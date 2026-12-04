//! TASK-87 parent facts: one canonical fact contract across direct SQL, dbt
//! compiled SQL/dependencies/catalog/constraints and ODCS, with explicit
//! fail-closed diagnostics and a recorded quoted-identity adapter boundary.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, analyze_dbt_artifacts,
    analyze_dbt_manifest_with_schemas, analyze_inputs, dialect_from_name, parse_dbt_catalog,
    parse_dbt_manifest, physical_ordered_lifecycle_plan, to_bundle_json, AnalysisBundle,
    ComposedSemantics, ConfiguredSqlInput, ConstraintEnforcement, ConstraintSourceKind, DataType,
    DbtArtifactsError, LiteralValue, PhysicalOrderedLifecycleProof, PhysicalWriteRow,
    PhysicalWriteState, RelationCatalog, RelationConstraint, RelationConstraintSet, RelationSchema,
    SchemaColumn, SchemaSourceKind, SqlInput, ValueDomain,
};

const FILTER: &str = "SELECT k FROM raw.orders WHERE k >= 1";
const QUOTED_FILTER: &str = "SELECT k FROM \"Analytics\".\"Orders\" WHERE k >= 1";
const QUOTED_RELATION: &str = "\"Analytics\".\"Orders\"";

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

fn source_state(relation: &str) -> PhysicalWriteState {
    PhysicalWriteState::new(
        relation,
        vec![row(Some(1)), row(Some(1)), row(None), row(Some(0))],
    )
    .expect("complete four-row source")
}

fn assert_inclusive_lower_one(domain: &ValueDomain) {
    let ValueDomain::Ranges(ranges) = domain else {
        panic!("expected a provable range, got {domain:?}");
    };
    let [range] = ranges.ranges() else {
        panic!("expected one range, got {domain:?}");
    };
    let lower = range.lower().expect(">= 1 retains a lower bound");
    assert!(lower.inclusive());
    assert_eq!(lower.value().value(), &LiteralValue::Number("1".into()));
    assert!(range.upper().is_none(), "no upper bound is justified");
    assert_eq!(domain.admits_null(), Some(false));
}

fn filter_domain(catalog: &RelationCatalog, dialect_name: &str, sql: &str) -> ValueDomain {
    let dialect = dialect_from_name(dialect_name).expect("public dialect");
    let input = SqlInput::inline(sql);
    let configured = [ConfiguredSqlInput::new(
        "task87-filter",
        &input,
        dialect_name,
        dialect.as_ref(),
    )];
    let bundle = analyze_configured_inputs_with_catalog(&configured, catalog)
        .expect("typed filter must analyze");
    let ComposedSemantics::Resolved(semantics) = bundle.layers()[0].composed_semantics() else {
        panic!("typed filter must resolve for {dialect_name}");
    };
    semantics.output().columns()[0].domain().clone()
}

fn exact_read(
    catalog: &RelationCatalog,
    relation: &str,
) -> (Vec<PhysicalWriteRow>, Vec<usize>, Vec<usize>) {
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
    let source = source_state(relation);
    let PhysicalOrderedLifecycleProof::Exact(exact) =
        physical_ordered_lifecycle_plan(&bundle, std::slice::from_ref(&source))
    else {
        panic!("complete typed source must prove an exact filter read");
    };
    let [read] = exact.reads.as_slice() else {
        panic!("one terminal read is required");
    };
    assert_eq!(read.output.rows(), &[row(Some(1)), row(Some(1))]);
    let domains = read.exact_domains().expect("complete typed histogram");
    assert_eq!(domains.len(), 1);
    assert_eq!(
        domains[0].values(),
        &[(LiteralValue::Number("1".to_string()), 2)]
    );
    (
        read.output.rows().to_vec(),
        read.surviving_source_ordinals.clone(),
        read.rejected_source_ordinals.clone(),
    )
}

fn dbt_catalog_from_schema(column_type: &str) -> Value {
    json!({
        "metadata": {
            "dbt_schema_version": "https://schemas.getdbt.com/dbt/catalog/v1.json",
            "dbt_version": "1.11.8"
        },
        "nodes": {},
        "sources": {
            "source.task87.orders": {
                "unique_id": "source.task87.orders",
                "metadata": {
                    "type": "BASE TABLE", "database": null, "schema": "raw", "name": "orders"
                },
                "columns": {"k": {"name": "k", "type": column_type, "index": 1}},
                "stats": {}
            }
        },
        "errors": null
    })
}

fn facts_manifest() -> Value {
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
                "relation_name": "filtered",
                "language": "sql",
                "raw_code": "SELECT k FROM raw.orders WHERE k < 0",
                "compiled_code": FILTER,
                "depends_on": {"nodes": ["source.task87.orders"]}
            },
            "test.task87.unique_orders_k": {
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
            }
        },
        "sources": {
            "source.task87.orders": {
                "unique_id": "source.task87.orders",
                "resource_type": "source",
                "name": "orders",
                "relation_name": "raw.orders",
                "columns": {"k": {"name": "k", "data_type": "INTEGER"}},
                "constraints": [{"type": "unique", "columns": ["k"]}]
            }
        }
    })
}

fn analyzed_facts() -> (AnalysisBundle, RelationCatalog) {
    let manifest = parse_dbt_manifest(&facts_manifest().to_string()).expect("dbt manifest");
    let catalog =
        parse_dbt_catalog(&dbt_catalog_from_schema("BIGINT").to_string()).expect("dbt catalog");
    let dialect = dialect_from_name("duckdb").expect("duckdb dialect");
    let bundle = analyze_dbt_artifacts(&manifest, &catalog, "duckdb", dialect.as_ref())
        .expect("dbt artifacts must analyze");
    let typed = RelationCatalog::from_schemas(bundle.source_schemas()).expect("typed catalog");
    (bundle, typed)
}

#[test]
fn compiled_sql_catalog_constraints_and_odcs_keep_one_fact_contract_with_distinct_provenance() {
    let frozen = parent_case("87-PARENT-FACTS-P");
    assert_eq!(frozen["classification"], "Exact");
    assert_eq!(frozen["source"]["manifest_declared_type"], "INTEGER");
    assert_eq!(frozen["source"]["catalog_type"], "BIGINT");
    assert_eq!(frozen["typed_outcome"]["admits_null"], false);
    assert_eq!(frozen["bags"]["terminal"], json!([1, 1]));

    let (bundle, catalog) = analyzed_facts();
    let [schema] = bundle.source_schemas() else {
        panic!("one physical source schema is required");
    };
    assert_eq!(schema.relation(), "raw.orders");
    assert_eq!(schema.source_kind(), Some(SchemaSourceKind::DbtCatalog));
    assert_eq!(
        schema.columns()[0].data_type(),
        &DataType::SignedInteger { bits: Some(64) },
        "catalog BIGINT must win over the manifest INTEGER declaration"
    );

    let [edge] = bundle.graph().edges() else {
        panic!("one dependency edge is required");
    };
    assert_eq!(edge.relation(), "raw.orders");
    assert!(edge.producer_layer_ids().is_empty());
    let [layer] = bundle.layers() else {
        panic!("one compiled model layer is required");
    };
    assert_eq!(layer.input_id(), "model.task87.filtered");
    assert_eq!(layer.consumes(), &["raw.orders".to_string()]);
    let ComposedSemantics::Resolved(semantics) = layer.composed_semantics() else {
        panic!("compiled SQL must resolve");
    };
    assert_inclusive_lower_one(semantics.output().columns()[0].domain());

    let set = bundle
        .relation_constraints()
        .iter()
        .find(|set| set.relation() == "raw.orders")
        .expect("manifest constraint set");
    let key = set
        .constraints()
        .iter()
        .find_map(|constraint| match constraint {
            RelationConstraint::UniqueKey(key) if key.columns() == ["k"] => Some(key),
            _ => None,
        })
        .expect("one merged unique key");
    assert_eq!(key.evidence().len(), 2);
    let sources = key
        .evidence()
        .iter()
        .map(|evidence| evidence.provenance().source_kind())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        sources,
        BTreeSet::from([
            ConstraintSourceKind::DbtConstraint,
            ConstraintSourceKind::DbtTest
        ])
    );
    assert!(key
        .evidence()
        .iter()
        .all(|evidence| evidence.enforcement() == ConstraintEnforcement::Unknown));

    let document = to_bundle_json(&bundle);
    assert!(document.contains(r#""source_kind":"dbt_catalog""#));
    assert!(document.contains(r#""source_kind":"dbt_constraint""#));
    assert!(document.contains(r#""source_kind":"dbt_test""#));
    assert!(document.contains(r#""enforcement":"unknown""#));

    let ddl = analyze_inputs(
        &[SqlInput::inline("CREATE TABLE raw.orders (k INTEGER)")],
        "duckdb",
        dialect_from_name("duckdb").unwrap().as_ref(),
    )
    .expect("direct DDL must analyze");
    let ddl_schema = ddl
        .source_schemas()
        .iter()
        .find(|schema| schema.relation() == "raw.orders")
        .expect("direct DDL schema");
    assert_eq!(ddl_schema.source_kind(), Some(SchemaSourceKind::SqlDdl));
    assert_eq!(
        ddl_schema.columns()[0].data_type(),
        &DataType::SignedInteger { bits: Some(32) }
    );
    let direct = exact_read(
        &RelationCatalog::from_schemas(ddl.source_schemas()).expect("direct catalog"),
        "raw.orders",
    );
    let from_dbt = exact_read(&catalog, "raw.orders");
    assert_eq!(direct, from_dbt);
    assert_eq!(from_dbt.1, vec![0, 1]);
    assert_eq!(from_dbt.2, vec![2, 3]);

    #[cfg(feature = "odcs")]
    {
        use sql_semantic_protocol::parse_odcs_yaml;

        let odcs = parse_odcs_yaml(
            "apiVersion: v3.2.0\nkind: DataContract\nid: task87-facts\nname: TASK-87\nversion: 1.0.0\nstatus: active\nschema:\n  - name: orders\n    physicalName: raw.orders\n    properties:\n      - name: k\n        physicalType: INTEGER\n",
            "duckdb",
            &RelationCatalog::new(&["raw.orders"]).expect("known relation"),
        )
        .expect("ODCS facts");
        let odcs_schema = &odcs.source_schemas()[0];
        assert_eq!(
            odcs_schema.source_kind(),
            Some(SchemaSourceKind::ExternalMetadata)
        );
        assert_eq!(
            odcs_schema.columns()[0].data_type(),
            &DataType::SignedInteger { bits: Some(32) }
        );
        let odcs_catalog =
            RelationCatalog::from_schemas(odcs.source_schemas()).expect("odcs catalog");
        assert_eq!(
            filter_domain(&odcs_catalog, "duckdb", FILTER),
            filter_domain(&catalog, "duckdb", FILTER)
        );
        assert_eq!(exact_read(&odcs_catalog, "raw.orders"), from_dbt);
    }
}

fn equiv_manifest() -> Value {
    json!({
        "metadata": {
            "dbt_schema_version": "https://schemas.getdbt.com/dbt/manifest/v12.json",
            "dbt_version": "1.11.8",
            "adapter_type": "duckdb"
        },
        "nodes": {
            "model.task87.equiv": {
                "unique_id": "model.task87.equiv",
                "resource_type": "model",
                "name": "equiv",
                "relation_name": "analytics.equiv",
                "language": "sql",
                "config": {"materialized": "view"},
                "compiled_code": FILTER,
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

#[test]
fn direct_dbt_and_odcs_emit_one_canonical_read_fact_contract() {
    let frozen = parent_case("87-PARENT-EQUIV-P");
    assert_eq!(frozen["classification"], "Exact");
    assert_eq!(frozen["bags"]["terminal"], json!([1, 1]));
    assert_eq!(frozen["bags"]["true_source_ordinals"], json!([0, 1]));
    assert_eq!(frozen["bags"]["false_source_ordinals"], json!([3]));
    assert_eq!(frozen["bags"]["unknown_source_ordinals"], json!([2]));

    let dialect = dialect_from_name("duckdb").expect("duckdb dialect");
    let direct = analyze_inputs(
        &[SqlInput::inline("CREATE TABLE raw.orders (k INTEGER)")],
        "duckdb",
        dialect.as_ref(),
    )
    .expect("direct DDL must analyze");
    let direct_catalog =
        RelationCatalog::from_schemas(direct.source_schemas()).expect("direct catalog");
    let direct_schema = direct
        .source_schemas()
        .iter()
        .find(|schema| schema.relation() == "raw.orders")
        .expect("direct schema");
    assert_eq!(direct_schema.source_kind(), Some(SchemaSourceKind::SqlDdl));

    let manifest = parse_dbt_manifest(&equiv_manifest().to_string()).expect("dbt manifest");
    let catalog =
        parse_dbt_catalog(&dbt_catalog_from_schema("INTEGER").to_string()).expect("dbt catalog");
    let dbt = analyze_dbt_artifacts(&manifest, &catalog, "duckdb", dialect.as_ref())
        .expect("dbt artifacts must analyze");
    let dbt_schema = dbt
        .source_schemas()
        .iter()
        .find(|schema| schema.relation() == "raw.orders")
        .expect("dbt schema");
    assert_eq!(dbt_schema.source_kind(), Some(SchemaSourceKind::DbtCatalog));
    assert_eq!(
        dbt_schema.columns()[0].data_type(),
        &DataType::SignedInteger { bits: Some(32) }
    );
    assert_eq!(
        direct_schema.columns()[0].data_type(),
        dbt_schema.columns()[0].data_type()
    );
    let dbt_catalog =
        RelationCatalog::from_schemas(dbt.source_schemas()).expect("dbt typed catalog");

    let expected_domain = filter_domain(&direct_catalog, "duckdb", FILTER);
    assert_inclusive_lower_one(&expected_domain);
    assert_eq!(
        filter_domain(&dbt_catalog, "duckdb", FILTER),
        expected_domain
    );
    assert_eq!(
        filter_domain(&dbt_catalog, "postgresql", FILTER),
        expected_domain
    );

    let expected_read = exact_read(&direct_catalog, "raw.orders");
    assert_eq!(expected_read.0, vec![row(Some(1)), row(Some(1))]);
    assert_eq!(expected_read.1, vec![0, 1]);
    assert_eq!(expected_read.2, vec![2, 3]);
    assert_eq!(exact_read(&dbt_catalog, "raw.orders"), expected_read);

    #[cfg(feature = "odcs")]
    {
        use sql_semantic_protocol::parse_odcs_yaml;

        let odcs = parse_odcs_yaml(
            "apiVersion: v3.2.0\nkind: DataContract\nid: task87-equiv\nname: TASK-87\nversion: 1.0.0\nstatus: active\nschema:\n  - name: orders\n    physicalName: raw.orders\n    properties:\n      - name: k\n        physicalType: INTEGER\n",
            "duckdb",
            &RelationCatalog::new(&["raw.orders"]).expect("known relation"),
        )
        .expect("ODCS facts");
        assert_eq!(
            odcs.source_schemas()[0].source_kind(),
            Some(SchemaSourceKind::ExternalMetadata)
        );
        assert_eq!(
            odcs.source_schemas()[0].columns()[0].data_type(),
            &DataType::SignedInteger { bits: Some(32) }
        );
        let odcs_catalog =
            RelationCatalog::from_schemas(odcs.source_schemas()).expect("odcs catalog");
        assert_eq!(
            filter_domain(&odcs_catalog, "duckdb", FILTER),
            expected_domain
        );
        assert_eq!(exact_read(&odcs_catalog, "raw.orders"), expected_read);
    }

    let connection = duckdb::Connection::open_in_memory().expect("duckdb");
    connection
        .execute_batch(
            "CREATE SCHEMA raw;
             CREATE TABLE raw.orders(k INTEGER);
             INSERT INTO raw.orders VALUES (1),(1),(NULL),(0);",
        )
        .expect("seed");
    let values = |sql: &str| {
        let mut statement = connection.prepare(sql).expect("prepare");
        statement
            .query_map([], |row| row.get::<_, Option<i32>>(0))
            .expect("query")
            .collect::<Result<Vec<_>, _>>()
            .expect("rows")
    };
    assert_eq!(
        values("SELECT k FROM raw.orders ORDER BY k NULLS LAST"),
        vec![Some(0), Some(1), Some(1), None]
    );
    assert_eq!(
        values("SELECT k FROM raw.orders WHERE k >= 1 ORDER BY k"),
        vec![Some(1), Some(1)]
    );
    assert_eq!(
        values("SELECT k FROM raw.orders WHERE NOT (k >= 1)"),
        vec![Some(0)]
    );
    assert_eq!(
        values("SELECT k FROM raw.orders WHERE (k >= 1) IS NULL"),
        vec![None]
    );

    let frozen_rows = [json!(1), json!(1), Value::Null, json!(0)];
    for ordinal in frozen["bags"]["true_source_ordinals"].as_array().unwrap() {
        assert_eq!(frozen_rows[ordinal.as_u64().unwrap() as usize], json!(1));
    }
    for ordinal in frozen["bags"]["false_source_ordinals"].as_array().unwrap() {
        assert_eq!(frozen_rows[ordinal.as_u64().unwrap() as usize], json!(0));
    }
    for ordinal in frozen["bags"]["unknown_source_ordinals"]
        .as_array()
        .unwrap()
    {
        assert!(frozen_rows[ordinal.as_u64().unwrap() as usize].is_null());
    }
}

fn fk_manifest() -> Value {
    json!({
        "metadata": {
            "dbt_schema_version": "https://schemas.getdbt.com/dbt/manifest/v12.json",
            "dbt_version": "1.11.8",
            "adapter_type": "duckdb"
        },
        "nodes": {
            "model.task87.orders_view": {
                "unique_id": "model.task87.orders_view",
                "resource_type": "model",
                "name": "orders_view",
                "relation_name": "analytics.orders_view",
                "language": "sql",
                "config": {"materialized": "view"},
                "compiled_code": "SELECT parent_id FROM raw.orders WHERE parent_id >= 1",
                "depends_on": {"nodes": ["source.task87.raw.orders"]}
            },
            "test.task87.orders_parents": {
                "unique_id": "test.task87.orders_parents",
                "resource_type": "test",
                "relation_name": null,
                "attached_node": "source.task87.raw.orders",
                "column_name": "parent_id",
                "test_metadata": {
                    "name": "relationships",
                    "namespace": null,
                    "kwargs": {
                        "model": "{{ get_where_subquery(source('raw', 'orders')) }}",
                        "column_name": "parent_id",
                        "arguments": {
                            "to": "source('raw', 'parents')",
                            "field": "id"
                        }
                    }
                },
                "depends_on": {"nodes": ["source.task87.raw.orders", "source.task87.raw.parents"]}
            }
        },
        "sources": {
            "source.task87.raw.orders": {
                "unique_id": "source.task87.raw.orders",
                "resource_type": "source",
                "name": "orders",
                "relation_name": "raw.orders",
                "columns": {"parent_id": {"name": "parent_id", "data_type": "INTEGER"}}
            },
            "source.task87.raw.parents": {
                "unique_id": "source.task87.raw.parents",
                "resource_type": "source",
                "name": "parents",
                "relation_name": "raw.parents",
                "columns": {"id": {"name": "id", "data_type": "INTEGER"}},
                "constraints": [{"type": "primary_key", "columns": ["id"]}]
            }
        }
    })
}

#[derive(Debug, PartialEq, Eq)]
struct KeyFacts {
    foreign_key_columns: Vec<String>,
    referenced_relation: String,
    referenced_columns: Vec<String>,
    foreign_key_source: ConstraintSourceKind,
    foreign_key_enforcement: ConstraintEnforcement,
    primary_key_columns: Vec<String>,
    primary_key_source: ConstraintSourceKind,
    primary_key_enforcement: ConstraintEnforcement,
    local_type: DataType,
    referenced_type: DataType,
}

fn column_type(schemas: &[RelationSchema], relation: &str, column: &str) -> DataType {
    schemas
        .iter()
        .find(|schema| schema.relation() == relation)
        .unwrap_or_else(|| panic!("missing typed schema {relation}"))
        .columns()
        .iter()
        .find(|candidate| candidate.name() == column)
        .unwrap_or_else(|| panic!("missing typed column {relation}.{column}"))
        .data_type()
        .clone()
}

fn key_facts(schemas: &[RelationSchema], sets: &[RelationConstraintSet]) -> KeyFacts {
    let orders = sets
        .iter()
        .find(|set| set.relation() == "raw.orders")
        .expect("orders constraint set");
    let parents = sets
        .iter()
        .find(|set| set.relation() == "raw.parents")
        .expect("parents constraint set");
    let foreign_key = orders
        .constraints()
        .iter()
        .find_map(|constraint| match constraint {
            RelationConstraint::ForeignKey(key) => Some(key),
            _ => None,
        })
        .expect("canonical foreign key");
    let primary_key = parents
        .constraints()
        .iter()
        .find_map(|constraint| match constraint {
            RelationConstraint::PrimaryKey(key) => Some(key),
            _ => None,
        })
        .expect("canonical referenced primary key");
    let foreign_evidence = &foreign_key.evidence()[0];
    let primary_evidence = &primary_key.evidence()[0];
    KeyFacts {
        foreign_key_columns: foreign_key.columns().to_vec(),
        referenced_relation: foreign_key.referenced_relation().to_string(),
        referenced_columns: foreign_key.referenced_columns().to_vec(),
        foreign_key_source: foreign_evidence.provenance().source_kind(),
        foreign_key_enforcement: foreign_evidence.enforcement(),
        primary_key_columns: primary_key.columns().to_vec(),
        primary_key_source: primary_evidence.provenance().source_kind(),
        primary_key_enforcement: primary_evidence.enforcement(),
        local_type: column_type(schemas, "raw.orders", "parent_id"),
        referenced_type: column_type(schemas, "raw.parents", "id"),
    }
}

#[test]
fn cross_layer_key_and_source_target_type_metadata_match_across_sql_dbt_and_odcs() {
    let frozen = parent_case("87-PARENT-FK-P");
    assert_eq!(frozen["classification"], "Exact");
    assert_eq!(frozen["typed_outcome"]["enforcement"], "Residual");
    assert_eq!(
        frozen["typed_outcome"]["numeric_join_cardinality"],
        "not_represented"
    );
    assert_eq!(
        frozen["constraints"]["foreign_key"]["columns"],
        json!(["parent_id"])
    );
    assert_eq!(
        frozen["constraints"]["foreign_key"]["referenced_relation"],
        "raw.parents"
    );
    assert_eq!(
        frozen["constraints"]["foreign_key"]["referenced_columns"],
        json!(["id"])
    );
    assert_eq!(
        frozen["constraints"]["referenced_primary_key"]["columns"],
        json!(["id"])
    );

    let dialect = dialect_from_name("duckdb").expect("duckdb dialect");
    let ddl = analyze_inputs(
        &[SqlInput::inline(
            "CREATE TABLE raw.parents (id INTEGER PRIMARY KEY); CREATE TABLE raw.orders (parent_id INTEGER, FOREIGN KEY (parent_id) REFERENCES raw.parents(id))",
        )],
        "duckdb",
        dialect.as_ref(),
    )
    .expect("direct DDL must analyze");
    let ddl_facts = key_facts(ddl.source_schemas(), ddl.relation_constraints());
    assert_eq!(ddl_facts.foreign_key_columns, ["parent_id"]);
    assert_eq!(ddl_facts.referenced_relation, "raw.parents");
    assert_eq!(ddl_facts.referenced_columns, ["id"]);
    assert_eq!(ddl_facts.primary_key_columns, ["id"]);
    assert_eq!(ddl_facts.foreign_key_source, ConstraintSourceKind::SqlDdl);
    assert_eq!(ddl_facts.primary_key_source, ConstraintSourceKind::SqlDdl);

    let manifest = parse_dbt_manifest(&fk_manifest().to_string()).expect("dbt manifest");
    let dbt = analyze_dbt_manifest_with_schemas(&manifest, "duckdb", dialect.as_ref())
        .expect("dbt FK metadata");
    let dbt_facts = key_facts(dbt.source_schemas(), dbt.relation_constraints());
    assert_eq!(dbt_facts.foreign_key_columns, ["parent_id"]);
    assert_eq!(dbt_facts.referenced_relation, "raw.parents");
    assert_eq!(dbt_facts.referenced_columns, ["id"]);
    assert_eq!(dbt_facts.primary_key_columns, ["id"]);
    assert_eq!(dbt_facts.foreign_key_source, ConstraintSourceKind::DbtTest);
    assert_eq!(
        dbt_facts.primary_key_source,
        ConstraintSourceKind::DbtConstraint
    );

    assert_eq!(ddl_facts.local_type, dbt_facts.local_type);
    assert_eq!(ddl_facts.referenced_type, dbt_facts.referenced_type);
    assert_eq!(
        ddl_facts.local_type,
        DataType::SignedInteger { bits: Some(32) }
    );
    assert_eq!(
        ddl_facts.referenced_type,
        DataType::SignedInteger { bits: Some(32) }
    );
    for facts in [&ddl_facts, &dbt_facts] {
        assert_eq!(
            facts.foreign_key_enforcement,
            ConstraintEnforcement::Unknown
        );
        assert_eq!(
            facts.primary_key_enforcement,
            ConstraintEnforcement::Unknown
        );
    }

    #[cfg(feature = "odcs")]
    {
        use sql_semantic_protocol::parse_odcs_yaml;

        let odcs = parse_odcs_yaml(
            "apiVersion: v3.2.0\nkind: DataContract\nid: task87-fk\nname: TASK-87 FK\nversion: 1.0.0\nstatus: active\nschema:\n  - id: parents\n    name: parents\n    physicalName: raw.parents\n    properties:\n      - name: id\n        physicalType: INTEGER\n        primaryKey: true\n  - id: orders\n    name: orders\n    physicalName: raw.orders\n    properties:\n      - name: parent_id\n        physicalType: INTEGER\n    relationships:\n      - id: orders_parent\n        type: foreignKey\n        from:\n          - schema/orders/properties/parent_id\n        to:\n          - schema/parents/properties/id\n",
            "duckdb",
            &RelationCatalog::new(&["raw.orders", "raw.parents"]).expect("known relations"),
        )
        .expect("ODCS FK metadata");
        let odcs_facts = key_facts(odcs.source_schemas(), odcs.relation_constraints());
        assert_eq!(odcs_facts.foreign_key_columns, ["parent_id"]);
        assert_eq!(odcs_facts.referenced_relation, "raw.parents");
        assert_eq!(odcs_facts.referenced_columns, ["id"]);
        assert_eq!(odcs_facts.primary_key_columns, ["id"]);
        assert_eq!(
            odcs_facts.foreign_key_source,
            ConstraintSourceKind::ExternalMetadata
        );
        assert_eq!(
            odcs_facts.primary_key_source,
            ConstraintSourceKind::ExternalMetadata
        );
        assert_eq!(odcs_facts.local_type, ddl_facts.local_type);
        assert_eq!(odcs_facts.referenced_type, ddl_facts.referenced_type);
        assert_eq!(
            odcs_facts.foreign_key_enforcement,
            ConstraintEnforcement::Unknown
        );
        assert_eq!(
            odcs_facts.primary_key_enforcement,
            ConstraintEnforcement::Unknown
        );
    }
}

fn quoted_manifest() -> Value {
    json!({
        "metadata": {
            "dbt_schema_version": "https://schemas.getdbt.com/dbt/manifest/v12.json",
            "dbt_version": "1.11.8",
            "adapter_type": "duckdb"
        },
        "nodes": {
            "model.task87.quoted": {
                "unique_id": "model.task87.quoted",
                "resource_type": "model",
                "name": "quoted",
                "relation_name": "analytics.quoted",
                "language": "sql",
                "config": {"materialized": "view"},
                "compiled_code": QUOTED_FILTER,
                "depends_on": {"nodes": ["source.task87.quoted_orders"]}
            }
        },
        "sources": {
            "source.task87.quoted_orders": {
                "unique_id": "source.task87.quoted_orders",
                "resource_type": "source",
                "name": "orders",
                "relation_name": QUOTED_RELATION,
                "columns": {"k": {"name": "k", "data_type": "INTEGER"}}
            }
        }
    })
}

#[test]
fn quoted_qualified_identity_matches_and_odcs_records_its_boundary() {
    let frozen = parent_case("87-PARENT-QUOTED-P");
    assert_eq!(frozen["classification"], "Exact");
    assert_eq!(frozen["quoted_relation"], QUOTED_RELATION);
    assert_eq!(frozen["odcs_status"], "not_representable");
    assert_eq!(frozen["dialects"], json!(["postgresql", "duckdb"]));

    for dialect_name in ["postgresql", "duckdb"] {
        let dialect = dialect_from_name(dialect_name).expect("public dialect");
        let catalog = RelationCatalog::from_schemas(&[
            RelationSchema::new(
                QUOTED_RELATION,
                vec![SchemaColumn::from_sql_type("k", "INTEGER", dialect_name)
                    .expect("typed quoted column")],
            )
            .expect("quoted schema"),
            RelationSchema::new(
                "analytics.orders",
                vec![SchemaColumn::from_sql_type("k", "INTEGER", dialect_name)
                    .expect("typed lowercase column")],
            )
            .expect("lowercase schema"),
        ])
        .expect("quoted catalog");
        assert_eq!(
            catalog
                .resolve(QUOTED_RELATION, dialect_name, None)
                .unwrap(),
            QUOTED_RELATION
        );
        assert_eq!(
            catalog
                .resolve("analytics.orders", dialect_name, None)
                .unwrap(),
            "analytics.orders",
            "{dialect_name}: the quoted variant must not collapse"
        );

        let ddl = analyze_inputs(
            &[SqlInput::inline(
                "CREATE TABLE \"Analytics\".\"Orders\" (k INTEGER)",
            )],
            dialect_name,
            dialect.as_ref(),
        )
        .expect("quoted direct DDL must analyze");
        let ddl_schema = ddl
            .source_schemas()
            .iter()
            .find(|schema| schema.relation() == QUOTED_RELATION)
            .expect("quoted DDL identity");
        assert_eq!(ddl_schema.source_kind(), Some(SchemaSourceKind::SqlDdl));
        let direct_catalog =
            RelationCatalog::from_schemas(ddl.source_schemas()).expect("direct catalog");
        assert_inclusive_lower_one(&filter_domain(&direct_catalog, dialect_name, QUOTED_FILTER));

        let manifest = parse_dbt_manifest(&quoted_manifest().to_string()).expect("dbt manifest");
        let dbt = analyze_dbt_manifest_with_schemas(&manifest, dialect_name, dialect.as_ref())
            .expect("quoted dbt identity");
        let dbt_schema = dbt
            .source_schemas()
            .iter()
            .find(|schema| schema.relation() == QUOTED_RELATION)
            .expect("quoted dbt identity");
        assert_eq!(
            dbt_schema.source_kind(),
            Some(SchemaSourceKind::DbtManifest)
        );
        let [layer] = dbt.layers() else {
            panic!("one quoted model layer");
        };
        assert_eq!(layer.consumes(), &[QUOTED_RELATION.to_string()]);
        let dbt_catalog = RelationCatalog::from_schemas(dbt.source_schemas()).expect("dbt catalog");
        assert_inclusive_lower_one(&filter_domain(&dbt_catalog, dialect_name, QUOTED_FILTER));
    }

    #[cfg(feature = "odcs")]
    {
        use sql_semantic_protocol::parse_odcs_yaml;

        let catalog = RelationCatalog::new(&[QUOTED_RELATION, "analytics.orders"])
            .expect("known quoted and unquoted relations");
        let quoted_yaml = "apiVersion: v3.2.0\nkind: DataContract\nid: task87-quoted\nname: TASK-87\nversion: 1.0.0\nstatus: active\nschema:\n  - name: orders\n    physicalName: '\"Analytics\".\"Orders\"'\n    properties:\n      - name: k\n        physicalType: INTEGER\n";
        let quoted = parse_odcs_yaml(quoted_yaml, "postgresql", &catalog)
            .expect("explicitly quoted ODCS name");
        assert_eq!(
            quoted.source_schemas()[0].relation(),
            QUOTED_RELATION,
            "an explicitly quoted string is preserved exactly, not collapsed"
        );
        let unquoted_yaml = "apiVersion: v3.2.0\nkind: DataContract\nid: task87-unquoted\nname: TASK-87\nversion: 1.0.0\nstatus: active\nschema:\n  - name: orders\n    physicalName: Analytics.Orders\n    properties:\n      - name: k\n        physicalType: INTEGER\n";
        let unquoted =
            parse_odcs_yaml(unquoted_yaml, "postgresql", &catalog).expect("unquoted ODCS name");
        assert_eq!(unquoted.source_schemas()[0].relation(), "analytics.orders");
        assert_ne!(
            unquoted.source_schemas()[0].relation(),
            quoted.source_schemas()[0].relation(),
            "ODCS must not guess an unquoted spelling equal to the quoted identity"
        );
    }
}

#[test]
fn absent_types_targets_and_conflicts_fail_closed_with_named_diagnostics() {
    let frozen = parent_case("87-PARENT-ABSENT-N");
    assert_eq!(frozen["classification"], "Diagnostic");
    let diagnostics = frozen["diagnostics"].as_array().expect("diagnostics");
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic["code"] == "MissingDeclaredColumnTypes"));
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic["code"] == "MissingConstraintSchema"));
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic["code"] == "unresolved_relationship_target"));
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic["code"] == "odcs_unresolved_data_type"));
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic["code"] == "OdcsError::DatatypeConflict"));

    let dialect = dialect_from_name("duckdb").expect("duckdb dialect");

    let mut missing_types = facts_manifest();
    missing_types["sources"]["source.task87.orders"]["columns"]["k"]
        .as_object_mut()
        .unwrap()
        .remove("data_type");
    let manifest = parse_dbt_manifest(&missing_types.to_string()).expect("dbt manifest");
    assert!(matches!(
        analyze_dbt_manifest_with_schemas(&manifest, "duckdb", dialect.as_ref()),
        Err(DbtArtifactsError::MissingDeclaredColumnTypes { relation, columns })
            if relation == "raw.orders" && columns == ["k"]
    ));

    let mut missing_constraint_schema = fk_manifest();
    missing_constraint_schema["sources"]["source.task87.raw.parents"]["columns"] = json!({});
    let manifest =
        parse_dbt_manifest(&missing_constraint_schema.to_string()).expect("dbt manifest");
    assert!(matches!(
        analyze_dbt_manifest_with_schemas(&manifest, "duckdb", dialect.as_ref()),
        Err(DbtArtifactsError::MissingConstraintSchema { relation, columns })
            if relation == "raw.parents" && columns == ["id"]
    ));

    let mut unresolved = fk_manifest();
    unresolved["nodes"]["test.task87.orders_parents"]["test_metadata"]["kwargs"]["arguments"]
        ["to"] = json!("source('raw', 'missing')");
    let manifest = parse_dbt_manifest(&unresolved.to_string()).expect("dbt manifest");
    let orders = manifest
        .relation_constraints()
        .iter()
        .find(|set| set.relation() == "raw.orders")
        .expect("orders constraint set");
    assert!(orders
        .diagnostics()
        .iter()
        .any(|diagnostic| diagnostic.code() == "unresolved_relationship_target"));
    assert!(orders
        .constraints()
        .iter()
        .all(|constraint| !matches!(constraint, RelationConstraint::ForeignKey(_))));

    #[cfg(feature = "odcs")]
    {
        use sql_semantic_protocol::{parse_odcs_yaml, OdcsError};

        let missing = parse_odcs_yaml(
            "apiVersion: v3.2.0\nkind: DataContract\nid: task87-missing\nname: TASK-87\nversion: 1.0.0\nstatus: active\nschema:\n  - name: orders\n    physicalName: raw.orders\n    properties:\n      - name: k\n",
            "duckdb",
            &RelationCatalog::new(&["raw.orders"]).expect("known relation"),
        )
        .expect("absent ODCS types are non-fatal diagnostics");
        let codes = missing
            .diagnostics()
            .iter()
            .map(|diagnostic| diagnostic.code())
            .collect::<BTreeSet<_>>();
        assert!(codes.contains("odcs_unresolved_data_type"));
        assert!(codes.contains("odcs_incomplete_source_schema"));
        assert!(missing.source_schemas().is_empty());

        let mut bundle = analyze_inputs(
            &[SqlInput::inline("CREATE TABLE raw.orders (k INTEGER)")],
            "duckdb",
            dialect.as_ref(),
        )
        .expect("direct DDL");
        let conflict = parse_odcs_yaml(
            "apiVersion: v3.2.0\nkind: DataContract\nid: task87-conflict\nname: TASK-87\nversion: 1.0.0\nstatus: active\nschema:\n  - name: orders\n    physicalName: raw.orders\n    properties:\n      - name: k\n        physicalType: TEXT\n",
            "duckdb",
            &RelationCatalog::new(&["raw.orders"]).expect("known relation"),
        )
        .expect("ODCS document parses before merge");
        assert!(matches!(
            conflict.enrich_bundle(&mut bundle),
            Err(OdcsError::DatatypeConflict { relation, column, .. })
                if relation == "raw.orders" && column == "k"
        ));
    }
}

#[test]
fn parent_frozen_parser_cells_execute_across_all_thirteen_dialects() {
    let freeze = parent_freeze();
    let cells = freeze["parser_cells"]
        .as_array()
        .expect("parent parser cells");
    assert_eq!(cells.len(), 130);
    let mut ids = BTreeSet::new();
    for cell in cells {
        let id = cell["id"].as_str().expect("parser cell id");
        assert!(ids.insert(id.to_string()), "duplicate parser cell {id}");
        let dialect_name = cell["dialect"].as_str().expect("dialect");
        let dialect = dialect_from_name(dialect_name).expect("public dialect");
        let sql = cell["sql"].as_str().expect("cell SQL");
        match cell["catalog"].as_str().expect("catalog mode") {
            "typed_integer" => {
                let catalog = RelationCatalog::from_schemas(&[RelationSchema::new(
                    "raw.orders",
                    vec![SchemaColumn::from_sql_type("k", "INTEGER", dialect_name)
                        .expect("typed column")],
                )
                .expect("typed schema")])
                .expect("typed catalog");
                assert_inclusive_lower_one(&filter_domain(&catalog, dialect_name, sql));
            }
            "quoted_identity" => {
                let catalog = RelationCatalog::from_schemas(&[RelationSchema::new(
                    QUOTED_RELATION,
                    vec![SchemaColumn::from_sql_type("k", "INTEGER", dialect_name)
                        .expect("typed quoted column")],
                )
                .expect("quoted schema")])
                .expect("quoted catalog");
                let domain = filter_domain(&catalog, dialect_name, sql);
                assert_inclusive_lower_one(&domain);
            }
            "untyped" => {
                assert_eq!(
                    cell["expected_diagnostic"], "MissingDeclaredColumnTypes",
                    "{id}: untyped fixture names its metadata boundary"
                );
                let bundle =
                    analyze_inputs(&[SqlInput::inline(sql)], dialect_name, dialect.as_ref())
                        .unwrap_or_else(|error| {
                            panic!(
                                "{id}: portable filter must parse without a source schema: {error}"
                            )
                        });
                assert!(bundle.source_schemas().is_empty());
                assert_eq!(bundle.layers().len(), 1);
            }
            other => panic!("{id}: unknown catalog mode {other}"),
        }
    }
    assert_eq!(ids.len(), 130);
}
