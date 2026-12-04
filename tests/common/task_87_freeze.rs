//! Shared TASK-87 parent freeze reader for the parent test targets.

use serde_json::Value;

/// Parse the versioned TASK-87 parent acceptance freeze.
pub fn freeze() -> Value {
    serde_json::from_str(include_str!("../../docs/task-87-acceptance-freeze.json"))
        .expect("frozen parent inventory")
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
