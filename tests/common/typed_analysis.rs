//! Shared typed fixture schema and analysis helpers for the TASK-170/TASK-171 suites.
//!
//! Each suite supplies its own input id prefix so layer identities stay
//! task-local while the typed schema and catalog construction have one owner.

use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, dialect_from_name, AnalysisBundle, ConfiguredSqlInput,
    RelationCatalog, RelationSchema, SchemaColumn, SqlInput,
};

/// Build a typed schema for `relation` with signed 32-bit INTEGER columns.
fn schema(relation: &str, columns: &[&str]) -> RelationSchema {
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
    id_prefix: &str,
) -> AnalysisBundle {
    let parser = dialect_from_name(dialect).expect("canonical dialect");
    let inputs = statements
        .iter()
        .map(|sql| SqlInput::inline(*sql))
        .collect::<Vec<_>>();
    let ids = (0..inputs.len())
        .map(|index| format!("{id_prefix}-{index}"))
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
