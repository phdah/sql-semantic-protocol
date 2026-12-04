//! TASK-170: constructive rejection alternatives with provenance.
//!
//! The expected alternatives are authored by hand in
//! `docs/task-170-acceptance-freeze.json` from SQL three-valued logic and the
//! minimal non-TRUE leaf rule, never from the implementation.

#[path = "common/schema.rs"]
mod schema_validator;
#[path = "common/task_170.rs"]
mod task_170;

use std::collections::BTreeMap;

use schema_validator::SchemaValidator;
use serde_json::{json, Value};
use sql_semantic_protocol::{
    physical_rejection_alternatives_plan, to_bundle_json, to_physical_rejection_alternatives_json,
    AnalysisBundle, Bound, ColumnDomain, ColumnRef, ConstraintEnforcement, ConstraintEvidence,
    ConstraintProvenance, ConstraintSourceKind, ConstraintValue, LiteralValue, OutcomeGoal,
    PhysicalRejectionAlternatives, PhysicalRejectionAlternativesProof, PhysicalWriteRow,
    PhysicalWriteState, RelationConstraint, RelationConstraintSet, SetMode,
    TerminalRejectionAlternatives, ValueDomain, PROTOCOL_VERSION,
};
use task_170::freeze_data::frozen_reader::literal;
use task_170::{case, freeze, layer_id, snapshot};

fn row2(a: Option<i64>, b: Option<i64>) -> PhysicalWriteRow {
    PhysicalWriteRow::new(BTreeMap::from([
        (
            "a".to_string(),
            a.map_or(LiteralValue::Null, |value| {
                LiteralValue::Number(value.to_string())
            }),
        ),
        (
            "b".to_string(),
            b.map_or(LiteralValue::Null, |value| {
                LiteralValue::Number(value.to_string())
            }),
        ),
    ]))
    .expect("nonempty column identities")
}

fn bundle_for(case: &Value, dialect: &str) -> AnalysisBundle {
    let sql = case["sql"].as_str().expect("frozen SQL");
    let nested = case["id"].as_str().is_some_and(|id| id.contains("nested"));
    let columns: &[&str] = if nested {
        &["a", "b", "c"]
    } else {
        &["a", "b"]
    };
    task_170::analyze(&[sql], dialect, task_170::RELATION, columns)
}

fn goals(case: &Value, bundle: &AnalysisBundle) -> Vec<OutcomeGoal> {
    let requested = case["terminals"][0]["requested_rows"]
        .as_u64()
        .expect("frozen requested rows");
    vec![OutcomeGoal::new(
        layer_id(bundle, "task-170-0"),
        Some(requested),
        None,
        Vec::new(),
    )
    .expect("valid outcome goal")]
}

fn run_case(case: &Value, dialect: &str) -> (AnalysisBundle, PhysicalRejectionAlternativesProof) {
    let bundle = bundle_for(case, dialect);
    let proof = physical_rejection_alternatives_plan(
        &bundle,
        &goals(case, &bundle),
        &[snapshot(task_170::RELATION, case)],
    );
    (bundle, proof)
}

fn exact(proof: PhysicalRejectionAlternativesProof) -> PhysicalRejectionAlternatives {
    match proof {
        PhysicalRejectionAlternativesProof::Exact(alternatives) => alternatives,
        other => panic!("expected exact rejection alternatives, got {other:?}"),
    }
}

fn find_terminal<'a>(
    alternatives: &'a PhysicalRejectionAlternatives,
    terminal_id: &str,
) -> &'a TerminalRejectionAlternatives {
    alternatives
        .terminals()
        .iter()
        .find(|terminal| terminal.terminal_id() == terminal_id)
        .expect("terminal for case")
}

fn qualified_name(column: &Value) -> String {
    let relation = column["relation"].as_str();
    let name = column["name"].as_str().expect("column name");
    match relation {
        Some(relation) => format!("{relation}.{name}"),
        None => name.to_string(),
    }
}

fn normalized_alternative(value: &Value) -> Value {
    json!({
        "alternative_id": value["alternative_id"],
        "goal": value["goal"],
        "requirements": value["requirements"]
            .as_array()
            .expect("requirements")
            .iter()
            .map(|requirement| json!({
                "leaf_path": requirement["leaf_path"],
                "column": qualified_name(&requirement["column"]),
                "outcome": requirement["outcome"],
                "condition": requirement["condition"],
            }))
            .collect::<Vec<_>>(),
        "sample_values": value["sample_values"],
        "sample_truth": value["sample_truth"],
    })
}

fn assert_exact_case(case: &Value) {
    let label = case["id"].as_str().expect("case id");
    let (bundle, proof) = run_case(case, "postgresql");
    let document: Value =
        serde_json::from_str(&to_physical_rejection_alternatives_json(&bundle, &proof)).unwrap();
    assert_eq!(
        document["kind"], "physical_rejection_alternatives",
        "{label}"
    );
    assert_eq!(document["status"], "exact", "{label}");

    let alternatives = exact(proof);
    assert_eq!(alternatives.snapshot().relation(), task_170::RELATION);
    let terminal = find_terminal(&alternatives, &layer_id(&bundle, "task-170-0"));
    let frozen_terminal = &case["terminals"][0];
    assert_eq!(
        terminal.present_rows(),
        frozen_terminal["present_rows"]
            .as_u64()
            .expect("present rows"),
        "{label}"
    );
    assert_eq!(
        terminal.requested_rows(),
        frozen_terminal["requested_rows"]
            .as_u64()
            .expect("requested rows"),
        "{label}"
    );
    assert_eq!(
        terminal.availability().as_str(),
        frozen_terminal["availability"]
            .as_str()
            .expect("availability"),
        "{label}"
    );

    let emitted = document["terminals"][0]["alternatives"]
        .as_array()
        .expect("emitted alternatives")
        .iter()
        .map(normalized_alternative)
        .collect::<Vec<_>>();
    let expected = case["alternatives"]
        .as_array()
        .expect("frozen alternatives")
        .clone();
    assert_eq!(emitted, expected, "{label}: alternative set");

    let emitted_impossible = document["terminals"][0]["impossible_outcomes"]
        .as_array()
        .expect("emitted impossible outcomes")
        .iter()
        .map(|item| {
            json!({
                "leaf_path": item["leaf_path"],
                "column": qualified_name(&item["column"]),
                "outcome": item["outcome"],
                "reason": item["reason"],
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(
        emitted_impossible,
        case["impossible_outcomes"]
            .as_array()
            .expect("frozen impossible outcomes")
            .clone(),
        "{label}: impossible outcomes"
    );

    // Frozen typed domains and reference cells (AC #1 and #2).
    assert_reference_source_columns(terminal, case);
    let label = case["terminals"][0]["label"]
        .as_str()
        .expect("terminal label");
    assert_domain_cells(
        terminal
            .source_domains()
            .iter()
            .map(|domain| (qualified_column(domain.column()), domain))
            .collect(),
        &case["typed_source_domains"][label],
        &format!("{label}: source domains"),
    );
    assert_domain_cells(
        terminal
            .output_domains()
            .iter()
            .map(|domain| (domain.column().name().to_string(), domain))
            .collect(),
        &case["typed_output_domains"][label],
        &format!("{label}: output domains"),
    );
}

fn qualified_column(column: &ColumnRef) -> String {
    match column.relation() {
        Some(relation) => format!("{relation}.{}", column.name()),
        None => column.name().to_string(),
    }
}

fn assert_reference_source_columns(terminal: &TerminalRejectionAlternatives, case: &Value) {
    let expected = case["reference_source_columns"]
        .as_array()
        .expect("frozen reference source columns")
        .iter()
        .map(|column| column.as_str().expect("column name").to_string())
        .collect::<Vec<_>>();
    let actual = terminal
        .referenced_source_columns()
        .iter()
        .map(qualified_column)
        .collect::<Vec<_>>();
    assert_eq!(actual, expected, "referenced source columns");
}

fn assert_domain_cells(actual: BTreeMap<String, &ColumnDomain>, frozen: &Value, label: &str) {
    let frozen = frozen.as_object().expect("frozen domains");
    assert_eq!(
        actual.keys().collect::<Vec<_>>(),
        frozen.keys().collect::<Vec<_>>(),
        "{label}: domain column set"
    );
    for (column, expected) in frozen {
        let domain = *actual
            .get(column)
            .unwrap_or_else(|| panic!("{label}: missing domain for {column}"));
        assert_domain(domain, expected, &format!("{label}/{column}"));
    }
}

fn assert_domain(domain: &ColumnDomain, expected: &Value, label: &str) {
    let expected_kind = expected["kind"].as_str().expect("domain kind");
    match (domain.domain(), expected_kind) {
        (ValueDomain::Unbounded, "unbounded") => assert_eq!(
            domain.domain().admits_null(),
            Some(expected["contains_null"].as_bool().expect("contains_null")),
            "{label}: NULL admission"
        ),
        (ValueDomain::Ranges(ranges), "ranges") => {
            assert_eq!(ranges.ranges().len(), 1, "{label}: one frozen range");
            let range = &ranges.ranges()[0];
            assert_frozen_bound(
                range.lower(),
                &expected["lower"],
                expected["lower_inclusive"]
                    .as_bool()
                    .expect("lower inclusivity"),
                label,
            );
            assert_frozen_bound(
                range.upper(),
                &expected["upper"],
                expected["upper_inclusive"]
                    .as_bool()
                    .expect("upper inclusivity"),
                label,
            );
            assert_eq!(
                domain.domain().admits_null(),
                Some(expected["contains_null"].as_bool().expect("contains_null")),
                "{label}: NULL admission"
            );
        }
        (ValueDomain::Set(set), "set") => {
            let expected_mode = match expected.get("mode").and_then(Value::as_str) {
                Some("exclude") => SetMode::Exclude,
                Some("include") | None => SetMode::Include,
                Some(other) => panic!("{label}: unsupported set mode {other}"),
            };
            assert_eq!(set.mode(), expected_mode, "{label}: set mode");
            let mut actual_values = set
                .values()
                .iter()
                .map(|literal| literal.value().clone())
                .collect::<Vec<_>>();
            actual_values.sort_by_key(|value| format!("{value:?}"));
            let mut expected_values = expected["values"]
                .as_array()
                .expect("frozen values")
                .iter()
                .map(literal)
                .collect::<Vec<_>>();
            expected_values.sort_by_key(|value| format!("{value:?}"));
            assert_eq!(actual_values, expected_values, "{label}: set values");
            assert_eq!(
                domain.domain().admits_null(),
                Some(expected["contains_null"].as_bool().expect("contains_null")),
                "{label}: NULL admission"
            );
            // Output sets additionally freeze their derived inclusive bounds.
            if let Some(lower) = expected.get("lower") {
                assert_set_bounds(set, lower, &expected["upper"], expected, label);
            }
        }
        (ValueDomain::Empty, "empty") => {
            assert_eq!(
                domain.domain().admits_null(),
                Some(expected["contains_null"].as_bool().expect("contains_null")),
                "{label}: NULL admission"
            );
            assert!(expected["lower"].is_null(), "{label}: empty lower bound");
            assert!(expected["upper"].is_null(), "{label}: empty upper bound");
            assert_eq!(
                expected["values"].as_array().expect("frozen values").len(),
                0,
                "{label}: empty value set"
            );
        }
        (other, kind) => panic!("{label}: domain {other:?} does not match frozen kind {kind}"),
    }
}

fn assert_frozen_bound(bound: Option<&Bound>, value: &Value, inclusive: bool, label: &str) {
    match value {
        Value::Null => assert!(bound.is_none(), "{label}: unexpected frozen bound"),
        Value::Number(number) => {
            let bound = bound.unwrap_or_else(|| panic!("{label}: missing frozen bound"));
            assert_eq!(
                bound.value().value(),
                &LiteralValue::Number(number.to_string()),
                "{label}: bound value"
            );
            assert_eq!(bound.inclusive(), inclusive, "{label}: bound inclusivity");
        }
        other => panic!("{label}: unsupported frozen bound {other}"),
    }
}

fn assert_set_bounds(
    set: &sql_semantic_protocol::SetDomain,
    lower: &Value,
    upper: &Value,
    expected: &Value,
    label: &str,
) {
    let mut non_null = set
        .values()
        .iter()
        .filter_map(|literal| match literal.value() {
            LiteralValue::Number(text) => text.parse::<i64>().ok(),
            _ => None,
        })
        .collect::<Vec<_>>();
    non_null.sort_unstable();
    assert_eq!(
        non_null.first().copied(),
        lower.as_i64(),
        "{label}: derived lower bound"
    );
    assert_eq!(
        non_null.last().copied(),
        upper.as_i64(),
        "{label}: derived upper bound"
    );
    assert_eq!(
        expected["lower_inclusive"].as_bool(),
        Some(true),
        "{label}: set lower inclusivity"
    );
    assert_eq!(
        expected["upper_inclusive"].as_bool(),
        Some(true),
        "{label}: set upper inclusivity"
    );
}

#[test]
fn every_frozen_exact_case_emits_exactly_the_authored_alternatives() {
    let freeze = freeze();
    let matrix = freeze["matrix"].as_array().expect("frozen matrix");
    let mut exact_cases = 0;
    for case in matrix {
        if case["expected_classification"] == "Exact" {
            exact_cases += 1;
            assert_exact_case(case);
        }
    }
    assert_eq!(exact_cases, 5);
}

#[test]
fn absent_terminal_keeps_its_alternatives_and_proven_absence() {
    let freeze = freeze();
    let frozen_case = case(&freeze, "86-C170-N-absence");
    let (bundle, proof) = run_case(frozen_case, "postgresql");
    let document: Value =
        serde_json::from_str(&to_physical_rejection_alternatives_json(&bundle, &proof)).unwrap();
    assert_eq!(document["status"], "exact");
    let alternatives = exact(proof);
    let terminal = find_terminal(&alternatives, &layer_id(&bundle, "task-170-0"));
    assert_eq!(
        terminal.availability().as_str(),
        "proven_absent",
        "the terminal is proven absent, not impossible"
    );
    assert_eq!(
        terminal
            .availability()
            .reason()
            .map(|reason| reason.as_str()),
        Some("no_source_row_satisfies_predicate")
    );
    assert_eq!(
        document["terminals"][0]["absence_reason"],
        "no_source_row_satisfies_predicate"
    );
    assert_eq!(terminal.alternatives().len(), 4);
}

#[test]
fn opaque_leaf_propagates_the_task169_residual_without_alternatives() {
    let freeze = freeze();
    let frozen_case = case(&freeze, "86-C170-N-residual");
    let (bundle, proof) = run_case(frozen_case, "postgresql");
    let PhysicalRejectionAlternativesProof::Residual {
        reason,
        terminal_id,
    } = &proof
    else {
        panic!("expected residual propagation, got {proof:?}");
    };
    assert_eq!(reason, "terminal_boolean_witness_not_exact");
    assert_eq!(terminal_id, &None);
    let document: Value =
        serde_json::from_str(&to_physical_rejection_alternatives_json(&bundle, &proof)).unwrap();
    assert_eq!(document["status"], "residual");
    assert_eq!(document["reason"], "terminal_boolean_witness_not_exact");
    assert!(document["terminal_id"].is_null());
    assert_eq!(document["terminals"], json!([]));
}

#[test]
fn requested_row_deficit_propagates_the_plan_level_impossible_without_alternatives() {
    let freeze = freeze();
    let frozen_case = case(&freeze, "86-C170-P-and");
    let bundle = bundle_for(frozen_case, "postgresql");
    let goals =
        [OutcomeGoal::new(layer_id(&bundle, "task-170-0"), Some(5), None, Vec::new()).unwrap()];
    let proof = physical_rejection_alternatives_plan(
        &bundle,
        &goals,
        &[snapshot(task_170::RELATION, frozen_case)],
    );
    assert!(
        matches!(
            &proof,
            PhysicalRejectionAlternativesProof::Impossible {
                reason,
                terminal_id: None
            } if reason == "requested_rows_unreachable"
        ),
        "a requested-row deficit is a plan-level Impossible: {proof:?}"
    );
    let document: Value =
        serde_json::from_str(&to_physical_rejection_alternatives_json(&bundle, &proof)).unwrap();
    assert_eq!(document["status"], "impossible");
    assert_eq!(document["reason"], "requested_rows_unreachable");
    assert!(document["terminal_id"].is_null());
    assert_eq!(document["terminals"], json!([]));
}

#[test]
fn sidecar_is_opt_in_deterministic_and_the_root_and_active_schema_are_unchanged() {
    let freeze = freeze();
    let case = &freeze["matrix"][0];
    let (bundle, proof) = run_case(case, "postgresql");
    let before = to_bundle_json(&bundle);
    let first = to_physical_rejection_alternatives_json(&bundle, &proof);
    let second = to_physical_rejection_alternatives_json(&bundle, &proof);
    assert_eq!(first, second);
    assert_eq!(before, to_bundle_json(&bundle));
    assert!(!before.contains("physical_rejection_alternatives"));
    let document: Value = serde_json::from_str(&first).unwrap();
    assert_eq!(document["protocol_version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(PROTOCOL_VERSION, env!("CARGO_PKG_VERSION"));
    assert_eq!(document["kind"], "physical_rejection_alternatives");
    assert_eq!(
        document["sources"],
        json!([{"relation": task_170::RELATION}])
    );
    let active_schema = include_str!("../schema/protocol.schema.json");
    assert!(!active_schema.contains("physical_rejection_alternatives"));
}

fn enforced_evidence() -> Vec<ConstraintEvidence> {
    vec![ConstraintEvidence::new(
        ConstraintProvenance::new(ConstraintSourceKind::ExternalMetadata, "task-170-test").unwrap(),
        ConstraintEnforcement::Enforced,
    )]
}

fn residual_reason(proof: PhysicalRejectionAlternativesProof) -> (String, Option<String>) {
    match proof {
        PhysicalRejectionAlternativesProof::Residual {
            reason,
            terminal_id,
        } => (reason, terminal_id),
        other => panic!("expected residual, got {other:?}"),
    }
}

fn run_sql(
    sql: &str,
    rows: Vec<PhysicalWriteRow>,
    columns: &[&str],
    requested: u64,
) -> (AnalysisBundle, PhysicalRejectionAlternativesProof) {
    let bundle = task_170::analyze(&[sql], "postgresql", task_170::RELATION, columns);
    let goals = [OutcomeGoal::new(
        layer_id(&bundle, "task-170-0"),
        Some(requested),
        None,
        Vec::new(),
    )
    .unwrap()];
    let snapshot = PhysicalWriteState::new(task_170::RELATION, rows).unwrap();
    let proof = physical_rejection_alternatives_plan(&bundle, &goals, &[snapshot]);
    (bundle, proof)
}

#[test]
fn repeated_predicate_column_stays_a_terminal_residual() {
    let rows = vec![row2(Some(1), Some(0)), row2(Some(6), Some(0))];
    let (bundle, proof) = run_sql(
        "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 AND a < 5",
        rows,
        &["a", "b"],
        1,
    );
    let (reason, terminal_id) = residual_reason(proof);
    assert_eq!(reason, "alternative_repeated_predicate_column");
    assert_eq!(
        terminal_id,
        Some(layer_id(&bundle, "task-170-0")),
        "per-terminal guard failures name the terminal"
    );
}

#[test]
fn column_to_column_comparison_stays_a_terminal_residual() {
    let rows = vec![row2(Some(1), Some(0)), row2(Some(-1), Some(0))];
    // Cover both a two-column and a three-column fixture through the shared
    // builder; the predicate itself only needs a and b.
    let rows = rows
        .into_iter()
        .map(|row| {
            let mut values = row.values().clone();
            values.insert("c".to_string(), LiteralValue::Number("1".to_string()));
            PhysicalWriteRow::new(values).unwrap()
        })
        .collect();
    let (_, proof) = run_sql(
        "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 AND b < c",
        rows,
        &["a", "b", "c"],
        1,
    );
    let (reason, terminal_id) = residual_reason(proof);
    assert_eq!(reason, "alternative_leaf_not_column_literal_comparison");
    assert!(terminal_id.is_some());
}

#[test]
fn more_than_four_leaves_stays_a_terminal_residual() {
    let rows = vec![row2(Some(1), Some(0)), row2(Some(-1), Some(0))];
    let rows = rows
        .into_iter()
        .map(|row| {
            let mut values = row.values().clone();
            values.insert("c".to_string(), LiteralValue::Number("1".to_string()));
            PhysicalWriteRow::new(values).unwrap()
        })
        .collect();
    let (_, proof) = run_sql(
        "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 AND a < 10 AND b > 0 AND b < 10 AND c > 0",
        rows,
        &["a", "b", "c"],
        0,
    );
    let (reason, terminal_id) = residual_reason(proof);
    assert_eq!(reason, "alternative_predicate_too_wide");
    assert!(terminal_id.is_some());
}

#[test]
fn accepted_values_on_a_referenced_column_stays_a_terminal_residual() {
    let freeze = freeze();
    let case = &freeze["matrix"][0];
    let mut bundle = bundle_for(case, "postgresql");
    let constraints = RelationConstraintSet::new(
        task_170::RELATION,
        vec![RelationConstraint::accepted_values(
            "a",
            vec![ConstraintValue::Integer(1)],
            false,
            enforced_evidence(),
        )
        .unwrap()],
    )
    .unwrap();
    bundle.enrich_relation_constraints(&[constraints]);
    let proof = physical_rejection_alternatives_plan(
        &bundle,
        &goals(case, &bundle),
        &[snapshot(task_170::RELATION, case)],
    );
    let (reason, terminal_id) = residual_reason(proof);
    assert_eq!(reason, "alternative_column_constraint_unproven");
    assert!(terminal_id.is_some());
}

#[test]
fn an_enforced_not_null_column_records_an_impossible_unknown_leaf_outcome() {
    let freeze = freeze();
    let case = &freeze["matrix"][0];
    let mut bundle = bundle_for(case, "postgresql");
    let constraints = RelationConstraintSet::new(
        task_170::RELATION,
        vec![RelationConstraint::not_null("a", enforced_evidence()).unwrap()],
    )
    .unwrap();
    bundle.enrich_relation_constraints(&[constraints]);
    let proof = physical_rejection_alternatives_plan(
        &bundle,
        &goals(case, &bundle),
        &[snapshot(task_170::RELATION, case)],
    );
    let alternatives = exact(proof);
    let terminal = &alternatives.terminals()[0];
    assert!(
        terminal.impossible_outcomes().iter().any(|outcome| {
            outcome.column().name() == "a"
                && outcome.outcome().as_str() == "unknown"
                && outcome.reason() == "column_does_not_admit_null"
        }),
        "a NOT NULL column has no UNKNOWN region: {:?}",
        terminal.impossible_outcomes()
    );
    assert!(
        terminal.alternatives().iter().all(|alternative| {
            alternative.requirements().iter().all(|requirement| {
                !(requirement.column().name() == "a" && requirement.outcome().as_str() == "unknown")
            })
        }),
        "no alternative may assign UNKNOWN to a NOT NULL column"
    );
}

#[test]
fn join_terminals_inherit_the_task169_residual_boundary() {
    let rows = vec![row2(Some(1), Some(1))];
    let (_, proof) = run_sql(
        "SELECT t.a AS a_out, u.b AS b_out FROM t JOIN t AS u ON t.a = u.a WHERE t.a > 0",
        rows,
        &["a", "b"],
        0,
    );
    let (reason, terminal_id) = residual_reason(proof);
    assert_eq!(reason, "terminal_query_not_single_source_row_filter");
    assert_eq!(terminal_id, None);
}

#[test]
fn every_emitted_sidecar_validates_against_the_sidecar_schema() {
    let freeze = freeze();
    let matrix = freeze["matrix"].as_array().expect("frozen matrix");
    assert_eq!(matrix.len(), 6, "all six frozen cases must be validated");
    for case in matrix {
        let label = case["id"].as_str().expect("case id");
        let (bundle, proof) = run_case(case, "postgresql");
        let document: Value =
            serde_json::from_str(&to_physical_rejection_alternatives_json(&bundle, &proof))
                .expect("sidecar is valid JSON");
        let schema: Value =
            serde_json::from_str(include_str!("../schema/rejection-alternatives.schema.json"))
                .expect("valid rejection-alternatives schema");
        let legacy: Value = serde_json::from_str(include_str!("../schema/protocol-v0.schema.json"))
            .expect("valid legacy domain schema");
        let validator = SchemaValidator::new(
            schema,
            vec![("schema/protocol-v0.schema.json".to_string(), legacy)],
        );
        validator
            .validate(&document)
            .unwrap_or_else(|error| panic!("{label}: sidecar violates its schema: {error}"));
    }
}

#[test]
fn a_single_true_arm_never_becomes_a_rejection_alternative() {
    let freeze = freeze();
    let case = freeze["matrix"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["id"] == "86-C170-P-or")
        .unwrap();
    let (_, proof) = run_case(case, "postgresql");
    let alternatives = exact(proof);
    let terminal = &alternatives.terminals()[0];
    for alternative in terminal.alternatives() {
        let a = alternative
            .requirements()
            .iter()
            .find(|requirement| requirement.column().name() == "a")
            .expect("a requirement");
        let b = alternative
            .requirements()
            .iter()
            .find(|requirement| requirement.column().name() == "b")
            .expect("b requirement");
        assert!(
            !(a.outcome().as_str() == "false" && b.outcome().as_str() == "true"),
            "A=FALSE, B=TRUE is TRUE through the other arm and must never be a rejection"
        );
    }
}
