//! TASK-171: public-API DuckDB differential for seeded reachability.
//!
//! The complete source bags, per-terminal truth cells, terminal bags, typed
//! domains and seeded samples come from the frozen acceptance matrix. DuckDB is
//! the only executed native engine; the opaque residual case is not executed.

#[path = "common/task_171.rs"]
mod task_171;

use std::collections::BTreeMap;

use duckdb::Connection;
use serde_json::Value;
use sql_semantic_protocol::{
    physical_seeded_reachability_plan, ColumnRef, GlobalCompatibility, LiteralValue, OutcomeGoal,
    PhysicalSeededReachability, PhysicalSeededReachabilityProof, SetMode, ValueDomain,
};
use task_171::{case, freeze, layer_id, snapshot};

fn row_values(value: &Value) -> BTreeMap<String, Option<i64>> {
    value
        .as_object()
        .expect("frozen row")
        .iter()
        .filter(|(column, _)| column.as_str() != "row_id")
        .map(|(column, value)| {
            (
                column.clone(),
                match value {
                    Value::Null => None,
                    Value::Number(number) => Some(number.as_i64().expect("integer fixture")),
                    other => panic!("unsupported row value {other}"),
                },
            )
        })
        .collect()
}

fn columns(case: &Value) -> Vec<String> {
    case["source_schema"]
        .as_array()
        .expect("frozen source schema")
        .iter()
        .map(|column| column["column"].as_str().expect("column name").to_string())
        .collect()
}

fn terminal_sqls(case: &Value) -> Vec<(String, String)> {
    case["terminals"]
        .as_array()
        .expect("frozen terminals")
        .iter()
        .map(|terminal| {
            (
                terminal["label"].as_str().expect("label").to_string(),
                terminal["sql"].as_str().expect("terminal SQL").to_string(),
            )
        })
        .collect()
}

/// Split the simple frozen `SELECT <source> AS <alias>, ... FROM ...` shape.
fn projection(sql: &str) -> Vec<(String, String)> {
    let select = sql.strip_prefix("SELECT ").expect("frozen SELECT");
    let (list, _) = select.split_once(" FROM ").expect("frozen FROM");
    list.split(", ")
        .map(|item| {
            let (source, alias) = item.split_once(" AS ").expect("frozen alias");
            (source.trim().to_string(), alias.trim().to_string())
        })
        .collect()
}

fn predicate(sql: &str) -> &str {
    sql.split_once(" WHERE ").expect("frozen WHERE").1
}

fn create_table(db: &Connection, columns: &[String]) {
    db.execute_batch("DROP TABLE IF EXISTS t;").unwrap();
    let columns = columns
        .iter()
        .map(|column| format!("{column} INTEGER NULL"))
        .collect::<Vec<_>>()
        .join(", ");
    db.execute_batch(&format!("CREATE TABLE t({columns});"))
        .unwrap();
}

fn insert_row(
    db: &Connection,
    table: &str,
    columns: &[String],
    row: &BTreeMap<String, Option<i64>>,
) {
    let values = columns
        .iter()
        .map(|column| match row.get(column).copied().flatten() {
            Some(value) => value.to_string(),
            None => "NULL".to_string(),
        })
        .collect::<Vec<_>>()
        .join(", ");
    db.execute_batch(&format!("INSERT INTO {table} VALUES ({values});"))
        .unwrap();
}

fn read_bag(db: &Connection, sql: &str, width: usize) -> Vec<Vec<Option<i64>>> {
    let mut statement = db.prepare(sql).unwrap();
    let mut rows = statement.query([]).unwrap();
    let mut bag = Vec::new();
    while let Some(row) = rows.next().unwrap() {
        let mut values = Vec::with_capacity(width);
        for index in 0..width {
            values.push(row.get::<_, Option<i64>>(index).unwrap());
        }
        bag.push(values);
    }
    bag.sort();
    bag
}

fn read_truth(db: &Connection, predicate: &str) -> String {
    let sql = format!(
        "SELECT CASE WHEN {predicate} THEN 'true' WHEN NOT ({predicate}) THEN 'false' ELSE 'unknown' END FROM probe"
    );
    db.query_row(&sql, [], |row| row.get(0)).unwrap()
}

fn planned(
    case: &Value,
) -> (
    sql_semantic_protocol::AnalysisBundle,
    PhysicalSeededReachability,
) {
    let sql = terminal_sqls(case)
        .into_iter()
        .map(|(_, sql)| sql)
        .collect::<Vec<_>>();
    let sql = sql.iter().map(String::as_str).collect::<Vec<_>>();
    let columns = columns(case);
    let column_refs = columns.iter().map(String::as_str).collect::<Vec<_>>();
    let bundle = task_171::analyze(&sql, "postgresql", task_171::RELATION, &column_refs);
    let goals = case["terminals"]
        .as_array()
        .expect("frozen terminals")
        .iter()
        .map(|terminal| {
            OutcomeGoal::new(
                layer_id(&bundle, terminal["input_id"].as_str().expect("input id")),
                Some(terminal["requested_rows"].as_u64().expect("requested rows")),
                None,
                Vec::new(),
            )
            .unwrap()
        })
        .collect::<Vec<_>>();
    let seeds = (0..=15).collect::<Vec<_>>();
    let proof = physical_seeded_reachability_plan(
        &bundle,
        &goals,
        &[snapshot(task_171::RELATION, case)],
        &seeds,
    );
    let PhysicalSeededReachabilityProof::Exact(exact) = proof else {
        panic!("expected exact seeded reachability, got {proof:?}");
    };
    (bundle, exact)
}

fn expected_bag(case: &Value, terminal: &Value) -> Vec<Vec<Option<i64>>> {
    let projection = projection(terminal["sql"].as_str().expect("terminal SQL"));
    let truths = terminal["expected_truths"]
        .as_array()
        .expect("frozen truths");
    let mut bag = case["source_snapshot"]
        .as_array()
        .expect("frozen snapshot")
        .iter()
        .zip(truths)
        .filter(|(_, truth)| truth.as_str() == Some("true"))
        .map(|(row, _)| {
            let values = row_values(row);
            projection
                .iter()
                .map(|(source, _)| values.get(source).copied().flatten())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    bag.sort();
    bag
}

fn sample_map(values: &BTreeMap<ColumnRef, LiteralValue>) -> BTreeMap<String, Option<i64>> {
    values
        .iter()
        .map(|(column, value)| {
            (
                column.name().to_string(),
                match value {
                    LiteralValue::Null => None,
                    LiteralValue::Number(text) => Some(text.parse::<i64>().expect("integer")),
                    other => panic!("unexpected sample value {other:?}"),
                },
            )
        })
        .collect()
}

fn frozen_terminal<'a>(case: &'a Value, label: &str) -> &'a Value {
    case["terminals"]
        .as_array()
        .expect("frozen terminals")
        .iter()
        .find(|terminal| terminal["label"].as_str() == Some(label))
        .expect("frozen terminal")
}

fn assert_exact_case(case: &Value) {
    let label = case["id"].as_str().expect("case id");
    let (bundle, exact) = planned(case);
    let db = Connection::open_in_memory().unwrap();
    let columns = columns(case);
    create_table(&db, &columns);

    // Complete physical input, including NULLs and duplicate occurrences.
    let rows = case["source_snapshot"]
        .as_array()
        .expect("snapshot")
        .iter()
        .map(row_values)
        .collect::<Vec<_>>();
    for row in &rows {
        insert_row(&db, "t", &columns, row);
    }
    let source_sql = format!("SELECT {} FROM t ORDER BY rowid", columns.join(", "));
    let source = read_bag(&db, &source_sql, columns.len());
    let mut expected_source = rows
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|column| row.get(column).copied().flatten())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    expected_source.sort();
    assert_eq!(source, expected_source, "{label}: complete source bag");

    let frozen_terminals = case["terminals"].as_array().expect("terminals").clone();
    assert_eq!(exact.terminals().len(), frozen_terminals.len());
    for (terminal, frozen_terminal) in exact.terminals().iter().zip(&frozen_terminals) {
        let terminal_label = frozen_terminal["label"].as_str().expect("label");
        let sql = frozen_terminal["sql"].as_str().expect("terminal SQL");
        let pred = predicate(sql);
        let expected_truths = frozen_terminal["expected_truths"]
            .as_array()
            .expect("truths")
            .iter()
            .map(|truth| truth.as_str().unwrap().to_string())
            .collect::<Vec<_>>();
        let mut statement = db
            .prepare(&format!(
                "SELECT CASE WHEN {pred} THEN 'true' WHEN NOT ({pred}) THEN 'false' ELSE 'unknown' END FROM t ORDER BY rowid"
            ))
            .unwrap();
        let truths = statement
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(
            truths, expected_truths,
            "{label}/{terminal_label}: truth cells"
        );

        let projection = projection(sql);
        let width = projection.len();
        assert_eq!(
            terminal.output_columns(),
            projection
                .iter()
                .map(|(_, alias)| alias.clone())
                .collect::<Vec<_>>()
        );
        let actual = read_bag(&db, sql, width);
        assert_eq!(
            actual,
            expected_bag(case, frozen_terminal),
            "{label}/{terminal_label}: complete terminal bag and multiplicity"
        );

        for domain in terminal.output_domains() {
            let name = domain.column().name();
            let distinct_sql =
                format!("SELECT {name}, COUNT(*) FROM ({sql}) AS terminal GROUP BY {name}");
            let mut statement = db.prepare(&distinct_sql).unwrap();
            let mut rows = statement.query([]).unwrap();
            let mut non_null = Vec::new();
            let mut contains_null = false;
            while let Some(row) = rows.next().unwrap() {
                match row.get::<_, Option<i64>>(0).unwrap() {
                    Some(value) => non_null.push(LiteralValue::Number(value.to_string())),
                    None => contains_null = true,
                }
            }
            non_null.sort_by_key(|value| format!("{value:?}"));
            match domain.domain() {
                ValueDomain::Set(set) => {
                    assert_eq!(
                        set.mode(),
                        SetMode::Include,
                        "{label}/{terminal_label}/{name}"
                    );
                    let emitted = set
                        .values()
                        .iter()
                        .filter(|literal| !matches!(literal.value(), LiteralValue::Null))
                        .map(|literal| literal.value().clone())
                        .collect::<Vec<_>>();
                    assert_eq!(emitted, non_null, "{label}/{terminal_label}/{name}: values");
                    assert_eq!(
                        domain.domain().admits_null(),
                        Some(contains_null),
                        "{label}/{terminal_label}/{name}: NULL membership"
                    );
                }
                ValueDomain::Empty => {
                    assert!(non_null.is_empty());
                    assert!(!contains_null);
                }
                other => panic!("{label}/{terminal_label}/{name}: unexpected domain {other:?}"),
            }
        }
    }

    // Every selected alternative is re-evaluated on a one-row relation built
    // from its complete sample, and compatible unions are replayed together.
    db.execute_batch("DROP TABLE IF EXISTS probe;").unwrap();
    let probe_columns = columns
        .iter()
        .map(|column| format!("{column} INTEGER NULL"))
        .collect::<Vec<_>>()
        .join(", ");
    db.execute_batch(&format!("CREATE TABLE probe({probe_columns});"))
        .unwrap();
    for assignment in exact.seed_assignments() {
        for selection in assignment.selections() {
            let terminal_label = terminal_label(&bundle, case, selection.terminal_id());
            let frozen = frozen_terminal(case, terminal_label);
            let pred = predicate(frozen["sql"].as_str().unwrap());
            db.execute("DELETE FROM probe", []).unwrap();
            insert_row(
                &db,
                "probe",
                &columns,
                &sample_map(selection.sample_values()),
            );
            assert_eq!(
                read_truth(&db, pred),
                selection.goal().as_str(),
                "{label}/{terminal_label}/seed {}: selected sample must reproduce its goal",
                assignment.seed()
            );
        }
        match assignment.compatibility() {
            GlobalCompatibility::Compatible {
                combined_sample_values,
            } => {
                db.execute("DELETE FROM probe", []).unwrap();
                insert_row(&db, "probe", &columns, &sample_map(combined_sample_values));
                for selection in assignment.selections() {
                    let terminal_label = terminal_label(&bundle, case, selection.terminal_id());
                    let frozen = frozen_terminal(case, terminal_label);
                    let pred = predicate(frozen["sql"].as_str().unwrap());
                    assert_eq!(
                        read_truth(&db, pred),
                        selection.goal().as_str(),
                        "{label}/{terminal_label}/seed {}: compatible union must reach every goal",
                        assignment.seed()
                    );
                }
            }
            GlobalCompatibility::Incompatible { values, .. } => {
                let distinct = values
                    .iter()
                    .map(|value| format!("{value:?}"))
                    .collect::<std::collections::BTreeSet<_>>();
                assert!(
                    distinct.len() > 1,
                    "seed {}: incompatible literals must differ",
                    assignment.seed()
                );
            }
        }
    }
}

fn terminal_label<'a>(
    bundle: &sql_semantic_protocol::AnalysisBundle,
    case: &'a Value,
    terminal_id: &str,
) -> &'a str {
    case["terminals"]
        .as_array()
        .expect("terminals")
        .iter()
        .find(|terminal| {
            layer_id(bundle, terminal["input_id"].as_str().expect("input id")) == terminal_id
        })
        .and_then(|terminal| terminal["label"].as_str())
        .expect("frozen terminal for identity")
}

#[test]
fn exact_cases_replay_complete_inputs_claims_and_seeded_bags() {
    let freeze = freeze();
    for id in ["86-C171-P-seeded", "86-C171-N-incompatible"] {
        assert_exact_case(case(&freeze, id));
    }
}

#[test]
fn opaque_residual_is_not_executed_and_is_recorded() {
    let freeze = freeze();
    let frozen_case = case(&freeze, "86-C171-N-residual");
    assert_eq!(frozen_case["expected_classification"], "Residual");
    assert_eq!(
        frozen_case["expected_reason"],
        "terminal_boolean_witness_not_exact"
    );
    // The opaque function has no DuckDB-constructive alternative; the frozen
    // matrix records the residual boundary instead of executing it.
}
