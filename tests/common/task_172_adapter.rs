//! Direct SQL, compiled dbt manifest+catalog and ODCS source-fact builders for
//! the TASK-172 adapter-parity suite.
//!
//! Every adapter supplies the same qualified physical schemas, terminal SQL and
//! configured input ids, so the project sidecar must be byte-identical.

use serde_json::{json, Value};
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, analyze_dbt_artifacts, dialect_from_name,
    parse_dbt_catalog, parse_dbt_manifest, physical_project_terminal_snapshot_plan,
    to_physical_project_terminal_snapshots_json, AnalysisBundle, ConfiguredSqlInput, OutcomeGoal,
    PhysicalWriteState, RelationCatalog, RelationSchema, SchemaColumn, SqlInput,
};

use crate::layer::layer_id;
use crate::task_172_freeze;

/// Qualified physical relation name used by adapter fixtures.
pub fn qualified_relation(relation: &str) -> String {
    format!("warehouse.raw.{relation}")
}

/// Frozen terminal SQL rewritten to the qualified relation names.
pub fn adapter_sql(node: &Value) -> Vec<String> {
    let relations = task_172_freeze::source_relations(node);
    task_172_freeze::sqls(node)
        .iter()
        .map(|sql| {
            let mut qualified = sql.clone();
            for relation in &relations {
                qualified = qualified.replace(
                    &format!(" FROM {relation}"),
                    &format!(" FROM {}", qualified_relation(relation)),
                );
            }
            qualified
        })
        .collect()
}

/// Relation schema for one frozen relation under its qualified name.
fn schema(node: &Value, relation: &str) -> RelationSchema {
    let declared = task_172_freeze::relation_columns(node)
        .into_iter()
        .find(|(name, _)| name == relation)
        .unwrap_or_else(|| panic!("missing schema for {relation}"));
    RelationSchema::new(
        qualified_relation(relation),
        declared
            .1
            .iter()
            .map(|(column, sql_type)| {
                SchemaColumn::from_sql_type(column, sql_type, "postgresql")
                    .expect("typed adapter column")
            })
            .collect(),
    )
    .expect("valid adapter relation schema")
}

/// Complete qualified adapter catalog.
pub fn catalog(node: &Value) -> RelationCatalog {
    let schemas = task_172_freeze::source_relations(node)
        .iter()
        .map(|relation| schema(node, relation))
        .collect::<Vec<_>>();
    RelationCatalog::from_schemas(&schemas).expect("valid adapter catalog")
}

/// Complete source snapshots under the qualified adapter relation names.
pub fn adapter_snapshots(node: &Value) -> Vec<PhysicalWriteState> {
    task_172_freeze::snapshots(node)
        .into_iter()
        .map(|snapshot| {
            PhysicalWriteState::new(
                qualified_relation(snapshot.relation()),
                snapshot.rows().to_vec(),
            )
            .expect("valid qualified snapshot")
        })
        .collect()
}

fn configured(node: &Value) -> (Vec<SqlInput>, Vec<String>) {
    let sql = adapter_sql(node);
    let ids = task_172_freeze::input_ids(node);
    (
        sql.iter()
            .map(|sql| SqlInput::inline(sql.as_str()))
            .collect(),
        ids,
    )
}

/// Analyze the frozen terminals as direct public-API SQL.
pub fn direct(node: &Value) -> AnalysisBundle {
    let (inputs, ids) = configured(node);
    let parser = dialect_from_name("postgresql").expect("postgres");
    let configured = inputs
        .iter()
        .zip(&ids)
        .map(|(input, id)| ConfiguredSqlInput::new(id, input, "postgresql", parser.as_ref()))
        .collect::<Vec<_>>();
    analyze_configured_inputs_with_catalog(&configured, &catalog(node))
        .expect("direct adapter analysis")
}

/// Analyze the frozen terminals as compiled dbt models plus warehouse catalog facts.
pub fn dbt(node: &Value) -> AnalysisBundle {
    let sql = adapter_sql(node);
    let ids = task_172_freeze::input_ids(node);
    let relations = task_172_freeze::source_relations(node);
    let relation_columns = task_172_freeze::relation_columns(node);
    let terminal_relations = task_172_freeze::terminals(node)
        .iter()
        .map(|terminal| {
            terminal["source_relations"]
                .as_array()
                .expect("terminal source relations")
                .iter()
                .map(|relation| format!("source.demo.{}", relation.as_str().unwrap()))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let nodes = sql
        .iter()
        .zip(&ids)
        .zip(&terminal_relations)
        .enumerate()
        .map(|(index, ((sql, id), depends_on))| {
            (
                id.clone(),
                json!({
                    "unique_id": id,
                    "resource_type": "model",
                    "relation_name": format!("warehouse.analytics.case{index}"),
                    "database": "warehouse",
                    "schema": "analytics",
                    "original_file_path": format!("models/case{index}.sql"),
                    "language": "sql",
                    "raw_code": sql,
                    "compiled_code": sql,
                    "depends_on": {"nodes": depends_on}
                }),
            )
        })
        .collect::<serde_json::Map<_, _>>();

    let sources = relations
        .iter()
        .zip(&relation_columns)
        .map(|(relation, (_, columns))| {
            let manifest_columns = columns
                .iter()
                .map(|(column, sql_type)| {
                    (
                        column.clone(),
                        json!({"name": column, "data_type": sql_type}),
                    )
                })
                .collect::<serde_json::Map<_, _>>();
            (
                format!("source.demo.{relation}"),
                json!({
                    "unique_id": format!("source.demo.{relation}"),
                    "resource_type": "source",
                    "relation_name": qualified_relation(relation),
                    "database": "warehouse",
                    "schema": "raw",
                    "name": relation,
                    "columns": manifest_columns
                }),
            )
        })
        .collect::<serde_json::Map<_, _>>();

    let catalog_sources = relations
        .iter()
        .zip(&relation_columns)
        .map(|(relation, (_, columns))| {
            let catalog_columns = columns
                .iter()
                .enumerate()
                .map(|(index, (column, sql_type))| {
                    (
                        column.clone(),
                        json!({"name": column, "type": sql_type, "index": index + 1}),
                    )
                })
                .collect::<serde_json::Map<_, _>>();
            (
                format!("source.demo.{relation}"),
                json!({
                    "unique_id": format!("source.demo.{relation}"),
                    "metadata": {
                        "type": "BASE TABLE",
                        "database": "warehouse",
                        "schema": "raw",
                        "name": relation
                    },
                    "columns": catalog_columns,
                    "stats": {}
                }),
            )
        })
        .collect::<serde_json::Map<_, _>>();

    let manifest = json!({
        "metadata": {
            "dbt_schema_version": "https://schemas.getdbt.com/dbt/manifest/v12.json",
            "dbt_version": "1.11.8",
            "adapter_type": "postgres"
        },
        "nodes": nodes,
        "sources": sources
    });
    let catalog = json!({
        "metadata": {
            "dbt_schema_version": "https://schemas.getdbt.com/dbt/catalog/v1.json",
            "dbt_version": "1.11.8"
        },
        "nodes": {},
        "sources": catalog_sources,
        "errors": null
    });
    let manifest = parse_dbt_manifest(&manifest.to_string()).expect("valid dbt manifest");
    let catalog = parse_dbt_catalog(&catalog.to_string()).expect("valid dbt catalog");
    let parser = dialect_from_name("postgresql").expect("postgres");
    analyze_dbt_artifacts(&manifest, &catalog, "postgresql", parser.as_ref())
        .expect("dbt adapter analysis")
}

#[cfg(feature = "odcs")]
fn odcs_catalog(node: &Value) -> RelationCatalog {
    use sql_semantic_protocol::parse_odcs_yaml;
    let relation_columns = task_172_freeze::relation_columns(node);
    let schemas = relation_columns
        .iter()
        .map(|(relation, columns)| {
            let properties = columns
                .iter()
                .map(|(column, sql_type)| {
                    format!("      - name: {column}\n        physicalType: {sql_type}")
                })
                .collect::<Vec<_>>()
                .join("\n");
            format!(
                "  - name: {relation}\n    physicalName: {}\n    properties:\n{properties}",
                qualified_relation(relation)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let contract = format!(
        "apiVersion: v3.2.0\nkind: DataContract\nid: task172source\nname: TASK-172 project source\nversion: 1.0.0\nstatus: active\nschema:\n{schemas}\n"
    );
    let qualified = task_172_freeze::source_relations(node)
        .iter()
        .map(|relation| qualified_relation(relation))
        .collect::<Vec<_>>();
    let known_refs = qualified.iter().map(String::as_str).collect::<Vec<_>>();
    let known = RelationCatalog::new(&known_refs).expect("known relations");
    let document = parse_odcs_yaml(&contract, "postgresql", &known).expect("valid ODCS document");
    RelationCatalog::from_schemas(document.source_schemas()).expect("ODCS catalog")
}

#[cfg(feature = "odcs")]
/// Analyze the frozen terminals with an ODCS-provided physical catalog.
pub fn odcs(node: &Value) -> AnalysisBundle {
    let (inputs, ids) = configured(node);
    let parser = dialect_from_name("postgresql").expect("postgres");
    let configured = inputs
        .iter()
        .zip(&ids)
        .map(|(input, id)| ConfiguredSqlInput::new(id, input, "postgresql", parser.as_ref()))
        .collect::<Vec<_>>();
    analyze_configured_inputs_with_catalog(&configured, &odcs_catalog(node))
        .expect("ODCS adapter analysis")
}

/// Emit the project sidecar for an already analyzed adapter bundle.
pub fn signature(node: &Value, bundle: &AnalysisBundle) -> String {
    let ids = task_172_freeze::input_ids(node);
    let rows = task_172_freeze::requested_rows(node);
    let goals = ids
        .iter()
        .zip(&rows)
        .map(|(id, rows)| {
            OutcomeGoal::new(layer_id(bundle, id), Some(*rows), None, Vec::new())
                .expect("valid adapter goal")
        })
        .collect::<Vec<_>>();
    let proof = physical_project_terminal_snapshot_plan(bundle, &goals, &adapter_snapshots(node));
    to_physical_project_terminal_snapshots_json(bundle, &proof)
}
