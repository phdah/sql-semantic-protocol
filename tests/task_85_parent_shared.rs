//! TASK-85 parent closure: two terminal goals share one complete physical source.
//! The parent fixture adds NULL, duplicates and a conflicting/DISTINCT/opaque goal
//! on top of the merged TASK-166 child evidence.

mod common;

use common::DIALECTS;
use duckdb::Connection;
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, dialect_from_name, physical_joint_distribution_plan,
    AnalysisBundle, ConfiguredSqlInput, ConstraintValue, OutcomeGoal, OutcomeGoalStatus,
    OutputDistribution, OutputValueCount, RelationCatalog, RelationSchema, SchemaColumn, SqlInput,
    WitnessDirection, WitnessObligation,
};

const SHARED: [&str; 2] = [
    "SELECT k AS whole FROM t",
    "SELECT k AS filtered FROM t WHERE k = 1",
];

fn canonical_dialects() -> impl Iterator<Item = &'static str> {
    DIALECTS
        .iter()
        .copied()
        .filter(|dialect| *dialect != "postgres")
}

fn analyze(statements: &[&str], dialect: &str, typed: bool) -> AnalysisBundle {
    let schemas = if typed {
        vec![RelationSchema::new(
            "t",
            vec![SchemaColumn::from_sql_type("k", "INTEGER", "postgresql").unwrap()],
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

fn histogram(column: &str, items: &[(ConstraintValue, u64)]) -> OutputDistribution {
    OutputDistribution::new(
        column,
        items
            .iter()
            .map(|(value, rows)| OutputValueCount::new(value.clone(), *rows))
            .collect(),
    )
    .unwrap()
}

fn shared_histogram() -> [(ConstraintValue, u64); 3] {
    [
        (ConstraintValue::Integer(1), 2),
        (ConstraintValue::Integer(2), 1),
        (ConstraintValue::Null, 1),
    ]
}

fn goals(bundle: &AnalysisBundle, filtered: Option<&[(ConstraintValue, u64)]>) -> Vec<OutcomeGoal> {
    let whole = shared_histogram();
    vec![
        OutcomeGoal::new(
            bundle.layers()[0].id(),
            Some(4),
            None,
            vec![histogram("whole", &whole)],
        )
        .unwrap(),
        OutcomeGoal::new(
            bundle.layers()[1].id(),
            Some(2),
            None,
            filtered
                .map(|values| vec![histogram("filtered", values)])
                .unwrap_or_default(),
        )
        .unwrap(),
    ]
}

#[test]
fn shared_source_proves_two_exact_terminals_across_thirteen_dialects() {
    for dialect in canonical_dialects() {
        let bundle = analyze(&SHARED, dialect, true);
        let targets = goals(&bundle, Some(&[(ConstraintValue::Integer(1), 2)]));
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
        assert_eq!((source[0].0.as_str(), *source[0].1), ("t", 4), "{dialect}");
        assert_eq!(source[0].2.len(), 1, "{dialect}");
        assert_eq!(source[0].2[0].column(), "k", "{dialect}");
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
fn complete_histogram_exposes_duplicates_null_fraction_and_typed_domain() {
    let distribution = histogram("whole", &shared_histogram());
    let statistics = distribution.statistics().unwrap();
    assert_eq!(statistics.rows(), 4);
    assert_eq!(statistics.distinct_non_null(), 2);
    assert_eq!(statistics.null_rows(), 1);
    assert_eq!(statistics.duplicate_rows(), 1);
    let fraction = statistics.null_fraction().unwrap();
    assert_eq!((fraction.numerator(), fraction.denominator()), (1, 4));
    let values = distribution
        .values()
        .iter()
        .filter_map(|entry| match entry.value() {
            ConstraintValue::Integer(value) => Some(*value),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(values.iter().min(), Some(&1));
    assert_eq!(values.iter().max(), Some(&2));
    assert!(distribution
        .values()
        .iter()
        .any(|entry| matches!(entry.value(), ConstraintValue::Null)));
}

#[test]
fn conflicting_filtered_goal_is_impossible_and_distinct_goal_is_unsatisfiable() {
    for dialect in canonical_dialects() {
        let bundle = analyze(&SHARED, dialect, true);
        let conflict = goals(&bundle, Some(&[(ConstraintValue::Integer(2), 2)]));
        assert_eq!(
            physical_joint_distribution_plan(&bundle, &conflict),
            WitnessDirection::Impossible,
            "{dialect}: WHERE k = 1 cannot emit two k = 2 rows"
        );

        let mut distinct = analyze(&["SELECT DISTINCT k FROM t"], dialect, true);
        distinct
            .set_outcome_goals(&[OutcomeGoal::new(
                distinct.layers()[0].id(),
                Some(2),
                None,
                vec![histogram("k", &[(ConstraintValue::Integer(1), 2)])],
            )
            .unwrap()])
            .unwrap();
        let result = &distinct.outcome_goals()[0];
        assert_eq!(
            result.status(),
            OutcomeGoalStatus::Unsatisfiable,
            "{dialect}"
        );
        assert!(
            result
                .reason()
                .contains("DISTINCT permits at most one row per value, including NULL"),
            "{dialect}: {}",
            result.reason()
        );
    }
}

#[test]
fn opaque_filter_is_residual_without_a_fabricated_source_or_terminal() {
    for dialect in canonical_dialects() {
        let bundle = analyze(
            &[
                "SELECT k AS whole FROM t",
                "SELECT k AS filtered FROM t WHERE opaque(k)",
            ],
            dialect,
            true,
        );
        let witness = physical_joint_distribution_plan(&bundle, &goals(&bundle, None));
        let WitnessDirection::Residual { reason } = &witness else {
            panic!("{dialect}: opaque filter must fail closed, got {witness:?}");
        };
        assert!(
            reason.contains("non_invertible_transformation"),
            "{dialect}: {reason}"
        );
    }
}

#[test]
fn untyped_source_is_residual_for_the_same_shared_fixture() {
    let bundle = analyze(&SHARED, "postgresql", false);
    let witness = physical_joint_distribution_plan(
        &bundle,
        &goals(&bundle, Some(&[(ConstraintValue::Integer(1), 2)])),
    );
    assert!(matches!(witness, WitnessDirection::Residual { .. }));
}

#[test]
fn native_duckdb_observes_the_complete_whole_and_filtered_bags() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE t(k INTEGER); INSERT INTO t VALUES (1), (1), (2), (NULL);")
        .unwrap();
    for (sql, expected) in [
        (
            "SELECT k FROM t ORDER BY k NULLS LAST",
            vec![Some(1_i64), Some(1), Some(2), None],
        ),
        (
            "SELECT k FROM t WHERE k = 1 ORDER BY k",
            vec![Some(1_i64), Some(1)],
        ),
    ] {
        let mut statement = db.prepare(sql).unwrap();
        let actual = statement
            .query_map([], |row| row.get::<_, Option<i64>>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(actual, expected, "{sql}");
    }
    let (rows, distinct, nulls): (i64, i64, i64) = db
        .query_row(
            "SELECT COUNT(*), COUNT(DISTINCT k), COUNT(*) FILTER (WHERE k IS NULL) FROM t",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!((rows, distinct, nulls), (4, 2, 1));
}
