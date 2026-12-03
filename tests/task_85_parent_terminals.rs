//! TASK-85 parent closure: cross-operator terminals over one complete physical
//! assignment. Native DuckDB bags are independent of the proof implementation.

mod common;

use common::DIALECTS;
use duckdb::Connection;
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, dialect_from_name, physical_joint_terminal_bag_plan,
    physical_joint_tuple_histogram_plan, physical_single_tuple_histogram_plan, AnalysisBundle,
    ConfiguredSqlInput, ConstraintValue, LiteralValue, OutcomeGoal, OutputDistribution,
    OutputValueCount, PhysicalJointOtherExact, PhysicalJointTerminalProof, PhysicalPageRow,
    PhysicalSingleTupleExact, PhysicalSingleTupleProof, PhysicalTupleBucket,
    PhysicalTupleHistogramGoal, PhysicalWriteRow, PhysicalWriteState, RelationCatalog,
    RelationSchema, SchemaColumn, SqlInput, ValueDomain,
};
use std::collections::{BTreeMap, BTreeSet};

const JOIN_GE: &str =
    "SELECT l.k AS k, COUNT(*) AS n FROM l JOIN r ON l.k = r.k GROUP BY l.k HAVING COUNT(*) >= 2";
const JOIN_EQ: &str =
    "SELECT l.k AS k, COUNT(*) AS n FROM l JOIN r ON l.k = r.k GROUP BY l.k HAVING COUNT(*) = 4";
const WINDOW: &str = "SELECT k, COUNT(*) OVER (PARTITION BY k) AS copies FROM l";
const SET: &str = "SELECT v FROM l UNION ALL SELECT v FROM r";
const LIMIT: &str = "SELECT k, v FROM l ORDER BY v LIMIT 3";
const LIMIT_OFFSET: &str = "SELECT k, v FROM l ORDER BY v LIMIT 2 OFFSET 1";
const QUALIFY: &str =
    "SELECT k, v FROM l QUALIFY ROW_NUMBER() OVER (PARTITION BY k ORDER BY v) = 1";

fn canonical_dialects() -> impl Iterator<Item = &'static str> {
    DIALECTS
        .iter()
        .copied()
        .filter(|dialect| *dialect != "postgres")
}

fn catalog() -> RelationCatalog {
    let schemas = ["l", "r"]
        .into_iter()
        .map(|relation| {
            RelationSchema::new(
                relation,
                [("id", "VARCHAR"), ("k", "INTEGER"), ("v", "INTEGER")]
                    .into_iter()
                    .map(|(column, kind)| {
                        SchemaColumn::from_sql_type(column, kind, "postgresql").unwrap()
                    })
                    .collect(),
            )
            .unwrap()
        })
        .collect::<Vec<_>>();
    RelationCatalog::from_schemas(&schemas).unwrap()
}

fn analyze(join: &str, other: &str, dialect: &str) -> AnalysisBundle {
    let inputs = [SqlInput::inline(join), SqlInput::inline(other)];
    let ids = ["task-85-join", "task-85-other"];
    let parser = dialect_from_name(dialect).unwrap();
    let configured = inputs
        .iter()
        .zip(ids)
        .map(|(sql, id)| ConfiguredSqlInput::new(id, sql, dialect, parser.as_ref()))
        .collect::<Vec<_>>();
    analyze_configured_inputs_with_catalog(&configured, &catalog()).unwrap()
}

fn physical_row(id: &str, k: Option<i64>, v: i64) -> PhysicalWriteRow {
    PhysicalWriteRow::new(BTreeMap::from([
        ("id".into(), LiteralValue::Text(id.into())),
        (
            "k".into(),
            k.map_or(LiteralValue::Null, |value| {
                LiteralValue::Number(value.to_string())
            }),
        ),
        ("v".into(), LiteralValue::Number(v.to_string())),
    ]))
    .unwrap()
}

fn sources() -> Vec<PhysicalWriteState> {
    vec![
        PhysicalWriteState::new(
            "l",
            vec![
                physical_row("l0", Some(1), 10),
                physical_row("l1", Some(1), 20),
                physical_row("l2", Some(2), 30),
                physical_row("l3", None, 40),
            ],
        )
        .unwrap(),
        PhysicalWriteState::new(
            "r",
            vec![
                physical_row("r0", Some(1), 10),
                physical_row("r1", Some(1), 20),
            ],
        )
        .unwrap(),
    ]
}

fn source_l() -> Vec<PhysicalWriteState> {
    vec![sources()[0].clone()]
}

fn histogram(column: &str, values: &[(ConstraintValue, u64)]) -> OutputDistribution {
    OutputDistribution::new(
        column,
        values
            .iter()
            .map(|(value, rows)| OutputValueCount::new(value.clone(), *rows))
            .collect(),
    )
    .unwrap()
}

fn join_goal(bundle: &AnalysisBundle, n: u64) -> OutcomeGoal {
    OutcomeGoal::new(
        bundle.layers()[0].id(),
        Some(1),
        Some(1),
        vec![histogram(
            "n",
            &[(ConstraintValue::Integer(i64::try_from(n).unwrap()), 1)],
        )],
    )
    .unwrap()
}

fn window_goal(bundle: &AnalysisBundle) -> OutcomeGoal {
    OutcomeGoal::new(
        bundle.layers()[1].id(),
        Some(4),
        None,
        vec![histogram(
            "copies",
            &[
                (ConstraintValue::Integer(1), 2),
                (ConstraintValue::Integer(2), 2),
            ],
        )],
    )
    .unwrap()
}

fn set_goal(bundle: &AnalysisBundle) -> OutcomeGoal {
    OutcomeGoal::new(
        bundle.layers()[1].id(),
        Some(6),
        None,
        vec![histogram(
            "v",
            &[
                (ConstraintValue::Integer(10), 2),
                (ConstraintValue::Integer(20), 2),
                (ConstraintValue::Integer(30), 1),
                (ConstraintValue::Integer(40), 1),
            ],
        )],
    )
    .unwrap()
}

fn terminal_rows(
    values: &[(&str, Option<i64>, Option<i64>)],
) -> Vec<BTreeMap<String, LiteralValue>> {
    values
        .iter()
        .map(|(_label, k, copies)| {
            let mut row = BTreeMap::new();
            row.insert(
                "k".to_string(),
                k.map_or(LiteralValue::Null, |value| {
                    LiteralValue::Number(value.to_string())
                }),
            );
            row.insert(
                "copies".to_string(),
                copies.map_or(LiteralValue::Null, |value| {
                    LiteralValue::Number(value.to_string())
                }),
            );
            row
        })
        .collect::<Vec<_>>()
}

fn normalized(rows: &[BTreeMap<String, LiteralValue>]) -> Vec<String> {
    let mut output = rows
        .iter()
        .map(|row| format!("{row:?}"))
        .collect::<Vec<_>>();
    output.sort();
    output
}

fn domain_values(domain: &ValueDomain) -> (BTreeSet<String>, Option<bool>) {
    let ValueDomain::Set(set) = domain else {
        panic!("expected exact finite set domain, got {domain:?}");
    };
    (
        set.values()
            .iter()
            .map(|value| format!("{:?}", value.value()))
            .collect(),
        domain.admits_null(),
    )
}

fn expected(value: &str) -> String {
    value.to_string()
}

fn page_row(k: i64, v: i64) -> BTreeMap<String, LiteralValue> {
    BTreeMap::from([
        ("k".to_string(), LiteralValue::Number(k.to_string())),
        ("v".to_string(), LiteralValue::Number(v.to_string())),
    ])
}

fn tuple_goal(
    layer_id: &str,
    columns: [&str; 2],
    buckets: &[([ConstraintValue; 2], u64)],
) -> PhysicalTupleHistogramGoal {
    PhysicalTupleHistogramGoal::new(
        layer_id,
        vec![columns[0].into(), columns[1].into()],
        buckets
            .iter()
            .map(|(values, rows)| PhysicalTupleBucket::new(values.to_vec(), *rows))
            .collect(),
    )
    .unwrap()
}

#[test]
fn join_group_and_window_use_one_closed_assignment_for_thirteen_dialects() {
    for dialect in canonical_dialects() {
        let bundle = analyze(JOIN_GE, WINDOW, dialect);
        let mut assignment = sources();
        assignment.reverse();
        let goals = vec![join_goal(&bundle, 4), window_goal(&bundle)];
        let proof = physical_joint_terminal_bag_plan(&bundle, &goals, &assignment);
        let PhysicalJointTerminalProof::Exact(exact) = proof else {
            panic!("{dialect}: expected exact join/window assignment, got {proof:?}");
        };
        assert_eq!(exact.sources.len(), 2, "{dialect}");
        assert_eq!(exact.grouped.selected.len(), 4, "{dialect}");
        assert_eq!(exact.grouped.rejected.len(), 4, "{dialect}");
        assert_eq!(
            exact.grouped.terminal,
            vec![BTreeMap::from([
                ("k".into(), LiteralValue::Number("1".into())),
                ("n".into(), LiteralValue::Number("4".into())),
            ])],
            "{dialect}"
        );
        let PhysicalJointOtherExact::Window(window) = &exact.other else {
            panic!("{dialect}: second terminal must be a window");
        };
        assert_eq!(
            normalized(&window.terminal),
            normalized(&terminal_rows(&[
                ("k", Some(1), Some(2)),
                ("k", Some(1), Some(2)),
                ("k", Some(2), Some(1)),
                ("k", None, Some(1)),
            ])),
            "{dialect}"
        );
        let (k_values, k_nullable) = domain_values(&window.terminal_domains["k"]);
        assert_eq!(
            k_values,
            [
                expected("Number(\"1\")"),
                expected("Number(\"2\")"),
                expected("Null")
            ]
            .into_iter()
            .collect::<BTreeSet<_>>(),
            "{dialect}: k domain"
        );
        assert_eq!(k_nullable, Some(true), "{dialect}: k is nullable");
        let (copies_values, copies_nullable) = domain_values(&window.terminal_domains["copies"]);
        assert_eq!(
            copies_values,
            [expected("Number(\"1\")"), expected("Number(\"2\")")]
                .into_iter()
                .collect::<BTreeSet<_>>(),
            "{dialect}: copies domain"
        );
        assert_eq!(copies_nullable, Some(false), "{dialect}");
        let (n_values, n_nullable) = domain_values(&exact.grouped.terminal_domains["n"]);
        assert_eq!(
            n_values,
            [expected("Number(\"4\")")]
                .into_iter()
                .collect::<BTreeSet<_>>(),
            "{dialect}: n domain"
        );
        assert_eq!(n_nullable, Some(false), "{dialect}");
    }
}

#[test]
fn reversed_source_assignment_proves_the_same_join_window_result() {
    let bundle = analyze(JOIN_GE, WINDOW, "duckdb");
    let goals = vec![join_goal(&bundle, 4), window_goal(&bundle)];
    let forward = physical_joint_terminal_bag_plan(&bundle, &goals, &sources());
    let mut reversed = sources();
    reversed.reverse();
    assert_eq!(
        physical_joint_terminal_bag_plan(&bundle, &goals, &reversed),
        forward
    );
}

#[test]
fn contradictory_join_count_is_impossible_without_a_terminal_bag() {
    for dialect in canonical_dialects() {
        let bundle = analyze(JOIN_GE, WINDOW, dialect);
        let goals = vec![join_goal(&bundle, 5), window_goal(&bundle)];
        let proof = physical_joint_terminal_bag_plan(&bundle, &goals, &sources());
        let PhysicalJointTerminalProof::Impossible { reason } = proof else {
            panic!("{dialect}: n = 5 must contradict the complete bags, got {proof:?}");
        };
        assert!(
            reason.contains(
                "requested terminal count or typed histogram contradicts the complete shared source bags"
            ),
            "{dialect}: {reason}"
        );
    }
}

#[test]
fn join_and_union_all_share_the_same_two_source_bags() {
    for dialect in canonical_dialects() {
        let bundle = analyze(JOIN_EQ, SET, dialect);
        let goals = vec![join_goal(&bundle, 4), set_goal(&bundle)];
        let proof = physical_joint_terminal_bag_plan(&bundle, &goals, &sources());
        let PhysicalJointTerminalProof::Exact(exact) = proof else {
            panic!("{dialect}: expected exact join/set assignment, got {proof:?}");
        };
        assert_eq!(exact.grouped.selected.len(), 4, "{dialect}");
        assert_eq!(exact.grouped.rejected.len(), 4, "{dialect}");
        let PhysicalJointOtherExact::Set(set) = &exact.other else {
            panic!("{dialect}: second terminal must be a set");
        };
        let mut expected_rows = vec![
            BTreeMap::from([("v".into(), LiteralValue::Number("10".into()))]),
            BTreeMap::from([("v".into(), LiteralValue::Number("10".into()))]),
            BTreeMap::from([("v".into(), LiteralValue::Number("20".into()))]),
            BTreeMap::from([("v".into(), LiteralValue::Number("20".into()))]),
            BTreeMap::from([("v".into(), LiteralValue::Number("30".into()))]),
            BTreeMap::from([("v".into(), LiteralValue::Number("40".into()))]),
        ];
        expected_rows.sort_by_key(|row| format!("{row:?}"));
        assert_eq!(
            normalized(&set.terminal),
            normalized(&expected_rows),
            "{dialect}"
        );
        let set_domain = &set.terminal_domains[0];
        assert_eq!(
            set_domain.values,
            vec![10, 20, 30, 40],
            "{dialect}: v domain"
        );
        assert!(!set_domain.contains_null, "{dialect}");
        assert_eq!(set_domain.bounds(), Some((10, 40)), "{dialect}");
    }
}

#[test]
fn correlated_window_tuple_histogram_matches_the_closed_bag() {
    for dialect in canonical_dialects() {
        let bundle = analyze(JOIN_GE, WINDOW, dialect);
        let goals = vec![join_goal(&bundle, 4), window_goal(&bundle)];
        let window = tuple_goal(
            bundle.layers()[1].id(),
            ["k", "copies"],
            &[
                (
                    [ConstraintValue::Integer(1), ConstraintValue::Integer(2)],
                    2,
                ),
                (
                    [ConstraintValue::Integer(2), ConstraintValue::Integer(1)],
                    1,
                ),
                ([ConstraintValue::Null, ConstraintValue::Integer(1)], 1),
            ],
        );
        assert!(
            matches!(
                physical_joint_tuple_histogram_plan(&bundle, &goals, &sources(), &[window]),
                PhysicalJointTerminalProof::Exact(_)
            ),
            "{dialect}: complete window tuples must be exact"
        );
    }
}

#[test]
fn wrong_window_pairs_with_identical_marginals_are_impossible() {
    for dialect in canonical_dialects() {
        let bundle = analyze(JOIN_GE, WINDOW, dialect);
        let goals = vec![join_goal(&bundle, 4), window_goal(&bundle)];
        // The actual bag is (1,2)x2, (2,1), (NULL,1). This alternative keeps
        // both k and copies marginals identical but changes the row pairs.
        let wrong = tuple_goal(
            bundle.layers()[1].id(),
            ["k", "copies"],
            &[
                (
                    [ConstraintValue::Integer(1), ConstraintValue::Integer(1)],
                    1,
                ),
                (
                    [ConstraintValue::Integer(1), ConstraintValue::Integer(2)],
                    1,
                ),
                (
                    [ConstraintValue::Integer(2), ConstraintValue::Integer(2)],
                    1,
                ),
                ([ConstraintValue::Null, ConstraintValue::Integer(1)], 1),
            ],
        );
        let proof = physical_joint_tuple_histogram_plan(&bundle, &goals, &sources(), &[wrong]);
        let PhysicalJointTerminalProof::Impossible { reason } = proof else {
            panic!("{dialect}: wrong pairs must contradict the closed bag, got {proof:?}");
        };
        assert!(
            reason.contains(
                "requested correlated tuple histogram contradicts the complete terminal bag"
            ),
            "{dialect}: {reason}"
        );
    }
}

fn page_goal(
    bundle: &AnalysisBundle,
    buckets: &[([ConstraintValue; 2], u64)],
) -> PhysicalTupleHistogramGoal {
    tuple_goal(bundle.layers().last().unwrap().id(), ["k", "v"], buckets)
}

fn row_ids(rows: &[PhysicalPageRow], survives: bool) -> Vec<String> {
    rows.iter()
        .filter(|row| row.survives == survives)
        .map(|row| row.source_row_id.clone())
        .collect()
}

#[test]
fn limit_pages_retain_complete_source_selection_and_rejection() {
    for dialect in canonical_dialects() {
        let bundle = analyze(LIMIT, LIMIT, dialect);
        let goal = page_goal(
            &bundle,
            &[
                (
                    [ConstraintValue::Integer(1), ConstraintValue::Integer(10)],
                    1,
                ),
                (
                    [ConstraintValue::Integer(1), ConstraintValue::Integer(20)],
                    1,
                ),
                (
                    [ConstraintValue::Integer(2), ConstraintValue::Integer(30)],
                    1,
                ),
            ],
        );
        let proof = physical_single_tuple_histogram_plan(&bundle, &source_l(), &goal);
        let PhysicalSingleTupleProof::Exact(PhysicalSingleTupleExact::Page(page)) = proof else {
            panic!("{dialect}: expected exact ordered page, got {proof:?}");
        };
        assert_eq!(page.terminal.len(), 3, "{dialect}");
        assert_eq!(
            row_ids(&page.rows, true),
            vec!["l#0", "l#1", "l#2"],
            "{dialect}"
        );
        assert_eq!(row_ids(&page.rows, false), vec!["l#3"], "{dialect}");
        assert_eq!(
            page.terminal,
            vec![page_row(1, 10), page_row(1, 20), page_row(2, 30)],
            "{dialect}"
        );

        let offset_bundle = analyze(LIMIT_OFFSET, LIMIT_OFFSET, dialect);
        let offset_goal = page_goal(
            &offset_bundle,
            &[
                (
                    [ConstraintValue::Integer(1), ConstraintValue::Integer(20)],
                    1,
                ),
                (
                    [ConstraintValue::Integer(2), ConstraintValue::Integer(30)],
                    1,
                ),
            ],
        );
        let offset_proof =
            physical_single_tuple_histogram_plan(&offset_bundle, &source_l(), &offset_goal);
        let PhysicalSingleTupleProof::Exact(PhysicalSingleTupleExact::Page(offset_page)) =
            offset_proof
        else {
            panic!("{dialect}: expected exact OFFSET page, got {offset_proof:?}");
        };
        assert_eq!(
            row_ids(&offset_page.rows, true),
            vec!["l#1", "l#2",],
            "{dialect}"
        );
        assert_eq!(
            row_ids(&offset_page.rows, false),
            vec!["l#0", "l#3"],
            "{dialect}"
        );
        assert_eq!(offset_page.terminal.len(), 2, "{dialect}");
    }
}

#[test]
fn wrong_limit_tuple_is_impossible_against_the_complete_page_bag() {
    for dialect in canonical_dialects() {
        let bundle = analyze(LIMIT, LIMIT, dialect);
        let wrong = page_goal(
            &bundle,
            &[
                (
                    [ConstraintValue::Integer(1), ConstraintValue::Integer(10)],
                    1,
                ),
                (
                    [ConstraintValue::Integer(1), ConstraintValue::Integer(30)],
                    1,
                ),
            ],
        );
        let proof = physical_single_tuple_histogram_plan(&bundle, &source_l(), &wrong);
        let PhysicalSingleTupleProof::Impossible { reason } = proof else {
            panic!("{dialect}: wrong page tuple must be impossible, got {proof:?}");
        };
        assert!(
            reason
                .contains("requested tuple histogram contradicts the complete page or QUALIFY bag"),
            "{dialect}: {reason}"
        );
    }
}

#[test]
fn qualify_with_implicit_null_ordering_stays_residual() {
    for dialect in canonical_dialects() {
        let bundle = analyze(QUALIFY, QUALIFY, dialect);
        let goal = page_goal(
            &bundle,
            &[
                (
                    [ConstraintValue::Integer(1), ConstraintValue::Integer(10)],
                    1,
                ),
                (
                    [ConstraintValue::Integer(2), ConstraintValue::Integer(30)],
                    1,
                ),
                ([ConstraintValue::Null, ConstraintValue::Integer(40)], 1),
            ],
        );
        let proof = physical_single_tuple_histogram_plan(&bundle, &source_l(), &goal);
        let PhysicalSingleTupleProof::Residual { reason } = proof else {
            panic!("{dialect}: implicit NULL ordering must not be promoted to exact: {proof:?}");
        };
        assert!(
            reason.contains("rank query has no supported ranking function"),
            "{dialect}: unexpected residual reason: {reason}"
        );
    }
}

#[test]
fn native_duckdb_replays_join_window_set_and_page_bags() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE l(id VARCHAR, k INTEGER, v INTEGER);
         CREATE TABLE r(id VARCHAR, k INTEGER, v INTEGER);
         INSERT INTO l VALUES ('l0',1,10),('l1',1,20),('l2',2,30),('l3',NULL,40);
         INSERT INTO r VALUES ('r0',1,10),('r1',1,20);",
    )
    .unwrap();
    let joined: Vec<(Option<i64>, i64)> = db
        .prepare(JOIN_GE)
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(joined, vec![(Some(1), 4)]);
    let mut window = db.prepare(&format!("{WINDOW} ORDER BY id")).unwrap();
    let window_rows = window
        .query_map([], |row| {
            Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, i64>(1)?))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        window_rows,
        vec![(Some(1), 2), (Some(1), 2), (Some(2), 1), (None, 1)]
    );
    let mut set = db
        .prepare(SET)
        .unwrap()
        .query_map([], |row| row.get::<_, i64>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    set.sort();
    assert_eq!(set, vec![10, 10, 20, 20, 30, 40]);
    let mut page = db
        .prepare(LIMIT)
        .unwrap()
        .query_map([], |row| {
            Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, i64>(1)?))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    page.sort();
    assert_eq!(page, vec![(Some(1), 10), (Some(1), 20), (Some(2), 30)]);
    let mut offset = db
        .prepare(LIMIT_OFFSET)
        .unwrap()
        .query_map([], |row| {
            Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, i64>(1)?))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    offset.sort();
    assert_eq!(offset, vec![(Some(1), 20), (Some(2), 30)]);
    let mut qualify = db
        .prepare(QUALIFY)
        .unwrap()
        .query_map([], |row| {
            Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, i64>(1)?))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    qualify.sort();
    assert_eq!(
        qualify,
        vec![(None, 40), (Some(1), 10), (Some(2), 30)],
        "native DuckDB outcome is diagnostic only; the parent proof stays Residual"
    );
}
