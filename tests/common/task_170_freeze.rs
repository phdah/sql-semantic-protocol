//! Shared readers for the frozen TASK-170 acceptance matrix.
//!
//! The generic frozen scalar and snapshot readers are owned by
//! `frozen_reader.rs`, which is re-exported here so every suite shares one copy;
//! `snapshot` is re-exported directly and `literal` stays available through
//! `frozen_reader::literal`.

use serde_json::Value;

#[path = "frozen_reader.rs"]
pub mod frozen_reader;

pub use frozen_reader::snapshot;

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
