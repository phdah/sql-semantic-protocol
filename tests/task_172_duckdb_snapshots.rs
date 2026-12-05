//! TASK-172: public-API DuckDB differential for project terminal snapshots.
//!
//! Complete frozen source bags, terminal bags, multiplicities, NULLs and typed
//! domains are replayed in DuckDB. The opaque residual oracle is not executed.

#[path = "common/layer.rs"]
pub mod layer;
#[path = "common/task_172.rs"]
pub mod task_172;
#[path = "common/task_172_freeze.rs"]
pub mod task_172_freeze;
#[path = "common/task_172_input.rs"]
pub mod task_172_input;
#[path = "common/task_172_literal.rs"]
pub mod task_172_literal;

use std::collections::BTreeMap;

use duckdb::Connection;
use serde_json::Value;
use sql_semantic_protocol::{
    ColumnDomain, PhysicalProjectTerminalMembership, PhysicalProjectTerminalSnapshot,
    PhysicalProjectTerminalSnapshotProof, PhysicalProjectTerminalSnapshots, SetMode, ValueDomain,
};
use task_172_freeze::{case, freeze, oracle};

fn sql_literal(value: &Value) -> String {
    match value {
        Value::Null => "NULL".to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => format!("'{}'", text.replace('\'', "''")),
        Value::Bool(flag) => if *flag { "TRUE" } else { "FALSE" }.to_string(),
        other => panic!("unsupported fixture value {other}"),
    }
}

fn create_tables(db: &Connection, node: &Value) {
    for relation in node["source_schema"].as_array().expect("source schema") {
        let name = relation["relation"].as_str().expect("relation");
        let columns = relation["columns"]
            .as_array()
            .expect("columns")
            .iter()
            .map(|column| {
                let name = column["column"].as_str().expect("column");
                let sql_type = column["type"].as_str().expect("type");
                let nullable = column["nullable"].as_bool().unwrap_or(true);
                if nullable {
                    format!("{name} {sql_type} NULL")
                } else {
                    format!("{name} {sql_type} NOT NULL")
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        db.execute_batch(&format!("DROP TABLE IF EXISTS {name};"))
            .unwrap();
        db.execute_batch(&format!("CREATE TABLE {name}({columns});"))
            .unwrap();
    }
}

fn insert_rows(db: &Connection, node: &Value) {
    for relation in task_172_freeze::source_relations(node) {
        let columns = node["source_schema"]
            .as_array()
            .expect("source schema")
            .iter()
            .find(|item| item["relation"] == relation.as_str())
            .and_then(|item| item["columns"].as_array())
            .expect("relation columns")
            .iter()
            .map(|column| column["column"].as_str().expect("column").to_string())
            .collect::<Vec<_>>();
        for row in node["source_snapshots"][&relation]
            .as_array()
            .expect("source rows")
        {
            let values = columns
                .iter()
                .map(|column| sql_literal(&row[column]))
                .collect::<Vec<_>>()
                .join(", ");
            db.execute_batch(&format!("INSERT INTO {relation} VALUES ({values});"))
                .unwrap();
        }
    }
}

fn column_type(node: &Value, relation: &str, column: &str) -> String {
    node["source_schema"]
        .as_array()
        .expect("source schema")
        .iter()
        .find(|item| item["relation"] == relation)
        .and_then(|item| item["columns"].as_array())
        .expect("relation columns")
        .iter()
        .find(|item| item["column"] == column)
        .and_then(|item| item["type"].as_str())
        .expect("column type")
        .to_string()
}

fn source_bag(db: &Connection, node: &Value, relation: &str) -> Vec<Vec<Option<String>>> {
    let columns = node["source_schema"]
        .as_array()
        .expect("source schema")
        .iter()
        .find(|item| item["relation"] == relation)
        .and_then(|item| item["columns"].as_array())
        .expect("relation columns")
        .iter()
        .map(|column| column["column"].as_str().expect("column").to_string())
        .collect::<Vec<_>>();
    let sql = format!("SELECT * FROM {relation} ORDER BY rowid");
    let mut statement = db.prepare(&sql).unwrap();
    let mut rows = statement.query([]).unwrap();
    let mut bag = Vec::new();
    while let Some(row) = rows.next().unwrap() {
        let mut values = Vec::with_capacity(columns.len());
        for (index, column) in columns.iter().enumerate() {
            let sql_type = column_type(node, relation, column);
            let value = match sql_type.as_str() {
                "INTEGER" => row
                    .get::<_, Option<i64>>(index)
                    .unwrap()
                    .map(|value| value.to_string()),
                "TEXT" => row.get::<_, Option<String>>(index).unwrap(),
                other => panic!("unsupported native fixture type {other}"),
            };
            values.push(value);
        }
        bag.push(values);
    }
    bag.sort();
    bag
}

fn expected_source_bag(node: &Value, relation: &str) -> Vec<Vec<Option<String>>> {
    let columns = node["source_schema"]
        .as_array()
        .expect("source schema")
        .iter()
        .find(|item| item["relation"] == relation)
        .and_then(|item| item["columns"].as_array())
        .expect("relation columns")
        .iter()
        .map(|column| column["column"].as_str().expect("column").to_string())
        .collect::<Vec<_>>();
    let mut bag = node["source_snapshots"][relation]
        .as_array()
        .expect("source rows")
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|column| match &row[column] {
                    Value::Null => None,
                    Value::Number(number) => Some(number.to_string()),
                    Value::String(text) => Some(text.clone()),
                    other => panic!("unsupported frozen source value {other}"),
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    bag.sort();
    bag
}

fn output_sql(sql: &str, columns: &[String]) -> String {
    let projection = columns
        .iter()
        .map(|column| format!("CAST({column} AS BIGINT)"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("SELECT {projection} FROM ({sql}) AS terminal")
}

fn native_bag(db: &Connection, sql: &str, columns: &[String]) -> Vec<Vec<Option<i64>>> {
    let mut statement = db.prepare(&output_sql(sql, columns)).unwrap();
    let mut rows = statement.query([]).unwrap();
    let mut bag = Vec::new();
    while let Some(row) = rows.next().unwrap() {
        let mut values = Vec::with_capacity(columns.len());
        for index in 0..columns.len() {
            values.push(row.get::<_, Option<i64>>(index).unwrap());
        }
        bag.push(values);
    }
    bag.sort();
    bag
}

fn expected_bag(terminal: &Value) -> Vec<Vec<Option<i64>>> {
    let columns = terminal["output_columns"]
        .as_array()
        .expect("output columns")
        .iter()
        .map(|column| column.as_str().expect("column").to_string())
        .collect::<Vec<_>>();
    let mut bag = terminal["terminal_bag"]
        .as_array()
        .expect("terminal bag")
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|column| row[column].as_i64())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    bag.sort();
    bag
}

fn assert_native_domains(actual: &[ColumnDomain], bag: &[Vec<Option<i64>>]) {
    for (index, domain) in actual.iter().enumerate() {
        let mut values = bag
            .iter()
            .filter_map(|row| row.get(index).copied().flatten())
            .collect::<Vec<_>>();
        values.sort_by_key(|value| value.to_string());
        values.dedup();
        let contains_null = bag
            .iter()
            .any(|row| row.get(index).copied().flatten().is_none());
        match domain.domain() {
            ValueDomain::Set(set) => {
                assert_eq!(set.mode(), SetMode::Include, "{}", domain.column().name());
                let emitted = set
                    .values()
                    .iter()
                    .filter_map(|literal| match literal.value() {
                        sql_semantic_protocol::LiteralValue::Number(text) => {
                            text.parse::<i64>().ok()
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert_eq!(emitted, values, "{}: native values", domain.column().name());
                assert_eq!(
                    domain.domain().admits_null(),
                    Some(contains_null),
                    "{}: native NULL",
                    domain.column().name()
                );
            }
            ValueDomain::Empty => {
                assert!(
                    values.is_empty(),
                    "{}: empty native",
                    domain.column().name()
                );
                assert!(!contains_null, "{}: empty NULL", domain.column().name());
            }
            other => panic!("unexpected native domain family {other:?}"),
        }
    }
}

fn plan(
    node: &Value,
    prefix: &str,
) -> (
    sql_semantic_protocol::AnalysisBundle,
    PhysicalProjectTerminalSnapshots,
) {
    let (bundle, proof) = task_172_input::plan(node, "postgresql", prefix);
    let exact = match proof {
        PhysicalProjectTerminalSnapshotProof::Exact(exact) => exact,
        other => panic!("expected exact project snapshots, got {other:?}"),
    };
    (bundle, exact)
}

fn find_terminal<'a>(
    exact: &'a PhysicalProjectTerminalSnapshots,
    bundle: &sql_semantic_protocol::AnalysisBundle,
    input_id: &str,
) -> &'a PhysicalProjectTerminalSnapshot {
    let id = layer::layer_id(bundle, input_id);
    exact
        .terminals()
        .iter()
        .find(|terminal| terminal.terminal_id() == id)
        .unwrap_or_else(|| panic!("missing terminal {input_id}"))
}

fn assert_row_filter_truth(
    db: &Connection,
    terminal: &PhysicalProjectTerminalSnapshot,
    frozen: &Value,
) {
    let sql = frozen["sql"].as_str().expect("terminal SQL");
    let Some((_, predicate)) = sql.split_once(" WHERE ") else {
        panic!("row filter SQL has no WHERE: {sql}");
    };
    let relation = frozen["source_relations"]
        .as_array()
        .expect("source relations")
        .first()
        .and_then(Value::as_str)
        .expect("one source");
    let query = format!(
        "SELECT CASE WHEN {predicate} THEN 'true' WHEN NOT ({predicate}) THEN 'false' ELSE 'unknown' END FROM {relation} ORDER BY rowid"
    );
    let mut statement = db.prepare(&query).unwrap();
    let truths = statement
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let PhysicalProjectTerminalMembership::RowFilter { rows } = terminal.membership() else {
        panic!("expected row-filter membership");
    };
    let expected = rows
        .iter()
        .map(|row| row.truth().as_str().to_string())
        .collect::<Vec<_>>();
    assert_eq!(truths, expected, "{}: native truth cells", frozen["label"]);
}

fn assert_set_native_counts(
    db: &Connection,
    terminal: &PhysicalProjectTerminalSnapshot,
    frozen: &Value,
) {
    let sql = frozen["sql"].as_str().expect("terminal SQL");
    let PhysicalProjectTerminalMembership::Set { tuples, .. } = terminal.membership() else {
        panic!("expected set membership");
    };
    let query = format!("SELECT k, v, COUNT(*) FROM ({sql}) AS terminal GROUP BY k, v");
    let mut statement = db.prepare(&query).unwrap();
    let mut rows = statement.query([]).unwrap();
    let mut native = BTreeMap::<Vec<Option<i64>>, u64>::new();
    while let Some(row) = rows.next().unwrap() {
        let key = vec![
            row.get::<_, Option<i64>>(0).unwrap(),
            row.get::<_, Option<i64>>(1).unwrap(),
        ];
        native.insert(key, row.get::<_, u64>(2).unwrap());
    }
    for tuple in tuples {
        let key = tuple
            .values()
            .iter()
            .map(|value| value.map(|value| value as i64))
            .collect::<Vec<_>>();
        match tuple.output_count() {
            0 => assert!(
                !native.contains_key(&key),
                "{key:?} must be natively absent"
            ),
            count => assert_eq!(
                native.get(&key),
                Some(&count),
                "{key:?} native multiplicity"
            ),
        }
    }
}

fn assert_window_native_rejections(
    db: &Connection,
    terminal: &PhysicalProjectTerminalSnapshot,
    frozen: &Value,
) {
    let PhysicalProjectTerminalMembership::Window {
        rejected_row_ids, ..
    } = terminal.membership()
    else {
        panic!("expected window membership");
    };
    let relation = frozen["source_relations"]
        .as_array()
        .expect("source relations")
        .first()
        .and_then(Value::as_str)
        .expect("one source");
    let query = format!(
        "SELECT id FROM (SELECT id, ROW_NUMBER() OVER (PARTITION BY k ORDER BY id) AS rn FROM {relation}) AS q WHERE NOT (rn = 1) ORDER BY id"
    );
    let mut statement = db.prepare(&query).unwrap();
    let rejected = statement
        .query_map([], |row| row.get::<_, i64>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let expected = rejected_row_ids
        .iter()
        .map(|id| {
            id.split_once('#')
                .expect("row identity")
                .1
                .parse::<i64>()
                .unwrap()
        })
        .collect::<Vec<_>>();
    assert_eq!(
        rejected, expected,
        "{}: native NOT TRUE window identities",
        frozen["label"]
    );
}

fn assert_exact_node(node: &Value, prefix: &str, label: &str) {
    let (bundle, exact) = plan(node, prefix);
    let db = Connection::open_in_memory().unwrap();
    create_tables(&db, node);
    insert_rows(&db, node);

    for relation in task_172_freeze::source_relations(node) {
        assert_eq!(
            source_bag(&db, node, &relation),
            expected_source_bag(node, &relation),
            "{label}/{relation}: complete native source bag"
        );
    }

    let frozen_terminals = task_172_freeze::terminals(node);
    for frozen in frozen_terminals {
        let terminal = find_terminal(&exact, &bundle, frozen["input_id"].as_str().unwrap());
        let columns = frozen["output_columns"]
            .as_array()
            .expect("output columns")
            .iter()
            .map(|column| column.as_str().unwrap().to_string())
            .collect::<Vec<_>>();
        let native = native_bag(&db, frozen["sql"].as_str().unwrap(), &columns);
        assert_eq!(
            native,
            expected_bag(frozen),
            "{}: complete native terminal bag and multiplicity",
            frozen["label"]
        );
        assert_native_domains(terminal.output_domains(), &native);
        match terminal.membership() {
            PhysicalProjectTerminalMembership::RowFilter { .. } => {
                assert_row_filter_truth(&db, terminal, frozen)
            }
            PhysicalProjectTerminalMembership::Set { .. } => {
                assert_set_native_counts(&db, terminal, frozen)
            }
            PhysicalProjectTerminalMembership::Window { .. } => {
                assert_window_native_rejections(&db, terminal, frozen)
            }
            PhysicalProjectTerminalMembership::Grouped { .. } => {}
        }
    }

    if label.contains("grouped") {
        // The impossible group count is natively empty, not merely absent in the
        // projected plan.
        let g_abs = task_172_freeze::terminals(node)
            .iter()
            .find(|terminal| terminal["label"] == "G_abs")
            .expect("G_abs");
        let count: i64 = db
            .query_row(
                &format!(
                    "SELECT COUNT(*) FROM ({}) AS terminal",
                    g_abs["sql"].as_str().unwrap()
                ),
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 0, "G_abs must have zero native groups");
    }
}

#[test]
fn positive_cases_replay_complete_native_bags_domains_and_multiplicities() {
    let freeze = freeze();
    for (id, prefix) in [
        ("86-C172-P-complementary", "task-172-complementary"),
        ("86-C172-P-grouped", "task-172-grouped"),
        ("86-C172-P-window", "task-172-window"),
        ("86-C172-P-set", "task-172-set"),
    ] {
        assert_exact_node(case(&freeze, id), prefix, id);
    }
}

#[test]
fn impossible_direction_is_native_but_plans_impossible_with_no_fabricated_rows() {
    let freeze = freeze();
    let node = oracle(&freeze, "86-C172-N-impossible");
    let (bundle, proof) = task_172_input::plan(node, "postgresql", "task-172-impossible");
    assert!(matches!(
        proof,
        PhysicalProjectTerminalSnapshotProof::Impossible { .. }
    ));
    let db = Connection::open_in_memory().unwrap();
    create_tables(&db, node);
    insert_rows(&db, node);
    let terminal = &task_172_freeze::terminals(node)[0];
    let columns = terminal["output_columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|column| column.as_str().unwrap().to_string())
        .collect::<Vec<_>>();
    let native = native_bag(&db, terminal["sql"].as_str().unwrap(), &columns);
    let expected = terminal["native_terminal_bag"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|column| row[column].as_i64())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    assert_eq!(native, expected, "native terminal really has one TRUE row");
    let _ = bundle;
}

#[test]
fn opaque_residual_is_not_executed_and_records_its_boundary() {
    let freeze = freeze();
    let node = oracle(&freeze, "86-C172-N-residual");
    assert_eq!(node["expected_classification"], "Residual");
    assert_eq!(
        node["expected_reason"],
        "terminal_boolean_witness_not_exact"
    );
    let terminals = task_172_freeze::terminals(node);
    assert_eq!(terminals.len(), 1);
    assert!(terminals[0]["sql"].as_str().unwrap().contains("opaque"));
}
