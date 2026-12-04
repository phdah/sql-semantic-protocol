//! TASK-170: public-API DuckDB differential for constructive rejections.
//!
//! The expected truth cells, complete terminal bags and feasible samples come
//! from the frozen acceptance matrix, never from the implementation. DuckDB is
//! the only executed native engine; the opaque residual case is not executed.

#[path = "common/task_170.rs"]
mod task_170;

use std::collections::BTreeMap;

use duckdb::params;
use duckdb::Connection;
use serde_json::Value;
use sql_semantic_protocol::{
    physical_rejection_alternatives_plan, LiteralValue, OutcomeGoal,
    PhysicalRejectionAlternativesProof, PhysicalWriteRow, PhysicalWriteState, SetMode, ValueDomain,
};
use task_170::layer_id;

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

fn predicate(case_id: &str) -> &'static str {
    match case_id {
        "86-C170-P-and" => "a > 0 AND b > 0",
        "86-C170-P-or" => "a > 0 OR b > 0",
        "86-C170-P-nested" => "(a > 0 AND b > 0) OR c > 0",
        "86-C170-P-twovalued" => "a IS NOT NULL AND b > 0",
        "86-C170-N-absence" => "a > 5 AND b > 5",
        other => panic!("no DuckDB predicate for {other}"),
    }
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
            PhysicalWriteRow::new(values).expect("nonempty row")
        })
        .collect::<Vec<_>>();
    PhysicalWriteState::new(task_170::RELATION, rows).expect("nonempty relation")
}

fn run(case: &Value) -> (PhysicalRejectionAlternativesProof, String) {
    let sql = case["sql"].as_str().expect("frozen SQL");
    let nested = case["id"].as_str().is_some_and(|id| id.contains("nested"));
    let columns: &[&str] = if nested {
        &["a", "b", "c"]
    } else {
        &["a", "b"]
    };
    let bundle = task_170::analyze(&[sql], "postgresql", task_170::RELATION, columns);
    let goals = [OutcomeGoal::new(
        layer_id(&bundle, "task-170-0"),
        Some(
            case["terminals"][0]["requested_rows"]
                .as_u64()
                .expect("requested rows"),
        ),
        None,
        Vec::new(),
    )
    .unwrap()];
    let proof = physical_rejection_alternatives_plan(&bundle, &goals, &[snapshot(case)]);
    let sidecar = sql_semantic_protocol::to_physical_rejection_alternatives_json(&bundle, &proof);
    (proof, sidecar)
}

fn create_table(db: &Connection, rows: &[BTreeMap<String, Option<i64>>]) {
    db.execute_batch(
        "DROP TABLE IF EXISTS t; CREATE TABLE t(a INTEGER NULL, b INTEGER NULL, c INTEGER NULL);",
    )
    .unwrap();
    for row in rows {
        db.execute(
            "INSERT INTO t VALUES (?1, ?2, ?3)",
            params![
                row.get("a").copied().flatten(),
                row.get("b").copied().flatten(),
                row.get("c").copied().flatten()
            ],
        )
        .unwrap();
    }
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

fn expected_bag(case: &Value, columns: &[&str]) -> Vec<Vec<Option<i64>>> {
    let truths = case["terminals"][0]["expected_truths"]
        .as_array()
        .expect("frozen truths");
    let rows = case["source_snapshot"].as_array().expect("snapshot");
    let mut bag = rows
        .iter()
        .zip(truths)
        .filter(|(_, truth)| truth.as_str() == Some("true"))
        .map(|(row, _)| {
            let values = row_values(row);
            columns
                .iter()
                .map(|column| values.get(*column).copied().flatten())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    bag.sort();
    bag
}

fn assert_exact_case(case: &Value) {
    let label = case["id"].as_str().expect("case id");
    let (proof, sidecar) = run(case);
    let document: Value = serde_json::from_str(&sidecar).unwrap();
    assert_eq!(document["status"], "exact", "{label}");
    let PhysicalRejectionAlternativesProof::Exact(alternatives) = proof else {
        panic!("{label}: expected exact alternatives, got {proof:?}");
    };
    let terminal = &alternatives.terminals()[0];
    let frozen = &case["terminals"][0];

    let db = Connection::open_in_memory().unwrap();
    let rows = case["source_snapshot"]
        .as_array()
        .unwrap()
        .iter()
        .map(row_values)
        .collect::<Vec<_>>();
    create_table(&db, &rows);

    // Complete physical input, including NULLs and duplicate occurrences.
    let source = read_bag(&db, "SELECT a, b, c FROM t ORDER BY rowid", 3);
    let mut expected_source = rows
        .iter()
        .map(|row| {
            vec![
                row.get("a").copied().flatten(),
                row.get("b").copied().flatten(),
                row.get("c").copied().flatten(),
            ]
        })
        .collect::<Vec<_>>();
    expected_source.sort();
    assert_eq!(source, expected_source, "{label}: complete source bag");

    // Frozen per-row truth cells through SQL three-valued logic.
    let truth_sql = format!(
        "SELECT CASE WHEN {pred} THEN 'true' WHEN NOT ({pred}) THEN 'false' ELSE 'unknown' END FROM t ORDER BY rowid",
        pred = predicate(label)
    );
    let mut statement = db.prepare(&truth_sql).unwrap();
    let truths = statement
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let expected_truths = frozen["expected_truths"]
        .as_array()
        .expect("frozen truths")
        .iter()
        .map(|truth| truth.as_str().unwrap().to_string())
        .collect::<Vec<_>>();
    assert_eq!(truths, expected_truths, "{label}: truth cells");

    // Complete terminal bag and multiplicity.
    let nested = label.contains("nested");
    let (sql, columns): (String, &[&str]) = if nested {
        (
            format!(
                "SELECT a AS a_out, b AS b_out, c AS c_out FROM t WHERE {}",
                predicate(label)
            ),
            &["a", "b", "c"],
        )
    } else {
        (
            format!(
                "SELECT a AS a_out, b AS b_out FROM t WHERE {}",
                predicate(label)
            ),
            &["a", "b"],
        )
    };
    let width = columns.len();
    let actual = read_bag(&db, &sql, width);
    assert_eq!(
        actual,
        expected_bag(case, columns),
        "{label}: complete terminal bag and multiplicity"
    );

    // Emitted output domains agree with the same native bag, including NULL.
    for domain in terminal.output_domains() {
        let name = domain.column().name();
        let truth_filter = if label == "86-C170-N-absence" {
            "WHERE 1 = 0".to_string()
        } else {
            format!("WHERE {}", predicate(label))
        };
        let distinct_sql = format!(
            "SELECT {name}, COUNT(*) FROM (SELECT a AS a_out, b AS b_out, c AS c_out FROM t {truth_filter}) AS terminal GROUP BY {name}"
        );
        let mut statement = db.prepare(&distinct_sql).unwrap();
        let mut rows = statement.query([]).unwrap();
        let mut non_null = Vec::new();
        let mut contains_null = false;
        while let Some(row) = rows.next().unwrap() {
            let value = row.get::<_, Option<i64>>(0).unwrap();
            match value {
                Some(value) => non_null.push(LiteralValue::Number(value.to_string())),
                None => contains_null = true,
            }
        }
        non_null.sort_by_key(|value| format!("{value:?}"));
        match domain.domain() {
            ValueDomain::Set(set) => {
                assert_eq!(set.mode(), SetMode::Include, "{label}/{name}");
                let emitted = set
                    .values()
                    .iter()
                    .filter(|literal| !matches!(literal.value(), LiteralValue::Null))
                    .map(|literal| literal.value().clone())
                    .collect::<Vec<_>>();
                assert_eq!(emitted, non_null, "{label}/{name}: output values");
                assert_eq!(
                    domain.domain().admits_null(),
                    Some(contains_null),
                    "{label}/{name}: NULL membership"
                );
            }
            ValueDomain::Empty => {
                assert!(non_null.is_empty(), "{label}/{name}: expected empty domain");
                assert!(!contains_null, "{label}/{name}: expected no NULL");
            }
            other => panic!("{label}/{name}: unexpected output domain {other:?}"),
        }
    }

    // Every feasible alternative is independently re-evaluated on a one-row
    // relation built from its complete sample, not from generated expectations.
    db.execute_batch("DROP TABLE IF EXISTS probe; CREATE TABLE probe(a INTEGER NULL, b INTEGER NULL, c INTEGER NULL);")
        .unwrap();
    let probe_sql = format!(
        "SELECT CASE WHEN {pred} THEN 'true' WHEN NOT ({pred}) THEN 'false' ELSE 'unknown' END FROM probe",
        pred = predicate(label)
    );
    for alternative in terminal.alternatives() {
        let mut a = None;
        let mut b = None;
        let mut c = None;
        for (column, value) in alternative.sample_values() {
            let parsed = match value {
                LiteralValue::Null => None,
                LiteralValue::Number(number) => {
                    Some(number.parse::<i64>().expect("integer sample"))
                }
                other => panic!("unexpected sample value {other:?}"),
            };
            match column.name() {
                "a" => a = parsed,
                "b" => b = parsed,
                "c" => c = parsed,
                other => panic!("unexpected sample column {other}"),
            }
        }
        db.execute("DELETE FROM probe", []).unwrap();
        db.execute("INSERT INTO probe VALUES (?1, ?2, ?3)", params![a, b, c])
            .unwrap();
        let truth: String = db.query_row(&probe_sql, [], |row| row.get(0)).unwrap();
        assert_eq!(
            truth,
            alternative.sample_truth().as_str(),
            "{label}/{}: complete sample must reproduce the declared goal",
            alternative.alternative_id()
        );
    }

    if label == "86-C170-P-or" {
        assert!(
            source
                .iter()
                .any(|row| row[0] == Some(-1) && row[1] == Some(1)),
            "the A=FALSE,B=TRUE occurrence must stay present"
        );
        assert!(
            terminal
                .alternatives()
                .iter()
                .all(|alternative| alternative.alternative_id() != "false/t.a=false;t.b=true"),
            "a single falsified OR arm is never a rejection alternative"
        );
    }
}

#[test]
fn duckdb_replays_every_exact_case_bag_domain_and_feasible_sample() {
    let freeze = freeze();
    for id in [
        "86-C170-P-and",
        "86-C170-P-or",
        "86-C170-P-nested",
        "86-C170-P-twovalued",
    ] {
        assert_exact_case(case(&freeze, id));
    }
}

#[test]
fn duckdb_replays_proven_absence_and_keeps_the_empty_terminal_bag() {
    let freeze = freeze();
    let case = case(&freeze, "86-C170-N-absence");
    let (proof, _) = run(case);
    let PhysicalRejectionAlternativesProof::Exact(alternatives) = proof else {
        panic!("expected exact absence enumeration");
    };
    let terminal = &alternatives.terminals()[0];
    assert_eq!(
        terminal.availability().as_str(),
        "proven_absent",
        "a complete nonempty source with no TRUE row is proven absent"
    );
    assert_eq!(
        terminal
            .availability()
            .reason()
            .map(|reason| reason.as_str()),
        Some("no_source_row_satisfies_predicate")
    );

    let db = Connection::open_in_memory().unwrap();
    let rows = case["source_snapshot"]
        .as_array()
        .unwrap()
        .iter()
        .map(row_values)
        .collect::<Vec<_>>();
    create_table(&db, &rows);
    let bag = read_bag(
        &db,
        "SELECT a AS a_out, b AS b_out FROM t WHERE a > 5 AND b > 5",
        2,
    );
    assert!(bag.is_empty(), "proven absence has no terminal row");
    assert_eq!(terminal.present_rows(), 0);
    assert_eq!(terminal.requested_rows(), 0);
}

#[test]
fn duckdb_is_not_executed_for_the_opaque_residual_case() {
    let freeze = freeze();
    let case = case(&freeze, "86-C170-N-residual");
    let sql = case["sql"].as_str().unwrap();
    assert!(sql.contains("opaque"));
    let (proof, sidecar) = run(case);
    assert!(matches!(
        proof,
        PhysicalRejectionAlternativesProof::Residual { ref reason, terminal_id: None }
            if reason == "terminal_boolean_witness_not_exact"
    ));
    let document: Value = serde_json::from_str(&sidecar).unwrap();
    assert_eq!(document["status"], "residual");
    assert_eq!(document["terminals"], serde_json::json!([]));
}
