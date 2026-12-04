//! Shared fixtures for the TASK-170 constructive rejection-alternative suites.
//!
//! These helpers are intentionally tiny and local: importing the whole
//! TASK-169 shared module into a crate that only needs one helper would leave
//! the rest of that module dead and fail the strict test-target lint. The
//! frozen TASK-170 fixtures themselves live only in the acceptance freeze.

use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, dialect_from_name, AnalysisBundle, ConfiguredSqlInput,
    RelationCatalog, RelationSchema, SchemaColumn, SqlInput,
};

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

/// The canonical layer identity for one configured input id.
pub fn layer_id(bundle: &AnalysisBundle, input_id: &str) -> String {
    bundle
        .layers()
        .iter()
        .find(|layer| layer.input_id() == input_id)
        .expect("layer for input id")
        .id()
        .to_string()
}

/// Build the typed schema relation name used by the shared fixtures.
pub const RELATION: &str = "t";
