//! TASK-171: direct SQL, compiled dbt and ODCS supply equivalent canonical
//! facts for the same source. The opt-in seeded-reachability sidecar must be
//! byte-identical across adapters for every frozen case.

#[path = "common/frozen_reader.rs"]
pub mod frozen_reader;
#[path = "common/layer.rs"]
mod layer;
#[path = "common/task_171_freeze.rs"]
mod task_171_freeze;

use layer::layer_id;
use serde_json::{json, Value};
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, analyze_dbt_artifacts, dialect_from_name,
    parse_dbt_catalog, parse_dbt_manifest, physical_seeded_reachability_plan,
    to_physical_seeded_reachability_json, AnalysisBundle, ConfiguredSqlInput, OutcomeGoal,
    PhysicalWriteState, RelationCatalog, RelationSchema, SchemaColumn, SqlInput,
};
use task_171_freeze::{case, freeze, snapshot};

const RELATION: &str = "warehouse.raw.t";
const MODEL_IDS: [&str; 2] = ["model.demo.case0", "model.demo.case1"];

fn adapter_sql(case: &Value) -> Vec<String> {
    if let Some(statements) = case["statements"]
        .as_array()
        .filter(|items| !items.is_empty())
    {
        return statements
            .iter()
            .map(|statement| {
                statement["sql"]
                    .as_str()
                    .expect("statement SQL")
                    .replace(" FROM t", " FROM warehouse.raw.t")
            })
            .collect();
    }
    case["terminals"]
        .as_array()
        .expect("terminals")
        .iter()
        .map(|terminal| {
            terminal["sql"]
                .as_str()
                .expect("terminal SQL")
                .replace(" FROM t", " FROM warehouse.raw.t")
        })
        .collect()
}

fn requested_rows(case: &Value) -> Vec<u64> {
    if let Some(statements) = case["statements"]
        .as_array()
        .filter(|items| !items.is_empty())
    {
        return statements
            .iter()
            .map(|statement| {
                statement["requested_rows"]
                    .as_u64()
                    .expect("requested rows")
            })
            .collect();
    }
    case["terminals"]
        .as_array()
        .expect("terminals")
        .iter()
        .map(|terminal| terminal["requested_rows"].as_u64().expect("requested rows"))
        .collect()
}

fn model_ids(case: &Value) -> Vec<&'static str> {
    if case["terminals"]
        .as_array()
        .is_some_and(|terminals| terminals.len() == 1)
        || case["statements"]
            .as_array()
            .is_some_and(|items| !items.is_empty())
    {
        vec![MODEL_IDS[0]]
    } else {
        MODEL_IDS.to_vec()
    }
}

fn source_columns(case: &Value) -> Vec<String> {
    case["source_schema"]
        .as_array()
        .expect("frozen source schema")
        .iter()
        .map(|column| column["column"].as_str().expect("column name").to_string())
        .collect()
}

fn schema(case: &Value) -> RelationSchema {
    RelationSchema::new(
        RELATION,
        source_columns(case)
            .iter()
            .map(|column| SchemaColumn::from_sql_type(column, "INTEGER", "postgresql").unwrap())
            .collect(),
    )
    .unwrap()
}

fn catalog(case: &Value) -> RelationCatalog {
    RelationCatalog::from_schemas(&[schema(case)]).unwrap()
}

fn direct(case: &Value, sql: &[String], ids: &[&str]) -> AnalysisBundle {
    let parser = dialect_from_name("postgresql").unwrap();
    let inputs = sql
        .iter()
        .map(|sql| SqlInput::inline(sql.as_str()))
        .collect::<Vec<_>>();
    let configured = inputs
        .iter()
        .zip(ids)
        .map(|(input, id)| ConfiguredSqlInput::new(id, input, "postgresql", parser.as_ref()))
        .collect::<Vec<_>>();
    analyze_configured_inputs_with_catalog(&configured, &catalog(case)).unwrap()
}

fn dbt(case: &Value, sql: &[String], ids: &[&str]) -> AnalysisBundle {
    let nodes = sql
        .iter()
        .zip(ids)
        .enumerate()
        .map(|(index, (sql, id))| {
            (
                (*id).to_string(),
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
                    "depends_on": {"nodes": ["source.demo.t"]}
                }),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    let source_columns = source_columns(case);
    let manifest_columns = source_columns
        .iter()
        .map(|column| {
            (
                column.clone(),
                json!({"name": column, "data_type": "INTEGER"}),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    let catalog_columns = source_columns
        .iter()
        .enumerate()
        .map(|(index, column)| {
            (
                column.clone(),
                json!({"name": column, "type": "INTEGER", "index": index + 1}),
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
        "sources": {
            "source.demo.t": {
                "unique_id": "source.demo.t",
                "resource_type": "source",
                "relation_name": RELATION,
                "database": "warehouse",
                "schema": "raw",
                "name": "t",
                "columns": manifest_columns
            }
        }
    });
    let catalog = json!({
        "metadata": {
            "dbt_schema_version": "https://schemas.getdbt.com/dbt/catalog/v1.json",
            "dbt_version": "1.11.8"
        },
        "nodes": {},
        "sources": {
            "source.demo.t": {
                "unique_id": "source.demo.t",
                "metadata": {
                    "type": "BASE TABLE",
                    "database": "warehouse",
                    "schema": "raw",
                    "name": "t"
                },
                "columns": catalog_columns,
                "stats": {}
            }
        },
        "errors": null
    });
    let manifest = parse_dbt_manifest(&manifest.to_string()).unwrap();
    let catalog = parse_dbt_catalog(&catalog.to_string()).unwrap();
    let parser = dialect_from_name("postgresql").unwrap();
    analyze_dbt_artifacts(&manifest, &catalog, "postgresql", parser.as_ref()).unwrap()
}

#[cfg(feature = "odcs")]
fn odcs_catalog(case: &Value) -> RelationCatalog {
    use sql_semantic_protocol::parse_odcs_yaml;
    let properties = source_columns(case)
        .iter()
        .map(|column| format!("      - name: {column}\n        physicalType: INTEGER"))
        .collect::<Vec<_>>()
        .join("\n");
    let contract = format!(
        r#"
apiVersion: v3.2.0
kind: DataContract
id: task171source
name: TASK-171 seeded source
version: 1.0.0
status: active
schema:
  - name: t
    physicalName: warehouse.raw.t
    properties:
{properties}
"#
    );
    let known = RelationCatalog::new(&[RELATION]).unwrap();
    let document = parse_odcs_yaml(&contract, "postgresql", &known).unwrap();
    RelationCatalog::from_schemas(document.source_schemas()).unwrap()
}

#[cfg(feature = "odcs")]
fn direct_over(catalog: &RelationCatalog, sql: &[String], ids: &[&str]) -> AnalysisBundle {
    let parser = dialect_from_name("postgresql").unwrap();
    let inputs = sql
        .iter()
        .map(|sql| SqlInput::inline(sql.as_str()))
        .collect::<Vec<_>>();
    let configured = inputs
        .iter()
        .zip(ids)
        .map(|(input, id)| ConfiguredSqlInput::new(id, input, "postgresql", parser.as_ref()))
        .collect::<Vec<_>>();
    analyze_configured_inputs_with_catalog(&configured, catalog).unwrap()
}

fn signature(
    bundle: &AnalysisBundle,
    ids: &[&str],
    requested: &[u64],
    snapshot: &PhysicalWriteState,
) -> String {
    let goals = ids
        .iter()
        .zip(requested)
        .map(|(id, rows)| {
            OutcomeGoal::new(layer_id(bundle, id), Some(*rows), None, Vec::new()).unwrap()
        })
        .collect::<Vec<_>>();
    let seeds = (0..=15).collect::<Vec<_>>();
    let proof =
        physical_seeded_reachability_plan(bundle, &goals, std::slice::from_ref(snapshot), &seeds);
    to_physical_seeded_reachability_json(bundle, &proof)
}

const FROZEN_CASE_IDS: [&str; 3] = [
    "86-C171-P-seeded",
    "86-C171-N-incompatible",
    "86-C171-N-residual",
];

/// Compare one case across adapters and return its ODCS-gated cell count.
fn compare_case(frozen_case: &Value) -> usize {
    let label = frozen_case["id"].as_str().expect("case id");
    let sql = adapter_sql(frozen_case);
    let ids = model_ids(frozen_case);
    let requested = requested_rows(frozen_case);
    let frozen_snapshot = snapshot(RELATION, frozen_case);
    let direct = direct(frozen_case, &sql, &ids);
    let expected = signature(&direct, &ids, &requested, &frozen_snapshot);
    assert_eq!(
        signature(
            &dbt(frozen_case, &sql, &ids),
            &ids,
            &requested,
            &frozen_snapshot
        ),
        expected,
        "{label}: compiled dbt manifest plus catalog"
    );
    #[cfg(feature = "odcs")]
    {
        let odcs = direct_over(&odcs_catalog(frozen_case), &sql, &ids);
        assert_eq!(
            signature(&odcs, &ids, &requested, &frozen_snapshot),
            expected,
            "{label}: ODCS physical schema"
        );
        1
    }
    #[cfg(not(feature = "odcs"))]
    {
        0
    }
}

#[test]
fn sql_dbt_and_odcs_emit_identical_seeded_reachability_sidecars() {
    let freeze = freeze();
    let mut mandatory_cells = 0;
    let mut odcs_cells = 0;
    for id in FROZEN_CASE_IDS {
        odcs_cells += compare_case(case(&freeze, id));
        mandatory_cells += 2;
    }
    assert_eq!(
        mandatory_cells, 6,
        "three cases x direct SQL and compiled dbt cells"
    );
    let expected_odcs = if cfg!(feature = "odcs") { 3 } else { 0 };
    assert_eq!(
        odcs_cells, expected_odcs,
        "the ODCS-gated path must run for every frozen case when the feature is enabled"
    );
    let expected_total = if cfg!(feature = "odcs") { 9 } else { 6 };
    assert_eq!(
        mandatory_cells + odcs_cells,
        expected_total,
        "the frozen adapter matrix is nine cells (six under no-default-features)"
    );
}
