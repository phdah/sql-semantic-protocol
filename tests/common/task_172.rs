//! Shared typed fixture schema builder for the TASK-172 project-snapshot suites.
//!
//! The general schema, catalog and configured-input construction is owned by
//! `typed_analysis.rs`; this module only exposes the names the TASK-172 suites
//! use so they share one implementation with TASK-170/TASK-171.

#[path = "typed_analysis.rs"]
pub mod typed_analysis;

pub use typed_analysis::{analyze_relations as analyze_with_prefix, RelationColumns};
