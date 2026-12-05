//! Shared TASK-86 parent input wiring for mixed child suites.
//!
//! The child suites load `frozen_reader.rs`, `layer.rs` and `typed_analysis.rs`
//! through their own task module. A parent target that mixes two child suites
//! cannot include both task modules without loading a common file twice, which
//! Clippy rejects. This helper therefore adapts the canonical `task_170` and
//! `task_171` input contracts onto the single crate-level copy each parent
//! target declares. It owns no frozen-input parsing; the child input helpers
//! remain authoritative.

/// The typed relation name shared by the TASK-170/TASK-171 fixtures.
pub const RELATION: &str = "t";

/// The TASK-170 input contract used by the parent vector oracle.
pub mod task_170 {
    use sql_semantic_protocol::AnalysisBundle;

    pub use crate::frozen_reader::snapshot;
    pub use crate::layer::layer_id;

    /// Build the typed schema relation name used by the shared fixtures.
    pub const RELATION: &str = super::RELATION;

    /// Analyze the listed SQL strings under one dialect with the shared schema.
    pub fn analyze(
        statements: &[&str],
        dialect: &str,
        relation: &str,
        columns: &[&str],
    ) -> AnalysisBundle {
        crate::typed_analysis::analyze(statements, dialect, relation, columns, "task-170")
    }
}

/// The TASK-171 input contract used by the parent seeded-reachability oracle.
pub mod task_171 {
    use sql_semantic_protocol::AnalysisBundle;

    pub use crate::frozen_reader::snapshot;
    pub use crate::layer::layer_id;

    /// Build the typed schema relation name used by the shared fixtures.
    pub const RELATION: &str = super::RELATION;

    /// Analyze the listed SQL strings under one dialect with the shared schema.
    pub fn analyze(
        statements: &[&str],
        dialect: &str,
        relation: &str,
        columns: &[&str],
    ) -> AnalysisBundle {
        crate::typed_analysis::analyze(statements, dialect, relation, columns, "task-171")
    }
}
