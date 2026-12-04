//! TASK-169: direct SQL, compiled dbt and ODCS supply equivalent canonical
//! facts for the same shared per-terminal source. The opt-in vector sidecar
//! must be byte-identical across adapters.

use std::collections::BTreeMap;

use serde_json::json;
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, analyze_dbt_artifacts, dialect_from_name,
    parse_dbt_catalog, parse_dbt_manifest, physical_terminal_outcome_vectors_plan,
    to_physical_terminal_outcome_vectors_json, AnalysisBundle, ConfiguredSqlInput, LiteralValue,
    OutcomeGoal, PhysicalWriteRow, PhysicalWriteState, RelationCatalog, RelationSchema,
    SchemaColumn, SqlInput,
};

const RELATION: &str = "warehouse.raw.t";
const T_OR: &str = "SELECT a AS a_out, b AS b_out FROM warehouse.raw.t WHERE a > 0 OR b > 0";
const T_AND: &str = "SELECT a AS a_out, b AS b_out FROM warehouse.raw.t WHERE a > 0 AND b > 0";
const T_A: &str = "SELECT a AS a_out, b AS b_out FROM warehouse.raw.t WHERE a > 0";
const T_B: &str = "SELECT a AS a_out, b AS b_out FROM warehouse.raw.t WHERE b > 0";
const T_OPAQUE: &str =
    "SELECT a AS a_out, b AS b_out FROM warehouse.raw.t WHERE a > 0 OR opaque(b) = 1";

fn schema() -> RelationSchema {
    RelationSchema::new(
        RELATION,
        ["a", "b"]
            .into_iter()
            .map(|column| SchemaColumn::from_sql_type(column, "INTEGER", "postgresql").unwrap())
            .collect(),
    )
    .unwrap()
}

fn catalog() -> RelationCatalog {
    RelationCatalog::from_schemas(&[schema()]).unwrap()
}

fn direct(entries: &[(&str, &str)]) -> AnalysisBundle {
    let parser = dialect_from_name("postgresql").unwrap();
    let inputs = entries
        .iter()
        .map(|(_, sql)| SqlInput::inline(*sql))
        .collect::<Vec<_>>();
    let ids = entries.iter().map(|(id, _)| *id).collect::<Vec<_>>();
    let configured = inputs
        .iter()
        .zip(&ids)
        .map(|(input, id)| ConfiguredSqlInput::new(id, input, "postgresql", parser.as_ref()))
        .collect::<Vec<_>>();
    analyze_configured_inputs_with_catalog(&configured, &catalog()).unwrap()
}

fn dbt(entries: &[(&str, &str)]) -> AnalysisBundle {
    let source = json!({
        "unique_id":"source.demo.t","resource_type":"source",
        "relation_name":RELATION,"database":"warehouse","schema":"raw","name":"t",
        "columns":{
            "a":{"name":"a","data_type":"INTEGER"},
            "b":{"name":"b","data_type":"INTEGER"}
        }
    });
    let models = entries
        .iter()
        .map(|(id, sql)| {
            let name = id.rsplit('.').next().unwrap();
            (
                (*id).to_string(),
                json!({
                    "unique_id":id,"resource_type":"model",
                    "relation_name":format!("warehouse.analytics.{name}"),
                    "database":"warehouse","schema":"analytics",
                    "original_file_path":format!("models/{name}.sql"),
                    "language":"sql","raw_code":sql,"compiled_code":sql,
                    "depends_on":{"nodes":["source.demo.t"]}
                }),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    let manifest = json!({
        "metadata":{
            "dbt_schema_version":"https://schemas.getdbt.com/dbt/manifest/v12.json",
            "dbt_version":"1.11.8","adapter_type":"postgres"
        },
        "nodes":models,
        "sources":{"source.demo.t":source}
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
                    "b":{"name":"b","type":"INTEGER","index":2}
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
id: task169source
name: TASK-169 per-terminal source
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
"#;
    let known = RelationCatalog::new(&[RELATION]).unwrap();
    let document = parse_odcs_yaml(contract, "postgresql", &known).unwrap();
    RelationCatalog::from_schemas(document.source_schemas()).unwrap()
}

#[cfg(feature = "odcs")]
fn direct_over(catalog: &RelationCatalog, entries: &[(&str, &str)]) -> AnalysisBundle {
    let parser = dialect_from_name("postgresql").unwrap();
    let inputs = entries
        .iter()
        .map(|(_, sql)| SqlInput::inline(*sql))
        .collect::<Vec<_>>();
    let ids = entries.iter().map(|(id, _)| *id).collect::<Vec<_>>();
    let configured = inputs
        .iter()
        .zip(&ids)
        .map(|(input, id)| ConfiguredSqlInput::new(id, input, "postgresql", parser.as_ref()))
        .collect::<Vec<_>>();
    analyze_configured_inputs_with_catalog(&configured, catalog).unwrap()
}

fn physical_row(a: Option<i64>, b: Option<i64>) -> PhysicalWriteRow {
    PhysicalWriteRow::new(BTreeMap::from([
        (
            "a".into(),
            a.map_or(LiteralValue::Null, |value| {
                LiteralValue::Number(value.to_string())
            }),
        ),
        (
            "b".into(),
            b.map_or(LiteralValue::Null, |value| {
                LiteralValue::Number(value.to_string())
            }),
        ),
    ]))
    .unwrap()
}

fn snapshot() -> PhysicalWriteState {
    PhysicalWriteState::new(
        RELATION,
        vec![
            physical_row(Some(1), Some(0)),
            physical_row(Some(-1), Some(1)),
            physical_row(Some(-1), Some(0)),
            physical_row(None, Some(0)),
            physical_row(Some(1), None),
            physical_row(Some(-1), Some(1)),
        ],
    )
    .unwrap()
}

fn empty_snapshot() -> PhysicalWriteState {
    PhysicalWriteState::new(RELATION, Vec::new()).unwrap()
}

fn layer_id(bundle: &AnalysisBundle, input_id: &str) -> String {
    bundle
        .layers()
        .iter()
        .find(|layer| layer.input_id() == input_id)
        .unwrap()
        .id()
        .to_string()
}

fn signature(
    bundle: &AnalysisBundle,
    requested: &[(&str, u64)],
    snapshot: &PhysicalWriteState,
) -> String {
    let goals = requested
        .iter()
        .map(|(input_id, rows)| {
            OutcomeGoal::new(layer_id(bundle, input_id), Some(*rows), None, Vec::new()).unwrap()
        })
        .collect::<Vec<_>>();
    let proof =
        physical_terminal_outcome_vectors_plan(bundle, &goals, std::slice::from_ref(snapshot));
    to_physical_terminal_outcome_vectors_json(bundle, &proof)
}

fn compare_case(
    label: &str,
    entries: &[(&str, &str)],
    requests: &[(&str, u64)],
    snapshot: &PhysicalWriteState,
) {
    let direct = self::direct(entries);
    let dbt = self::dbt(entries);
    let expected = signature(&direct, requests, snapshot);
    assert_eq!(
        signature(&dbt, requests, snapshot),
        expected,
        "{label}: compiled dbt manifest plus catalog"
    );
    #[cfg(feature = "odcs")]
    {
        let odcs = direct_over(&odcs_catalog(), entries);
        assert_eq!(
            signature(&odcs, requests, snapshot),
            expected,
            "{label}: ODCS physical schema"
        );
    }
}

#[test]
fn sql_dbt_and_odcs_emit_identical_per_terminal_vector_sidecars() {
    let vector_entries = [("model.demo.and", T_AND), ("model.demo.or", T_OR)];
    compare_case(
        "86-C169-P-vectors",
        &vector_entries,
        &[("model.demo.and", 0), ("model.demo.or", 4)],
        &snapshot(),
    );

    let column_entries = [("model.demo.a", T_A), ("model.demo.b", T_B)];
    compare_case(
        "86-C169-P-columns",
        &column_entries,
        &[("model.demo.a", 2), ("model.demo.b", 2)],
        &snapshot(),
    );

    compare_case(
        "86-C169-N-impossible",
        &[("model.demo.or", T_OR)],
        &[("model.demo.or", 5)],
        &snapshot(),
    );
    compare_case(
        "86-C169-N-absence",
        &[("model.demo.and", T_AND), ("model.demo.or", T_OR)],
        &[("model.demo.and", 0), ("model.demo.or", 0)],
        &empty_snapshot(),
    );
    compare_case(
        "86-C169-N-residual",
        &[("model.demo.opaque", T_OPAQUE)],
        &[("model.demo.opaque", 4)],
        &snapshot(),
    );
}
