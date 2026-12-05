//! Shared deterministic value encodings for the opt-in evidence sidecars.

use super::joint_terminals::exact_scalar;
use super::*;
use crate::physical_realization::ImpossibleLeafOutcome;

/// Serialize a complete column-to-literal assignment with exact scalar encodings.
pub(super) fn sample_values_to_value(values: &BTreeMap<ColumnRef, LiteralValue>) -> Value {
    json!(values
        .iter()
        .map(|(column, value)| (column.qualified_name(), exact_scalar(value)))
        .collect::<BTreeMap<_, _>>())
}

/// Serialize one typed impossible leaf outcome with its canonical identity.
pub(super) fn impossible_outcome_to_value(outcome: &ImpossibleLeafOutcome) -> Value {
    json!({
        "leaf_path": outcome.leaf_path(),
        "column": column_ref_to_value(outcome.column()),
        "outcome": outcome.outcome().as_str(),
        "reason": outcome.reason(),
    })
}
