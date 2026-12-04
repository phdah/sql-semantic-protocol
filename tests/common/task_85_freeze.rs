//! Shared TASK-85 parent freeze reader for the parent test targets.

use serde_json::Value;

/// Parse the versioned TASK-85 parent acceptance freeze.
pub fn freeze() -> Value {
    serde_json::from_str(include_str!(
        "../../docs/task-85-parent-acceptance-freeze.json"
    ))
    .expect("versioned TASK-85 parent freeze")
}

/// Return one frozen parent fixture by its stable fixture id.
pub fn case(id: &str) -> Value {
    freeze()["cases"]
        .as_array()
        .expect("parent freeze cases")
        .iter()
        .find(|case| case["id"] == id)
        .unwrap_or_else(|| panic!("missing parent fixture {id}"))
        .clone()
}
