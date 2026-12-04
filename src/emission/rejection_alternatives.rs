//! Deterministic constructive rejection-alternative sidecar serialization (TASK-170).
//!
//! Only an already evaluated canonical plan is serialized. The protocol root
//! document and the active `protocol.schema.json` contract are unchanged; this
//! is an opt-in evidence sidecar with `kind: "physical_rejection_alternatives"`.

use super::*;
use crate::physical_realization::{
    ImpossibleLeafOutcome, PhysicalRejectionAlternativesProof, RejectingAlternative,
    RejectionRequirement, RejectionRequirementCondition, TerminalRejectionAlternatives,
};

fn qualified(column: &ColumnRef) -> String {
    match column.relation() {
        Some(relation) => format!("{relation}.{}", column.name()),
        None => column.name().to_string(),
    }
}

fn sample_values_to_value(values: &BTreeMap<ColumnRef, LiteralValue>) -> Value {
    json!(values
        .iter()
        .map(|(column, value)| (qualified(column), literal_value_to_value(value)))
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
    let (status, sources, terminals, reason, terminal_id): (
        &str,
        Vec<Value>,
        Vec<Value>,
        Value,
        Value,
    ) = match proof {
        PhysicalRejectionAlternativesProof::Exact(alternatives) => (
            "exact",
            vec![json!({"relation": alternatives.snapshot().relation()})],
            alternatives
                .terminals()
                .iter()
                .map(terminal_to_value)
                .collect(),
            Value::Null,
            Value::Null,
        ),
        PhysicalRejectionAlternativesProof::Impossible {
            reason,
            terminal_id,
        } => (
            "impossible",
            Vec::new(),
            Vec::new(),
            json!(reason),
            terminal_id.as_deref().map_or(Value::Null, |id| json!(id)),
        ),
        PhysicalRejectionAlternativesProof::Residual {
            reason,
            terminal_id,
        } => (
            "residual",
            Vec::new(),
            Vec::new(),
            json!(reason),
            terminal_id.as_deref().map_or(Value::Null, |id| json!(id)),
        ),
    };
    json!({
        "protocol_version": bundle.protocol_version(),
        "kind": "physical_rejection_alternatives",
        "status": status,
        "sources": sources,
        "terminals": terminals,
        "reason": reason,
        "terminal_id": terminal_id,
    })
    .to_string()
}
