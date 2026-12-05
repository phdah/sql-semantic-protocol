//! Project-wide per-terminal snapshots over caller-attested complete sources (TASK-172).
//!
//! One [`AnalysisBundle`] may carry several terminal goals over one or more
//! physically controlled relations. This module dispatches each terminal to the
//! existing exact planner that owns its shape, in the fixed precedence
//! `set > window > grouped > row filter`, and composes their complete source and
//! terminal evidence without adding SQL semantics. Joins, CTEs and goals that
//! are not exact row targets fail closed; no planner is asked to approximate
//! them and no independent witness conjunction is inferred.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::boolean_witness::SqlTruth;
use crate::outcome_goals::OutcomeGoal;
use crate::protocol::{
    ColumnDomain, ColumnRef, LiteralExpression, LiteralType, LiteralValue, SetMode, ValueDomain,
};

/// Stable machine-readable reasons emitted by the project plan.
mod reason {
    pub(super) const EMPTY_TERMINALS: &str = "project_requires_at_least_one_terminal";
    pub(super) const EMPTY_SNAPSHOTS: &str = "project_requires_at_least_one_snapshot";
    pub(super) const DUPLICATE_SNAPSHOT: &str = "project_snapshot_duplicate_relation";
    pub(super) const SOURCE_SET_MISMATCH: &str = "project_snapshot_source_set_mismatch";
    pub(super) const DUPLICATE_TERMINAL: &str = "project_terminal_goal_layer_ids_not_distinct";
    pub(super) const LAYER_MISSING: &str = "terminal_layer_not_in_bundle";
    pub(super) const GOAL_NOT_EXACT: &str = "terminal_goal_not_exact_row_target";
    pub(super) const JOIN_OR_CTE: &str = "project_terminal_join_or_cte_not_supported";
    pub(super) const DOMAIN_MISSING: &str = "project_terminal_output_domain_missing";
    pub(super) const OUTPUT_VALUE_MISSING: &str = "project_terminal_output_value_missing";
    pub(super) const LAYER_QUERY_UNSUPPORTED: &str = "terminal_layer_has_no_supported_query";
    pub(super) const PLAN_NO_SUMMARY: &str = "terminal_plan_returned_no_summary";
    pub(super) const ROW_CELL_MISSING: &str = "terminal_row_cell_missing";
    pub(super) const REQUESTED_ROWS_UNREACHABLE: &str = "requested_rows_unreachable";
    pub(super) const REQUESTED_ROWS_SURPLUS: &str = "requested_rows_below_present_occurrences";
}

/// The physical shape that owns one terminal's complete evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalProjectTerminalShape {
    /// A nested or flat SQL set operation with tuple-level multiplicity.
    Set,
    /// A QUALIFY window terminal with selected and NOT TRUE identities.
    Window,
    /// A GROUP BY or global aggregate terminal with group-correlated HAVING.
    Grouped,
    /// A single-source row-filter terminal with complete-tree truth cells.
    RowFilter,
}

impl PhysicalProjectTerminalShape {
    /// Stable protocol discriminator.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Set => "set",
            Self::Window => "window",
            Self::Grouped => "grouped",
            Self::RowFilter => "row_filter",
        }
    }
}

/// Complete SQL truth for one physical source occurrence of a row-filter terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRowMembership {
    row_id: String,
    truth: SqlTruth,
}

impl ProjectRowMembership {
    /// Stable physical occurrence identity `"{relation}#{ordinal}"`.
    pub fn row_id(&self) -> &str {
        &self.row_id
    }

    /// Complete-tree SQL truth, never a collapsed TRUE/NOT TRUE label.
    pub fn truth(&self) -> SqlTruth {
        self.truth
    }
}

/// Group-correlated HAVING evidence for one grouped terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectGroupMembership {
    key: Option<i128>,
    source_row_ids: Vec<String>,
    having_truth: Option<SqlTruth>,
    survives: bool,
}

impl ProjectGroupMembership {
    /// The single grouping key, or `None` for the SQL NULL key.
    pub fn key(&self) -> Option<i128> {
        self.key
    }

    /// Complete physical source occurrences contributing to this group.
    pub fn source_row_ids(&self) -> &[String] {
        &self.source_row_ids
    }

    /// The group's complete HAVING truth, or `None` without HAVING.
    pub fn having_truth(&self) -> Option<SqlTruth> {
        self.having_truth
    }

    /// Whether the group survives the terminal's HAVING predicate.
    pub fn survives(&self) -> bool {
        self.survives
    }
}

/// Per-leaf TRUE/FALSE/UNKNOWN and page rejection evidence for one set branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectSetBranchMembership {
    source: String,
    selected_row_ids: Vec<String>,
    false_row_ids: Vec<String>,
    unknown_row_ids: Vec<String>,
    page_rejected_row_ids: Vec<String>,
}

impl ProjectSetBranchMembership {
    /// The branch's physical source relation.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Row identities whose branch predicate and page window selected them.
    pub fn selected_row_ids(&self) -> &[String] {
        &self.selected_row_ids
    }

    /// Row identities whose branch predicate is SQL FALSE.
    pub fn false_row_ids(&self) -> &[String] {
        &self.false_row_ids
    }

    /// Row identities whose branch predicate is SQL UNKNOWN.
    pub fn unknown_row_ids(&self) -> &[String] {
        &self.unknown_row_ids
    }

    /// Row identities rejected only by branch-local pagination.
    pub fn page_rejected_row_ids(&self) -> &[String] {
        &self.page_rejected_row_ids
    }
}

/// One NULL-safe positional tuple and its closed-world terminal multiplicity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectSetTupleMembership {
    values: Vec<Option<i128>>,
    output_count: u64,
}

impl ProjectSetTupleMembership {
    /// NULL-safe positional tuple values.
    pub fn values(&self) -> &[Option<i128>] {
        &self.values
    }

    /// Closed-world terminal multiplicity, including zero for absent tuples.
    pub fn output_count(&self) -> u64 {
        self.output_count
    }
}

/// Shape-specific membership evidence for one exact terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhysicalProjectTerminalMembership {
    /// One complete-tree truth cell per source occurrence.
    RowFilter {
        /// Source rows in physical insertion order.
        rows: Vec<ProjectRowMembership>,
    },
    /// One group-correlated HAVING row per grouping key.
    Grouped {
        /// Groups in canonical key order, including NULL and rejected groups.
        groups: Vec<ProjectGroupMembership>,
    },
    /// Selected and NOT TRUE identities of a window/QUALIFY terminal.
    Window {
        /// Every physical source occurrence, in source order.
        source_row_ids: Vec<String>,
        /// Occurrences surviving QUALIFY, in terminal order.
        terminal_row_ids: Vec<String>,
        /// Occurrences for which QUALIFY is NOT TRUE.
        rejected_row_ids: Vec<String>,
    },
    /// Per-branch partition and complete tuple multiplicities of a set terminal.
    Set {
        /// Canonical branch evidence in tree order.
        branches: Vec<ProjectSetBranchMembership>,
        /// Complete candidate tuple universe in canonical value order.
        tuples: Vec<ProjectSetTupleMembership>,
    },
}

impl PhysicalProjectTerminalMembership {
    /// Stable shape discriminator that matches the owning terminal.
    pub const fn shape(&self) -> PhysicalProjectTerminalShape {
        match self {
            Self::RowFilter { .. } => PhysicalProjectTerminalShape::RowFilter,
            Self::Grouped { .. } => PhysicalProjectTerminalShape::Grouped,
            Self::Window { .. } => PhysicalProjectTerminalShape::Window,
            Self::Set { .. } => PhysicalProjectTerminalShape::Set,
        }
    }
}

/// One exact terminal snapshot with its complete output bag and typed domains.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalProjectTerminalSnapshot {
    terminal_id: String,
    source_relations: Vec<String>,
    output_columns: Vec<String>,
    output_domains: Vec<ColumnDomain>,
    terminal: Vec<BTreeMap<String, LiteralValue>>,
    membership: PhysicalProjectTerminalMembership,
}

impl PhysicalProjectTerminalSnapshot {
    /// Canonical outcome-goal layer identity.
    pub fn terminal_id(&self) -> &str {
        &self.terminal_id
    }

    /// Physical source relations read by this terminal, sorted.
    pub fn source_relations(&self) -> &[String] {
        &self.source_relations
    }

    /// Output column names in SELECT-list order.
    pub fn output_columns(&self) -> &[String] {
        &self.output_columns
    }

    /// Exact typed domains aligned with [`Self::output_columns`].
    pub fn output_domains(&self) -> &[ColumnDomain] {
        &self.output_domains
    }

    /// Complete terminal row multiset preserving duplicates and SQL NULL.
    pub fn terminal(&self) -> &[BTreeMap<String, LiteralValue>] {
        &self.terminal
    }

    /// Shape-specific membership evidence.
    pub fn membership(&self) -> &PhysicalProjectTerminalMembership {
        &self.membership
    }

    /// The physical shape that produced this terminal.
    pub fn shape(&self) -> PhysicalProjectTerminalShape {
        self.membership.shape()
    }
}

/// One exact project-wide terminal proof over the supplied complete sources.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalProjectTerminalSnapshots {
    sources: Vec<PhysicalWriteState>,
    terminals: Vec<PhysicalProjectTerminalSnapshot>,
}

impl PhysicalProjectTerminalSnapshots {
    /// Complete source snapshots, sorted by relation name.
    pub fn sources(&self) -> &[PhysicalWriteState] {
        &self.sources
    }

    /// Exact terminal snapshots, sorted by canonical terminal identity.
    pub fn terminals(&self) -> &[PhysicalProjectTerminalSnapshot] {
        &self.terminals
    }
}

/// Whole-plan classification for the project snapshot composition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhysicalProjectTerminalSnapshotProof {
    /// Every terminal was proven exactly over the complete source set.
    Exact(PhysicalProjectTerminalSnapshots),
    /// A complete source proves the requested rows cannot be realized.
    Impossible {
        /// Stable machine-readable reason.
        reason: String,
        /// Terminal identity for a per-terminal boundary, or `None` for a
        /// plan-level failure.
        terminal_id: Option<String>,
    },
    /// Missing or unproved semantics prevent a fabricated snapshot.
    Residual {
        /// Stable machine-readable reason.
        reason: String,
        /// Terminal identity for a per-terminal boundary, or `None` for a
        /// plan-level failure.
        terminal_id: Option<String>,
    },
}

fn residual(
    reason: impl Into<String>,
    terminal_id: Option<String>,
) -> PhysicalProjectTerminalSnapshotProof {
    PhysicalProjectTerminalSnapshotProof::Residual {
        reason: reason.into(),
        terminal_id,
    }
}

fn impossible(
    reason: impl Into<String>,
    terminal_id: Option<String>,
) -> PhysicalProjectTerminalSnapshotProof {
    PhysicalProjectTerminalSnapshotProof::Impossible {
        reason: reason.into(),
        terminal_id,
    }
}

fn group_truth(truth: PhysicalAggregateTruth) -> SqlTruth {
    match truth {
        PhysicalAggregateTruth::True => SqlTruth::True,
        PhysicalAggregateTruth::False => SqlTruth::False,
        PhysicalAggregateTruth::Unknown => SqlTruth::Unknown,
    }
}

fn set_column_domain(domain: &PhysicalSetColumnDomain) -> ValueDomain {
    let mut literals = domain
        .values
        .iter()
        .map(|value| {
            LiteralExpression::new(
                LiteralType::Integer,
                LiteralValue::Number(value.to_string()),
            )
        })
        .collect::<Vec<_>>();
    if domain.contains_null {
        literals.push(LiteralExpression::new(
            LiteralType::Null,
            LiteralValue::Null,
        ));
    }
    ValueDomain::set(SetMode::Include, literals)
}

/// Convert an ordered output-domain map into the aligned [`ColumnDomain`] form.
fn ordered_domains(
    columns: &[String],
    domains: &BTreeMap<String, ValueDomain>,
) -> Result<Vec<ColumnDomain>, String> {
    columns
        .iter()
        .map(|name| {
            domains
                .get(name)
                .cloned()
                .map(|domain| ColumnDomain::new(ColumnRef::new(None, name.clone()), domain))
                .ok_or_else(|| format!("{}:{name}", reason::DOMAIN_MISSING))
        })
        .collect()
}

fn terminal_sources(
    bundle: &AnalysisBundle,
    terminal_id: &str,
) -> Result<BTreeSet<String>, PhysicalProjectTerminalSnapshotProof> {
    let mut walker = Walker::new(bundle);
    walker
        .visit(terminal_id)
        .map_err(|gap| residual(gap.as_str().to_string(), Some(terminal_id.to_string())))?;
    Ok(walker.sources)
}

fn query_for_terminal<'a>(
    bundle: &'a AnalysisBundle,
    terminal_id: &str,
) -> Result<&'a QueryStatement, PhysicalProjectTerminalSnapshotProof> {
    let Some(layer) = bundle
        .layers()
        .iter()
        .find(|layer| layer.id() == terminal_id)
    else {
        return Err(residual(
            reason::LAYER_MISSING,
            Some(terminal_id.to_string()),
        ));
    };
    query_for(bundle, layer).ok_or_else(|| {
        residual(
            reason::LAYER_QUERY_UNSUPPORTED,
            Some(terminal_id.to_string()),
        )
    })
}

fn terminal_shape(query: &QueryStatement) -> PhysicalProjectTerminalShape {
    if query.set_operation().is_some() {
        PhysicalProjectTerminalShape::Set
    } else if query.window_witness().is_some() {
        PhysicalProjectTerminalShape::Window
    } else if query.aggregation().is_some() {
        PhysicalProjectTerminalShape::Grouped
    } else {
        PhysicalProjectTerminalShape::RowFilter
    }
}

fn snapshot_subset(
    snapshots: &[PhysicalWriteState],
    sources: &BTreeSet<String>,
) -> Vec<PhysicalWriteState> {
    snapshots
        .iter()
        .filter(|snapshot| sources.contains(snapshot.relation()))
        .cloned()
        .collect()
}

fn project_output_row(
    output_columns: &[String],
    output_sources: &[ColumnRef],
    values: &BTreeMap<ColumnRef, LiteralValue>,
    terminal_id: &str,
) -> Result<BTreeMap<String, LiteralValue>, PhysicalProjectTerminalSnapshotProof> {
    let mut projected = BTreeMap::new();
    for (name, source) in output_columns.iter().zip(output_sources) {
        let Some(value) = values.get(source) else {
            return Err(residual(
                format!("{}:{name}", reason::OUTPUT_VALUE_MISSING),
                Some(terminal_id.to_string()),
            ));
        };
        projected.insert(name.clone(), value.clone());
    }
    Ok(projected)
}

fn enforce_requested_rows(
    terminal_id: &str,
    requested: u64,
    present: usize,
) -> Result<(), PhysicalProjectTerminalSnapshotProof> {
    let present = u64::try_from(present).unwrap_or(u64::MAX);
    if present < requested {
        Err(impossible(
            reason::REQUESTED_ROWS_UNREACHABLE,
            Some(terminal_id.to_string()),
        ))
    } else if present > requested {
        Err(residual(
            reason::REQUESTED_ROWS_SURPLUS,
            Some(terminal_id.to_string()),
        ))
    } else {
        Ok(())
    }
}

fn row_filter_snapshot(
    bundle: &AnalysisBundle,
    goal: &OutcomeGoal,
    snapshots: &[PhysicalWriteState],
    sources: &BTreeSet<String>,
) -> Result<PhysicalProjectTerminalSnapshot, PhysicalProjectTerminalSnapshotProof> {
    let terminal_id = goal.layer_id().to_string();
    let proof =
        physical_terminal_outcome_vectors_plan(bundle, std::slice::from_ref(goal), snapshots);
    let vectors = match proof {
        PhysicalTerminalOutcomeVectorProof::Exact(vectors) => vectors,
        PhysicalTerminalOutcomeVectorProof::Impossible { reason } => {
            return Err(impossible(reason, Some(terminal_id)))
        }
        PhysicalTerminalOutcomeVectorProof::Residual { reason } => {
            return Err(residual(reason, Some(terminal_id)))
        }
    };
    let Some(summary) = vectors.terminals().first() else {
        return Err(residual(reason::PLAN_NO_SUMMARY, Some(terminal_id)));
    };
    let output_columns = summary.output_columns().to_vec();
    let output_sources = summary.output_source_columns();
    let mut terminal = Vec::new();
    let mut rows = Vec::new();
    for row in vectors.rows() {
        let Some(cell) = row
            .truths()
            .iter()
            .find(|truth| truth.terminal_id() == terminal_id)
        else {
            return Err(residual(reason::ROW_CELL_MISSING, Some(terminal_id)));
        };
        rows.push(ProjectRowMembership {
            row_id: row.row_id().to_string(),
            truth: cell.truth(),
        });
        if cell.truth() != SqlTruth::True {
            continue;
        }
        let projected =
            project_output_row(&output_columns, output_sources, row.values(), &terminal_id)?;
        terminal.push(projected);
    }
    Ok(PhysicalProjectTerminalSnapshot {
        terminal_id,
        source_relations: sources.iter().cloned().collect(),
        output_columns,
        output_domains: summary.output_domains().to_vec(),
        terminal,
        membership: PhysicalProjectTerminalMembership::RowFilter { rows },
    })
}

fn grouped_snapshot(
    bundle: &AnalysisBundle,
    goal: &OutcomeGoal,
    snapshots: &[PhysicalWriteState],
    query: &QueryStatement,
) -> Result<PhysicalProjectTerminalSnapshot, PhysicalProjectTerminalSnapshotProof> {
    let terminal_id = goal.layer_id().to_string();
    let proof = physical_finite_aggregate_bag_plan(bundle, &terminal_id, snapshots);
    let exact = match proof {
        PhysicalFiniteAggregateProof::Exact(exact) => exact,
        PhysicalFiniteAggregateProof::Impossible { reason } => {
            return Err(impossible(reason, Some(terminal_id)))
        }
        PhysicalFiniteAggregateProof::Residual { reason } => {
            return Err(residual(reason, Some(terminal_id)))
        }
    };
    let output_columns = query
        .output()
        .columns()
        .iter()
        .map(|column| column.name().to_string())
        .collect::<Vec<_>>();
    let output_domains = ordered_domains(&output_columns, &exact.terminal_domains)
        .map_err(|reason| residual(reason, Some(terminal_id.clone())))?;
    let groups = exact
        .groups
        .iter()
        .map(|group| {
            let having_truth = group.having_truth.map(group_truth);
            ProjectGroupMembership {
                key: group.key,
                source_row_ids: group.source_row_ids.clone(),
                having_truth,
                survives: having_truth.is_none_or(|truth| truth == SqlTruth::True),
            }
        })
        .collect();
    enforce_requested_rows(
        &terminal_id,
        goal.rows()
            .expect("project plan rejects goals without exact rows before dispatch"),
        exact.terminal.len(),
    )?;
    Ok(PhysicalProjectTerminalSnapshot {
        terminal_id,
        source_relations: vec![exact.source.clone()],
        output_columns,
        output_domains,
        terminal: exact.terminal.clone(),
        membership: PhysicalProjectTerminalMembership::Grouped { groups },
    })
}

fn window_snapshot(
    bundle: &AnalysisBundle,
    goal: &OutcomeGoal,
    snapshots: &[PhysicalWriteState],
    query: &QueryStatement,
) -> Result<PhysicalProjectTerminalSnapshot, PhysicalProjectTerminalSnapshotProof> {
    let terminal_id = goal.layer_id().to_string();
    let proof = physical_finite_window_bag_plan(bundle, &terminal_id, snapshots);
    let exact = match proof {
        PhysicalFiniteWindowProof::Exact(exact) => exact,
        PhysicalFiniteWindowProof::Impossible { reason } => {
            return Err(impossible(reason, Some(terminal_id)))
        }
        PhysicalFiniteWindowProof::Residual { reason } => {
            return Err(residual(reason, Some(terminal_id)))
        }
    };
    let output_columns = query
        .output()
        .columns()
        .iter()
        .map(|column| column.name().to_string())
        .collect::<Vec<_>>();
    let output_domains = ordered_domains(&output_columns, &exact.terminal_domains)
        .map_err(|reason| residual(reason, Some(terminal_id.clone())))?;
    enforce_requested_rows(
        &terminal_id,
        goal.rows()
            .expect("project plan rejects goals without exact rows before dispatch"),
        exact.terminal.len(),
    )?;
    Ok(PhysicalProjectTerminalSnapshot {
        terminal_id,
        source_relations: vec![exact.source.clone()],
        output_columns,
        output_domains,
        terminal: exact.terminal.clone(),
        membership: PhysicalProjectTerminalMembership::Window {
            source_row_ids: exact.source_row_ids.clone(),
            terminal_row_ids: exact.terminal_row_ids.clone(),
            rejected_row_ids: exact.rejected_row_ids.clone(),
        },
    })
}

fn set_snapshot(
    bundle: &AnalysisBundle,
    goal: &OutcomeGoal,
    snapshots: &[PhysicalWriteState],
    query: &QueryStatement,
) -> Result<PhysicalProjectTerminalSnapshot, PhysicalProjectTerminalSnapshotProof> {
    let terminal_id = goal.layer_id().to_string();
    let proof = physical_finite_set_tree_plan(bundle, &terminal_id, snapshots);
    let exact = match proof {
        PhysicalFiniteSetTreeProof::Exact(exact) => exact,
        PhysicalFiniteSetTreeProof::Impossible { reason } => {
            return Err(impossible(reason, Some(terminal_id)))
        }
        PhysicalFiniteSetTreeProof::Residual { reason } => {
            return Err(residual(reason, Some(terminal_id)))
        }
    };
    let output_columns = query
        .output()
        .columns()
        .iter()
        .map(|column| column.name().to_string())
        .collect::<Vec<_>>();
    if exact.terminal_domains.len() != output_columns.len() {
        return Err(residual(reason::DOMAIN_MISSING, Some(terminal_id)));
    }
    let output_domains = exact
        .terminal_domains
        .iter()
        .zip(&output_columns)
        .map(|(domain, name)| {
            ColumnDomain::new(
                ColumnRef::new(None, name.clone()),
                set_column_domain(domain),
            )
        })
        .collect::<Vec<_>>();
    let branches = exact
        .branches
        .iter()
        .map(|branch| ProjectSetBranchMembership {
            source: branch.source.clone(),
            selected_row_ids: branch.selected_row_ids.clone(),
            false_row_ids: branch.false_row_ids.clone(),
            unknown_row_ids: branch.unknown_row_ids.clone(),
            page_rejected_row_ids: branch.page_rejected_row_ids.clone(),
        })
        .collect();
    let tuples = exact
        .tuples
        .iter()
        .map(|tuple| ProjectSetTupleMembership {
            values: tuple.values.clone(),
            output_count: tuple.output_count,
        })
        .collect();
    enforce_requested_rows(
        &terminal_id,
        goal.rows()
            .expect("project plan rejects goals without exact rows before dispatch"),
        exact.terminal.len(),
    )?;
    Ok(PhysicalProjectTerminalSnapshot {
        terminal_id,
        source_relations: exact.sources.clone(),
        output_columns,
        output_domains,
        terminal: exact.terminal.clone(),
        membership: PhysicalProjectTerminalMembership::Set { branches, tuples },
    })
}

/// Evaluate every terminal goal over the caller-attested complete source set.
///
/// Supplied snapshot relations must equal the union of every terminal's
/// transitive physical sources. Each terminal dispatches to its canonical exact
/// planner; the first non-exact terminal determines the whole-plan
/// `Impossible`/`Residual` classification with its terminal identity. Terminals
/// are ordered by canonical layer identity and sources by relation name, so the
/// result is deterministic.
pub fn physical_project_terminal_snapshot_plan(
    bundle: &AnalysisBundle,
    goals: &[OutcomeGoal],
    snapshots: &[PhysicalWriteState],
) -> PhysicalProjectTerminalSnapshotProof {
    if goals.is_empty() {
        return residual(reason::EMPTY_TERMINALS, None);
    }
    if snapshots.is_empty() {
        return residual(reason::EMPTY_SNAPSHOTS, None);
    }
    let mut relations = BTreeSet::new();
    for snapshot in snapshots {
        if !relations.insert(snapshot.relation().to_string()) {
            return residual(reason::DUPLICATE_SNAPSHOT, None);
        }
    }

    let mut ordered = goals.iter().collect::<Vec<_>>();
    ordered.sort_by(|left, right| left.layer_id().cmp(right.layer_id()));
    let mut seen = BTreeSet::new();
    for goal in &ordered {
        if !seen.insert(goal.layer_id()) {
            return residual(
                reason::DUPLICATE_TERMINAL,
                Some(goal.layer_id().to_string()),
            );
        }
    }

    struct Planned<'a> {
        goal: &'a OutcomeGoal,
        shape: PhysicalProjectTerminalShape,
        sources: BTreeSet<String>,
        query: &'a QueryStatement,
    }

    let mut union = BTreeSet::new();
    let mut planned = Vec::with_capacity(ordered.len());
    for goal in ordered {
        let terminal_id = goal.layer_id();
        if goal.rows().is_none() || goal.groups().is_some() || !goal.distributions().is_empty() {
            return residual(reason::GOAL_NOT_EXACT, Some(terminal_id.to_string()));
        }
        let query = match query_for_terminal(bundle, terminal_id) {
            Ok(query) => query,
            Err(proof) => return proof,
        };
        let sources = match terminal_sources(bundle, terminal_id) {
            Ok(sources) => sources,
            Err(proof) => return proof,
        };
        if query.cte_program().is_some() || !query.joins().is_empty() {
            return residual(reason::JOIN_OR_CTE, Some(terminal_id.to_string()));
        }
        union.extend(sources.iter().cloned());
        planned.push(Planned {
            goal,
            shape: terminal_shape(query),
            sources,
            query,
        });
    }
    if union != relations {
        return residual(reason::SOURCE_SET_MISMATCH, None);
    }

    let mut terminals = Vec::with_capacity(planned.len());
    for plan in planned {
        let subset = snapshot_subset(snapshots, &plan.sources);
        let built = match plan.shape {
            PhysicalProjectTerminalShape::RowFilter => {
                row_filter_snapshot(bundle, plan.goal, &subset, &plan.sources)
            }
            PhysicalProjectTerminalShape::Grouped => {
                grouped_snapshot(bundle, plan.goal, &subset, plan.query)
            }
            PhysicalProjectTerminalShape::Window => {
                window_snapshot(bundle, plan.goal, &subset, plan.query)
            }
            PhysicalProjectTerminalShape::Set => {
                set_snapshot(bundle, plan.goal, &subset, plan.query)
            }
        };
        match built {
            Ok(snapshot) => terminals.push(snapshot),
            Err(proof) => return proof,
        }
    }

    let mut sources = snapshots.to_vec();
    sources.sort_by(|left, right| left.relation().cmp(right.relation()));
    PhysicalProjectTerminalSnapshotProof::Exact(PhysicalProjectTerminalSnapshots {
        sources,
        terminals,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_discriminators_are_stable() {
        assert_eq!(PhysicalProjectTerminalShape::Set.as_str(), "set");
        assert_eq!(PhysicalProjectTerminalShape::Window.as_str(), "window");
        assert_eq!(PhysicalProjectTerminalShape::Grouped.as_str(), "grouped");
        assert_eq!(
            PhysicalProjectTerminalShape::RowFilter.as_str(),
            "row_filter"
        );
    }

    #[test]
    fn set_column_domain_includes_null_and_empty_cases() {
        let domain = PhysicalSetColumnDomain {
            values: vec![-1, 2],
            contains_null: true,
        };
        let converted = set_column_domain(&domain);
        assert_eq!(converted.admits_null(), Some(true));
        assert_eq!(
            converted,
            ValueDomain::set(
                SetMode::Include,
                vec![
                    LiteralExpression::new(
                        LiteralType::Integer,
                        LiteralValue::Number("-1".to_string())
                    ),
                    LiteralExpression::new(
                        LiteralType::Integer,
                        LiteralValue::Number("2".to_string())
                    ),
                    LiteralExpression::new(LiteralType::Null, LiteralValue::Null),
                ]
            )
        );
        let empty = set_column_domain(&PhysicalSetColumnDomain {
            values: Vec::new(),
            contains_null: false,
        });
        assert_eq!(empty, ValueDomain::Empty);
    }

    #[test]
    fn ordered_domains_name_a_missing_output_column() {
        let columns = vec!["a".to_string(), "b".to_string()];
        let domains = BTreeMap::from([(
            "a".to_string(),
            ValueDomain::set(SetMode::Include, Vec::new()),
        )]);
        let error = ordered_domains(&columns, &domains).expect_err("missing b");
        assert_eq!(error, format!("{}:b", reason::DOMAIN_MISSING));
    }

    #[test]
    fn project_output_row_reports_a_missing_source_value() {
        let columns = vec!["a".to_string()];
        let sources = vec![ColumnRef::new(Some("t".to_string()), "a".to_string())];
        let values = BTreeMap::new();
        let proof = project_output_row(&columns, &sources, &values, "terminal")
            .expect_err("missing source value");
        assert!(matches!(
            proof,
            PhysicalProjectTerminalSnapshotProof::Residual {
                reason: ref emitted_reason,
                ref terminal_id,
            } if emitted_reason
                == &format!("{}:a", reason::OUTPUT_VALUE_MISSING)
                && terminal_id.as_deref() == Some("terminal")
        ));
    }
}
