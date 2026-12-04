//! Deterministic per-terminal outcome-vector sidecar serialization (TASK-169).
//!
//! The protocol root document and the active `protocol.schema.json` contract are
//! unchanged. Only an already evaluated canonical vector proof is serialized,
//! and `FALSE`/`UNKNOWN` stay distinct cells.

use super::*;
use crate::physical_realization::{
    PhysicalSourceRowVector, PhysicalTerminalOutcomeVectorProof, PhysicalTerminalSummary,
    TerminalAvailability,
};

pub(super) fn qualified_column_name(column: &ColumnRef) -> String {
    match column.relation() {
        Some(relation) => format!("{relation}.{}", column.name()),
        None => column.name().to_string(),
    }
}

fn row_values_to_value(values: &BTreeMap<ColumnRef, LiteralValue>) -> Value {
    let by_name = values
        .iter()
        .map(|(column, value)| (qualified_column_name(column), value.clone()))
        .collect::<BTreeMap<_, _>>();
    super::joint_terminals::row_to_value(&by_name)
}

fn availability_reason(availability: &TerminalAvailability) -> Value {
    availability
        .reason()
        .map_or(Value::Null, |reason| json!(reason.as_str()))
}

fn terminal_to_value(terminal: &PhysicalTerminalSummary) -> Value {
    json!({
        "terminal_id": terminal.terminal_id(),
        "source_relation": terminal.source_relation(),
        "requested_rows": terminal.requested_rows(),
        "present_rows": terminal.present_rows(),
        "availability": terminal.availability().as_str(),
        "absence_reason": availability_reason(terminal.availability()),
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
    })
}

fn row_to_vector_value(row: &PhysicalSourceRowVector) -> Value {
    json!({
        "row_id": row.row_id(),
        "values": row_values_to_value(row.values()),
        "truths": row
            .truths()
            .iter()
            .map(|truth| json!({
                "terminal_id": truth.terminal_id(),
                "truth": truth.truth().as_str(),
            }))
            .collect::<Vec<_>>(),
    })
}

/// Emit the opt-in per-source, per-terminal outcome-vector sidecar.
///
/// Exact proofs carry one complete source snapshot, every terminal summary in
/// sorted `terminal_id` order and one full cell vector per source occurrence.
/// `Impossible` and `Residual` emit only their classification and reason; they
/// never contain fabricated cells. This is not a second protocol root version.
pub fn to_physical_terminal_outcome_vectors_json(
    bundle: &AnalysisBundle,
    proof: &PhysicalTerminalOutcomeVectorProof,
) -> String {
    let (status, sources, terminals, rows, reason): (
        &str,
        Vec<Value>,
        Vec<Value>,
        Vec<Value>,
        Value,
    ) = match proof {
        PhysicalTerminalOutcomeVectorProof::Exact(vectors) => (
            "exact",
            vectors
                .sources()
                .iter()
                .map(|source| json!({"relation": source.relation()}))
                .collect(),
            vectors.terminals().iter().map(terminal_to_value).collect(),
            vectors.rows().iter().map(row_to_vector_value).collect(),
            Value::Null,
        ),
        PhysicalTerminalOutcomeVectorProof::Impossible { reason } => (
            "impossible",
            Vec::new(),
            Vec::new(),
            Vec::new(),
            json!(reason),
        ),
        PhysicalTerminalOutcomeVectorProof::Residual { reason } => (
            "residual",
            Vec::new(),
            Vec::new(),
            Vec::new(),
            json!(reason),
        ),
    };
    json!({
        "protocol_version": bundle.protocol_version(),
        "kind": "physical_terminal_outcome_vectors",
        "status": status,
        "sources": sources,
        "terminals": terminals,
        "rows": rows,
        "reason": reason,
    })
    .to_string()
}
