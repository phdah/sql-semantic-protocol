//! Per-source, per-terminal TRUE/FALSE/UNKNOWN and absence vectors (TASK-169).
//!
//! One complete closed-world physical source snapshot feeds every terminal, so
//! a per-row cell is evaluated over that row's canonical predicate tree. This
//! is an opt-in physical evidence sidecar, not a change to the protocol root.
//! Multi-source, grouped, windowed, set, join and CTE terminals stay explicit
//! `Residual` boundaries.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::boolean_witness::{
    BooleanRowConstraint, BooleanWitness, BooleanWitnessDirection, SqlTruth,
};
use crate::outcome_goals::OutcomeGoal;
use crate::protocol::{ColumnDomain, ColumnRef, LiteralValue};

/// Stable machine-readable reasons emitted by the vector plan.
mod reason {
    pub(super) const SNAPSHOT_COUNT: &str = "requires_exactly_one_closed_world_snapshot";
    pub(super) const EMPTY_GOALS: &str = "requires_at_least_one_terminal_goal";
    pub(super) const GOAL_NOT_EXACT: &str = "terminal_goal_not_exact_row_target";
    pub(super) const DUPLICATE_LAYER: &str = "terminal_goal_layer_ids_not_distinct";
    pub(super) const LAYER_MISSING: &str = "terminal_layer_not_in_bundle";
    pub(super) const NO_QUERY: &str = "terminal_layer_has_no_supported_query";
    pub(super) const NOT_ROW_FILTER: &str = "terminal_query_not_single_source_row_filter";
    pub(super) const SOURCE_COUNT: &str = "terminal_query_not_single_source";
    pub(super) const SOURCE_MISMATCH: &str = "terminal_query_source_mismatch";
    pub(super) const SCHEMA_MISSING: &str = "terminal_source_schema_missing";
    pub(super) const WITNESS_MISSING: &str = "terminal_boolean_witness_missing";
    pub(super) const WITNESS_NOT_EXACT: &str = "terminal_boolean_witness_not_exact";
    pub(super) const WITNESS_NO_COLUMNS: &str = "terminal_boolean_witness_has_no_columns";
    pub(super) const OTHER_SOURCE: &str = "terminal_predicate_references_other_source";
    pub(super) const MAPPING_FAILED: &str = "terminal_predicate_column_mapping_failed";
    pub(super) const OUTPUT_NOT_COPY: &str = "terminal_output_column_is_not_plain_source_copy";
    pub(super) const OUTPUT_OTHER_SOURCE: &str = "terminal_output_source_not_in_snapshot";
    pub(super) const OUTPUT_VALUE_MISSING: &str = "terminal_output_source_value_missing";
    pub(super) const UNSUPPORTED_SOURCE_SCALAR: &str = "unsupported_source_scalar";
    pub(super) const WITNESS_CONTRADICTION: &str = "witness_direction_contradiction";
    pub(super) const MISSING_REQUESTED: &str = "terminal_goal_missing_requested_rows";
    pub(super) const SURPLUS: &str = "requested_rows_below_present_occurrences";
}

const IMPOSSIBLE_DEFICIT: &str = "requested_rows_unreachable";

/// One exact per-row outcome vector, or a traceable failure boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhysicalTerminalOutcomeVectorProof {
    /// Every source occurrence carries a cell for every requested terminal.
    Exact(PhysicalTerminalOutcomeVectors),
    /// An attested complete source proves the requested rows cannot be realized.
    Impossible {
        /// Stable machine-readable reason.
        reason: String,
    },
    /// Missing or unproved semantics prevent a fabricated vector.
    Residual {
        /// Stable machine-readable reason.
        reason: String,
    },
}

/// One closed-world source snapshot and its per-terminal row vectors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalTerminalOutcomeVectors {
    sources: Vec<PhysicalWriteState>,
    terminals: Vec<PhysicalTerminalSummary>,
    rows: Vec<PhysicalSourceRowVector>,
}

impl PhysicalTerminalOutcomeVectors {
    /// The single complete physical source snapshot used for every terminal.
    pub fn sources(&self) -> &[PhysicalWriteState] {
        &self.sources
    }

    /// Terminal summaries, sorted by `terminal_id`.
    pub fn terminals(&self) -> &[PhysicalTerminalSummary] {
        &self.terminals
    }

    /// One vector per source occurrence, in source insertion order.
    pub fn rows(&self) -> &[PhysicalSourceRowVector] {
        &self.rows
    }
}

/// One terminal's proof summary over the shared source snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalTerminalSummary {
    terminal_id: String,
    source_relation: String,
    requested_rows: u64,
    present_rows: u64,
    availability: TerminalAvailability,
    referenced_source_columns: Vec<ColumnRef>,
    source_domains: Vec<ColumnDomain>,
    output_columns: Vec<String>,
    output_source_columns: Vec<ColumnRef>,
    output_domains: Vec<ColumnDomain>,
    condition: BooleanRowConstraint,
}

impl PhysicalTerminalSummary {
    /// Canonical outcome-goal layer identity.
    pub fn terminal_id(&self) -> &str {
        &self.terminal_id
    }

    /// The one physical source relation shared by every terminal.
    pub fn source_relation(&self) -> &str {
        &self.source_relation
    }

    /// Exact requested terminal output rows.
    pub fn requested_rows(&self) -> u64 {
        self.requested_rows
    }

    /// Source occurrences whose predicate tree evaluates to TRUE.
    pub fn present_rows(&self) -> u64 {
        self.present_rows
    }

    /// Present or proven-absent classification for this terminal.
    pub fn availability(&self) -> &TerminalAvailability {
        &self.availability
    }

    /// Qualified source columns referenced by the complete predicate tree.
    pub fn referenced_source_columns(&self) -> &[ColumnRef] {
        &self.referenced_source_columns
    }

    /// Output column names in SELECT-list order.
    pub fn output_columns(&self) -> &[String] {
        &self.output_columns
    }

    /// Qualified source column copied by each output column, in the same order.
    ///
    /// Every entry is a plain source copy because the row-filter planner only
    /// admits transparent projections; the identity is intentionally aligned
    /// with [`Self::output_columns`] so downstream sidecars can rebuild a
    /// complete terminal bag without re-deriving the projection.
    pub fn output_source_columns(&self) -> &[ColumnRef] {
        &self.output_source_columns
    }

    /// Domains derived for the referenced source columns by the analysis layer.
    pub fn source_domains(&self) -> &[ColumnDomain] {
        &self.source_domains
    }

    /// Exact domains of the complete realized terminal output rows.
    ///
    /// These are exact only because the single snapshot is complete and
    /// closed-world: every value that can survive is observed. They are not a
    /// general unbounded-query guarantee.
    pub fn output_domains(&self) -> &[ColumnDomain] {
        &self.output_domains
    }

    /// The mapped canonical source-row boolean tree evaluated for every terminal
    /// occurrence.
    ///
    /// This is the exact predicate whose complete-tree SQL truth produced the
    /// terminal vectors. It is exposed for downstream constructive evidence such
    /// as rejection alternatives; it is not part of the emitted TASK-169 sidecar.
    pub fn condition(&self) -> &BooleanRowConstraint {
        &self.condition
    }
}

/// Stable spelling of a proven terminal absence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalAbsenceReason {
    /// The complete closed-world snapshot has no source occurrence at all.
    ClosedWorldEmptySource,
    /// The complete source has occurrences, but none satisfies the predicate.
    NoSourceRowSatisfiesPredicate,
}

impl TerminalAbsenceReason {
    /// Stable protocol discriminator.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ClosedWorldEmptySource => "closed_world_empty_source",
            Self::NoSourceRowSatisfiesPredicate => "no_source_row_satisfies_predicate",
        }
    }
}

/// Whether a terminal observation is present or provably absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalAvailability {
    /// At least one complete source occurrence satisfies the terminal predicate.
    Present,
    /// A closed-world source proves the terminal has no surviving occurrence.
    ProvenAbsent {
        /// Stable machine-readable absence reason.
        reason: TerminalAbsenceReason,
    },
}

impl TerminalAvailability {
    /// Stable protocol discriminator.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Present => "present",
            Self::ProvenAbsent { .. } => "proven_absent",
        }
    }

    /// Absence reason, or `None` when the terminal is present.
    pub fn reason(&self) -> Option<TerminalAbsenceReason> {
        match self {
            Self::Present => None,
            Self::ProvenAbsent { reason } => Some(*reason),
        }
    }
}

/// One complete source occurrence and its per-terminal truth cells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalSourceRowVector {
    row_id: String,
    values: BTreeMap<ColumnRef, LiteralValue>,
    truths: Vec<TerminalRowTruth>,
}

impl PhysicalSourceRowVector {
    /// Stable physical occurrence identity as `"{relation}#{ordinal}"`.
    pub fn row_id(&self) -> &str {
        &self.row_id
    }

    /// Complete qualified source values for this occurrence.
    pub fn values(&self) -> &BTreeMap<ColumnRef, LiteralValue> {
        &self.values
    }

    /// One cell per terminal, in the same order as `terminals`.
    pub fn truths(&self) -> &[TerminalRowTruth] {
        &self.truths
    }
}

/// The SQL three-valued cell for one terminal on one source occurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalRowTruth {
    terminal_id: String,
    truth: SqlTruth,
}

impl TerminalRowTruth {
    /// Canonical terminal layer identity.
    pub fn terminal_id(&self) -> &str {
        &self.terminal_id
    }

    /// Complete-tree SQL truth, never a collapsed TRUE/NOT TRUE label.
    pub fn truth(&self) -> SqlTruth {
        self.truth
    }
}

fn residual(reason: impl Into<String>) -> PhysicalTerminalOutcomeVectorProof {
    PhysicalTerminalOutcomeVectorProof::Residual {
        reason: reason.into(),
    }
}

fn impossible(reason: impl Into<String>) -> PhysicalTerminalOutcomeVectorProof {
    PhysicalTerminalOutcomeVectorProof::Impossible {
        reason: reason.into(),
    }
}

/// How one output column maps back to its plain source copy.
struct OutputColumn {
    name: String,
    source: ColumnRef,
}

struct TerminalPlan<'a> {
    goal: &'a OutcomeGoal,
    witness: BooleanWitness,
    condition: BooleanRowConstraint,
    referenced_source_columns: Vec<ColumnRef>,
    source_domains: Vec<ColumnDomain>,
    output_columns: Vec<OutputColumn>,
}

/// One terminal plan with its running exact counts and realized output domains.
struct TerminalEvaluation<'a> {
    plan: TerminalPlan<'a>,
    requested_rows: u64,
    present_rows: u64,
    output_domains: Vec<ColumnDomain>,
}

fn terminal_plan<'a>(
    bundle: &'a AnalysisBundle,
    goal: &'a OutcomeGoal,
    snapshot: &PhysicalWriteState,
) -> Result<TerminalPlan<'a>, PhysicalTerminalOutcomeVectorProof> {
    let Some(layer) = bundle
        .layers()
        .iter()
        .find(|layer| layer.id() == goal.layer_id())
    else {
        return Err(residual(reason::LAYER_MISSING));
    };
    let Some(query) = query_for(bundle, layer) else {
        return Err(residual(reason::NO_QUERY));
    };
    if !query.diagnostics().is_empty()
        || !query.filter_only_row_shape()
        || !query.joins().is_empty()
    {
        return Err(residual(reason::NOT_ROW_FILTER));
    }
    let [source] = query.sources() else {
        return Err(residual(reason::SOURCE_COUNT));
    };
    if source.name() != snapshot.relation() {
        return Err(residual(reason::SOURCE_MISMATCH));
    }
    let witness = match query.boolean_witness() {
        Some(witness) => witness.clone(),
        None => {
            let Some(schema) = bundle
                .source_schemas()
                .iter()
                .find(|schema| schema.relation() == snapshot.relation())
            else {
                return Err(residual(reason::SCHEMA_MISSING));
            };
            let Some(witness) = crate::boolean_witness::analyze_physical_scalar(
                query.predicates().where_predicate(),
                query.sources(),
                |column| {
                    (column.relation() == Some(snapshot.relation()))
                        .then(|| physical_integer_evidence(schema, column))
                        .flatten()
                },
                |_column| None,
                |column| {
                    (column.relation() == Some(snapshot.relation()))
                        .then(|| physical_column_datatype(schema, column))
                        .flatten()
                },
            ) else {
                return Err(residual(reason::WITNESS_MISSING));
            };
            witness
        }
    };
    let condition = witness.condition();
    if !condition.is_exact() {
        return Err(residual(reason::WITNESS_NOT_EXACT));
    }
    let referenced = condition.referenced_columns();
    if referenced.is_empty() {
        return Err(residual(reason::WITNESS_NO_COLUMNS));
    }
    let mut mapping = BTreeMap::new();
    for column in &referenced {
        match column.relation() {
            Some(relation) if relation != snapshot.relation() => {
                return Err(residual(reason::OTHER_SOURCE));
            }
            Some(_) => {
                mapping.insert(column.clone(), column.clone());
            }
            None => {
                mapping.insert(
                    column.clone(),
                    ColumnRef::new(
                        Some(snapshot.relation().to_string()),
                        column.name().to_string(),
                    ),
                );
            }
        }
    }
    let Some(condition) = condition.mapped_columns(&mapping) else {
        return Err(residual(reason::MAPPING_FAILED));
    };
    let mut referenced_source_columns = mapping.values().cloned().collect::<Vec<_>>();
    referenced_source_columns.sort();
    referenced_source_columns.dedup();
    let mut output_columns = Vec::new();
    for column in query.output().columns() {
        let Some(source) = column.plain_copy_source() else {
            return Err(residual(reason::OUTPUT_NOT_COPY));
        };
        if source.relation() != snapshot.relation() {
            return Err(residual(reason::OUTPUT_OTHER_SOURCE));
        }
        output_columns.push(OutputColumn {
            name: column.name().to_string(),
            source: ColumnRef::new(
                Some(source.relation().to_string()),
                source.column().to_string(),
            ),
        });
    }
    Ok(TerminalPlan {
        goal,
        witness,
        condition,
        referenced_source_columns,
        source_domains: query.column_domains().to_vec(),
        output_columns,
    })
}

/// Build one per-source, per-terminal TRUE/FALSE/UNKNOWN vector proof.
///
/// The bounded contract is exactly one complete closed-world snapshot feeding
/// row-filtering terminals. Multi-source, grouped, windowed, set, join and CTE
/// terminals, unsupported scalars and unproved predicates return `Residual`.
/// `Impossible` is reserved for a requested-row deficit; a requested count
/// already surpassed by the complete source is a `Residual` exactness failure.
/// Counts are only compared after every source occurrence was evaluated, so a
/// single FALSE branch can never masquerade as a negative terminal.
pub fn physical_terminal_outcome_vectors_plan(
    bundle: &AnalysisBundle,
    goals: &[OutcomeGoal],
    snapshots: &[PhysicalWriteState],
) -> PhysicalTerminalOutcomeVectorProof {
    let [snapshot] = snapshots else {
        return residual(reason::SNAPSHOT_COUNT);
    };
    if goals.is_empty() {
        return residual(reason::EMPTY_GOALS);
    }
    let mut layer_ids = BTreeSet::new();
    for goal in goals {
        if !layer_ids.insert(goal.layer_id()) {
            return residual(reason::DUPLICATE_LAYER);
        }
        if goal.rows().is_none() || goal.groups().is_some() || !goal.distributions().is_empty() {
            return residual(reason::GOAL_NOT_EXACT);
        }
    }

    let mut ordered = goals.iter().collect::<Vec<_>>();
    ordered.sort_by(|left, right| left.layer_id().cmp(right.layer_id()));
    let mut evaluations = Vec::with_capacity(ordered.len());
    for goal in ordered {
        let Some(requested_rows) = goal.rows() else {
            return residual(reason::MISSING_REQUESTED);
        };
        match terminal_plan(bundle, goal, snapshot) {
            Ok(plan) => evaluations.push(TerminalEvaluation {
                plan,
                requested_rows,
                present_rows: 0,
                output_domains: Vec::new(),
            }),
            Err(proof) => return proof,
        }
    }

    let mut rows = Vec::with_capacity(snapshot.rows().len());
    for (ordinal, source_row) in snapshot.rows().iter().enumerate() {
        let values = source_row
            .values()
            .iter()
            .map(|(name, value)| {
                (
                    ColumnRef::new(Some(snapshot.relation().to_string()), name.clone()),
                    value.clone(),
                )
            })
            .collect::<BTreeMap<_, _>>();
        let mut truths = Vec::with_capacity(evaluations.len());
        for evaluation in &mut evaluations {
            let Some(truth) = evaluation.plan.condition.evaluate_row(&values) else {
                return residual(reason::UNSUPPORTED_SOURCE_SCALAR);
            };
            if truth == SqlTruth::True {
                evaluation.present_rows += 1;
            }
            truths.push(TerminalRowTruth {
                terminal_id: evaluation.plan.goal.layer_id().to_string(),
                truth,
            });
        }
        rows.push(PhysicalSourceRowVector {
            row_id: physical_row_id(snapshot.relation(), ordinal),
            values,
            truths,
        });
    }

    let total_rows = u64::try_from(rows.len()).unwrap_or(u64::MAX);
    for evaluation in &evaluations {
        if matches!(
            evaluation.plan.witness.qualifying(),
            BooleanWitnessDirection::Impossible
        ) && evaluation.present_rows > 0
        {
            return residual(reason::WITNESS_CONTRADICTION);
        }
        if matches!(
            evaluation.plan.witness.rejected(),
            BooleanWitnessDirection::Impossible
        ) && total_rows > evaluation.present_rows
        {
            return residual(reason::WITNESS_CONTRADICTION);
        }
        if evaluation.present_rows < evaluation.requested_rows {
            return impossible(IMPOSSIBLE_DEFICIT);
        }
        if evaluation.present_rows > evaluation.requested_rows {
            return residual(reason::SURPLUS);
        }
    }

    // Exact output domains from the complete realized terminal rows. This is
    // exact only because the snapshot is complete and closed-world; it is not
    // a general unbounded-query guarantee. Literal classification is delegated
    // to the canonical exact-domain helper so decimals are never over-claimed
    // as integers.
    for (index, evaluation) in evaluations.iter_mut().enumerate() {
        let mut domains = Vec::with_capacity(evaluation.plan.output_columns.len());
        for column in &evaluation.plan.output_columns {
            let mut literals = Vec::new();
            for row in &rows {
                if row.truths[index].truth != SqlTruth::True {
                    continue;
                }
                let Some(value) = row.values.get(&column.source) else {
                    return residual(reason::OUTPUT_VALUE_MISSING);
                };
                literals.push(value.clone());
            }
            domains.push(ColumnDomain::new(
                ColumnRef::new(None, column.name.clone()),
                super::rank_bags::exact_domain(literals.into_iter()),
            ));
        }
        evaluation.output_domains = domains;
    }

    let empty_source = snapshot.rows().is_empty();
    let terminals = evaluations
        .iter()
        .map(|evaluation| {
            let plan = &evaluation.plan;
            let availability = if empty_source {
                TerminalAvailability::ProvenAbsent {
                    reason: TerminalAbsenceReason::ClosedWorldEmptySource,
                }
            } else if evaluation.present_rows > 0 {
                TerminalAvailability::Present
            } else {
                TerminalAvailability::ProvenAbsent {
                    reason: TerminalAbsenceReason::NoSourceRowSatisfiesPredicate,
                }
            };
            PhysicalTerminalSummary {
                terminal_id: plan.goal.layer_id().to_string(),
                source_relation: snapshot.relation().to_string(),
                requested_rows: evaluation.requested_rows,
                present_rows: evaluation.present_rows,
                availability,
                referenced_source_columns: plan.referenced_source_columns.clone(),
                source_domains: plan.source_domains.clone(),
                output_columns: plan
                    .output_columns
                    .iter()
                    .map(|column| column.name.clone())
                    .collect(),
                output_source_columns: plan
                    .output_columns
                    .iter()
                    .map(|column| column.source.clone())
                    .collect(),
                output_domains: evaluation.output_domains.clone(),
                condition: plan.condition.clone(),
            }
        })
        .collect();

    PhysicalTerminalOutcomeVectorProof::Exact(PhysicalTerminalOutcomeVectors {
        sources: vec![snapshot.clone()],
        terminals,
        rows,
    })
}
