//! Shared fixtures for the TASK-170 constructive rejection-alternative suites.
//!
//! Only the helpers this suite actually uses are included, so no test target
//! inherits dead code from another suite. The frozen matrix readers live in
//! `task_170_freeze.rs` and the layer identity lookup lives in `layer.rs`, both
//! reachable from every TASK-170 target without a duplicate definition.

use sql_semantic_protocol::AnalysisBundle;

#[path = "frozen_reader.rs"]
pub mod frozen_reader;
#[path = "layer.rs"]
mod layer;

#[path = "task_170_freeze.rs"]
pub mod freeze_data;

#[path = "typed_analysis.rs"]
mod typed_analysis;

pub use self::freeze_data::{case, freeze, snapshot};
pub use self::layer::layer_id;

/// Analyze the listed SQL strings under one dialect with the shared schema.
pub fn analyze(
    statements: &[&str],
    dialect: &str,
    relation: &str,
    columns: &[&str],
) -> AnalysisBundle {
    typed_analysis::analyze(statements, dialect, relation, columns, "task-170")
}

/// Build the typed schema relation name used by the shared fixtures.
pub const RELATION: &str = "t";
