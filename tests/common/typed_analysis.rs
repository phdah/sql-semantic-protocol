//! Shared typed fixture schema and analysis helpers for the TASK-170/TASK-171/TASK-172 suites.
//!
//! Each suite supplies its own input id prefix so layer identities stay
//! task-local while the typed schema, catalog and configured-input construction
//! have one owner.

use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, dialect_from_name, AnalysisBundle,
    ConfiguredInputAnalysisError, ConfiguredSqlInput, RelationCatalog, RelationSchema,
    SchemaColumn, SqlInput,
};

/// One relation schema: relation name followed by `(column, SQL type)` pairs.
pub type RelationColumns<'a> = (&'a str, &'a [(&'a str, &'a str)]);

/// Build typed relation schemas. SQL types are normalized with the stable
/// Postgres metadata dialect because the fixtures are parser-independent.
pub fn schemas(relations: &[RelationColumns<'_>]) -> Vec<RelationSchema> {
    relations
        .iter()
        .map(|(relation, columns)| {
            RelationSchema::new(
                *relation,
                columns
                    .iter()
                    .map(|(column, sql_type)| {
                        SchemaColumn::from_sql_type(*column, sql_type, "postgresql")
                            .expect("typed fixture column")
                    })
                    .collect(),
            )
            .expect("valid relation schema")
        })
        .collect()
}

/// Analyze listed SQL strings under one dialect with the supplied relation schemas.
///
/// Configured input ids are `"{prefix}-{index}"` so each terminal keeps a stable
/// canonical layer identity across direct SQL, dbt and ODCS adapters.
pub fn analyze_relations(
    statements: &[&str],
    dialect: &str,
    relations: &[RelationColumns<'_>],
    prefix: &str,
) -> Result<AnalysisBundle, ConfiguredInputAnalysisError> {
    let parser = dialect_from_name(dialect).expect("canonical dialect");
    let catalog =
        RelationCatalog::from_schemas(&schemas(relations)).expect("valid relation catalog");
    let inputs = statements
        .iter()
        .map(|sql| SqlInput::inline(*sql))
        .collect::<Vec<_>>();
    let ids = (0..inputs.len())
        .map(|index| format!("{prefix}-{index}"))
        .collect::<Vec<_>>();
    let configured = inputs
        .iter()
        .zip(&ids)
        .map(|(input, id)| ConfiguredSqlInput::new(id, input, dialect, parser.as_ref()))
        .collect::<Vec<_>>();
    analyze_configured_inputs_with_catalog(&configured, &catalog)
}

/// Analyze the listed SQL strings under one dialect with signed 32-bit INTEGER columns.
pub fn analyze(
    statements: &[&str],
    dialect: &str,
    relation: &str,
    columns: &[&str],
    id_prefix: &str,
) -> AnalysisBundle {
    let columns = columns
        .iter()
        .map(|column| (*column, "INTEGER"))
        .collect::<Vec<_>>();
    analyze_relations(
        statements,
        dialect,
        &[(relation, columns.as_slice())],
        id_prefix,
    )
    .unwrap_or_else(|error| panic!("{dialect}: fixture must analyze: {error}"))
}
