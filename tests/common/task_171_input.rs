//! Shared frozen-case input builders for the TASK-171 seeded-reachability suites.
//!
//! The dialect matrix and seeded-reachability targets derive their SQL,
//! columns, outcome goals and bundles from the same frozen matrix so they cannot
//! drift apart.

use serde_json::Value;
use sql_semantic_protocol::{AnalysisBundle, OutcomeGoal};

use crate::task_171;

/// Frozen statement SQL, from `statements` or the simpler `terminals` shape.
pub fn statements(case: &Value) -> Vec<String> {
    if let Some(statements) = case["statements"]
        .as_array()
        .filter(|items| !items.is_empty())
    {
        return statements
            .iter()
            .map(|statement| {
                statement["sql"]
                    .as_str()
                    .expect("frozen statement SQL")
                    .to_string()
            })
            .collect();
    }
    case["terminals"]
        .as_array()
        .expect("frozen terminals")
        .iter()
        .map(|terminal| {
            terminal["sql"]
                .as_str()
                .expect("frozen terminal SQL")
                .to_string()
        })
        .collect()
}

/// Frozen source column names.
pub fn columns(case: &Value) -> Vec<&str> {
    case["source_schema"]
        .as_array()
        .expect("frozen source schema")
        .iter()
        .map(|column| column["column"].as_str().expect("column name"))
        .collect()
}

/// Analyze the frozen statements under one dialect with the shared schema.
pub fn bundle_for(case: &Value, dialect: &str) -> AnalysisBundle {
    let sql = statements(case);
    let sql = sql.iter().map(String::as_str).collect::<Vec<_>>();
    let columns = columns(case);
    task_171::analyze(&sql, dialect, task_171::RELATION, &columns)
}

/// Typed outcome goals for the frozen terminals.
pub fn goals(case: &Value, bundle: &AnalysisBundle) -> Vec<OutcomeGoal> {
    if let Some(statements) = case["statements"]
        .as_array()
        .filter(|items| !items.is_empty())
    {
        return statements
            .iter()
            .map(|statement| {
                OutcomeGoal::new(
                    task_171::layer_id(bundle, statement["input_id"].as_str().expect("input id")),
                    Some(
                        statement["requested_rows"]
                            .as_u64()
                            .expect("requested rows"),
                    ),
                    None,
                    Vec::new(),
                )
                .expect("valid outcome goal")
            })
            .collect();
    }
    case["terminals"]
        .as_array()
        .expect("frozen terminals")
        .iter()
        .map(|terminal| {
            OutcomeGoal::new(
                task_171::layer_id(bundle, terminal["input_id"].as_str().expect("input id")),
                Some(terminal["requested_rows"].as_u64().expect("requested rows")),
                None,
                Vec::new(),
            )
            .expect("valid outcome goal")
        })
        .collect()
}
