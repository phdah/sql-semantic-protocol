//! TASK-84 parent closure: DuckDB transaction scripts, native checkpoints,
//! rollback, savepoint and vendor/session-law boundaries at the public seam.

use std::collections::{BTreeMap, BTreeSet};

use duckdb::{params, Connection};
use serde_json::Value;
use sql_semantic_protocol::{
    analyze_inputs, dialect_from_name, physical_duckdb_sql_transaction_plan,
    physical_duckdb_sql_transaction_plan_with_laws, physical_sequential_state_graph_plan,
    AnalysisBundle, LiteralValue, PhysicalScriptCatalog, PhysicalSequentialStateGraphProof,
    PhysicalTransactionAction, PhysicalTransactionCheckpoint, PhysicalTransactionScriptProof,
    PhysicalTransactionSessionLaw, PhysicalWriteRow, PhysicalWriteState, RelationSchema,
    SchemaColumn, SqlInput,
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

fn native_program(case: &Value) -> Vec<String> {
    case["native_program"]
        .as_array()
        .map(|program| {
            program
                .iter()
                .map(|sql| sql.as_str().unwrap().to_string())
                .collect()
        })
        .unwrap_or_else(|| program(case))
}

fn analyze(program: &[String]) -> AnalysisBundle {
    let dialect = dialect_from_name("duckdb").unwrap();
    let inputs = program
        .iter()
        .map(|sql| SqlInput::inline(sql.as_str()))
        .collect::<Vec<_>>();
    analyze_inputs(&inputs, "duckdb", dialect.as_ref()).unwrap()
}

fn empty_catalog() -> PhysicalScriptCatalog {
    PhysicalScriptCatalog {
        states: Vec::new(),
        schemas: Vec::new(),
    }
}

fn law(key: &str) -> PhysicalTransactionSessionLaw {
    match key {
        "duckdb_transactional_ddl_rollback" => {
            PhysicalTransactionSessionLaw::DuckDbTransactionalDdlRollback
        }
        "temporary_table_lifetime" => PhysicalTransactionSessionLaw::TemporaryTableLifetime,
        "deferred_foreign_key_checks" => PhysicalTransactionSessionLaw::DeferredForeignKeyChecks,
        "concurrent_isolation" => PhysicalTransactionSessionLaw::ConcurrentIsolation,
        "vendor_implicit_ddl_commit" => PhysicalTransactionSessionLaw::VendorImplicitDdlCommit,
        "vendor_transaction_options" => PhysicalTransactionSessionLaw::VendorTransactionOptions,
        other => panic!("unknown frozen session law {other}"),
    }
}

fn required_laws(case: &Value) -> Vec<PhysicalTransactionSessionLaw> {
    case["required_laws"]
        .as_array()
        .map(|laws| {
            laws.iter()
                .map(|law| self::law(law.as_str().unwrap()))
                .collect()
        })
        .unwrap_or_default()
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

fn assert_catalog(
    catalog: &PhysicalScriptCatalog,
    expected: &Value,
    native: &Connection,
    label: &str,
) {
    let expected_relations = expected
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>();
    let canonical_relations = catalog
        .states
        .iter()
        .map(|state| state.relation().to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        canonical_relations, expected_relations,
        "{label}: canonical relations"
    );
    let schema_relations = catalog
        .schemas
        .iter()
        .map(|schema| schema.relation().to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        schema_relations, expected_relations,
        "{label}: canonical schemas"
    );

    let observed = native_catalog(native);
    let observed_relations = observed
        .states
        .iter()
        .map(|state| state.relation().to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        observed_relations, expected_relations,
        "{label}: native relations"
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
            "{label}: {relation} canonical bag"
        );
        let native_state = observed
            .states
            .iter()
            .find(|state| state.relation() == relation)
            .unwrap();
        assert_eq!(
            sorted_rows(native_state),
            sorted_rows(&expected_state),
            "{label}: {relation} native bag"
        );

        let canonical_schema = catalog
            .schemas
            .iter()
            .find(|schema| schema.relation() == relation)
            .unwrap();
        let native_schema = observed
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
            native_schema
                .columns()
                .iter()
                .map(|column| (column.name(), column.data_type()))
                .collect::<Vec<_>>(),
            "{label}: {relation} typed schema"
        );
    }
}

fn assert_domains(state: &PhysicalWriteState, schema: &RelationSchema, expected: &Value) {
    let domains = state.exact_domains(schema).unwrap();
    assert_eq!(domains.len(), schema.columns().len());
    for domain in domains {
        let target = &expected[domain.column()];
        assert_eq!(target["type"], "INTEGER");
        let frequencies = domain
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
            .collect::<BTreeMap<_, _>>();
        let expected_frequencies = target["frequencies"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(number, count)| (number.clone(), count.as_u64().unwrap()))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(
            frequencies,
            expected_frequencies,
            "{}: frequencies",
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

fn assert_write_effects(checkpoint: &PhysicalTransactionCheckpoint, effect: &Value, label: &str) {
    let write = checkpoint
        .statement
        .as_ref()
        .unwrap()
        .write
        .as_ref()
        .unwrap();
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

fn assert_read(checkpoint: &PhysicalTransactionCheckpoint, expected: &Value, label: &str) {
    let read = checkpoint
        .statement
        .as_ref()
        .unwrap()
        .read
        .as_ref()
        .unwrap();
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

#[test]
fn rollback_parent_script_matches_native_checkpoints_and_final_read() {
    let case = case("84-PARENT-ROLLBACK-P");
    assert_eq!(case["classification"], "Exact");
    let program = program(&case);
    let proof = physical_duckdb_sql_transaction_plan_with_laws(
        &program.iter().map(String::as_str).collect::<Vec<_>>(),
        &empty_catalog(),
        &required_laws(&case),
    );
    let PhysicalTransactionScriptProof::Exact(exact) = proof else {
        panic!("rollback parent script must be exact: {proof:?}");
    };
    assert_eq!(exact.checkpoints.len(), program.len());
    assert_eq!(
        exact.checkpoints.len(),
        case["checkpoints"].as_array().unwrap().len()
    );

    for (index, statement) in program.iter().enumerate() {
        let checkpoint = &exact.checkpoints[index];
        assert_eq!(checkpoint.step_index, index);
        if index == 2 || index == 8 {
            assert_eq!(checkpoint.action, PhysicalTransactionAction::Begin);
        }
        if index == 7 {
            assert_eq!(checkpoint.action, PhysicalTransactionAction::Rollback);
        }
        if index == 11 {
            assert_eq!(checkpoint.action, PhysicalTransactionAction::Commit);
        }

        let before = if index == 0 {
            serde_json::json!({})
        } else {
            case["checkpoints"][index - 1].clone()
        };
        if index == 0 {
            assert!(
                checkpoint.before.states.is_empty(),
                "ROLLBACK step 0: no initial physical state"
            );
            assert!(
                checkpoint.before.schemas.is_empty(),
                "ROLLBACK step 0: no initial physical schema"
            );
        } else {
            assert_eq!(
                checkpoint.before,
                exact.checkpoints[index - 1].after,
                "ROLLBACK step {index}: before must equal the preceding after"
            );
        }

        let db = Connection::open_in_memory().unwrap();
        for replay in &program[..index] {
            db.execute_batch(replay).unwrap();
        }
        assert_catalog(
            &checkpoint.before,
            &before,
            &db,
            &format!("ROLLBACK step {index} before"),
        );
        let observed = apply_native_step(&db, statement);
        if let Some(effect) = case["write_effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|effect| effect["step"].as_u64().unwrap() as usize == index)
        {
            assert_native_effects(observed, effect, &format!("ROLLBACK step {index}"));
        }
        assert_catalog(
            &checkpoint.after,
            &case["checkpoints"][index],
            &db,
            &format!("ROLLBACK step {index} after"),
        );
    }

    for effect in case["write_effects"].as_array().unwrap() {
        let step = effect["step"].as_u64().unwrap() as usize;
        assert_write_effects(
            &exact.checkpoints[step],
            effect,
            &format!("ROLLBACK step {step}"),
        );
    }
    let read = case["reads"].as_array().unwrap().first().unwrap();
    let step = read["step"].as_u64().unwrap() as usize;
    assert_read(&exact.checkpoints[step], read, "ROLLBACK final read");

    let db = Connection::open_in_memory().unwrap();
    for statement in &program[..=step] {
        db.execute_batch(statement).unwrap();
    }
    let native = native_read_rows(&db, &program[step]);
    let expected = read["rows"].as_array().unwrap();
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
    assert_eq!(native, expected, "ROLLBACK native read bag");

    // The rollback checkpoint restores the complete pre-BEGIN catalog,
    // including the removal of the created table u.
    assert_eq!(exact.checkpoints[7].after, exact.checkpoints[2].after);

    // The committed bag is a separate intermediate outcome; the final DROP
    // removes the table without inventing a terminal population.
    let committed = &exact.checkpoints[11].after;
    let committed_db = Connection::open_in_memory().unwrap();
    for statement in &program[..=11] {
        committed_db.execute_batch(statement).unwrap();
    }
    assert_catalog(
        committed,
        &case["committed_bag"],
        &committed_db,
        "ROLLBACK committed bag",
    );
    let committed_state = committed
        .states
        .iter()
        .find(|state| state.relation() == "t")
        .unwrap();
    let committed_schema = committed
        .schemas
        .iter()
        .find(|schema| schema.relation() == "t")
        .unwrap();
    assert_domains(
        committed_state,
        committed_schema,
        &case["committed_typed_domains"]["t"],
    );
    assert!(exact.final_catalog.states.is_empty());
}

#[test]
fn post_commit_read_of_a_script_dropped_table_is_impossible_in_the_core_and_native() {
    let case = case("84-PARENT-FAILING-N");
    assert_eq!(case["classification"], "Impossible");
    let core = program(&case);
    let proof = physical_sequential_state_graph_plan(&analyze(&core), &[]);
    let PhysicalSequentialStateGraphProof::Impossible { reason } = proof else {
        panic!("the DDL/read core must be Impossible, got {proof:?}");
    };
    assert!(reason.contains(case["expected_reason_contains"].as_str().unwrap()));

    // The transaction wrapper cannot certify a post-commit read of a relation
    // the same script dropped. It must fail closed instead of fabricating rows.
    let native_sql = native_program(&case);
    let wrapped = physical_duckdb_sql_transaction_plan(
        &native_sql.iter().map(String::as_str).collect::<Vec<_>>(),
        &empty_catalog(),
    );
    let PhysicalTransactionScriptProof::Residual { step_index, reason } = wrapped else {
        panic!("post-commit read must not become an Exact transaction: {wrapped:?}");
    };
    assert_eq!(
        step_index,
        case["transaction_residual_step"].as_u64().unwrap() as usize
    );
    assert!(reason.contains(
        case["transaction_residual_reason_contains"]
            .as_str()
            .unwrap()
    ));

    let db = Connection::open_in_memory().unwrap();
    for statement in &native_sql[..native_sql.len() - 1] {
        db.execute_batch(statement).unwrap();
    }
    assert!(
        db.prepare(native_sql.last().unwrap()).is_err(),
        "native DuckDB must reject the post-DROP SELECT"
    );
}

#[test]
fn savepoint_control_is_a_typed_residual_at_the_pinned_native_boundary() {
    let case = case("84-PARENT-SAVEPOINT-N");
    assert_eq!(case["classification"], "Residual");
    let program = program(&case);
    let proof = physical_duckdb_sql_transaction_plan_with_laws(
        &program.iter().map(String::as_str).collect::<Vec<_>>(),
        &empty_catalog(),
        &[],
    );
    let PhysicalTransactionScriptProof::Residual { step_index, reason } = proof else {
        panic!("SAVEPOINT must remain Residual: {proof:?}");
    };
    assert_eq!(
        step_index,
        case["expected_step_index"].as_u64().unwrap() as usize
    );
    assert!(reason.contains(case["expected_reason_contains"].as_str().unwrap()));

    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("BEGIN").unwrap();
    for statement in &program[1..] {
        assert!(
            db.execute_batch(statement).is_err(),
            "pinned DuckDB must reject {statement}"
        );
    }
}

#[test]
fn vendor_session_laws_remain_residual_and_never_claim_transaction_equivalence() {
    let case = case("84-PARENT-SESSION-LAW-N");
    assert_eq!(case["classification"], "Residual");
    let program = program(&case);
    for entry in case["laws"].as_array().unwrap() {
        let law = law(entry["law"].as_str().unwrap());
        let proof = physical_duckdb_sql_transaction_plan_with_laws(
            &program.iter().map(String::as_str).collect::<Vec<_>>(),
            &empty_catalog(),
            &[law],
        );
        let PhysicalTransactionScriptProof::Residual { step_index, reason } = proof else {
            panic!("{law:?} must be Residual: {proof:?}");
        };
        assert_eq!(
            step_index,
            case["expected_step_index"].as_u64().unwrap() as usize
        );
        assert!(reason.contains(case["expected_reason_contains"].as_str().unwrap()));
        assert!(reason.contains(law.as_str()), "{reason}");
    }

    let no_witness = &case["ddl_rollback_without_witness"];
    let proof = physical_duckdb_sql_transaction_plan_with_laws(
        &program.iter().map(String::as_str).collect::<Vec<_>>(),
        &empty_catalog(),
        &[PhysicalTransactionSessionLaw::DuckDbTransactionalDdlRollback],
    );
    let PhysicalTransactionScriptProof::Residual { step_index, reason } = proof else {
        panic!("DDL rollback without a witness must be Residual: {proof:?}");
    };
    assert_eq!(step_index, 0);
    assert!(reason.contains(case["expected_reason_contains"].as_str().unwrap()));
    assert!(reason.contains(no_witness["reason_contains"].as_str().unwrap()));
}
