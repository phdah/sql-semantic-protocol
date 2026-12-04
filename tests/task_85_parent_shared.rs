//! TASK-85 parent closure: two terminal goals share one complete physical source.
//! Fixtures, expected bags and expectations are read from the parent freeze; the
//! parent fixture adds NULL, duplicates and a conflicting/DISTINCT/opaque goal on
//! top of the merged TASK-166 child evidence.

mod common;

#[path = "common/dialects.rs"]
mod dialects;

#[path = "common/task_85_freeze.rs"]
mod task_85_freeze;

#[path = "common/task_85_output.rs"]
mod task_85_output;

use dialects::canonical_dialects;
use duckdb::Connection;
use serde_json::Value;
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, dialect_from_name, physical_joint_distribution_plan,
    AnalysisBundle, ConfiguredSqlInput, ConstraintValue, OutcomeGoal, OutputDistribution,
    RelationCatalog, RelationSchema, SchemaColumn, SqlInput, WitnessDirection, WitnessObligation,
};
use task_85_freeze::case;
use task_85_output::distribution;

fn goals(bundle: &AnalysisBundle, terminals: &[Value]) -> Vec<OutcomeGoal> {
    terminals
        .iter()
        .enumerate()
        .map(|(index, terminal)| {
            let column = terminal["column"].as_str().expect("frozen terminal column");
            let entries = terminal["histogram"]
                .as_array()
                .expect("frozen terminal histogram");
            let distributions = if entries.is_empty() {
                Vec::new()
            } else {
                vec![distribution(column, &terminal["histogram"])]
            };
            OutcomeGoal::new(
                bundle.layers()[index].id(),
                Some(terminal["rows"].as_u64().expect("frozen terminal rows")),
                None,
                distributions,
            )
            .unwrap()
        })
        .collect()
}

fn terminal_sql(terminals: &Value) -> Vec<&str> {
    terminals
        .as_array()
        .expect("frozen terminals")
        .iter()
        .map(|terminal| terminal["sql"].as_str().expect("frozen terminal SQL"))
        .collect()
}

fn analyze(case: &Value, statements: &[&str], dialect: &str, typed: bool) -> AnalysisBundle {
    let source = &case["source"];
    let schemas = if typed {
        vec![RelationSchema::new(
            source["relation"].as_str().expect("frozen relation"),
            vec![SchemaColumn::from_sql_type(
                source["column"].as_str().expect("frozen column"),
                source["sql_type"].as_str().expect("frozen SQL type"),
                "postgresql",
            )
            .unwrap()],
        )
        .unwrap()]
    } else {
        Vec::new()
    };
    let catalog = RelationCatalog::from_schemas(&schemas).unwrap();
    let parser = dialect_from_name(dialect).unwrap();
    let sources = statements
        .iter()
        .map(|sql| SqlInput::inline(*sql))
        .collect::<Vec<_>>();
    let ids = (0..sources.len())
        .map(|index| format!("task-85-parent-{index}"))
        .collect::<Vec<_>>();
    let configured = sources
        .iter()
        .zip(&ids)
        .map(|(source, id)| ConfiguredSqlInput::new(id, source, dialect, parser.as_ref()))
        .collect::<Vec<_>>();
    analyze_configured_inputs_with_catalog(&configured, &catalog).unwrap()
}

#[test]
fn shared_source_proves_two_exact_terminals_across_thirteen_dialects() {
    let fixture = case("85-PARENT-SHARED-P");
    let terminals = fixture["terminals"].as_array().expect("frozen terminals");
    assert_eq!(
        fixture["terminal_goal_order_independent"].as_bool(),
        Some(true),
        "the freeze must record the terminal-goal order property"
    );
    let statements = terminal_sql(&fixture["terminals"]);
    for dialect in canonical_dialects() {
        let bundle = analyze(&fixture, &statements, dialect, true);
        let targets = goals(&bundle, terminals);
        let witness = physical_joint_distribution_plan(&bundle, &targets);
        let WitnessDirection::Feasible(cases) = &witness else {
            panic!("{dialect}: expected exact shared-source proof, got {witness:?}");
        };
        assert_eq!(cases.len(), 1, "{dialect}");
        let obligations = cases[0].obligations();
        let source = obligations
            .iter()
            .filter_map(|obligation| match obligation {
                WitnessObligation::OperatorPopulation {
                    witness:
                        sql_semantic_protocol::OutcomeWitness::SourceRows {
                            relation,
                            rows,
                            columns,
                        },
                } => Some((relation, rows, columns)),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(source.len(), 1, "{dialect}");
        assert_eq!(
            source[0].0.as_str(),
            fixture["source"]["relation"].as_str().unwrap(),
            "{dialect}"
        );
        assert_eq!(
            *source[0].1,
            fixture["statistics"]["rows"].as_u64().unwrap(),
            "{dialect}"
        );
        assert_eq!(source[0].2.len(), 1, "{dialect}");
        assert_eq!(
            source[0].2[0].column(),
            fixture["source"]["column"].as_str().unwrap(),
            "{dialect}"
        );
        assert_eq!(
            source[0].2[0].values(),
            targets[0].distributions()[0].values(),
            "{dialect}: source and whole histogram must be one bag"
        );
        assert_eq!(
            obligations
                .iter()
                .filter(|item| matches!(item, WitnessObligation::OutputRows { .. }))
                .count(),
            2,
            "{dialect}"
        );

        let reversed = targets.iter().rev().cloned().collect::<Vec<_>>();
        assert_eq!(
            physical_joint_distribution_plan(&bundle, &reversed),
            witness,
            "{dialect}: terminal order must not change the shared assignment"
        );
    }
}

#[test]
fn complete_histogram_exposes_duplicates_null_fraction_and_typed_bounds() {
    let fixture = case("85-PARENT-SHARED-P");
    let terminal = &fixture["terminals"][0];
    let expected = &fixture["statistics"];
    let statements = terminal_sql(&fixture["terminals"]);
    let bundle = analyze(&fixture, &statements, "postgresql", true);
    let targets = goals(
        &bundle,
        fixture["terminals"].as_array().expect("frozen terminals"),
    );
    let witness = physical_joint_distribution_plan(&bundle, &targets);
    let WitnessDirection::Feasible(cases) = &witness else {
        panic!("expected an exact shared-source proof, got {witness:?}");
    };
    let source = cases[0]
        .obligations()
        .iter()
        .find_map(|obligation| match obligation {
            WitnessObligation::OperatorPopulation {
                witness: sql_semantic_protocol::OutcomeWitness::SourceRows { columns, .. },
            } => columns.first(),
            _ => None,
        })
        .expect("analyzer-derived source histogram");
    let expected_distribution = distribution(
        terminal["column"].as_str().expect("frozen column"),
        &terminal["histogram"],
    );
    let derived = OutputDistribution::new(source.column(), source.values().to_vec()).unwrap();
    assert_eq!(
        derived.values(),
        expected_distribution.values(),
        "the analyzer source histogram must equal the frozen histogram"
    );
    let statistics = derived.statistics().unwrap();
    assert_eq!(statistics.rows(), expected["rows"].as_u64().unwrap());
    assert_eq!(
        statistics.distinct_non_null(),
        expected["distinct_non_null"].as_u64().unwrap()
    );
    assert_eq!(
        statistics.null_rows(),
        expected["null_rows"].as_u64().unwrap()
    );
    assert_eq!(
        statistics.duplicate_rows(),
        expected["duplicate_rows"].as_u64().unwrap()
    );
    let fraction = statistics.null_fraction().unwrap();
    assert_eq!(
        (fraction.numerator(), fraction.denominator()),
        (
            expected["null_fraction"]["numerator"].as_u64().unwrap(),
            expected["null_fraction"]["denominator"].as_u64().unwrap()
        )
    );
    let values = derived
        .values()
        .iter()
        .filter_map(|entry| match entry.value() {
            ConstraintValue::Integer(value) => Some(*value),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        values.iter().min().copied(),
        Some(expected["non_null_lower"].as_i64().unwrap())
    );
    assert_eq!(
        values.iter().max().copied(),
        Some(expected["non_null_upper"].as_i64().unwrap())
    );
    assert_eq!(
        derived
            .values()
            .iter()
            .any(|entry| matches!(entry.value(), ConstraintValue::Null)),
        expected["nullable"].as_bool().unwrap()
    );
}

#[test]
fn conflicting_filtered_goal_is_impossible_and_distinct_goal_is_unsatisfiable() {
    let fixture = case("85-PARENT-SHARED-N");
    let conflict_terminals = fixture["conflict_terminals"]
        .as_array()
        .expect("frozen conflict terminals");
    let statements = terminal_sql(&fixture["conflict_terminals"]);
    for dialect in canonical_dialects() {
        let bundle = analyze(&fixture, &statements, dialect, true);
        let conflict = goals(&bundle, conflict_terminals);
        assert_eq!(
            physical_joint_distribution_plan(&bundle, &conflict),
            WitnessDirection::Impossible,
            "{dialect}: WHERE k = 1 cannot emit two k = 2 rows"
        );

        let distinct_sql = fixture["distinct"]["sql"].as_str().unwrap();
        let mut distinct = analyze(&fixture, &[distinct_sql], dialect, true);
        distinct
            .set_outcome_goals(&[OutcomeGoal::new(
                distinct.layers()[0].id(),
                Some(fixture["distinct"]["rows"].as_u64().unwrap()),
                None,
                vec![distribution(
                    fixture["distinct"]["column"].as_str().unwrap(),
                    &fixture["distinct"]["histogram"],
                )],
            )
            .unwrap()])
            .unwrap();
        let result = &distinct.outcome_goals()[0];
        assert_eq!(
            result.status(),
            sql_semantic_protocol::OutcomeGoalStatus::Unsatisfiable,
            "{dialect}"
        );
        assert!(
            result
                .reason()
                .contains(fixture["distinct"]["reason_contains"].as_str().unwrap()),
            "{dialect}: {}",
            result.reason()
        );
    }
}

#[test]
fn opaque_filter_is_residual_without_a_fabricated_source_or_terminal() {
    let fixture = case("85-PARENT-SHARED-R");
    let terminals = fixture["terminals"].as_array().expect("frozen terminals");
    let statements = terminal_sql(&fixture["terminals"]);
    for dialect in canonical_dialects() {
        let bundle = analyze(&fixture, &statements, dialect, true);
        let witness = physical_joint_distribution_plan(&bundle, &goals(&bundle, terminals));
        let WitnessDirection::Residual { reason } = &witness else {
            panic!("{dialect}: opaque filter must fail closed, got {witness:?}");
        };
        assert!(
            reason.contains(
                fixture["expected_reason_contains"]
                    .as_str()
                    .expect("frozen residual reason")
            ),
            "{dialect}: {reason}"
        );
    }
}

#[test]
fn untyped_source_is_residual_for_the_same_shared_fixture() {
    let fixture = case("85-PARENT-SHARED-P");
    let statements = terminal_sql(&fixture["terminals"]);
    let bundle = analyze(&fixture, &statements, "postgresql", false);
    let targets = goals(
        &bundle,
        fixture["terminals"].as_array().expect("frozen terminals"),
    );
    let witness = physical_joint_distribution_plan(&bundle, &targets);
    assert!(matches!(witness, WitnessDirection::Residual { .. }));
}

fn sql_literal(value: &Value) -> String {
    if value.is_null() {
        "NULL".to_string()
    } else {
        value
            .as_i64()
            .expect("frozen INTEGER source row")
            .to_string()
    }
}

fn native_value(value: &Value) -> Option<i64> {
    if value.is_null() {
        None
    } else {
        Some(value.as_i64().expect("frozen native INTEGER value"))
    }
}

#[test]
fn native_duckdb_observes_the_complete_whole_and_filtered_bags() {
    let fixture = case("85-PARENT-SHARED-P");
    let source = &fixture["source"];
    let relation = source["relation"].as_str().unwrap();
    let column = source["column"].as_str().unwrap();
    let sql_type = source["sql_type"].as_str().unwrap();
    let values = source["rows"]
        .as_array()
        .expect("frozen source rows")
        .iter()
        .map(|value| format!("({})", sql_literal(value)))
        .collect::<Vec<_>>()
        .join(",");
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(&format!(
        "CREATE TABLE {relation}({column} {sql_type}); INSERT INTO {relation} VALUES {values};"
    ))
    .unwrap();

    let native_bags = &fixture["native_bags"];
    for terminal in fixture["terminals"].as_array().expect("frozen terminals") {
        let sql = terminal["sql"].as_str().expect("frozen terminal SQL");
        let mut actual = db
            .prepare(sql)
            .unwrap()
            .query_map([], |row| row.get::<_, Option<i64>>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        actual.sort();
        let mut expected = native_bags[terminal["id"].as_str().unwrap()]
            .as_array()
            .expect("frozen native bag")
            .iter()
            .map(native_value)
            .collect::<Vec<_>>();
        expected.sort();
        assert_eq!(actual, expected, "{sql}");
    }

    let expected = &fixture["statistics"];
    let (rows, distinct, nulls): (i64, i64, i64) = db
        .query_row(
            &format!(
                "SELECT COUNT(*), COUNT(DISTINCT {column}), COUNT(*) FILTER (WHERE {column} IS NULL) FROM {relation}"
            ),
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        (
            u64::try_from(rows).unwrap(),
            u64::try_from(distinct).unwrap(),
            u64::try_from(nulls).unwrap()
        ),
        (
            expected["rows"].as_u64().unwrap(),
            expected["distinct_non_null"].as_u64().unwrap(),
            expected["null_rows"].as_u64().unwrap()
        )
    );
}
