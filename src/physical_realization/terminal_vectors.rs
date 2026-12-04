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
    output_columns: Vec<String>,
    output_domains: Vec<ColumnDomain>,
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

    /// Strongest derived output domains, copied without recomputation.
    pub fn output_domains(&self) -> &[ColumnDomain] {
        &self.output_domains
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
        reason: String,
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
    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::Present => None,
            Self::ProvenAbsent { reason } => Some(reason),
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

struct TerminalPlan<'a> {
    goal: &'a OutcomeGoal,
    witness: BooleanWitness,
    condition: BooleanRowConstraint,
    referenced_source_columns: Vec<ColumnRef>,
    output_columns: Vec<String>,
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
        return Err(residual(
            "terminal layer identity is not present in the bundle",
        ));
    };
    let Some(query) = query_for(bundle, layer) else {
        return Err(residual("terminal layer has no supported query"));
    };
    if !query.diagnostics().is_empty()
        || !query.filter_only_row_shape()
        || !query.joins().is_empty()
    {
        return Err(residual(
            "terminal query is not a single-source row-filtering shape",
        ));
    }
    let [source] = query.sources() else {
        return Err(residual(
            "terminal query must read exactly one physical source",
        ));
    };
    if source.name() != snapshot.relation() {
        return Err(residual(
            "terminal query source does not match the supplied snapshot",
        ));
    }
    let witness = match query.boolean_witness() {
        Some(witness) => witness.clone(),
        None => {
            let Some(schema) = bundle
                .source_schemas()
                .iter()
                .find(|schema| schema.relation() == snapshot.relation())
            else {
                return Err(residual(
                    "terminal scalar witness requires an authoritative source schema",
                ));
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
                return Err(residual("terminal query has no typed boolean row witness"));
            };
            witness
        }
    };
    let condition = witness.condition();
    if !condition.is_exact() {
        return Err(residual("terminal boolean witness is not exact"));
    }
    let referenced = condition.referenced_columns();
    if referenced.is_empty() {
        return Err(residual(
            "terminal boolean witness references no source columns",
        ));
    }
    let mut mapping = BTreeMap::new();
    for column in &referenced {
        match column.relation() {
            Some(relation) if relation != snapshot.relation() => {
                return Err(residual(
                    "terminal predicate references another physical source",
                ));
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
        return Err(residual(
            "terminal predicate columns cannot be qualified to the snapshot",
        ));
    };
    let mut referenced_source_columns = mapping.values().cloned().collect::<Vec<_>>();
    referenced_source_columns.sort();
    referenced_source_columns.dedup();
    Ok(TerminalPlan {
        goal,
        witness,
        condition,
        referenced_source_columns,
        output_columns: query
            .output()
            .columns()
            .iter()
            .map(|column| column.name().to_string())
            .collect(),
        output_domains: query.column_domains().to_vec(),
    })
}

/// Build one per-source, per-terminal TRUE/FALSE/UNKNOWN vector proof.
///
/// The bounded contract is exactly one complete closed-world snapshot feeding
/// row-filtering terminals. Multi-source, grouped, windowed, set, join and CTE
/// terminals, unsupported scalars and unproved predicates return `Residual`.
/// Impossible requested row counts are only reported after every source
/// occurrence was evaluated, so a single FALSE branch can never masquerade as a
/// negative terminal.
pub fn physical_terminal_outcome_vectors_plan(
    bundle: &AnalysisBundle,
    goals: &[OutcomeGoal],
    snapshots: &[PhysicalWriteState],
) -> PhysicalTerminalOutcomeVectorProof {
    let [snapshot] = snapshots else {
        return residual("TASK-169 requires exactly one complete physical source snapshot");
    };
    if goals.is_empty() {
        return residual("TASK-169 requires at least one terminal goal");
    }
    let mut layer_ids = BTreeSet::new();
    for goal in goals {
        if !layer_ids.insert(goal.layer_id()) {
            return residual("terminal goals require distinct layer identities");
        }
        if goal.rows().is_none() || goal.groups().is_some() || !goal.distributions().is_empty() {
            return residual("terminal goals require only exact row targets");
        }
    }

    let mut ordered = goals.iter().collect::<Vec<_>>();
    ordered.sort_by(|left, right| left.layer_id().cmp(right.layer_id()));
    let mut plans = Vec::with_capacity(ordered.len());
    for goal in ordered {
        match terminal_plan(bundle, goal, snapshot) {
            Ok(plan) => plans.push(plan),
            Err(proof) => return proof,
        }
    }

    let mut present_rows = vec![0_u64; plans.len()];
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
        let mut truths = Vec::with_capacity(plans.len());
        for (index, plan) in plans.iter().enumerate() {
            let Some(truth) = plan.condition.evaluate_row(&values) else {
                return residual("unsupported_source_scalar");
            };
            if truth == SqlTruth::True {
                present_rows[index] += 1;
            }
            truths.push(TerminalRowTruth {
                terminal_id: plan.goal.layer_id().to_string(),
                truth,
            });
        }
        rows.push(PhysicalSourceRowVector {
            row_id: format!("{}#{ordinal}", snapshot.relation()),
            values,
            truths,
        });
    }

    let total_rows = u64::try_from(rows.len()).unwrap_or(u64::MAX);
    for (index, plan) in plans.iter().enumerate() {
        if matches!(
            plan.witness.qualifying(),
            BooleanWitnessDirection::Impossible
        ) && present_rows[index] > 0
        {
            return residual("witness_direction_contradiction");
        }
        if matches!(plan.witness.rejected(), BooleanWitnessDirection::Impossible)
            && total_rows > present_rows[index]
        {
            return residual("witness_direction_contradiction");
        }
        let Some(requested) = plan.goal.rows() else {
            return residual("terminal goals require exact requested rows");
        };
        if present_rows[index] != requested {
            return impossible("requested_rows_unreachable");
        }
    }

    let empty_source = snapshot.rows().is_empty();
    let terminals = plans
        .iter()
        .enumerate()
        .map(|(index, plan)| {
            let availability = if empty_source {
                TerminalAvailability::ProvenAbsent {
                    reason: "closed_world_empty_source".to_string(),
                }
            } else if present_rows[index] > 0 {
                TerminalAvailability::Present
            } else {
                TerminalAvailability::ProvenAbsent {
                    reason: "no_source_row_satisfies_predicate".to_string(),
                }
            };
            PhysicalTerminalSummary {
                terminal_id: plan.goal.layer_id().to_string(),
                source_relation: snapshot.relation().to_string(),
                requested_rows: plan.goal.rows().unwrap_or(0),
                present_rows: present_rows[index],
                availability,
                referenced_source_columns: plan.referenced_source_columns.clone(),
                output_columns: plan.output_columns.clone(),
                output_domains: plan.output_domains.clone(),
            }
        })
        .collect();

    PhysicalTerminalOutcomeVectorProof::Exact(PhysicalTerminalOutcomeVectors {
        sources: vec![snapshot.clone()],
        terminals,
        rows,
    })
}
