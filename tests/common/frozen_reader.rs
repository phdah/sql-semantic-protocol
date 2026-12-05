//! Canonical frozen-matrix readers shared by the TASK-170/TASK-171/TASK-172 suites.
//!
//! A frozen case owns either a `source_snapshot` array of `{row_id, column:
//! scalar}` objects or a `source_snapshots` map keyed by relation with the same
//! row shape, and typed scalar objects in its alternatives. These readers are the
//! single owner of converting that frozen JSON into protocol literals and a
//! complete physical source state.

use std::collections::BTreeMap;

use serde_json::Value;
use sql_semantic_protocol::{LiteralValue, PhysicalWriteRow, PhysicalWriteState};

/// Convert one frozen scalar into its canonical protocol literal.
pub fn literal(value: &Value) -> LiteralValue {
    match value {
        Value::Null => LiteralValue::Null,
        Value::Number(number) => LiteralValue::Number(number.to_string()),
        Value::String(text) => LiteralValue::Text(text.clone()),
        Value::Bool(flag) => LiteralValue::Boolean(*flag),
        other => panic!("unsupported frozen literal: {other}"),
    }
}

/// Build one complete frozen source snapshot from a frozen row array.
pub fn state(relation: &str, rows: &[Value]) -> PhysicalWriteState {
    let rows = rows
        .iter()
        .map(|row| {
            let values = row
                .as_object()
                .expect("frozen source row")
                .iter()
                .filter(|(column, _)| column.as_str() != "row_id")
                .map(|(column, value)| (column.clone(), literal(value)))
                .collect::<BTreeMap<_, _>>();
            PhysicalWriteRow::new(values).expect("nonempty physical row")
        })
        .collect::<Vec<_>>();
    PhysicalWriteState::new(relation, rows).expect("nonempty relation identity")
}

/// Build the complete frozen source snapshot from a `source_snapshot` array.
pub fn snapshot(relation: &str, case: &Value) -> PhysicalWriteState {
    let rows = case["source_snapshot"]
        .as_array()
        .expect("frozen source snapshot");
    state(relation, rows)
}
