//! Shared readers for the frozen TASK-170 acceptance matrix.

use std::collections::BTreeMap;

use serde_json::Value;
use sql_semantic_protocol::{LiteralValue, PhysicalWriteRow, PhysicalWriteState};

/// Parse the immutable TASK-170 acceptance freeze.
pub fn freeze() -> Value {
    serde_json::from_str(include_str!("../../docs/task-170-acceptance-freeze.json"))
        .expect("valid TASK-170 freeze")
}

/// Look up one frozen case by id.
pub fn case<'a>(freeze: &'a Value, id: &str) -> &'a Value {
    freeze["matrix"]
        .as_array()
        .expect("frozen matrix")
        .iter()
        .find(|case| case["id"] == id)
        .unwrap_or_else(|| panic!("missing frozen case {id}"))
}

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

/// Build the complete frozen source snapshot for `relation`.
pub fn snapshot(relation: &str, case: &Value) -> PhysicalWriteState {
    let rows = case["source_snapshot"]
        .as_array()
        .expect("frozen source snapshot")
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
