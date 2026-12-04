//! Deterministic constructive rejection-alternative sidecar serialization (TASK-170).
//!
//! Only an already evaluated canonical plan is serialized. The protocol root
//! document and the active `protocol.schema.json` contract are unchanged; this
//! is an opt-in evidence sidecar with `kind: "physical_rejection_alternatives"`.

use super::joint_terminals::exact_scalar;
use super::*;
use crate::physical_realization::{
    ImpossibleLeafOutcome, PhysicalRejectionAlternativesProof, RejectingAlternative,
    RejectionRequirement, RejectionRequirementCondition, TerminalRejectionAlternatives,
};

fn sample_values_to_value(values: &BTreeMap<ColumnRef, LiteralValue>) -> Value {
    json!(values
        .iter()
        .map(|(column, value)| (column.qualified_name(), exact_scalar(value)))
        .collect::<BTreeMap<_, _>>())
}

fn condition_to_value(condition: &RejectionRequirementCondition) -> Value {
    match condition {
        RejectionRequirementCondition::Comparison { operator, literal } => json!({
            "kind": "comparison",
            "operator": operator.as_str(),
            "literal": literal,
        }),
        RejectionRequirementCondition::NullTest { negated } => json!({
            "kind": "null_test",
            "negated": negated,
        }),
    }
}

fn requirement_to_value(requirement: &RejectionRequirement) -> Value {
    json!({
        "leaf_path": requirement.leaf_path(),
        "column": column_ref_to_value(requirement.column()),
        "outcome": requirement.outcome().as_str(),
        "condition": condition_to_value(requirement.condition()),
    })
}

fn alternative_to_value(alternative: &RejectingAlternative) -> Value {
    json!({
        "alternative_id": alternative.alternative_id(),
        "goal": alternative.goal().as_str(),
        "requirements": alternative
            .requirements()
            .iter()
            .map(requirement_to_value)
            .collect::<Vec<_>>(),
        "sample_values": sample_values_to_value(alternative.sample_values()),
        "sample_truth": alternative.sample_truth().as_str(),
    })
}

fn impossible_outcome_to_value(outcome: &ImpossibleLeafOutcome) -> Value {
    json!({
        "leaf_path": outcome.leaf_path(),
        "column": column_ref_to_value(outcome.column()),
        "outcome": outcome.outcome().as_str(),
        "reason": outcome.reason(),
    })
}

fn absence_reason(terminal: &TerminalRejectionAlternatives) -> Value {
    terminal
        .availability()
        .reason()
        .map_or(Value::Null, |reason| json!(reason.as_str()))
}

/// Status-dependent sidecar fields, kept named so the five roles cannot be
/// transposed at the match site.
struct SidecarFields {
    status: &'static str,
    sources: Vec<Value>,
    terminals: Vec<Value>,
    reason: Value,
    terminal_id: Value,
}

fn terminal_to_value(terminal: &TerminalRejectionAlternatives) -> Value {
    json!({
        "terminal_id": terminal.terminal_id(),
        "predicate_id": terminal.predicate_id(),
        "source_relation": terminal.source_relation(),
        "requested_rows": terminal.requested_rows(),
        "present_rows": terminal.present_rows(),
        "availability": terminal.availability().as_str(),
        "absence_reason": absence_reason(terminal),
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
        "alternatives": terminal
            .alternatives()
            .iter()
            .map(alternative_to_value)
            .collect::<Vec<_>>(),
        "impossible_outcomes": terminal
            .impossible_outcomes()
            .iter()
            .map(impossible_outcome_to_value)
            .collect::<Vec<_>>(),
    })
}

/// Emit the opt-in constructive rejection-alternatives sidecar.
///
/// Exact proofs carry one complete source snapshot and every terminal's
/// authoritative alternatives. `Impossible` and `Residual` emit only their
/// classification, reason and optional terminal identity; they never contain
/// fabricated alternatives. This is not a second protocol root version.
pub fn to_physical_rejection_alternatives_json(
    bundle: &AnalysisBundle,
    proof: &PhysicalRejectionAlternativesProof,
) -> String {
    let fields = match proof {
        PhysicalRejectionAlternativesProof::Exact(alternatives) => SidecarFields {
            status: "exact",
            sources: vec![json!({"relation": alternatives.snapshot().relation()})],
            terminals: alternatives
                .terminals()
                .iter()
                .map(terminal_to_value)
                .collect(),
            reason: Value::Null,
            terminal_id: Value::Null,
        },
        PhysicalRejectionAlternativesProof::Impossible {
            reason,
            terminal_id,
        } => SidecarFields {
            status: "impossible",
            sources: Vec::new(),
            terminals: Vec::new(),
            reason: json!(reason),
            terminal_id: terminal_id.as_deref().map_or(Value::Null, |id| json!(id)),
        },
        PhysicalRejectionAlternativesProof::Residual {
            reason,
            terminal_id,
        } => SidecarFields {
            status: "residual",
            sources: Vec::new(),
            terminals: Vec::new(),
            reason: json!(reason),
            terminal_id: terminal_id.as_deref().map_or(Value::Null, |id| json!(id)),
        },
    };
    json!({
        "protocol_version": bundle.protocol_version(),
        "kind": "physical_rejection_alternatives",
        "status": fields.status,
        "sources": fields.sources,
        "terminals": fields.terminals,
        "reason": fields.reason,
        "terminal_id": fields.terminal_id,
    })
    .to_string()
}
