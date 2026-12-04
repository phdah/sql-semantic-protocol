//! Deterministic seeded-reachability sidecar serialization (TASK-171).
//!
//! Only an already evaluated canonical plan is serialized. The protocol root
//! document and the active `protocol.schema.json` contract are unchanged; this
//! is an opt-in evidence sidecar with `kind: "physical_seeded_reachability"`.

use super::joint_terminals::exact_scalar;
use super::*;
use crate::physical_realization::{
    GlobalCompatibility, ImpossibleLeafOutcome, PhysicalSeededReachabilityProof, SeedAssignment,
    SeedSelection, TerminalSeededReachability,
};

fn sample_values_to_value(values: &BTreeMap<ColumnRef, LiteralValue>) -> Value {
    json!(values
        .iter()
        .map(|(column, value)| (column.qualified_name(), exact_scalar(value)))
        .collect::<BTreeMap<_, _>>())
}

fn impossible_outcome_to_value(outcome: &ImpossibleLeafOutcome) -> Value {
    json!({
        "leaf_path": outcome.leaf_path(),
        "column": column_ref_to_value(outcome.column()),
        "outcome": outcome.outcome().as_str(),
        "reason": outcome.reason(),
    })
}

fn terminal_to_value(terminal: &TerminalSeededReachability) -> Value {
    json!({
        "terminal_id": terminal.terminal_id(),
        "predicate_id": terminal.predicate_id(),
        "source_relation": terminal.source_relation(),
        "requested_rows": terminal.requested_rows(),
        "present_rows": terminal.present_rows(),
        "availability": terminal.availability().as_str(),
        "referenced_source_columns": terminal
            .referenced_source_columns()
            .iter()
            .map(column_ref_to_value)
            .collect::<Vec<_>>(),
        "source_domains": terminal
            .source_domains()
            .iter()
            .map(column_domain_to_value)
            .collect::<Vec<_>>(),
        "output_columns": terminal.output_columns(),
        "output_domains": terminal
            .output_domains()
            .iter()
            .map(column_domain_to_value)
            .collect::<Vec<_>>(),
        "feasible_alternative_ids": terminal.feasible_alternative_ids(),
        "reached_alternative_ids": terminal.reached_alternative_ids(),
        "unreached_alternative_ids": terminal.unreached_alternative_ids(),
        "impossible_outcomes": terminal
            .impossible_outcomes()
            .iter()
            .map(impossible_outcome_to_value)
            .collect::<Vec<_>>(),
        "boundary": terminal.boundary().map_or(Value::Null, |reason| json!(reason)),
    })
}

fn selection_to_value(selection: &SeedSelection) -> Value {
    json!({
        "terminal_id": selection.terminal_id(),
        "alternative_id": selection.alternative_id(),
        "goal": selection.goal().as_str(),
        "rejected_columns": selection
            .rejected_columns()
            .iter()
            .map(column_ref_to_value)
            .collect::<Vec<_>>(),
        "sample_values": sample_values_to_value(selection.sample_values()),
    })
}

fn compatibility_to_value(compatibility: &GlobalCompatibility) -> Value {
    match compatibility {
        GlobalCompatibility::Compatible {
            combined_sample_values,
        } => json!({
            "status": compatibility.status(),
            "combined_sample_values": sample_values_to_value(combined_sample_values),
        }),
        GlobalCompatibility::Incompatible {
            reason,
            column,
            terminal_ids,
            values,
        } => json!({
            "status": compatibility.status(),
            "reason": reason,
            "column": column_ref_to_value(column),
            "terminal_ids": terminal_ids,
            "values": values.iter().map(exact_scalar).collect::<Vec<_>>(),
        }),
    }
}

fn assignment_to_value(assignment: &SeedAssignment) -> Value {
    json!({
        "seed": assignment.seed(),
        "selections": assignment
            .selections()
            .iter()
            .map(selection_to_value)
            .collect::<Vec<_>>(),
        "compatibility": compatibility_to_value(assignment.compatibility()),
    })
}

/// Status-dependent sidecar fields, kept named so the five roles cannot be
/// transposed at the match site.
struct SidecarFields {
    status: &'static str,
    seeds: Vec<u64>,
    terminals: Vec<Value>,
    seed_assignments: Vec<Value>,
    reason: Value,
    terminal_id: Value,
}

/// Emit the opt-in seeded-reachability and global-compatibility sidecar.
///
/// Exact proofs carry the evaluated seeds, every terminal's reachability and one
/// joint selection per seed. `Impossible` and `Residual` emit only their
/// classification, reason and optional terminal identity; they never contain
/// fabricated selections.
pub fn to_physical_seeded_reachability_json(
    bundle: &AnalysisBundle,
    proof: &PhysicalSeededReachabilityProof,
) -> String {
    let fields = match proof {
        PhysicalSeededReachabilityProof::Exact(exact) => SidecarFields {
            status: "exact",
            seeds: exact.seeds().to_vec(),
            terminals: exact.terminals().iter().map(terminal_to_value).collect(),
            seed_assignments: exact
                .seed_assignments()
                .iter()
                .map(assignment_to_value)
                .collect(),
            reason: Value::Null,
            terminal_id: Value::Null,
        },
        PhysicalSeededReachabilityProof::Impossible {
            reason,
            terminal_id,
        } => SidecarFields {
            status: "impossible",
            seeds: Vec::new(),
            terminals: Vec::new(),
            seed_assignments: Vec::new(),
            reason: json!(reason),
            terminal_id: terminal_id.as_deref().map_or(Value::Null, |id| json!(id)),
        },
        PhysicalSeededReachabilityProof::Residual {
            reason,
            terminal_id,
        } => SidecarFields {
            status: "residual",
            seeds: Vec::new(),
            terminals: Vec::new(),
            seed_assignments: Vec::new(),
            reason: json!(reason),
            terminal_id: terminal_id.as_deref().map_or(Value::Null, |id| json!(id)),
        },
    };
    json!({
        "protocol_version": bundle.protocol_version(),
        "kind": "physical_seeded_reachability",
        "status": fields.status,
        "seeds": fields.seeds,
        "terminals": fields.terminals,
        "seed_assignments": fields.seed_assignments,
        "reason": fields.reason,
        "terminal_id": fields.terminal_id,
    })
    .to_string()
}
