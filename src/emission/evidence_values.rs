//! Shared deterministic value encodings for the opt-in evidence sidecars.

use super::joint_terminals::exact_scalar;
use super::*;
use crate::physical_realization::{ImpossibleLeafOutcome, PhysicalSetColumnDomain};

/// Serialize a complete column-to-literal assignment with exact scalar encodings.
pub(super) fn sample_values_to_value(values: &BTreeMap<ColumnRef, LiteralValue>) -> Value {
    json!(values
        .iter()
        .map(|(column, value)| (column.qualified_name(), exact_scalar(value)))
        .collect::<BTreeMap<_, _>>())
}

/// Serialize one exact signed-integer set domain with inclusive bounds.
pub(super) fn set_domain_to_value(domain: &PhysicalSetColumnDomain) -> Value {
    let bounds = domain.bounds();
    json!({
        "kind": "exact_signed_integer_set",
        "mode": "include",
        "values": domain.values.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "contains_null": domain.contains_null,
        "lower": bounds.map(|(lower, _)| lower.to_string()),
        "upper": bounds.map(|(_, upper)| upper.to_string()),
        "lower_inclusive": bounds.is_some(),
        "upper_inclusive": bounds.is_some()
    })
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
