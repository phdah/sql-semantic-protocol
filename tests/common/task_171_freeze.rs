//! Shared readers for the frozen TASK-171 acceptance matrix.
//!
//! The generic frozen-scalar and frozen-snapshot readers are owned by
//! `frozen_reader.rs`. Callers declare that module in the enclosing test
//! module and this module re-exports `snapshot` from it, so the file is loaded
//! only once per test crate; `literal` stays available through the enclosing
//! module's `frozen_reader`.

use serde_json::Value;

pub use super::frozen_reader::snapshot;

/// Parse the immutable TASK-171 acceptance freeze.
pub fn freeze() -> Value {
    serde_json::from_str(include_str!("../../docs/task-171-acceptance-freeze.json"))
        .expect("valid TASK-171 freeze")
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
