//! TASK-85 parent closure: cross-operator terminals over one complete physical
//! assignment. Fixtures, expected bags and domains are read from the parent
//! freeze; native DuckDB bags remain independent of the proof implementation.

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
    analyze_configured_inputs_with_catalog, dialect_from_name, physical_joint_terminal_bag_plan,
    physical_joint_tuple_histogram_plan, physical_single_tuple_histogram_plan, AnalysisBundle,
    ConfiguredSqlInput, ConstraintEnforcement, ConstraintEvidence, ConstraintProvenance,
    ConstraintSourceKind, LiteralValue, OutcomeGoal, OutputDistribution, PhysicalJointOtherExact,
    PhysicalJointTerminalProof, PhysicalPageRow, PhysicalSetColumnDomain, PhysicalSingleTupleExact,
    PhysicalSingleTupleProof, PhysicalTupleBucket, PhysicalTupleHistogramGoal, PhysicalWriteRow,
    PhysicalWriteState, RelationCatalog, RelationConstraint, RelationConstraintSet, RelationSchema,
    SchemaColumn, SqlInput, ValueDomain,
};
use std::collections::{BTreeMap, BTreeSet};
use task_85_freeze::case;
use task_85_output::{constraint_value, distribution};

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

fn literal(value: &Value) -> LiteralValue {
    match value {
        Value::Null => LiteralValue::Null,
        Value::Number(number) => LiteralValue::Number(number.to_string()),
        Value::String(text) => LiteralValue::Text(text.clone()),
        Value::Bool(flag) => LiteralValue::Boolean(*flag),
        other => panic!("unsupported frozen literal {other}"),
    }
}

fn record(value: &Value) -> BTreeMap<String, LiteralValue> {
    value
        .as_object()
        .expect("frozen row object")
        .iter()
        .map(|(name, value)| (name.clone(), literal(value)))
        .collect()
}

fn records(value: &Value) -> Vec<BTreeMap<String, LiteralValue>> {
    value
        .as_array()
        .expect("frozen row array")
        .iter()
        .map(record)
        .collect()
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("frozen string array")
        .iter()
        .map(|item| item.as_str().expect("frozen string").to_string())
        .collect()
}

fn state_at(rows: &Value, relation: &str) -> PhysicalWriteState {
    PhysicalWriteState::new(
        relation,
        rows.as_array()
            .expect("frozen relation rows")
            .iter()
            .map(|row| PhysicalWriteRow::new(record(row)).unwrap())
            .collect(),
    )
    .unwrap()
}

fn sources_at(root: &Value, relations: &[&str]) -> Vec<PhysicalWriteState> {
    relations
        .iter()
        .map(|relation| state_at(&root[*relation], relation))
        .collect()
}

fn sources(fixture: &Value, relations: &[&str]) -> Vec<PhysicalWriteState> {
    sources_at(&fixture["sources"], relations)
}

fn violating_sources(fixture: &Value, relations: &[&str]) -> Vec<PhysicalWriteState> {
    sources_at(&fixture["violating_sources"], relations)
}

fn constraint_evidence() -> Vec<ConstraintEvidence> {
    vec![ConstraintEvidence::new(
        ConstraintProvenance::new(
            ConstraintSourceKind::ExternalMetadata,
            "task-85-parent-freeze",
        )
        .expect("frozen constraint provenance"),
        ConstraintEnforcement::Enforced,
    )]
}

fn enforced_constraint_sets(fixture: &Value) -> Vec<RelationConstraintSet> {
    let mut by_relation = BTreeMap::<String, Vec<RelationConstraint>>::new();
    for spec in fixture["enforced_constraints"]
        .as_array()
        .expect("frozen enforced constraints")
    {
        let relation = spec["relation"]
            .as_str()
            .expect("frozen constraint relation");
        let column = spec["column"].as_str().expect("frozen constraint column");
        let constraint = match spec["kind"].as_str().expect("frozen constraint kind") {
            "not_null" => RelationConstraint::not_null(column, constraint_evidence())
                .expect("valid frozen NOT NULL constraint"),
            other => panic!("unsupported frozen constraint kind {other}"),
        };
        by_relation
            .entry(relation.to_string())
            .or_default()
            .push(constraint);
    }
    by_relation
        .into_iter()
        .map(|(relation, constraints)| {
            RelationConstraintSet::new(relation, constraints).expect("valid frozen constraint set")
        })
        .collect()
}

fn histograms(value: &Value) -> Vec<OutputDistribution> {
    value
        .as_object()
        .expect("frozen histogram column map")
        .iter()
        .map(|(column, entries)| distribution(column, entries))
        .collect()
}

fn terminal_layer<'a>(bundle: &'a AnalysisBundle, terminal: &str) -> &'a str {
    match terminal {
        "join" => bundle.layers()[0].id(),
        "window" | "set" => bundle.layers()[1].id(),
        other => panic!("unknown frozen terminal {other}"),
    }
}

fn goals(bundle: &AnalysisBundle, fixture: &Value) -> Vec<OutcomeGoal> {
    fixture["goals"]
        .as_array()
        .expect("frozen goals")
        .iter()
        .map(|goal| {
            OutcomeGoal::new(
                terminal_layer(
                    bundle,
                    goal["terminal"].as_str().expect("frozen terminal name"),
                ),
                Some(goal["rows"].as_u64().expect("frozen goal rows")),
                goal["groups"].as_u64(),
                histograms(&goal["histogram"]),
            )
            .unwrap()
        })
        .collect()
}

fn tuple_goal_parts(
    layer_id: &str,
    columns: &Value,
    buckets: &Value,
) -> PhysicalTupleHistogramGoal {
    PhysicalTupleHistogramGoal::new(
        layer_id,
        strings(columns),
        buckets
            .as_array()
            .expect("frozen tuple buckets")
            .iter()
            .map(|bucket| {
                PhysicalTupleBucket::new(
                    bucket["values"]
                        .as_array()
                        .expect("frozen tuple values")
                        .iter()
                        .map(constraint_value)
                        .collect(),
                    bucket["rows"].as_u64().expect("frozen bucket rows"),
                )
            })
            .collect(),
    )
    .unwrap()
}

fn tuple_goal(bundle: &AnalysisBundle, spec: &Value) -> PhysicalTupleHistogramGoal {
    tuple_goal_parts(
        terminal_layer(
            bundle,
            spec["terminal"].as_str().expect("frozen terminal name"),
        ),
        &spec["columns"],
        &spec["buckets"],
    )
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

fn expected_domain_set(domain: &Value) -> BTreeSet<String> {
    domain["values"]
        .as_array()
        .expect("frozen domain values")
        .iter()
        .map(|value| format!("{:?}", literal(value)))
        .collect()
}

fn assert_value_domain(domain: &ValueDomain, expected: &Value, context: &str) {
    let (values, nullable) = domain_values(domain);
    assert_eq!(values, expected_domain_set(expected), "{context}");
    assert_eq!(
        nullable,
        Some(expected["nullable"].as_bool().expect("frozen nullable")),
        "{context}"
    );
}

fn assert_set_column_domain(domain: &PhysicalSetColumnDomain, expected: &Value, context: &str) {
    let finite = expected["values"]
        .as_array()
        .expect("frozen domain values")
        .iter()
        .filter_map(Value::as_i64)
        .map(i128::from)
        .collect::<Vec<_>>();
    assert_eq!(domain.values, finite, "{context}");
    assert_eq!(
        domain.contains_null,
        expected["nullable"].as_bool().expect("frozen nullable"),
        "{context}"
    );
    let bounds = finite
        .first()
        .zip(finite.last())
        .map(|(lower, upper)| (*lower, *upper));
    assert_eq!(domain.bounds(), bounds, "{context}");
}

fn value_key(value: &Value) -> String {
    if value.is_null() {
        "NULL".to_string()
    } else {
        value.to_string()
    }
}

fn marginal_counts(columns: &Value, buckets: &Value) -> BTreeMap<String, BTreeMap<String, u64>> {
    let names = strings(columns);
    let mut counts = names
        .iter()
        .map(|column| (column.clone(), BTreeMap::new()))
        .collect::<BTreeMap<_, BTreeMap<String, u64>>>();
    for bucket in buckets.as_array().expect("frozen tuple buckets") {
        let rows = bucket["rows"].as_u64().expect("frozen bucket rows");
        for (column, value) in names
            .iter()
            .zip(bucket["values"].as_array().expect("frozen tuple values"))
        {
            *counts
                .get_mut(column)
                .expect("known marginal column")
                .entry(value_key(value))
                .or_default() += rows;
        }
    }
    counts
}

fn expected_marginals(marginals: &Value) -> BTreeMap<String, BTreeMap<String, u64>> {
    marginals
        .as_object()
        .expect("frozen marginals")
        .iter()
        .map(|(column, entries)| {
            (
                column.clone(),
                entries
                    .as_array()
                    .expect("frozen marginal entries")
                    .iter()
                    .map(|entry| {
                        (
                            value_key(&entry["value"]),
                            entry["rows"].as_u64().expect("frozen marginal rows"),
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

fn row_ids(rows: &[PhysicalPageRow], survives: bool) -> Vec<String> {
    rows.iter()
        .filter(|row| row.survives == survives)
        .map(|row| row.source_row_id.clone())
        .collect()
}

#[test]
fn join_group_and_window_use_one_closed_assignment_for_thirteen_dialects() {
    let fixture = case("85-PARENT-JOIN-P");
    let expected = &fixture["expected"];
    let join_sql = fixture["join_sql"].as_str().expect("frozen join SQL");
    let other_sql = fixture["other_sql"].as_str().expect("frozen other SQL");
    for dialect in canonical_dialects() {
        let bundle = analyze(join_sql, other_sql, dialect);
        let goals = goals(&bundle, &fixture);
        let proof =
            physical_joint_terminal_bag_plan(&bundle, &goals, &sources(&fixture, &["l", "r"]));
        let PhysicalJointTerminalProof::Exact(exact) = proof else {
            panic!("{dialect}: expected exact join/window assignment, got {proof:?}");
        };
        assert_eq!(exact.sources.len(), 2, "{dialect}");
        assert_eq!(
            u64::try_from(exact.grouped.selected.len()).unwrap(),
            expected["selected_pairs"].as_u64().unwrap(),
            "{dialect}"
        );
        assert_eq!(
            u64::try_from(exact.grouped.rejected.len()).unwrap(),
            expected["rejected_pairs"].as_u64().unwrap(),
            "{dialect}"
        );
        assert_eq!(
            exact.grouped.terminal,
            records(&expected["grouped_terminal"]),
            "{dialect}"
        );
        let PhysicalJointOtherExact::Window(window) = &exact.other else {
            panic!("{dialect}: second terminal must be a window");
        };
        assert_eq!(
            normalized(&window.terminal),
            normalized(&records(&expected["window_terminal"])),
            "{dialect}"
        );
        for (column, domain) in expected["domains"]["grouped"]
            .as_object()
            .expect("frozen grouped domains")
        {
            assert_value_domain(
                &exact.grouped.terminal_domains[column.as_str()],
                domain,
                &format!("{dialect}: grouped {column} domain"),
            );
        }
        for (column, domain) in expected["domains"]["window"]
            .as_object()
            .expect("frozen window domains")
        {
            assert_value_domain(
                &window.terminal_domains[column.as_str()],
                domain,
                &format!("{dialect}: window {column} domain"),
            );
        }
    }
}

#[test]
fn reversed_source_assignment_proves_the_same_join_window_result() {
    let fixture = case("85-PARENT-JOIN-P");
    let join_sql = fixture["join_sql"].as_str().expect("frozen join SQL");
    let other_sql = fixture["other_sql"].as_str().expect("frozen other SQL");
    for dialect in canonical_dialects() {
        let bundle = analyze(join_sql, other_sql, dialect);
        let goals = goals(&bundle, &fixture);
        let forward =
            physical_joint_terminal_bag_plan(&bundle, &goals, &sources(&fixture, &["l", "r"]));
        let mut reversed_assignment = sources(&fixture, &["l", "r"]);
        reversed_assignment.reverse();
        assert_eq!(
            physical_joint_terminal_bag_plan(&bundle, &goals, &reversed_assignment),
            forward,
            "{dialect}: source snapshot order must not change the assignment"
        );
    }
}

#[test]
fn contradictory_join_count_is_impossible_without_a_terminal_bag() {
    let fixture = case("85-PARENT-JOIN-N");
    let join_sql = fixture["join_sql"].as_str().expect("frozen join SQL");
    let other_sql = fixture["other_sql"].as_str().expect("frozen other SQL");
    let reason_contains = fixture["expected_reason_contains"]
        .as_str()
        .expect("frozen reason");
    for dialect in canonical_dialects() {
        let bundle = analyze(join_sql, other_sql, dialect);
        let goals = goals(&bundle, &fixture);
        let proof =
            physical_joint_terminal_bag_plan(&bundle, &goals, &sources(&fixture, &["l", "r"]));
        let PhysicalJointTerminalProof::Impossible { reason } = proof else {
            panic!("{dialect}: n = 5 must contradict the complete bags, got {proof:?}");
        };
        assert!(reason.contains(reason_contains), "{dialect}: {reason}");
    }
}

#[test]
fn join_and_union_all_share_the_same_two_source_bags() {
    let fixture = case("85-PARENT-SET-P");
    let expected = &fixture["expected"];
    assert_eq!(
        expected["snapshot_order_independent"].as_bool(),
        Some(true),
        "the freeze must record the source-order property"
    );
    let join_sql = fixture["join_sql"].as_str().expect("frozen join SQL");
    let other_sql = fixture["other_sql"].as_str().expect("frozen other SQL");
    for dialect in canonical_dialects() {
        let bundle = analyze(join_sql, other_sql, dialect);
        let goals = goals(&bundle, &fixture);
        let assignment = sources(&fixture, &["l", "r"]);
        let forward = physical_joint_terminal_bag_plan(&bundle, &goals, &assignment);
        let PhysicalJointTerminalProof::Exact(exact) = &forward else {
            panic!("{dialect}: expected exact join/set assignment, got {forward:?}");
        };
        assert_eq!(
            u64::try_from(exact.grouped.selected.len()).unwrap(),
            expected["selected_pairs"].as_u64().unwrap(),
            "{dialect}"
        );
        assert_eq!(
            u64::try_from(exact.grouped.rejected.len()).unwrap(),
            expected["rejected_pairs"].as_u64().unwrap(),
            "{dialect}"
        );
        let PhysicalJointOtherExact::Set(set) = &exact.other else {
            panic!("{dialect}: second terminal must be a set");
        };
        assert_eq!(
            normalized(&set.terminal),
            normalized(&records(&expected["set_terminal"])),
            "{dialect}"
        );
        assert_set_column_domain(
            &set.terminal_domains[0],
            &expected["domains"]["v"],
            &format!("{dialect}: set v domain"),
        );
        let mut reversed_assignment = assignment;
        reversed_assignment.reverse();
        assert_eq!(
            physical_joint_terminal_bag_plan(&bundle, &goals, &reversed_assignment),
            forward,
            "{dialect}: source snapshot order must not change the set assignment"
        );
    }
}

#[test]
fn join_and_union_distinct_share_the_same_two_source_bags() {
    let fixture = case("85-PARENT-SET-D");
    let expected = &fixture["expected"];
    assert_eq!(
        fixture["set_quantifier"].as_str(),
        Some("distinct"),
        "the freeze must name the set quantifier under test"
    );
    assert_eq!(
        expected["snapshot_order_independent"].as_bool(),
        Some(true),
        "the freeze must record the source-order property"
    );
    let join_sql = fixture["join_sql"].as_str().expect("frozen join SQL");
    let other_sql = fixture["other_sql"].as_str().expect("frozen set SQL");
    for dialect in canonical_dialects() {
        let bundle = analyze(join_sql, other_sql, dialect);
        let goals = goals(&bundle, &fixture);
        let assignment = sources(&fixture, &["l", "r"]);
        let forward = physical_joint_terminal_bag_plan(&bundle, &goals, &assignment);
        let PhysicalJointTerminalProof::Exact(exact) = &forward else {
            panic!("{dialect}: expected exact join/UNION DISTINCT assignment, got {forward:?}");
        };
        assert_eq!(
            u64::try_from(exact.grouped.selected.len()).unwrap(),
            expected["selected_pairs"].as_u64().unwrap(),
            "{dialect}"
        );
        assert_eq!(
            u64::try_from(exact.grouped.rejected.len()).unwrap(),
            expected["rejected_pairs"].as_u64().unwrap(),
            "{dialect}"
        );
        assert_eq!(
            exact.grouped.terminal,
            records(&expected["grouped_terminal"]),
            "{dialect}"
        );
        let PhysicalJointOtherExact::Set(set) = &exact.other else {
            panic!("{dialect}: second terminal must be a set");
        };
        assert_eq!(
            normalized(&set.terminal),
            normalized(&records(&expected["set_terminal"])),
            "{dialect}: UNION DISTINCT must deduplicate the shared values"
        );
        assert_eq!(
            set.terminal.len(),
            usize::try_from(fixture["goals"][1]["rows"].as_u64().unwrap()).unwrap(),
            "{dialect}"
        );
        assert_set_column_domain(
            &set.terminal_domains[0],
            &expected["domains"]["v"],
            &format!("{dialect}: UNION DISTINCT v domain"),
        );
        let mut reversed_assignment = assignment;
        reversed_assignment.reverse();
        assert_eq!(
            physical_joint_terminal_bag_plan(&bundle, &goals, &reversed_assignment),
            forward,
            "{dialect}: source snapshot order must not change the distinct set assignment"
        );
    }
}

#[test]
fn correlated_window_tuple_histogram_matches_the_closed_bag() {
    let fixture = case("85-PARENT-TUPLE-P");
    let expected = &fixture["expected"];
    assert_eq!(
        expected["snapshot_order_independent"].as_bool(),
        Some(true),
        "the freeze must record the source-order property"
    );
    let join_sql = fixture["join_sql"].as_str().expect("frozen join SQL");
    let other_sql = fixture["other_sql"].as_str().expect("frozen other SQL");
    for dialect in canonical_dialects() {
        let bundle = analyze(join_sql, other_sql, dialect);
        let goals = goals(&bundle, &fixture);
        let goal = tuple_goal(&bundle, &fixture["tuple_goal"]);
        let assignment = sources(&fixture, &["l", "r"]);
        let forward = physical_joint_tuple_histogram_plan(
            &bundle,
            &goals,
            &assignment,
            std::slice::from_ref(&goal),
        );
        let PhysicalJointTerminalProof::Exact(exact) = &forward else {
            panic!("{dialect}: complete window tuples must be exact, got {forward:?}");
        };
        let PhysicalJointOtherExact::Window(window) = &exact.other else {
            panic!("{dialect}: correlated tuple terminal must be a window");
        };
        for (column, domain) in expected["domains"]
            .as_object()
            .expect("frozen tuple domains")
        {
            assert_value_domain(
                &window.terminal_domains[column.as_str()],
                domain,
                &format!("{dialect}: tuple {column} domain"),
            );
        }
        let mut reversed_assignment = assignment;
        reversed_assignment.reverse();
        assert_eq!(
            physical_joint_tuple_histogram_plan(
                &bundle,
                &goals,
                &reversed_assignment,
                std::slice::from_ref(&goal),
            ),
            forward,
            "{dialect}: source snapshot order must not change the tuple assignment"
        );
    }
}

#[test]
fn wrong_window_pairs_with_identical_marginals_are_impossible() {
    let fixture = case("85-PARENT-TUPLE-N");
    let closed = case("85-PARENT-TUPLE-P");
    let columns = &fixture["tuple_goal"]["columns"];
    let frozen_marginals = expected_marginals(&fixture["tuple_goal"]["marginals"]);
    assert_eq!(
        marginal_counts(columns, &fixture["tuple_goal"]["buckets"]),
        frozen_marginals,
        "the wrong pairs must preserve the frozen marginals"
    );
    assert_eq!(
        marginal_counts(columns, &closed["tuple_goal"]["buckets"]),
        frozen_marginals,
        "the true closed window bag must carry the same marginals"
    );
    let join_sql = fixture["join_sql"].as_str().expect("frozen join SQL");
    let other_sql = fixture["other_sql"].as_str().expect("frozen other SQL");
    let reason_contains = fixture["expected_reason_contains"]
        .as_str()
        .expect("frozen reason");
    for dialect in canonical_dialects() {
        let bundle = analyze(join_sql, other_sql, dialect);
        let goals = goals(&bundle, &fixture);
        let goal = tuple_goal(&bundle, &fixture["tuple_goal"]);
        let proof = physical_joint_tuple_histogram_plan(
            &bundle,
            &goals,
            &sources(&fixture, &["l", "r"]),
            std::slice::from_ref(&goal),
        );
        let PhysicalJointTerminalProof::Impossible { reason } = proof else {
            panic!("{dialect}: wrong pairs must contradict the closed bag, got {proof:?}");
        };
        assert!(reason.contains(reason_contains), "{dialect}: {reason}");
    }
}

#[test]
fn limit_pages_retain_complete_source_selection_rejection_and_domains() {
    let fixture = case("85-PARENT-LIMIT-P");
    for dialect in canonical_dialects() {
        for page_spec in fixture["pages"].as_array().expect("frozen pages") {
            let sql = page_spec["sql"].as_str().expect("frozen page SQL");
            let bundle = analyze(sql, sql, dialect);
            let goal = tuple_goal_parts(
                bundle.layers().last().expect("page layer").id(),
                &page_spec["columns"],
                &page_spec["buckets"],
            );
            let proof =
                physical_single_tuple_histogram_plan(&bundle, &sources(&fixture, &["l"]), &goal);
            let PhysicalSingleTupleProof::Exact(PhysicalSingleTupleExact::Page(page)) = proof
            else {
                panic!("{dialect}: expected exact ordered page, got {proof:?}");
            };
            assert_eq!(
                page.terminal.len(),
                page_spec["terminal"]
                    .as_array()
                    .expect("frozen page terminal")
                    .len(),
                "{dialect}: {sql}"
            );
            assert_eq!(
                row_ids(&page.rows, true),
                strings(&page_spec["selected_row_ids"]),
                "{dialect}: {sql}"
            );
            assert_eq!(
                row_ids(&page.rows, false),
                strings(&page_spec["rejected_row_ids"]),
                "{dialect}: {sql}"
            );
            assert_eq!(
                page.terminal,
                records(&page_spec["terminal"]),
                "{dialect}: {sql}"
            );
            for (column, domain) in page_spec["domains"]
                .as_object()
                .expect("frozen page domains")
            {
                assert_value_domain(
                    &page.terminal_domains[column.as_str()],
                    domain,
                    &format!("{dialect}: {sql} {column} domain"),
                );
            }
        }
    }
}

#[test]
fn wrong_limit_tuple_is_impossible_against_the_complete_page_bag() {
    let fixture = case("85-PARENT-LIMIT-P");
    let wrong = &fixture["wrong_tuple"];
    let reason_contains = wrong["expected_reason_contains"]
        .as_str()
        .expect("frozen reason");
    let sql = fixture["pages"][0]["sql"]
        .as_str()
        .expect("frozen page SQL");
    for dialect in canonical_dialects() {
        let bundle = analyze(sql, sql, dialect);
        let goal = tuple_goal_parts(
            bundle.layers().last().expect("page layer").id(),
            &wrong["columns"],
            &wrong["buckets"],
        );
        let proof =
            physical_single_tuple_histogram_plan(&bundle, &sources(&fixture, &["l"]), &goal);
        let PhysicalSingleTupleProof::Impossible { reason } = proof else {
            panic!("{dialect}: wrong page tuple must be impossible, got {proof:?}");
        };
        assert!(reason.contains(reason_contains), "{dialect}: {reason}");
    }
}

#[test]
fn enforced_not_null_participates_in_the_shared_join_window_witness() {
    let fixture = case("85-PARENT-SCHEMA-P");
    let expected = &fixture["expected"];
    assert_eq!(
        fixture["expected_status"].as_str(),
        Some("Exact"),
        "the conforming snapshot must stay exact"
    );
    let reason_contains = fixture["expected_violation_reason_contains"]
        .as_str()
        .expect("frozen violation reason");
    let join_sql = fixture["join_sql"].as_str().expect("frozen join SQL");
    let other_sql = fixture["other_sql"].as_str().expect("frozen other SQL");
    for dialect in canonical_dialects() {
        let mut bundle = analyze(join_sql, other_sql, dialect);
        bundle.enrich_relation_constraints(&enforced_constraint_sets(&fixture));
        let goals = goals(&bundle, &fixture);
        let proof =
            physical_joint_terminal_bag_plan(&bundle, &goals, &sources(&fixture, &["l", "r"]));
        let PhysicalJointTerminalProof::Exact(exact) = &proof else {
            panic!(
                "{dialect}: conforming snapshot under an enforced NOT NULL must stay exact, got {proof:?}"
            );
        };
        assert_eq!(
            exact.grouped.terminal,
            records(&expected["grouped_terminal"]),
            "{dialect}"
        );
        let PhysicalJointOtherExact::Window(window) = &exact.other else {
            panic!("{dialect}: second terminal must be a window");
        };
        assert_eq!(
            window.terminal.len(),
            usize::try_from(expected["window_rows"].as_u64().unwrap()).unwrap(),
            "{dialect}"
        );

        let violating = physical_joint_terminal_bag_plan(
            &bundle,
            &goals,
            &violating_sources(&fixture, &["l", "r"]),
        );
        let PhysicalJointTerminalProof::Impossible { reason } = violating else {
            panic!(
                "{dialect}: a snapshot violating the enforced NOT NULL must be impossible, got {violating:?}"
            );
        };
        assert!(reason.contains(reason_contains), "{dialect}: {reason}");
    }
}

#[test]
fn qualify_without_a_supported_ranking_function_stays_residual() {
    let fixture = case("85-PARENT-FANOUT-R");
    let sql = fixture["sql"].as_str().expect("frozen QUALIFY SQL");
    let reason_contains = fixture["expected_reason_contains"]
        .as_str()
        .expect("frozen reason");
    for dialect in canonical_dialects() {
        let bundle = analyze(sql, sql, dialect);
        let goal = tuple_goal_parts(
            bundle.layers().last().expect("QUALIFY layer").id(),
            &fixture["columns"],
            &fixture["buckets"],
        );
        let proof =
            physical_single_tuple_histogram_plan(&bundle, &sources(&fixture, &["l"]), &goal);
        let PhysicalSingleTupleProof::Residual { reason } = proof else {
            panic!("{dialect}: unsupported ranking must not be promoted to exact: {proof:?}");
        };
        assert!(reason.contains(reason_contains), "{dialect}: {reason}");
    }
}

fn optional_i64(value: &Value) -> Option<i64> {
    if value.is_null() {
        None
    } else {
        Some(value.as_i64().expect("frozen native INTEGER"))
    }
}

fn required_i64(value: &Value) -> i64 {
    value.as_i64().expect("frozen native INTEGER")
}

fn expected_pairs(rows: &Value, left: &str, right: &str) -> Vec<(Option<i64>, i64)> {
    rows.as_array()
        .expect("frozen native rows")
        .iter()
        .map(|row| (optional_i64(&row[left]), required_i64(&row[right])))
        .collect()
}

#[test]
fn native_duckdb_replays_join_window_set_and_page_bags() {
    let join_fixture = case("85-PARENT-JOIN-P");
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE l(id VARCHAR, k INTEGER, v INTEGER);
         CREATE TABLE r(id VARCHAR, k INTEGER, v INTEGER);",
    )
    .unwrap();
    for relation in ["l", "r"] {
        let values = join_fixture["sources"][relation]
            .as_array()
            .expect("frozen source rows")
            .iter()
            .map(|row| {
                format!(
                    "('{}',{},{}),",
                    row["id"].as_str().expect("frozen id"),
                    row["k"]
                        .as_i64()
                        .map_or_else(|| "NULL".to_string(), |value| value.to_string()),
                    required_i64(&row["v"])
                )
            })
            .collect::<String>();
        db.execute_batch(&format!(
            "INSERT INTO {relation} VALUES {};",
            values.trim_end_matches(',')
        ))
        .unwrap();
    }

    let join_sql = join_fixture["join_sql"].as_str().expect("frozen join SQL");
    let joined = db
        .prepare(join_sql)
        .unwrap()
        .query_map([], |row| {
            Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, i64>(1)?))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        joined,
        expected_pairs(&join_fixture["expected"]["grouped_terminal"], "k", "n")
    );
    let other_sql = join_fixture["other_sql"]
        .as_str()
        .expect("frozen other SQL");
    let mut window = db.prepare(&format!("{other_sql} ORDER BY id")).unwrap();
    let window_rows = window
        .query_map([], |row| {
            Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, i64>(1)?))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        window_rows,
        expected_pairs(&join_fixture["expected"]["window_terminal"], "k", "copies")
    );

    let set_fixture = case("85-PARENT-SET-P");
    let set_sql = set_fixture["other_sql"].as_str().expect("frozen set SQL");
    let mut set = db
        .prepare(set_sql)
        .unwrap()
        .query_map([], |row| row.get::<_, i64>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    set.sort();
    let mut expected_set = expected_pairs(&set_fixture["expected"]["set_terminal"], "v", "v")
        .into_iter()
        .map(|(_, value)| value)
        .collect::<Vec<_>>();
    expected_set.sort();
    assert_eq!(set, expected_set);

    let distinct_fixture = case("85-PARENT-SET-D");
    let distinct_sql = distinct_fixture["other_sql"]
        .as_str()
        .expect("frozen distinct SQL");
    let mut distinct = db
        .prepare(distinct_sql)
        .unwrap()
        .query_map([], |row| row.get::<_, i64>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    distinct.sort();
    let mut expected_distinct =
        expected_pairs(&distinct_fixture["expected"]["set_terminal"], "v", "v")
            .into_iter()
            .map(|(_, value)| value)
            .collect::<Vec<_>>();
    expected_distinct.sort();
    assert_eq!(distinct, expected_distinct);

    let limit_fixture = case("85-PARENT-LIMIT-P");
    for page in limit_fixture["pages"].as_array().expect("frozen pages") {
        let sql = page["sql"].as_str().expect("frozen page SQL");
        let mut actual = db
            .prepare(sql)
            .unwrap()
            .query_map([], |row| {
                Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, i64>(1)?))
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        actual.sort();
        let mut expected = expected_pairs(&page["terminal"], "k", "v");
        expected.sort();
        assert_eq!(actual, expected, "{sql}");
    }

    let qualify_fixture = case("85-PARENT-FANOUT-R");
    let qualify_sql = qualify_fixture["sql"].as_str().expect("frozen QUALIFY SQL");
    let mut qualify = db
        .prepare(qualify_sql)
        .unwrap()
        .query_map([], |row| {
            Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, i64>(1)?))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    qualify.sort();
    let mut expected = expected_pairs(&qualify_fixture["native_diagnostic_bag"], "k", "v");
    expected.sort();
    assert_eq!(
        qualify, expected,
        "native DuckDB outcome is diagnostic only; the parent proof stays Residual"
    );
}
