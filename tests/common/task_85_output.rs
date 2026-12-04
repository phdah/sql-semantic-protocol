//! Shared TASK-85 parent freeze output-value helpers.

use serde_json::Value;
use sql_semantic_protocol::{ConstraintValue, OutputDistribution, OutputValueCount};

/// Build a frozen integer or NULL histogram value.
pub fn constraint_value(value: &Value) -> ConstraintValue {
    if value.is_null() {
        ConstraintValue::Null
    } else {
        ConstraintValue::Integer(value.as_i64().expect("frozen INTEGER value"))
    }
}

/// Build one exact output distribution from a frozen `value`/`rows` array.
pub fn distribution(column: &str, entries: &Value) -> OutputDistribution {
    OutputDistribution::new(
        column,
        entries
            .as_array()
            .expect("frozen histogram buckets")
            .iter()
            .map(|entry| {
                OutputValueCount::new(
                    constraint_value(&entry["value"]),
                    entry["rows"].as_u64().expect("frozen bucket rows"),
                )
            })
            .collect(),
    )
    .unwrap()
}
