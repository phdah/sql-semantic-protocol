//! TASK-87 parent materializations: table, view, ephemeral and incremental dbt
//! evidence keeps the same read facts while execution stays unattested; a
//! duplicate under an unknown-enforcement unique test stays Residual.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, analyze_dbt_manifest_with_schemas, analyze_inputs,
    dialect_from_name, parse_dbt_manifest, physical_closed_world_schema_plan,
    physical_ordered_lifecycle_plan, to_bundle_json, AnalysisBundle, ComposedSemantics,
    ConfiguredSqlInput, ConstraintEnforcement, ConstraintSourceKind, LiteralValue,
    PhysicalOrderedLifecycleProof, PhysicalWriteRow, PhysicalWriteState, PhysicalWriteStateGap,
    PhysicalWriteStatePlan, ProducerExecution, ProducerMaterialization, RelationCatalog,
    RelationConstraint, SqlInput, ValueDomain,
};

const FILTER: &str = "SELECT k FROM raw.orders WHERE k >= 1";

fn parent_freeze() -> Value {
    serde_json::from_str(include_str!("../docs/task-87-acceptance-freeze.json"))
        .expect("frozen parent inventory")
}

fn parent_case(id: &str) -> Value {
    parent_freeze()["cases"]
        .as_array()
        .expect("parent cases")
        .iter()
        .find(|case| case["id"] == id)
        .unwrap_or_else(|| panic!("missing parent fixture {id}"))
        .clone()
}

fn row(k: Option<i64>) -> PhysicalWriteRow {
    PhysicalWriteRow::new(BTreeMap::from([(
        "k".to_string(),
        k.map_or(LiteralValue::Null, |value| {
            LiteralValue::Number(value.to_string())
        }),
    )]))
    .expect("one typed row")
}

fn source_state() -> PhysicalWriteState {
    PhysicalWriteState::new(
        "raw.orders",
        vec![row(Some(1)), row(Some(1)), row(None), row(Some(0))],
    )
    .expect("complete four-row source")
}

fn assert_lower_bound(domain: &ValueDomain) {
    let ValueDomain::Ranges(ranges) = domain else {
        panic!("expected a typed range, got {domain:?}");
    };
    let [range] = ranges.ranges() else {
        panic!("expected one range, got {domain:?}");
    };
    let lower = range.lower().expect("inclusive lower bound");
    assert!(lower.inclusive());
    assert_eq!(lower.value().value(), &LiteralValue::Number("1".into()));
    assert!(range.upper().is_none());
    assert_eq!(domain.admits_null(), Some(false));
}

fn domain(bundle: &AnalysisBundle) -> ValueDomain {
    let layer = bundle.layers().last().expect("one produced SELECT");
    let ComposedSemantics::Resolved(semantics) = layer.composed_semantics() else {
        panic!("produced SELECT must resolve");
    };
    semantics.output().columns()[0].domain().clone()
}

fn read_proof(
    catalog: &RelationCatalog,
) -> (ValueDomain, Vec<PhysicalWriteRow>, Vec<usize>, Vec<usize>) {
    let dialect = dialect_from_name("duckdb").expect("duckdb dialect");
    let input = SqlInput::inline(FILTER);
    let configured = [ConfiguredSqlInput::new(
        "task87-read",
        &input,
        "duckdb",
        dialect.as_ref(),
    )];
    let bundle = analyze_configured_inputs_with_catalog(&configured, catalog)
        .expect("typed filter must analyze");
    let bounded = domain(&bundle);
    assert_lower_bound(&bounded);
    let source = source_state();
    let PhysicalOrderedLifecycleProof::Exact(exact) =
        physical_ordered_lifecycle_plan(&bundle, std::slice::from_ref(&source))
    else {
        panic!("complete typed source must prove an exact read");
    };
    assert_eq!(exact.final_states, vec![source]);
    let [read] = exact.reads.as_slice() else {
        panic!("one terminal read");
    };
    assert_eq!(read.output.rows(), &[row(Some(1)), row(Some(1))]);
    (
        bounded,
        read.output.rows().to_vec(),
        read.surviving_source_ordinals.clone(),
        read.rejected_source_ordinals.clone(),
    )
}

fn direct_read_catalog() -> RelationCatalog {
    let dialect = dialect_from_name("duckdb").expect("duckdb dialect");
    let ddl = analyze_inputs(
        &[SqlInput::inline("CREATE TABLE raw.orders(k INTEGER)")],
        "duckdb",
        dialect.as_ref(),
    )
    .expect("direct DDL must analyze");
    RelationCatalog::from_schemas(ddl.source_schemas()).expect("direct catalog")
}

fn manifest(kind: &str, relation: Option<&str>) -> Value {
    json!({
        "metadata": {
            "dbt_schema_version": "https://schemas.getdbt.com/dbt/manifest/v12.json",
            "dbt_version": "1.11.8",
            "adapter_type": "duckdb"
        },
        "nodes": {
            "model.task87.filtered": {
                "unique_id": "model.task87.filtered",
                "resource_type": "model",
                "name": "filtered",
                "language": "sql",
                "config": {"materialized": kind},
                "relation_name": relation,
                "compiled_code": FILTER,
                "raw_code": "SELECT k FROM {{ ref('missing') }}",
                "depends_on": {"nodes": ["source.task87.orders"]}
            }
        },
        "sources": {
            "source.task87.orders": {
                "unique_id": "source.task87.orders",
                "resource_type": "source",
                "name": "orders",
                "relation_name": "raw.orders",
                "columns": {"k": {"name": "k", "data_type": "INTEGER"}}
            }
        }
    })
}

fn analyze(value: &Value) -> AnalysisBundle {
    let manifest = parse_dbt_manifest(&value.to_string()).expect("dbt manifest");
    let dialect = dialect_from_name("duckdb").expect("duckdb dialect");
    analyze_dbt_manifest_with_schemas(&manifest, "duckdb", dialect.as_ref())
        .expect("dbt materialization must analyze")
}

fn duckdb_values(connection: &duckdb::Connection, sql: &str) -> Vec<Option<i32>> {
    let mut statement = connection.prepare(sql).expect("prepare");
    statement
        .query_map([], |row| row.get::<_, Option<i32>>(0))
        .expect("query")
        .collect::<Result<Vec<_>, _>>()
        .expect("rows")
}

#[test]
fn dbt_table_view_ephemeral_and_incremental_preserve_read_facts_and_unattested_execution() {
    for (fixture, kind, relation, materialization, intent) in [
        (
            "87-PARENT-TABLE-P",
            "table",
            Some("analytics.filtered"),
            ProducerMaterialization::PhysicalTable,
            Some("create_table"),
        ),
        (
            "87-PARENT-VIEW-P",
            "view",
            Some("analytics.filtered"),
            ProducerMaterialization::LogicalView,
            Some("create_view"),
        ),
        (
            "87-PARENT-EPHEMERAL-P",
            "ephemeral",
            None,
            ProducerMaterialization::Inline,
            None,
        ),
        (
            "87-PARENT-INCR-R",
            "incremental",
            Some("analytics.filtered"),
            ProducerMaterialization::Incremental,
            None,
        ),
    ] {
        let frozen = parent_case(fixture);
        assert_eq!(frozen["materialization"], kind);
        assert_eq!(frozen["producer_relation"], json!(relation));
        assert_eq!(frozen["execution"], "unattested");
        assert_eq!(frozen["bags"]["terminal"], json!([1, 1]));

        let bundle = analyze(&manifest(kind, relation));
        let [producer] = bundle.producer_evidence() else {
            panic!("{fixture}: one producer expected");
        };
        assert_eq!(producer.input_id(), "model.task87.filtered");
        assert_eq!(producer.relation(), relation);
        assert_eq!(producer.materialization(), materialization);
        assert_eq!(producer.execution(), ProducerExecution::Unattested);

        let catalog =
            RelationCatalog::from_schemas(bundle.source_schemas()).expect("dbt typed catalog");
        assert_eq!(
            read_proof(&catalog),
            read_proof(&direct_read_catalog()),
            "{fixture}: storage intent must not change read facts"
        );
        let emitted: Value = serde_json::from_str(&to_bundle_json(&bundle)).expect("emission");
        assert_eq!(emitted["producer_evidence"][0]["execution"], "unattested");
        assert_eq!(emitted["producer_evidence"][0]["relation"], json!(relation));
        assert!(emitted["graph"]["edges"].is_array());
        match intent {
            Some(intent) => assert!(
                emitted["inputs"][0]["statements"][0]
                    .to_string()
                    .contains(intent),
                "{fixture}: expected {intent} in the statement"
            ),
            None if kind == "ephemeral" => {
                assert!(relation.is_none());
                assert!(
                    !emitted.to_string().contains("create_table"),
                    "{fixture}: ephemeral has no materialized table"
                );
                assert!(
                    !emitted.to_string().contains("create_view"),
                    "{fixture}: ephemeral has no materialized view"
                );
            }
            None => {
                assert!(!emitted.to_string().contains("\"append\""));
                assert!(!emitted.to_string().contains("\"conditional_mutation\""));
            }
        }
    }

    let connection = duckdb::Connection::open_in_memory().expect("duckdb");
    connection
        .execute_batch(
            "CREATE SCHEMA raw;
             CREATE TABLE raw.orders(k INTEGER);
             INSERT INTO raw.orders VALUES (1),(1),(NULL),(0);
             CREATE TABLE task87_table AS SELECT k FROM raw.orders WHERE k >= 1;
             CREATE VIEW task87_view AS SELECT k FROM raw.orders WHERE k >= 1;",
        )
        .expect("seed");
    assert_eq!(
        duckdb_values(
            &connection,
            "SELECT k FROM raw.orders ORDER BY k NULLS LAST"
        ),
        vec![Some(0), Some(1), Some(1), None]
    );
    assert_eq!(
        duckdb_values(&connection, "SELECT k FROM task87_table ORDER BY k"),
        vec![Some(1), Some(1)]
    );
    assert_eq!(
        duckdb_values(&connection, "SELECT k FROM task87_view ORDER BY k"),
        vec![Some(1), Some(1)]
    );
    assert_eq!(
        duckdb_values(
            &connection,
            "WITH task87_inline AS (SELECT k FROM raw.orders WHERE k >= 1) SELECT k FROM task87_inline ORDER BY k",
        ),
        vec![Some(1), Some(1)]
    );
    // The incremental surrogate executes only the compiled SELECT, never a
    // target append or conditional mutation.
    assert_eq!(duckdb_values(&connection, FILTER), vec![Some(1), Some(1)]);
    assert_eq!(
        duckdb_values(&connection, "SELECT k FROM raw.orders WHERE NOT (k >= 1)"),
        vec![Some(0)]
    );
    assert_eq!(
        duckdb_values(
            &connection,
            "SELECT k FROM raw.orders WHERE (k >= 1) IS NULL"
        ),
        vec![None]
    );
}

fn duplicate_manifest() -> Value {
    let mut value = manifest("view", Some("analytics.filtered"));
    value["sources"]["source.task87.orders"]["constraints"] =
        json!([{"type": "unique", "columns": ["k"]}]);
    value["nodes"]["test.task87.unique_orders_k"] = json!({
        "unique_id": "test.task87.unique_orders_k",
        "resource_type": "test",
        "relation_name": null,
        "attached_node": "source.task87.orders",
        "column_name": "k",
        "test_metadata": {
            "name": "unique",
            "namespace": null,
            "kwargs": {"column_name": "k"}
        },
        "depends_on": {"nodes": ["source.task87.orders"]}
    });
    value
}

#[test]
fn duplicate_key_with_unknown_test_enforcement_stays_residual() {
    let frozen = parent_case("87-PARENT-DUP-R");
    assert_eq!(frozen["classification"], "Residual");
    assert_eq!(frozen["typed_outcome"]["gap"], "UnprovedConstraint");
    assert_eq!(
        frozen["typed_outcome"]["reason"],
        "constraint enforcement not attested"
    );
    assert_eq!(frozen["bags"]["false_source_ordinals"], json!([3]));
    assert_eq!(frozen["bags"]["unknown_source_ordinals"], json!([2]));

    let bundle = analyze(&duplicate_manifest());
    let set = bundle
        .relation_constraints()
        .iter()
        .find(|set| set.relation() == "raw.orders")
        .expect("source constraint set");
    let key = set
        .constraints()
        .iter()
        .find_map(|constraint| match constraint {
            RelationConstraint::UniqueKey(key) if key.columns() == ["k"] => Some(key),
            _ => None,
        })
        .expect("one declared unique key");
    let sources = key
        .evidence()
        .iter()
        .map(|evidence| evidence.provenance().source_kind())
        .collect::<Vec<_>>();
    assert!(sources.contains(&ConstraintSourceKind::DbtConstraint));
    assert!(sources.contains(&ConstraintSourceKind::DbtTest));
    assert!(key
        .evidence()
        .iter()
        .all(|evidence| evidence.enforcement() == ConstraintEnforcement::Unknown));

    let duplicate = PhysicalWriteState::new(
        "raw.orders",
        vec![row(Some(1)), row(Some(1)), row(None), row(Some(0))],
    )
    .expect("complete duplicate source");
    match physical_closed_world_schema_plan(&bundle, std::slice::from_ref(&duplicate)) {
        PhysicalWriteStatePlan::Residual { gap, reason, .. } => {
            assert_eq!(gap, PhysicalWriteStateGap::UnprovedConstraint);
            assert!(reason.contains("constraint enforcement not attested"));
        }
        other => panic!("unknown enforcement must stay Residual, got {other:?}"),
    }

    let connection = duckdb::Connection::open_in_memory().expect("duckdb");
    connection
        .execute_batch(
            "CREATE SCHEMA raw;
             CREATE TABLE raw.orders(k INTEGER);
             INSERT INTO raw.orders VALUES (1),(1),(NULL),(0);",
        )
        .expect("seed");
    assert_eq!(
        duckdb_values(&connection, "SELECT k FROM raw.orders WHERE NOT (k >= 1)"),
        vec![Some(0)]
    );
    assert_eq!(
        duckdb_values(
            &connection,
            "SELECT k FROM raw.orders WHERE (k >= 1) IS NULL"
        ),
        vec![None]
    );
    assert_eq!(
        duckdb_values(
            &connection,
            "SELECT k FROM raw.orders WHERE k >= 1 ORDER BY k"
        ),
        vec![Some(1), Some(1)]
    );
}
