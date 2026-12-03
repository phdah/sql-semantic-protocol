//! TASK-84 parent closure: ordered DDL/DML/MERGE/read scripts at the public
//! physical-state seam. Native DuckDB catalogs are independent oracles.

use std::collections::{BTreeMap, BTreeSet};

use duckdb::{params, Connection};
use serde_json::Value;
use sql_semantic_protocol::{
    analyze_inputs, dialect_from_name, physical_sequential_state_graph_plan, AnalysisBundle,
    LiteralValue, PhysicalScriptCatalog, PhysicalScriptProducer, PhysicalScriptStateNode,
    PhysicalSequentialStateGraphProof, PhysicalWriteColumnDomain, PhysicalWriteRow,
    PhysicalWriteState, RelationSchema, SchemaColumn, SqlInput,
};

fn frozen() -> Value {
    serde_json::from_str(include_str!(
        "../docs/task-84-parent-acceptance-freeze.json"
    ))
    .unwrap()
}

fn case(id: &str) -> Value {
    frozen()["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["id"] == id)
        .unwrap()
        .clone()
}

fn program(case: &Value) -> Vec<String> {
    case["program"]
        .as_array()
        .unwrap()
        .iter()
        .map(|sql| sql.as_str().unwrap().to_string())
        .collect()
}

fn analyze(program: &[String]) -> AnalysisBundle {
    let dialect = dialect_from_name("duckdb").unwrap();
    let inputs = program
        .iter()
        .map(|sql| SqlInput::inline(sql.as_str()))
        .collect::<Vec<_>>();
    analyze_inputs(&inputs, "duckdb", dialect.as_ref()).unwrap()
}

fn row(value: &Value) -> PhysicalWriteRow {
    PhysicalWriteRow::new(
        value
            .as_object()
            .unwrap()
            .iter()
            .map(|(name, value)| {
                (
                    name.clone(),
                    match value {
                        Value::Null => LiteralValue::Null,
                        Value::Number(number) if number.as_i64().is_some() => {
                            LiteralValue::Number(number.to_string())
                        }
                        other => panic!("unexpected frozen non-INTEGER value: {other}"),
                    },
                )
            })
            .collect(),
    )
    .unwrap()
}

fn state(relation: &str, rows: &Value) -> PhysicalWriteState {
    PhysicalWriteState::new(relation, rows.as_array().unwrap().iter().map(row).collect()).unwrap()
}

fn sorted_rows(state: &PhysicalWriteState) -> Vec<String> {
    let mut rows = state
        .rows()
        .iter()
        .map(|row| format!("{:?}", row.values()))
        .collect::<Vec<_>>();
    rows.sort();
    rows
}

fn native_schema(db: &Connection, relation: &str) -> RelationSchema {
    let mut statement = db
        .prepare(
            "SELECT column_name, data_type FROM information_schema.columns \
             WHERE table_schema = 'main' AND table_name = ? \
             ORDER BY ordinal_position",
        )
        .unwrap();
    let columns = statement
        .query_map(params![relation], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .unwrap()
        .collect::<duckdb::Result<Vec<_>>>()
        .unwrap()
        .into_iter()
        .map(|(name, data_type)| SchemaColumn::from_sql_type(name, &data_type, "duckdb").unwrap())
        .collect();
    RelationSchema::new(relation, columns).unwrap()
}

fn native_state(db: &Connection, schema: &RelationSchema) -> PhysicalWriteState {
    let mut statement = db
        .prepare(&format!("SELECT * FROM \"{}\"", schema.relation()))
        .unwrap();
    let rows = statement
        .query_map([], |record| {
            let mut values = BTreeMap::new();
            for (index, column) in schema.columns().iter().enumerate() {
                let value = record.get::<_, Option<i64>>(index)?;
                values.insert(
                    column.name().to_string(),
                    value.map_or(LiteralValue::Null, |number| {
                        LiteralValue::Number(number.to_string())
                    }),
                );
            }
            Ok(PhysicalWriteRow::new(values).unwrap())
        })
        .unwrap()
        .collect::<duckdb::Result<Vec<_>>>()
        .unwrap();
    PhysicalWriteState::new(schema.relation(), rows).unwrap()
}

fn native_catalog(db: &Connection) -> PhysicalScriptCatalog {
    let mut statement = db
        .prepare(
            "SELECT table_name FROM information_schema.tables \
             WHERE table_schema = 'main' AND table_type = 'BASE TABLE' \
             ORDER BY table_name",
        )
        .unwrap();
    let relations = statement
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<duckdb::Result<Vec<_>>>()
        .unwrap();
    let schemas = relations
        .iter()
        .map(|relation| native_schema(db, relation))
        .collect::<Vec<_>>();
    let states = schemas
        .iter()
        .map(|schema| native_state(db, schema))
        .collect::<Vec<_>>();
    PhysicalScriptCatalog { states, schemas }
}

fn expected_relations(value: &Value) -> BTreeSet<String> {
    value
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>()
}

fn assert_catalog(
    catalog: &PhysicalScriptCatalog,
    expected: &Value,
    native: &Connection,
    label: &str,
) {
    let expected_relations = expected_relations(expected);
    let canonical_relations = catalog
        .states
        .iter()
        .map(|state| state.relation().to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        canonical_relations, expected_relations,
        "{label}: canonical live relations"
    );
    let schema_relations = catalog
        .schemas
        .iter()
        .map(|schema| schema.relation().to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        schema_relations, expected_relations,
        "{label}: canonical typed schemas"
    );

    let observed = native_catalog(native);
    let observed_relations = observed
        .states
        .iter()
        .map(|state| state.relation().to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        observed_relations, expected_relations,
        "{label}: native live relations"
    );

    for relation in expected_relations {
        let expected_state = state(&relation, &expected[&relation]);
        let canonical = catalog
            .states
            .iter()
            .find(|state| state.relation() == relation)
            .unwrap();
        assert_eq!(
            sorted_rows(canonical),
            sorted_rows(&expected_state),
            "{label}: {relation} complete canonical bag"
        );
        let native_observed = observed
            .states
            .iter()
            .find(|state| state.relation() == relation)
            .unwrap();
        assert_eq!(
            sorted_rows(native_observed),
            sorted_rows(&expected_state),
            "{label}: {relation} complete native bag"
        );

        let canonical_schema = catalog
            .schemas
            .iter()
            .find(|schema| schema.relation() == relation)
            .unwrap();
        let native_typed = observed
            .schemas
            .iter()
            .find(|schema| schema.relation() == relation)
            .unwrap();
        assert_eq!(
            canonical_schema
                .columns()
                .iter()
                .map(|column| (column.name(), column.data_type()))
                .collect::<Vec<_>>(),
            native_typed
                .columns()
                .iter()
                .map(|column| (column.name(), column.data_type()))
                .collect::<Vec<_>>(),
            "{label}: {relation} canonical and native typed schema"
        );
    }
}

fn domain_frequencies(domain: &PhysicalWriteColumnDomain) -> BTreeMap<String, u64> {
    domain
        .values()
        .iter()
        .map(|(value, frequency)| {
            (
                match value {
                    LiteralValue::Null => "NULL".to_string(),
                    LiteralValue::Number(number) => number.clone(),
                    other => panic!("unexpected physical INTEGER value: {other:?}"),
                },
                *frequency,
            )
        })
        .collect()
}

fn assert_domains(state: &PhysicalWriteState, schema: &RelationSchema, expected: &Value) {
    let domains = state.exact_domains(schema).unwrap();
    assert_eq!(domains.len(), schema.columns().len());
    for domain in domains {
        let target = &expected[domain.column()];
        assert_eq!(target["type"], "INTEGER");
        let frequencies = domain_frequencies(&domain);
        let expected_frequencies = target["frequencies"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(number, count)| (number.clone(), count.as_u64().unwrap()))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(
            frequencies,
            expected_frequencies,
            "{}: complete typed frequency bag",
            domain.column()
        );
        let numeric = frequencies
            .keys()
            .filter(|number| number.as_str() != "NULL")
            .map(|number| number.parse::<i64>().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(numeric.iter().min().copied(), target["lower"].as_i64());
        assert_eq!(numeric.iter().max().copied(), target["upper"].as_i64());
        assert_eq!(
            frequencies.contains_key("NULL"),
            target["nullable"].as_bool().unwrap()
        );
        assert_eq!(
            !numeric.is_empty(),
            target["lower_inclusive"].as_bool().unwrap()
        );
        assert_eq!(
            !numeric.is_empty(),
            target["upper_inclusive"].as_bool().unwrap()
        );
    }
}

fn assert_final_states(
    exact: &sql_semantic_protocol::PhysicalSequentialStateGraphExact,
    case: &Value,
) {
    let expected = &case["final_bags"];
    let expected_relations = expected_relations(expected);
    let canonical_relations = exact
        .final_states
        .iter()
        .map(|state| state.relation().to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(canonical_relations, expected_relations);
    for relation in expected_relations {
        let expected_state = state(&relation, &expected[&relation]);
        let canonical = exact
            .final_states
            .iter()
            .find(|state| state.relation() == relation)
            .unwrap();
        assert_eq!(sorted_rows(canonical), sorted_rows(&expected_state));
    }
    for absent in case["final_absent"].as_array().unwrap() {
        let absent = absent.as_str().unwrap();
        assert!(
            exact
                .final_states
                .iter()
                .all(|state| state.relation() != absent),
            "{absent}: dropped relation must not retain a fabricated final bag"
        );
    }
    if let Some(domains) = case["final_typed_domains"].as_object() {
        for (relation, expected_domains) in domains {
            let state = exact
                .final_states
                .iter()
                .find(|state| state.relation() == relation)
                .unwrap();
            let schema = relation_schema(relation);
            assert_domains(state, &schema, expected_domains);
        }
    }
}

fn relation_schema(relation: &str) -> RelationSchema {
    let columns = ["id", "v"]
        .into_iter()
        .map(|column| SchemaColumn::from_sql_type(column, "INTEGER", "duckdb").unwrap())
        .collect();
    RelationSchema::new(relation, columns).unwrap()
}

fn assert_write_effects(node: &PhysicalScriptStateNode, effect: &Value, label: &str) {
    let write = node.write.as_ref().unwrap();
    assert_eq!(
        write.affected().inserted(),
        effect["inserted"].as_u64().unwrap(),
        "{label}: inserted"
    );
    assert_eq!(
        write.affected().updated(),
        effect["updated"].as_u64().unwrap(),
        "{label}: updated"
    );
    assert_eq!(
        write.affected().deleted(),
        effect["deleted"].as_u64().unwrap(),
        "{label}: deleted"
    );
}

fn assert_read(node: &PhysicalScriptStateNode, expected: &Value, label: &str) {
    let read = node.read.as_ref().unwrap();
    assert_eq!(
        read.source.rows().len(),
        expected["source_count"].as_u64().unwrap() as usize,
        "{label}: source occurrence count"
    );
    let rows = expected["rows"].as_array().unwrap();
    assert_eq!(
        read.output.rows().len(),
        rows.len(),
        "{label}: output count"
    );
    for (actual, expected_row) in read.output.rows().iter().zip(rows) {
        assert_eq!(
            actual.values(),
            row(expected_row).values(),
            "{label}: complete SELECT row"
        );
    }
    for (actual, field) in [
        (&read.surviving_source_ordinals, "true_ordinals"),
        (&read.rejected_source_ordinals, "not_true_ordinals"),
    ] {
        let expected_ordinals = expected[field]
            .as_array()
            .unwrap()
            .iter()
            .map(|ordinal| ordinal.as_u64().unwrap() as usize)
            .collect::<Vec<_>>();
        assert_eq!(actual, &expected_ordinals, "{label}: {field}");
    }
    assert_domains(
        &read.output,
        &read.output_schema,
        &expected["typed_domains"],
    );
}

fn assert_edges_never_point_forward(
    exact: &sql_semantic_protocol::PhysicalSequentialStateGraphExact,
) {
    let positions = exact
        .nodes
        .iter()
        .enumerate()
        .map(|(index, node)| (node.layer_id.clone(), index))
        .collect::<BTreeMap<_, _>>();
    for edge in &exact.edges {
        let consumer = positions[&edge.consumer_layer_id];
        let producer = match &edge.producer {
            PhysicalScriptProducer::Statement(layer_id) => positions[layer_id],
            PhysicalScriptProducer::Initial => {
                panic!("parent scripts start from an empty catalog, not an initial producer")
            }
        };
        assert!(
            producer < consumer,
            "edge {producer} -> {consumer} points forward"
        );
        assert!(
            exact.nodes[producer]
                .after
                .states
                .iter()
                .any(|state| state.relation() == edge.relation),
            "{}: producer does not expose the consumed relation bag",
            edge.relation
        );
    }
}

fn native_read_rows(db: &Connection, sql: &str) -> Vec<PhysicalWriteRow> {
    let mut statement = db.prepare(sql).unwrap();
    statement
        .query_map([], |row| {
            Ok(PhysicalWriteRow::new(BTreeMap::from([
                (
                    "id".to_string(),
                    row.get::<_, Option<i64>>(0)?
                        .map_or(LiteralValue::Null, |value| {
                            LiteralValue::Number(value.to_string())
                        }),
                ),
                (
                    "v".to_string(),
                    row.get::<_, Option<i64>>(1)?
                        .map_or(LiteralValue::Null, |value| {
                            LiteralValue::Number(value.to_string())
                        }),
                ),
            ]))
            .unwrap())
        })
        .unwrap()
        .collect::<duckdb::Result<Vec<_>>>()
        .unwrap()
}

fn relation_token<'a>(sql: &'a str, prefix: &str) -> &'a str {
    sql.trim_start()
        .strip_prefix(prefix)
        .unwrap_or_else(|| panic!("{sql}: expected {prefix}"))
        .trim_start()
        .split(|character: char| character.is_whitespace() || character == '(')
        .next()
        .unwrap()
}

fn native_relation_row_count(db: &Connection, relation: &str) -> u64 {
    let count: i64 = db
        .query_row(&format!("SELECT count(*) FROM \"{relation}\""), [], |row| {
            row.get(0)
        })
        .unwrap();
    u64::try_from(count).unwrap()
}

fn native_returning_rows(db: &Connection, sql: &str) -> u64 {
    let mut statement = db.prepare(&format!("{sql} RETURNING id")).unwrap();
    let rows = statement.query_map([], |_row| Ok(())).unwrap();
    let mut count = 0u64;
    for row in rows {
        row.unwrap();
        count += 1;
    }
    count
}

fn native_merge_action_counts(db: &Connection, sql: &str) -> (u64, u64, u64) {
    let mut statement = db
        .prepare(&format!("{sql} RETURNING merge_action"))
        .unwrap();
    let actions = statement
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap();
    let mut inserted = 0u64;
    let mut updated = 0u64;
    let mut deleted = 0u64;
    for action in actions {
        match action.unwrap().as_str() {
            "INSERT" => inserted += 1,
            "UPDATE" => updated += 1,
            "DELETE" => deleted += 1,
            other => panic!("unexpected native MERGE action {other}"),
        }
    }
    (inserted, updated, deleted)
}

// Execute one native statement exactly once and return the action counts the
// engine actually performed. MERGE uses RETURNING merge_action, DML counts its
// RETURNING rows and DROP compares the relation row count immediately before
// the drop. Other statements execute unchanged with zero write actions.
fn apply_native_step(db: &Connection, sql: &str) -> (u64, u64, u64) {
    let upper = sql.trim_start().to_ascii_uppercase();
    if upper.starts_with("MERGE ") {
        native_merge_action_counts(db, sql)
    } else if upper.starts_with("INSERT ") {
        (native_returning_rows(db, sql), 0, 0)
    } else if upper.starts_with("UPDATE ") {
        (0, native_returning_rows(db, sql), 0)
    } else if upper.starts_with("DELETE ") {
        (0, 0, native_returning_rows(db, sql))
    } else if upper.starts_with("DROP TABLE ") {
        let relation = relation_token(sql, "DROP TABLE");
        let before = native_relation_row_count(db, relation);
        db.execute_batch(sql).unwrap();
        (0, 0, before)
    } else if upper.starts_with("CREATE OR REPLACE TABLE ") {
        let relation = relation_token(sql, "CREATE OR REPLACE TABLE");
        let before = native_relation_row_count(db, relation);
        db.execute_batch(sql).unwrap();
        let after = native_relation_row_count(db, relation);
        (after, 0, before)
    } else {
        db.execute_batch(sql).unwrap();
        (0, 0, 0)
    }
}

fn assert_native_effects(observed: (u64, u64, u64), effect: &Value, label: &str) {
    assert_eq!(
        observed.0,
        effect["inserted"].as_u64().unwrap(),
        "{label}: native inserted"
    );
    assert_eq!(
        observed.1,
        effect["updated"].as_u64().unwrap(),
        "{label}: native updated"
    );
    assert_eq!(
        observed.2,
        effect["deleted"].as_u64().unwrap(),
        "{label}: native deleted"
    );
}

fn assert_script_case(id: &str) {
    let case = case(id);
    assert_eq!(case["classification"], "Exact");
    let program = program(&case);
    let bundle = analyze(&program);
    let proof = physical_sequential_state_graph_plan(&bundle, &[]);
    let PhysicalSequentialStateGraphProof::Exact(exact) = proof else {
        panic!("{id}: expected exact parent script, got {proof:?}");
    };
    assert_eq!(exact.nodes.len(), program.len());
    assert_eq!(
        exact.nodes.len(),
        case["checkpoints"].as_array().unwrap().len()
    );

    let db = Connection::open_in_memory().unwrap();
    for (index, sql) in program.iter().enumerate() {
        let before = if index == 0 {
            serde_json::json!({})
        } else {
            case["checkpoints"][index - 1].clone()
        };
        if index == 0 {
            assert!(
                exact.nodes[index].before.states.is_empty(),
                "{id}: no initial physical state"
            );
            assert!(
                exact.nodes[index].before.schemas.is_empty(),
                "{id}: no initial physical schema"
            );
        } else {
            assert_eq!(
                exact.nodes[index].before,
                exact.nodes[index - 1].after,
                "{id} step {index}: before must equal the preceding after"
            );
        }
        assert_catalog(
            &exact.nodes[index].before,
            &before,
            &db,
            &format!("{id} step {index} before"),
        );
        let observed = apply_native_step(&db, sql);
        if let Some(effect) = case["write_effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|effect| effect["step"].as_u64().unwrap() as usize == index)
        {
            assert_native_effects(observed, effect, &format!("{id} step {index}"));
        }
        assert_catalog(
            &exact.nodes[index].after,
            &case["checkpoints"][index],
            &db,
            &format!("{id} step {index} after"),
        );
    }

    for effect in case["write_effects"].as_array().unwrap() {
        let step = effect["step"].as_u64().unwrap() as usize;
        assert_write_effects(&exact.nodes[step], effect, &format!("{id} step {step}"));
    }
    for read in case["reads"].as_array().unwrap() {
        let step = read["step"].as_u64().unwrap() as usize;
        assert_read(&exact.nodes[step], read, &format!("{id} step {step}"));
        // Read from the step-local catalog, not the connection that has
        // already advanced through the rest of the script.
        let read_db = Connection::open_in_memory().unwrap();
        for statement in &program[..=step] {
            read_db.execute_batch(statement).unwrap();
        }
        let native = native_read_rows(&read_db, &program[step]);
        let expected = read["rows"].as_array().unwrap();
        assert_eq!(
            native.len(),
            expected.len(),
            "{id} step {step}: native read"
        );
        let mut native = native
            .iter()
            .map(|row| format!("{:?}", row.values()))
            .collect::<Vec<_>>();
        let mut expected = expected
            .iter()
            .map(|expected_row| format!("{:?}", row(expected_row).values()))
            .collect::<Vec<_>>();
        native.sort();
        expected.sort();
        assert_eq!(native, expected, "{id} step {step}: native read bag");
    }

    assert_final_states(&exact, &case);
    assert_edges_never_point_forward(&exact);
    let repeated = physical_sequential_state_graph_plan(&analyze(&program), &[]);
    assert_eq!(repeated, PhysicalSequentialStateGraphProof::Exact(exact));
}

#[test]
fn mixed_parent_script_preserves_every_native_catalog_and_read() {
    let case = case("84-PARENT-MIXED-P");
    assert_eq!(case["classification"], "Exact");
    assert_eq!(case["requirement"], "mandatory");
    assert_script_case("84-PARENT-MIXED-P");
    let proof = physical_sequential_state_graph_plan(&analyze(&program(&case)), &[]);
    let PhysicalSequentialStateGraphProof::Exact(exact) = proof else {
        panic!("mixed parent script must be exact");
    };
    assert_eq!(
        exact.nodes[5]
            .read
            .as_ref()
            .unwrap()
            .surviving_source_ordinals,
        vec![0, 3]
    );
    assert_eq!(
        exact.nodes[5]
            .read
            .as_ref()
            .unwrap()
            .rejected_source_ordinals,
        vec![1, 2]
    );
}

#[test]
fn create_or_replace_is_exact_and_overwrites_the_old_bag() {
    let case = case("84-PARENT-REPLACE-P");
    assert_eq!(case["classification"], "Exact");
    let replace = case["write_effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["step"] == 4)
        .unwrap();
    assert_eq!(replace["inserted"], 2);
    assert_eq!(replace["updated"], 0);
    assert_eq!(replace["deleted"], 3);
    assert_script_case("84-PARENT-REPLACE-P");
}

#[test]
fn repeated_merge_is_a_state_fixed_point_but_keeps_physical_update_actions() {
    let case = case("84-PARENT-IDEMPOTENT-P");
    assert_eq!(case["classification"], "Exact");
    let program = program(&case);
    let proof = physical_sequential_state_graph_plan(&analyze(&program), &[]);
    let PhysicalSequentialStateGraphProof::Exact(exact) = proof else {
        panic!("idempotent parent script must be exact");
    };
    let effects = case["write_effects"].as_array().unwrap();
    let first = effects.iter().find(|effect| effect["step"] == 4).unwrap();
    assert_eq!(first["inserted"], 1);
    assert_eq!(first["updated"], 1);
    let second = effects.iter().find(|effect| effect["step"] == 5).unwrap();
    assert_eq!(second["inserted"], 0);
    assert_eq!(second["updated"], 2);
    for step in [6, 7] {
        let effect = effects
            .iter()
            .find(|effect| effect["step"] == step)
            .unwrap();
        assert_eq!(effect["deleted"], 0);
    }
    assert_eq!(exact.nodes[4].after, exact.nodes[5].after);
    assert_script_case("84-PARENT-IDEMPOTENT-P");
}
