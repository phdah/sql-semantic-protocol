//! Shared fixtures for the TASK-170 constructive rejection-alternative suites.
//!
//! Only the helpers this suite actually uses are included, so no test target
//! inherits dead code from another suite. The frozen matrix readers live in
//! `task_170_freeze.rs` and the layer identity lookup lives in `layer.rs`, both
//! reachable from every TASK-170 target without a duplicate definition.

use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, dialect_from_name, AnalysisBundle, ConfiguredSqlInput,
    RelationCatalog, RelationSchema, SchemaColumn, SqlInput,
};

#[path = "layer.rs"]
mod layer;

#[path = "task_170_freeze.rs"]
pub mod freeze_data;

pub use self::freeze_data::{case, freeze, snapshot};
pub use self::layer::layer_id;

/// Build a typed schema for `relation` with signed 32-bit INTEGER columns.
pub fn schema(relation: &str, columns: &[&str]) -> RelationSchema {
    RelationSchema::new(
        relation,
        columns
            .iter()
            .map(|column| {
                SchemaColumn::from_sql_type(*column, "INTEGER", "postgresql")
                    .expect("INTEGER schema column")
            })
            .collect(),
    )
    .expect("valid relation schema")
}

/// Analyze the listed SQL strings under one dialect with the shared schema.
pub fn analyze(
    statements: &[&str],
    dialect: &str,
    relation: &str,
    columns: &[&str],
) -> AnalysisBundle {
    let parser = dialect_from_name(dialect).expect("canonical dialect");
    let inputs = statements
        .iter()
        .map(|sql| SqlInput::inline(*sql))
        .collect::<Vec<_>>();
    let ids = (0..inputs.len())
        .map(|index| format!("task-170-{index}"))
        .collect::<Vec<_>>();
    let configured = inputs
        .iter()
        .zip(&ids)
        .map(|(input, id)| ConfiguredSqlInput::new(id, input, dialect, parser.as_ref()))
        .collect::<Vec<_>>();
    analyze_configured_inputs_with_catalog(
        &configured,
        &RelationCatalog::from_schemas(&[schema(relation, columns)]).expect("catalog"),
    )
    .unwrap_or_else(|error| panic!("{dialect}: fixture must analyze: {error}"))
}

/// Build the typed schema relation name used by the shared fixtures.
pub const RELATION: &str = "t";
