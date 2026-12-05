//! Shared readers for the frozen TASK-172 project-snapshot matrix.
//!
//! Each case/oracle owns `source_schema` relation columns, `source_snapshots`
//! keyed by relation, and terminal definitions. The scalar reader is shared with
//! the expected-value fixtures through `task_172_literal.rs`.

use std::collections::BTreeMap;

use serde_json::Value;
use sql_semantic_protocol::{PhysicalWriteRow, PhysicalWriteState};

use crate::task_172_literal::literal;

/// Parse the immutable TASK-172 acceptance freeze.
pub fn freeze() -> Value {
    serde_json::from_str(include_str!("../../docs/task-172-acceptance-freeze.json"))
        .expect("valid TASK-172 freeze")
}

/// Look up one top-level frozen case by id.
pub fn case<'a>(freeze: &'a Value, id: &str) -> &'a Value {
    freeze["matrix"]
        .as_array()
        .expect("frozen matrix")
        .iter()
        .find(|case| case["id"] == id)
        .unwrap_or_else(|| panic!("missing frozen case {id}"))
}

/// Look up one frozen case or nested oracle by id.
pub fn oracle<'a>(freeze: &'a Value, id: &str) -> &'a Value {
    if let Some(case) = freeze["matrix"]
        .as_array()
        .expect("frozen matrix")
        .iter()
        .find(|case| case["id"] == id)
    {
        return case;
    }
    freeze["matrix"]
        .as_array()
        .expect("frozen matrix")
        .iter()
        .flat_map(|case| {
            case["oracles"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_default()
        })
        .find(|oracle| oracle["id"] == id)
        .unwrap_or_else(|| panic!("missing frozen oracle {id}"))
}

/// Terminals of a case or oracle.
pub fn terminals(node: &Value) -> &[Value] {
    node["terminals"].as_array().expect("frozen terminals")
}

/// SQL statements in terminal order.
pub fn sqls(node: &Value) -> Vec<String> {
    terminals(node)
        .iter()
        .map(|terminal| terminal["sql"].as_str().expect("terminal SQL").to_string())
        .collect()
}

/// Configured input ids in terminal order.
pub fn input_ids(node: &Value) -> Vec<String> {
    terminals(node)
        .iter()
        .map(|terminal| {
            terminal["input_id"]
                .as_str()
                .expect("terminal input id")
                .to_string()
        })
        .collect()
}

/// Requested terminal row counts in terminal order.
pub fn requested_rows(node: &Value) -> Vec<u64> {
    terminals(node)
        .iter()
        .map(|terminal| terminal["requested_rows"].as_u64().expect("requested rows"))
        .collect()
}

/// Relation names declared by the frozen source schema.
pub fn source_relations(node: &Value) -> Vec<String> {
    node["source_schema"]
        .as_array()
        .expect("frozen source schema")
        .iter()
        .map(|relation| {
            relation["relation"]
                .as_str()
                .expect("source relation")
                .to_string()
        })
        .collect()
}

/// `(relation, (column, SQL type))` declarations for the fixture analyzer.
pub fn relation_columns(node: &Value) -> Vec<(String, Vec<(String, String)>)> {
    node["source_schema"]
        .as_array()
        .expect("frozen source schema")
        .iter()
        .map(|relation| {
            let name = relation["relation"]
                .as_str()
                .expect("source relation")
                .to_string();
            let columns = relation["columns"]
                .as_array()
                .expect("relation columns")
                .iter()
                .map(|column| {
                    (
                        column["column"].as_str().expect("column name").to_string(),
                        column["type"].as_str().expect("column type").to_string(),
                    )
                })
                .collect();
            (name, columns)
        })
        .collect()
}

/// Build one complete frozen source snapshot.
pub fn snapshot(relation: &str, node: &Value) -> PhysicalWriteState {
    let rows = node["source_snapshots"][relation]
        .as_array()
        .unwrap_or_else(|| panic!("missing frozen snapshot for {relation}"))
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

/// All complete frozen source snapshots, sorted by relation name.
pub fn snapshots(node: &Value) -> Vec<PhysicalWriteState> {
    let mut relations = source_relations(node);
    relations.sort();
    relations
        .iter()
        .map(|relation| snapshot(relation, node))
        .collect()
}
