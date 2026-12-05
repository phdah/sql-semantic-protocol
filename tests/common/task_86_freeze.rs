//! Shared TASK-86 parent freeze readers for the three parent test targets.
//!
//! The parent freeze is authoritative for the parent fixtures and the child
//! freezes stay authoritative for the child cases. These readers only load the
//! frozen JSON; they never recompute an expected value from the implementation.

use serde_json::Value;

/// Parse the versioned TASK-86 parent acceptance freeze.
pub fn freeze() -> Value {
    serde_json::from_str(include_str!("../../docs/task-86-acceptance-freeze.json"))
        .expect("valid TASK-86 parent freeze")
}

/// Return one frozen parent fixture by its stable fixture id.
pub fn case(id: &str) -> Value {
    freeze()["cases"]
        .as_array()
        .expect("parent cases")
        .iter()
        .find(|case| case["id"] == id)
        .unwrap_or_else(|| panic!("missing parent fixture {id}"))
        .clone()
}

/// Parse one immutable child acceptance freeze by task id.
pub fn child_freeze(task: &str) -> Value {
    let text = match task {
        "TASK-169" => include_str!("../../docs/task-169-acceptance-freeze.json"),
        "TASK-170" => include_str!("../../docs/task-170-acceptance-freeze.json"),
        "TASK-171" => include_str!("../../docs/task-171-acceptance-freeze.json"),
        "TASK-172" => include_str!("../../docs/task-172-acceptance-freeze.json"),
        other => panic!("unknown child task {other}"),
    };
    serde_json::from_str(text)
        .unwrap_or_else(|error| panic!("{task}: invalid child freeze: {error}"))
}

/// Return one frozen child case by task id and case id.
///
/// A nested TASK-172 oracle id resolves to its full oracle definition.
pub fn child_case(task: &str, id: &str) -> Value {
    let freeze = child_freeze(task);
    let matrix = freeze["matrix"].as_array().expect("child matrix");
    if let Some(case) = matrix.iter().find(|case| case["id"] == id) {
        return case.clone();
    }
    matrix
        .iter()
        .filter_map(|case| case["oracles"].as_array())
        .flatten()
        .find(|oracle| oracle["id"] == id)
        .unwrap_or_else(|| panic!("missing child case {id} in {task}"))
        .clone()
}
