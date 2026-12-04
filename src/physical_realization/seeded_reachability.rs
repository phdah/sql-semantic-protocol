//! Seeded deterministic selection and global compatibility (TASK-171).
//!
//! This module selects the canonical TASK-170 rejection alternatives with a
//! stable deterministic reference mapping and classifies the joint selection of
//! several terminals over one shared physical source. It never re-enumerates
//! alternatives or reparses SQL: the TASK-170 plan owns the authoritative
//! alternative order, samples and impossible leaf outcomes.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::constraints::{ConstraintEnforcement, RelationConstraint};
use crate::outcome_goals::OutcomeGoal;
use crate::protocol::{ColumnDomain, ColumnRef, LiteralValue};

/// SplitMix64 finalizer constant that mixes the caller seed before indexing.
const MIX_ADD: u64 = 0x9E37_79B9_7F4A_7C15;
/// SplitMix64 finalizer multiplier applied after the first shift.
const MIX_MUL_1: u64 = 0xBF58_476D_1CE4_E5B9;
/// SplitMix64 finalizer multiplier applied after the second shift.
const MIX_MUL_2: u64 = 0x94D0_49BB_1331_11EB;

/// Stable machine-readable reasons emitted by the seeded reachability plan.
pub mod reason {
    /// The caller supplied no seeds to select from.
    pub const SEED_SET_EMPTY: &str = "seeded_seed_set_empty";
    /// A terminal has no feasible alternative to select.
    pub const NO_FEASIBLE_ALTERNATIVE: &str = "seeded_no_feasible_alternative";
    /// Two terminals assign different literals to one shared source column.
    pub const CONFLICTING_SHARED_COLUMN: &str = "seeded_assignment_conflicting_shared_column";
    /// An assigned literal violates an enforced NOT NULL or PRIMARY KEY.
    pub const ENFORCED_CONSTRAINT_VIOLATION: &str =
        "seeded_assignment_violates_enforced_constraint";
}

/// Whether a seeded plan is exact, impossible or residual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhysicalSeededReachabilityProof {
    /// Every exact terminal carries its seeded selections and reachability.
    Exact(PhysicalSeededReachability),
    /// A complete source proves the requested rows cannot be realized.
    Impossible {
        /// Stable machine-readable reason.
        reason: String,
        /// Terminal identity for a per-terminal boundary, or `None` when the
        /// underlying plan-level failure has no terminal identity.
        terminal_id: Option<String>,
    },
    /// Missing or unproved semantics prevent a fabricated selection.
    Residual {
        /// Stable machine-readable reason.
        reason: String,
        /// Terminal identity for a per-terminal boundary, or `None` when the
        /// underlying plan-level failure has no terminal identity.
        terminal_id: Option<String>,
    },
}

/// One exact seeded reachability proof over a single closed-world source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalSeededReachability {
    snapshot: PhysicalWriteState,
    seeds: Vec<u64>,
    terminals: Vec<TerminalSeededReachability>,
    assignments: Vec<SeedAssignment>,
}

impl PhysicalSeededReachability {
    /// The single complete physical source snapshot used by every terminal.
    pub fn snapshot(&self) -> &PhysicalWriteState {
        &self.snapshot
    }

    /// Sorted, deduplicated seeds that were evaluated.
    pub fn seeds(&self) -> &[u64] {
        &self.seeds
    }

    /// Per-terminal reachability, sorted by `terminal_id`.
    pub fn terminals(&self) -> &[TerminalSeededReachability] {
        &self.terminals
    }

    /// One joint selection per evaluated seed, in ascending seed order.
    pub fn seed_assignments(&self) -> &[SeedAssignment] {
        &self.assignments
    }
}

/// One terminal's seeded reachability over the evaluated seed set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalSeededReachability {
    terminal_id: String,
    predicate_id: String,
    source_relation: String,
    requested_rows: u64,
    present_rows: u64,
    availability: TerminalAvailability,
    referenced_source_columns: Vec<ColumnRef>,
    source_domains: Vec<ColumnDomain>,
    output_columns: Vec<String>,
    output_domains: Vec<ColumnDomain>,
    feasible_alternative_ids: Vec<String>,
    reached_alternative_ids: Vec<String>,
    unreached_alternative_ids: Vec<String>,
    impossible_outcomes: Vec<ImpossibleLeafOutcome>,
    boundary: Option<String>,
}

impl TerminalSeededReachability {
    /// Canonical terminal layer identity.
    pub fn terminal_id(&self) -> &str {
        &self.terminal_id
    }

    /// Stable local identity of the terminal's WHERE predicate tree.
    pub fn predicate_id(&self) -> &str {
        &self.predicate_id
    }

    /// The one physical source relation shared by every terminal.
    pub fn source_relation(&self) -> &str {
        &self.source_relation
    }

    /// Exact requested terminal output rows, copied from TASK-169.
    pub fn requested_rows(&self) -> u64 {
        self.requested_rows
    }

    /// Source occurrences whose predicate tree evaluates to TRUE.
    pub fn present_rows(&self) -> u64 {
        self.present_rows
    }

    /// Present or proven-absent classification, copied from TASK-169.
    pub fn availability(&self) -> &TerminalAvailability {
        &self.availability
    }

    /// Qualified source columns referenced by the complete predicate tree.
    pub fn referenced_source_columns(&self) -> &[ColumnRef] {
        &self.referenced_source_columns
    }

    /// Domains derived for the referenced source columns by the analysis layer.
    pub fn source_domains(&self) -> &[ColumnDomain] {
        &self.source_domains
    }

    /// Output column names in SELECT-list order.
    pub fn output_columns(&self) -> &[String] {
        &self.output_columns
    }

    /// Exact domains of the complete realized terminal output rows.
    pub fn output_domains(&self) -> &[ColumnDomain] {
        &self.output_domains
    }

    /// Every feasible alternative id in canonical TASK-170 order.
    pub fn feasible_alternative_ids(&self) -> &[String] {
        &self.feasible_alternative_ids
    }

    /// Alternatives selected by at least one evaluated seed, canonical order.
    pub fn reached_alternative_ids(&self) -> &[String] {
        &self.reached_alternative_ids
    }

    /// Feasible alternatives no evaluated seed selects, canonical order.
    pub fn unreached_alternative_ids(&self) -> &[String] {
        &self.unreached_alternative_ids
    }

    /// Impossible leaf outcomes inherited unchanged from TASK-170.
    pub fn impossible_outcomes(&self) -> &[ImpossibleLeafOutcome] {
        &self.impossible_outcomes
    }

    /// A per-terminal selection boundary, or `None` when selection is defined.
    pub fn boundary(&self) -> Option<&str> {
        self.boundary.as_deref()
    }
}

/// One terminal's selected alternative for one seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedSelection {
    terminal_id: String,
    alternative_id: String,
    goal: RejectionGoal,
    rejected_columns: Vec<ColumnRef>,
    sample_values: BTreeMap<ColumnRef, LiteralValue>,
}

impl SeedSelection {
    /// Terminal identity the selection belongs to.
    pub fn terminal_id(&self) -> &str {
        &self.terminal_id
    }

    /// Selected canonical alternative identity.
    pub fn alternative_id(&self) -> &str {
        &self.alternative_id
    }

    /// Complete-tree rejection goal of the selected alternative.
    pub fn goal(&self) -> RejectionGoal {
        self.goal
    }

    /// Columns whose selected leaf outcome is FALSE or UNKNOWN, sorted.
    pub fn rejected_columns(&self) -> &[ColumnRef] {
        &self.rejected_columns
    }

    /// Complete joint sample row of the selected alternative.
    pub fn sample_values(&self) -> &BTreeMap<ColumnRef, LiteralValue> {
        &self.sample_values
    }
}

/// The joint compatibility classification of one seed's selections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GlobalCompatibility {
    /// Every shared assigned column agrees and enforced constraints hold.
    Compatible {
        /// Merged union of every selected sample value.
        combined_sample_values: BTreeMap<ColumnRef, LiteralValue>,
    },
    /// A shared column disagrees or an enforced constraint is violated.
    Incompatible {
        /// Stable machine-readable reason.
        reason: String,
        /// First conflicting column in canonical column order.
        column: ColumnRef,
        /// Terminals participating in the conflict, in terminal-id order.
        terminal_ids: Vec<String>,
        /// Their assigned literals, in the same order.
        values: Vec<LiteralValue>,
    },
}

impl GlobalCompatibility {
    /// Stable protocol spelling.
    pub const fn status(&self) -> &'static str {
        match self {
            Self::Compatible { .. } => "compatible",
            Self::Incompatible { .. } => "incompatible",
        }
    }

    /// Merged values when the selections are compatible.
    pub fn combined_sample_values(&self) -> Option<&BTreeMap<ColumnRef, LiteralValue>> {
        match self {
            Self::Compatible {
                combined_sample_values,
            } => Some(combined_sample_values),
            Self::Incompatible { .. } => None,
        }
    }

    /// Stable reason when the selections are incompatible.
    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::Incompatible { reason, .. } => Some(reason),
            Self::Compatible { .. } => None,
        }
    }

    /// Conflicting column when the selections are incompatible.
    pub fn column(&self) -> Option<&ColumnRef> {
        match self {
            Self::Incompatible { column, .. } => Some(column),
            Self::Compatible { .. } => None,
        }
    }

    /// Participating terminals when the selections are incompatible.
    pub fn terminal_ids(&self) -> &[String] {
        match self {
            Self::Incompatible { terminal_ids, .. } => terminal_ids,
            Self::Compatible { .. } => &[],
        }
    }

    /// Conflicting literals when the selections are incompatible.
    pub fn values(&self) -> &[LiteralValue] {
        match self {
            Self::Incompatible { values, .. } => values,
            Self::Compatible { .. } => &[],
        }
    }
}

/// One seed's independent per-terminal selections and their joint classification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedAssignment {
    seed: u64,
    selections: Vec<SeedSelection>,
    compatibility: GlobalCompatibility,
}

impl SeedAssignment {
    /// The evaluated seed.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Selections in terminal-id order.
    pub fn selections(&self) -> &[SeedSelection] {
        &self.selections
    }

    /// Joint compatibility of the selections.
    pub fn compatibility(&self) -> &GlobalCompatibility {
        &self.compatibility
    }
}

/// Select one canonical alternative index from a seed and a feasible count.
///
/// The mapping is the documented SplitMix64 finalizer: a total deterministic
/// function of the seed over the caller's canonical order. It returns `None`
/// only for an empty alternative set, and it never divides by zero or panics.
pub fn stable_seed_index(seed: u64, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let modulus = u64::try_from(len).ok()?;
    let mut mixed = seed.wrapping_add(MIX_ADD);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(MIX_MUL_1);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(MIX_MUL_2);
    mixed ^= mixed >> 31;
    Some((mixed % modulus) as usize)
}

/// Sorted, deduplicated seeds. The reference mapping is order-independent, but
/// emission must not leak caller order.
fn normalized_seeds(seeds: &[u64]) -> Vec<u64> {
    let mut seeds = seeds.to_vec();
    seeds.sort_unstable();
    seeds.dedup();
    seeds
}

/// Columns whose leaf outcome is FALSE or UNKNOWN, sorted and deduplicated.
fn rejected_columns_from<'a>(
    requirements: impl Iterator<Item = (&'a ColumnRef, RejectionLeafOutcome)>,
) -> Vec<ColumnRef> {
    requirements
        .filter(|(_, outcome)| *outcome != RejectionLeafOutcome::True)
        .map(|(column, _)| column.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// The rejected columns of one canonical alternative.
fn rejected_columns(alternative: &RejectingAlternative) -> Vec<ColumnRef> {
    rejected_columns_from(
        alternative
            .requirements()
            .iter()
            .map(|requirement| (requirement.column(), requirement.outcome())),
    )
}

/// Enforced NOT NULL/PRIMARY KEY columns of the one shared source relation.
fn enforced_not_null_columns(bundle: &AnalysisBundle, relation: &str) -> BTreeSet<ColumnRef> {
    bundle
        .relation_constraints()
        .iter()
        .filter(|set| set.relation() == relation)
        .flat_map(|set| set.constraints())
        .filter(|constraint| {
            matches!(
                constraint,
                RelationConstraint::PrimaryKey(_) | RelationConstraint::NotNull(_)
            )
        })
        .filter(|constraint| {
            constraint
                .evidence()
                .iter()
                .any(|evidence| evidence.enforcement() == ConstraintEnforcement::Enforced)
        })
        .flat_map(|constraint| {
            constraint
                .columns()
                .iter()
                .map(|name| ColumnRef::new(Some(relation.to_string()), name.clone()))
        })
        .collect()
}

fn conflict(
    reason: impl Into<String>,
    column: ColumnRef,
    assigned: &[(String, LiteralValue)],
) -> GlobalCompatibility {
    GlobalCompatibility::Incompatible {
        reason: reason.into(),
        column,
        terminal_ids: assigned.iter().map(|(id, _)| id.clone()).collect(),
        values: assigned.iter().map(|(_, value)| value.clone()).collect(),
    }
}

/// Merge selected samples in terminal-id order.
///
/// The first shared column whose assigned literals differ produces an
/// `incompatible` classification with every participating terminal and value.
/// After a successful merge, an enforced NOT NULL/PRIMARY KEY column that was
/// assigned NULL is likewise `incompatible`.
fn merge_compatibility<'a>(
    selections: impl Iterator<Item = (&'a str, &'a BTreeMap<ColumnRef, LiteralValue>)>,
    forbidden_nulls: &BTreeSet<ColumnRef>,
) -> GlobalCompatibility {
    let mut combined = BTreeMap::new();
    let mut assigned = BTreeMap::<ColumnRef, Vec<(String, LiteralValue)>>::new();
    for (terminal_id, sample_values) in selections {
        for (column, value) in sample_values {
            let entries = assigned.entry(column.clone()).or_default();
            entries.push((terminal_id.to_string(), value.clone()));
            match combined.get(column) {
                Some(existing) if existing != value => {
                    return conflict(reason::CONFLICTING_SHARED_COLUMN, column.clone(), entries);
                }
                Some(_) => {}
                None => {
                    combined.insert(column.clone(), value.clone());
                }
            }
        }
    }
    for (column, entries) in &assigned {
        let assigns_null = entries
            .iter()
            .any(|(_, value)| matches!(value, LiteralValue::Null));
        if assigns_null && forbidden_nulls.contains(column) {
            let null_entries = entries
                .iter()
                .filter(|(_, value)| matches!(value, LiteralValue::Null))
                .cloned()
                .collect::<Vec<_>>();
            return conflict(
                reason::ENFORCED_CONSTRAINT_VIOLATION,
                column.clone(),
                &null_entries,
            );
        }
    }
    GlobalCompatibility::Compatible {
        combined_sample_values: combined,
    }
}

/// Build one terminal's reachability over the evaluated seed set.
fn terminal_reachability(
    terminal: &TerminalRejectionAlternatives,
    seeds: &[u64],
) -> TerminalSeededReachability {
    let feasible_alternative_ids = terminal
        .alternatives()
        .iter()
        .map(|alternative| alternative.alternative_id().to_string())
        .collect::<Vec<_>>();
    let reached = seeds
        .iter()
        .filter_map(|&seed| stable_seed_index(seed, feasible_alternative_ids.len()))
        .filter_map(|index| feasible_alternative_ids.get(index))
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let reached_alternative_ids = feasible_alternative_ids
        .iter()
        .filter(|id| reached.contains(id.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    let unreached_alternative_ids = feasible_alternative_ids
        .iter()
        .filter(|id| !reached.contains(id.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    let boundary = feasible_alternative_ids
        .is_empty()
        .then(|| reason::NO_FEASIBLE_ALTERNATIVE.to_string());
    TerminalSeededReachability {
        terminal_id: terminal.terminal_id().to_string(),
        predicate_id: terminal.predicate_id().to_string(),
        source_relation: terminal.source_relation().to_string(),
        requested_rows: terminal.requested_rows(),
        present_rows: terminal.present_rows(),
        availability: terminal.availability().clone(),
        referenced_source_columns: terminal.referenced_source_columns().to_vec(),
        source_domains: terminal.source_domains().to_vec(),
        output_columns: terminal.output_columns().to_vec(),
        output_domains: terminal.output_domains().to_vec(),
        feasible_alternative_ids,
        reached_alternative_ids,
        unreached_alternative_ids,
        impossible_outcomes: terminal.impossible_outcomes().to_vec(),
        boundary,
    }
}

/// Build one seed's independent selections and joint compatibility.
fn seed_assignment(
    alternatives: &PhysicalRejectionAlternatives,
    forbidden_nulls: &BTreeSet<ColumnRef>,
    seed: u64,
) -> SeedAssignment {
    let mut selections = Vec::new();
    for terminal in alternatives.terminals() {
        let feasible = terminal.alternatives();
        let Some(alternative) =
            stable_seed_index(seed, feasible.len()).and_then(|index| feasible.get(index))
        else {
            continue;
        };
        selections.push(SeedSelection {
            terminal_id: terminal.terminal_id().to_string(),
            alternative_id: alternative.alternative_id().to_string(),
            goal: alternative.goal(),
            rejected_columns: rejected_columns(alternative),
            sample_values: alternative.sample_values().clone(),
        });
    }
    let compatibility = merge_compatibility(
        selections
            .iter()
            .map(|selection| (selection.terminal_id.as_str(), &selection.sample_values)),
        forbidden_nulls,
    );
    SeedAssignment {
        seed,
        selections,
        compatibility,
    }
}

/// Select canonical TASK-170 rejection alternatives for a deterministic seed set
/// and classify their joint global compatibility.
///
/// The TASK-170 plan is evaluated first, so its `Impossible` and `Residual`
/// classifications propagate unchanged. Seeds are sorted and deduplicated; an
/// empty seed set is a plan-level `Residual`. Each terminal independently
/// selects `stable_seed_index(seed, feasible_count)`; a terminal without feasible
/// alternatives records a per-terminal boundary rather than failing the plan.
/// Joint conflicts are `incompatible`, never `Impossible`.
pub fn physical_seeded_reachability_plan(
    bundle: &AnalysisBundle,
    goals: &[OutcomeGoal],
    snapshots: &[PhysicalWriteState],
    seeds: &[u64],
) -> PhysicalSeededReachabilityProof {
    let alternatives = match physical_rejection_alternatives_plan(bundle, goals, snapshots) {
        PhysicalRejectionAlternativesProof::Exact(alternatives) => alternatives,
        PhysicalRejectionAlternativesProof::Impossible {
            reason,
            terminal_id,
        } => {
            return PhysicalSeededReachabilityProof::Impossible {
                reason,
                terminal_id,
            }
        }
        PhysicalRejectionAlternativesProof::Residual {
            reason,
            terminal_id,
        } => {
            return PhysicalSeededReachabilityProof::Residual {
                reason,
                terminal_id,
            }
        }
    };
    let seeds = normalized_seeds(seeds);
    if seeds.is_empty() {
        return PhysicalSeededReachabilityProof::Residual {
            reason: reason::SEED_SET_EMPTY.to_string(),
            terminal_id: None,
        };
    }
    let forbidden_nulls = enforced_not_null_columns(bundle, alternatives.snapshot().relation());
    let terminals = alternatives
        .terminals()
        .iter()
        .map(|terminal| terminal_reachability(terminal, &seeds))
        .collect::<Vec<_>>();
    let assignments = seeds
        .iter()
        .map(|&seed| seed_assignment(&alternatives, &forbidden_nulls, seed))
        .collect::<Vec<_>>();
    PhysicalSeededReachabilityProof::Exact(PhysicalSeededReachability {
        snapshot: alternatives.snapshot().clone(),
        seeds,
        terminals,
        assignments,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(name: &str) -> ColumnRef {
        ColumnRef::new(Some("t".to_string()), name.to_string())
    }

    fn number(value: i64) -> LiteralValue {
        LiteralValue::Number(value.to_string())
    }

    fn samples(pairs: &[(&str, LiteralValue)]) -> BTreeMap<ColumnRef, LiteralValue> {
        pairs
            .iter()
            .map(|(name, value)| (column(name), value.clone()))
            .collect()
    }

    #[test]
    fn empty_alternative_sets_have_no_seeded_index() {
        assert_eq!(stable_seed_index(0, 0), None);
        assert_eq!(stable_seed_index(u64::MAX, 0), None);
    }

    #[test]
    fn two_way_selection_matches_the_reference_sequence() {
        let indices = (0u64..=15)
            .map(|seed| stable_seed_index(seed, 2))
            .collect::<Vec<_>>();
        assert_eq!(
            indices,
            vec![
                Some(1),
                Some(1),
                Some(0),
                Some(1),
                Some(0),
                Some(0),
                Some(0),
                Some(1),
                Some(0),
                Some(0),
                Some(0),
                Some(1),
                Some(1),
                Some(1),
                Some(0),
                Some(1),
            ]
        );
    }

    #[test]
    fn three_way_selection_matches_the_reference_sequence() {
        let indices = (0u64..=15)
            .map(|seed| stable_seed_index(seed, 3))
            .collect::<Vec<_>>();
        assert_eq!(
            indices,
            vec![
                Some(1),
                Some(2),
                Some(1),
                Some(0),
                Some(1),
                Some(2),
                Some(2),
                Some(0),
                Some(1),
                Some(1),
                Some(1),
                Some(0),
                Some(0),
                Some(1),
                Some(2),
                Some(2),
            ]
        );
    }

    #[test]
    fn four_way_selection_matches_the_reference_sequence() {
        let indices = (0u64..=15)
            .map(|seed| stable_seed_index(seed, 4))
            .collect::<Vec<_>>();
        assert_eq!(
            indices,
            vec![
                Some(3),
                Some(1),
                Some(2),
                Some(1),
                Some(2),
                Some(2),
                Some(0),
                Some(3),
                Some(2),
                Some(0),
                Some(2),
                Some(1),
                Some(3),
                Some(3),
                Some(2),
                Some(1),
            ]
        );
    }

    #[test]
    fn every_index_stays_inside_the_feasible_set() {
        for len in 1..=9usize {
            for seed in 0u64..=255 {
                let index = stable_seed_index(seed, len).expect("nonempty set");
                assert!(index < len, "seed {seed}, len {len}, index {index}");
            }
        }
    }

    #[test]
    fn rejected_columns_keep_false_and_unknown_only_sorted_and_deduped() {
        let a = column("a");
        let b = column("b");
        let requirements = vec![
            (&a, RejectionLeafOutcome::True),
            (&b, RejectionLeafOutcome::False),
            (&a, RejectionLeafOutcome::Unknown),
            (&b, RejectionLeafOutcome::False),
        ];
        assert_eq!(rejected_columns_from(requirements.into_iter()), vec![a, b]);
    }

    #[test]
    fn compatible_selections_merge_disjoint_samples() {
        let first = samples(&[("a", number(0)), ("b", number(1))]);
        let second = samples(&[("c", LiteralValue::Null)]);
        let merged = merge_compatibility(
            [("terminal-1", &first), ("terminal-2", &second)].into_iter(),
            &BTreeSet::new(),
        );
        assert_eq!(merged.status(), "compatible");
        assert_eq!(
            merged.combined_sample_values(),
            Some(&samples(&[
                ("a", number(0)),
                ("b", number(1)),
                ("c", LiteralValue::Null)
            ]))
        );
    }

    #[test]
    fn a_conflicting_shared_column_names_both_terminals_and_values() {
        let first = samples(&[("a", number(1)), ("b", number(0))]);
        let second = samples(&[("a", number(6)), ("b", number(0))]);
        let merged = merge_compatibility(
            [("terminal-1", &first), ("terminal-2", &second)].into_iter(),
            &BTreeSet::new(),
        );
        assert_eq!(merged.status(), "incompatible");
        assert_eq!(merged.reason(), Some(reason::CONFLICTING_SHARED_COLUMN));
        assert_eq!(merged.column(), Some(&column("a")));
        assert_eq!(
            merged.terminal_ids(),
            ["terminal-1".to_string(), "terminal-2".to_string()]
        );
        assert_eq!(merged.values(), [number(1), number(6)]);
    }

    #[test]
    fn a_null_assignment_to_an_enforced_not_null_column_is_incompatible() {
        let selection = samples(&[("a", number(1)), ("b", LiteralValue::Null)]);
        let forbidden = BTreeSet::from([column("b")]);
        let merged = merge_compatibility([("terminal-1", &selection)].into_iter(), &forbidden);
        assert_eq!(merged.status(), "incompatible");
        assert_eq!(merged.reason(), Some(reason::ENFORCED_CONSTRAINT_VIOLATION));
        assert_eq!(merged.column(), Some(&column("b")));
        assert_eq!(merged.terminal_ids(), ["terminal-1".to_string()]);
        assert_eq!(merged.values(), [LiteralValue::Null]);
    }

    #[test]
    fn seeds_are_sorted_and_deduplicated_before_selection() {
        assert_eq!(normalized_seeds(&[7, 0, 7, 3, 0]), vec![0, 3, 7]);
        assert!(normalized_seeds(&[]).is_empty());
    }
}
