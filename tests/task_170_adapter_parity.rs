//! TASK-170: direct SQL, compiled dbt and ODCS supply equivalent canonical
//! facts for the same source. The opt-in rejection-alternative sidecar must be
//! byte-identical across adapters for every frozen case.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, analyze_dbt_artifacts, dialect_from_name,
    parse_dbt_catalog, parse_dbt_manifest, physical_rejection_alternatives_plan,
    to_physical_rejection_alternatives_json, AnalysisBundle, ConfiguredSqlInput, LiteralValue,
    OutcomeGoal, PhysicalWriteRow, PhysicalWriteState, RelationCatalog, RelationSchema,
    SchemaColumn, SqlInput,
};
const RELATION: &str = "warehouse.raw.t";

fn layer_id(bundle: &AnalysisBundle, input_id: &str) -> String {
    bundle
        .layers()
        .iter()
        .find(|layer| layer.input_id() == input_id)
        .expect("layer for input id")
        .id()
        .to_string()
}

fn freeze() -> Value {
    serde_json::from_str(include_str!("../docs/task-170-acceptance-freeze.json"))
        .expect("valid TASK-170 freeze")
}

fn case<'a>(freeze: &'a Value, id: &str) -> &'a Value {
    freeze["matrix"]
        .as_array()
        .expect("frozen matrix")
        .iter()
        .find(|case| case["id"] == id)
        .unwrap_or_else(|| panic!("missing frozen case {id}"))
}

fn adapter_sql(case: &Value) -> String {
    case["sql"]
        .as_str()
        .expect("frozen SQL")
        .replace(" FROM t", " FROM warehouse.raw.t")
}

fn literal(value: &Value) -> LiteralValue {
    match value {
        Value::Null => LiteralValue::Null,
        Value::Number(number) => LiteralValue::Number(number.to_string()),
        Value::String(text) => LiteralValue::Text(text.clone()),
        Value::Bool(flag) => LiteralValue::Boolean(*flag),
        other => panic!("unsupported frozen literal: {other}"),
    }
}

fn snapshot(case: &Value) -> PhysicalWriteState {
    let rows = case["source_snapshot"]
        .as_array()
        .expect("frozen source snapshot")
        .iter()
        .map(|row| {
            let values = row
                .as_object()
                .expect("frozen row")
                .iter()
                .filter(|(column, _)| column.as_str() != "row_id")
                .map(|(column, value)| (column.clone(), literal(value)))
                .collect::<BTreeMap<_, _>>();
            PhysicalWriteRow::new(values).expect("nonempty physical row")
        })
        .collect::<Vec<_>>();
    PhysicalWriteState::new(RELATION, rows).expect("nonempty relation identity")
}

fn schema() -> RelationSchema {
    RelationSchema::new(
        RELATION,
        ["a", "b", "c"]
            .into_iter()
            .map(|column| SchemaColumn::from_sql_type(column, "INTEGER", "postgresql").unwrap())
            .collect(),
    )
    .unwrap()
}

fn catalog() -> RelationCatalog {
    RelationCatalog::from_schemas(&[schema()]).unwrap()
}

fn direct(sql: &str) -> AnalysisBundle {
    let parser = dialect_from_name("postgresql").unwrap();
    let input = SqlInput::inline(sql);
    let configured = [ConfiguredSqlInput::new(
        "model.demo.case",
        &input,
        "postgresql",
        parser.as_ref(),
    )];
    analyze_configured_inputs_with_catalog(&configured, &catalog()).unwrap()
}

fn dbt(sql: &str) -> AnalysisBundle {
    let model = json!({
        "unique_id":"model.demo.case","resource_type":"model",
        "relation_name":"warehouse.analytics.case",
        "database":"warehouse","schema":"analytics",
        "original_file_path":"models/case.sql",
        "language":"sql","raw_code":sql,"compiled_code":sql,
        "depends_on":{"nodes":["source.demo.t"]}
    });
    let manifest = json!({
        "metadata":{
            "dbt_schema_version":"https://schemas.getdbt.com/dbt/manifest/v12.json",
            "dbt_version":"1.11.8","adapter_type":"postgres"
        },
        "nodes":{"model.demo.case":model},
        "sources":{
            "source.demo.t":{
                "unique_id":"source.demo.t","resource_type":"source",
                "relation_name":RELATION,"database":"warehouse","schema":"raw","name":"t",
                "columns":{
                    "a":{"name":"a","data_type":"INTEGER"},
                    "b":{"name":"b","data_type":"INTEGER"},
                    "c":{"name":"c","data_type":"INTEGER"}
                }
            }
        }
    });
    let catalog = json!({
        "metadata":{
            "dbt_schema_version":"https://schemas.getdbt.com/dbt/catalog/v1.json",
            "dbt_version":"1.11.8"
        },
        "nodes":{},
        "sources":{
            "source.demo.t":{
                "unique_id":"source.demo.t",
                "metadata":{"type":"BASE TABLE","database":"warehouse","schema":"raw","name":"t"},
                "columns":{
                    "a":{"name":"a","type":"INTEGER","index":1},
                    "b":{"name":"b","type":"INTEGER","index":2},
                    "c":{"name":"c","type":"INTEGER","index":3}
                },
                "stats":{}
            }
        },
        "errors":null
    });
    let manifest = parse_dbt_manifest(&manifest.to_string()).unwrap();
    let catalog = parse_dbt_catalog(&catalog.to_string()).unwrap();
    let parser = dialect_from_name("postgresql").unwrap();
    analyze_dbt_artifacts(&manifest, &catalog, "postgresql", parser.as_ref()).unwrap()
}

#[cfg(feature = "odcs")]
fn odcs_catalog() -> RelationCatalog {
    use sql_semantic_protocol::parse_odcs_yaml;
    let contract = r#"
apiVersion: v3.2.0
kind: DataContract
id: task170source
name: TASK-170 rejection source
version: 1.0.0
status: active
schema:
  - name: t
    physicalName: warehouse.raw.t
    properties:
      - name: a
        physicalType: INTEGER
      - name: b
        physicalType: INTEGER
      - name: c
        physicalType: INTEGER
"#;
    let known = RelationCatalog::new(&[RELATION]).unwrap();
    let document = parse_odcs_yaml(contract, "postgresql", &known).unwrap();
    RelationCatalog::from_schemas(document.source_schemas()).unwrap()
}

#[cfg(feature = "odcs")]
fn direct_over(catalog: &RelationCatalog, sql: &str) -> AnalysisBundle {
    let parser = dialect_from_name("postgresql").unwrap();
    let input = SqlInput::inline(sql);
    let configured = [ConfiguredSqlInput::new(
        "model.demo.case",
        &input,
        "postgresql",
        parser.as_ref(),
    )];
    analyze_configured_inputs_with_catalog(&configured, catalog).unwrap()
}

fn signature(bundle: &AnalysisBundle, requested: u64, snapshot: &PhysicalWriteState) -> String {
    let id = layer_id(bundle, "model.demo.case");
    let goals = [OutcomeGoal::new(id, Some(requested), None, Vec::new()).unwrap()];
    let proof =
        physical_rejection_alternatives_plan(bundle, &goals, std::slice::from_ref(snapshot));
    to_physical_rejection_alternatives_json(bundle, &proof)
}

fn compare_case(case: &Value) {
    let label = case["id"].as_str().expect("case id");
    let sql = adapter_sql(case);
    let requested = case["terminals"][0]["requested_rows"]
        .as_u64()
        .expect("requested rows");
    let snapshot = snapshot(case);
    let direct = direct(&sql);
    let expected = signature(&direct, requested, &snapshot);
    assert_eq!(
        signature(&dbt(&sql), requested, &snapshot),
        expected,
        "{label}: compiled dbt manifest plus catalog"
    );
    #[cfg(feature = "odcs")]
    {
        let odcs = direct_over(&odcs_catalog(), &sql);
        assert_eq!(
            signature(&odcs, requested, &snapshot),
            expected,
            "{label}: ODCS physical schema"
        );
    }
}

#[test]
fn sql_dbt_and_odcs_emit_identical_rejection_alternative_sidecars() {
    let freeze = freeze();
    let mut cells = 0;
    for id in [
        "86-C170-P-and",
        "86-C170-P-or",
        "86-C170-P-nested",
        "86-C170-P-twovalued",
        "86-C170-N-absence",
        "86-C170-N-residual",
    ] {
        compare_case(case(&freeze, id));
        cells += 1;
    }
    assert_eq!(cells, 6, "six frozen cases across each available adapter");
}
