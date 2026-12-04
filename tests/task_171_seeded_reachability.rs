//! TASK-171: seeded deterministic reachability and global compatibility.
//!
//! Expected selections, samples and compatibility are authored by hand in
//! `docs/task-171-acceptance-freeze.json` from the frozen TASK-170 canonical
//! alternative order and the reference SplitMix64 seed mapping, never from the
//! implementation.

#[path = "common/schema.rs"]
mod schema_validator;
#[path = "common/task_171.rs"]
mod task_171;

use std::collections::BTreeMap;

use schema_validator::SchemaValidator;
use serde_json::{json, Value};
use sql_semantic_protocol::{
    physical_seeded_reachability_plan, to_bundle_json, to_physical_seeded_reachability_json,
    AnalysisBundle, ColumnDomain, ColumnRef, ConstraintEnforcement, ConstraintEvidence,
    ConstraintProvenance, ConstraintSourceKind, GlobalCompatibility, LiteralValue, OutcomeGoal,
    PhysicalSeededReachabilityProof, RelationConstraint, RelationConstraintSet, SetMode,
    TerminalSeededReachability, ValueDomain, PROTOCOL_VERSION,
};
use task_171::{case, freeze, layer_id, snapshot};

fn statements(case: &Value) -> Vec<String> {
    if let Some(statements) = case["statements"]
        .as_array()
        .filter(|items| !items.is_empty())
    {
        return statements
            .iter()
            .map(|statement| {
                statement["sql"]
                    .as_str()
                    .expect("frozen statement SQL")
                    .to_string()
            })
            .collect();
    }
    case["terminals"]
        .as_array()
        .expect("frozen terminals")
        .iter()
        .map(|terminal| {
            terminal["sql"]
                .as_str()
                .expect("frozen terminal SQL")
                .to_string()
        })
        .collect()
}

fn columns(case: &Value) -> Vec<&str> {
    case["source_schema"]
        .as_array()
        .expect("frozen source schema")
        .iter()
        .map(|column| column["column"].as_str().expect("column name"))
        .collect()
}

fn bundle_for(case: &Value, dialect: &str) -> AnalysisBundle {
    let sql = statements(case);
    let sql = sql.iter().map(String::as_str).collect::<Vec<_>>();
    let columns = columns(case);
    task_171::analyze(&sql, dialect, task_171::RELATION, &columns)
}

fn goals(case: &Value, bundle: &AnalysisBundle) -> Vec<OutcomeGoal> {
    if let Some(statements) = case["statements"]
        .as_array()
        .filter(|items| !items.is_empty())
    {
        return statements
            .iter()
            .map(|statement| {
                OutcomeGoal::new(
                    layer_id(bundle, statement["input_id"].as_str().expect("input id")),
                    Some(
                        statement["requested_rows"]
                            .as_u64()
                            .expect("requested rows"),
                    ),
                    None,
                    Vec::new(),
                )
                .expect("valid outcome goal")
            })
            .collect();
    }
    case["terminals"]
        .as_array()
        .expect("frozen terminals")
        .iter()
        .map(|terminal| {
            OutcomeGoal::new(
                layer_id(bundle, terminal["input_id"].as_str().expect("input id")),
                Some(terminal["requested_rows"].as_u64().expect("requested rows")),
                None,
                Vec::new(),
            )
            .expect("valid outcome goal")
        })
        .collect()
}

fn seeds() -> Vec<u64> {
    (0..=15).collect()
}

fn run(case: &Value, dialect: &str) -> (AnalysisBundle, PhysicalSeededReachabilityProof) {
    let bundle = bundle_for(case, dialect);
    let proof = physical_seeded_reachability_plan(
        &bundle,
        &goals(case, &bundle),
        &[snapshot(task_171::RELATION, case)],
        &seeds(),
    );
    (bundle, proof)
}

fn exact(
    proof: PhysicalSeededReachabilityProof,
) -> sql_semantic_protocol::PhysicalSeededReachability {
    match proof {
        PhysicalSeededReachabilityProof::Exact(exact) => exact,
        other => panic!("expected exact seeded reachability, got {other:?}"),
    }
}

fn qualified(column: &ColumnRef) -> String {
    match column.relation() {
        Some(relation) => format!("{relation}.{}", column.name()),
        None => column.name().to_string(),
    }
}

fn frozen_scalar(value: &Value) -> LiteralValue {
    match value["kind"].as_str().expect("scalar kind") {
        "null" => LiteralValue::Null,
        "number" => LiteralValue::Number(
            value["lexical"]
                .as_str()
                .expect("number lexical")
                .to_string(),
        ),
        "text" => LiteralValue::Text(value["value"].as_str().expect("text").to_string()),
        "boolean" => LiteralValue::Boolean(value["value"].as_bool().expect("boolean")),
        other => panic!("unsupported frozen scalar kind {other}"),
    }
}

fn frozen_sample_values(value: &Value) -> BTreeMap<String, LiteralValue> {
    value
        .as_object()
        .expect("frozen sample values")
        .iter()
        .map(|(qualified_name, scalar)| (qualified_name.clone(), frozen_scalar(scalar)))
        .collect()
}

fn selection_sample_values(
    values: &BTreeMap<ColumnRef, LiteralValue>,
) -> BTreeMap<String, LiteralValue> {
    values
        .iter()
        .map(|(column, value)| (qualified(column), value.clone()))
        .collect()
}

fn frozen_bound(value: &Value, inclusive: &Value) -> Option<(LiteralValue, bool)> {
    if value.is_null() {
        None
    } else {
        Some((
            frozen_plain_literal(value),
            inclusive.as_bool().expect("bound inclusivity"),
        ))
    }
}

fn assert_domains(actual: &[ColumnDomain], frozen: &Value, label: &str) {
    let actual = actual
        .iter()
        .map(|domain| (qualified(domain.column()), domain))
        .collect::<BTreeMap<_, _>>();
    let frozen = frozen.as_object().expect("frozen domains");
    assert_eq!(
        actual.keys().collect::<Vec<_>>(),
        frozen.keys().collect::<Vec<_>>(),
        "{label}: domain column set"
    );
    for (column, expected) in frozen {
        let domain = actual
            .get(column)
            .unwrap_or_else(|| panic!("{label}: missing domain for {column}"));
        assert_domain(domain, expected, &format!("{label}/{column}"));
    }
}

fn assert_domain(domain: &ColumnDomain, expected: &Value, label: &str) {
    let kind = expected["kind"].as_str().expect("domain kind");
    match (domain.domain(), kind) {
        (ValueDomain::Set(set), "set") => {
            let mode = match expected["mode"].as_str() {
                Some("exclude") => SetMode::Exclude,
                Some("include") | None => SetMode::Include,
                Some(other) => panic!("{label}: unsupported set mode {other}"),
            };
            assert_eq!(set.mode(), mode, "{label}: set mode");
            let mut actual = set
                .values()
                .iter()
                .map(|literal| literal.value().clone())
                .collect::<Vec<_>>();
            actual.sort_by_key(|value| format!("{value:?}"));
            let mut expected_values = expected["values"]
                .as_array()
                .expect("frozen set values")
                .iter()
                .map(frozen_plain_literal)
                .collect::<Vec<_>>();
            expected_values.sort_by_key(|value| format!("{value:?}"));
            assert_eq!(actual, expected_values, "{label}: set values");
        }
        (ValueDomain::Ranges(ranges), "ranges") => {
            let frozen = expected["ranges"]
                .as_array()
                .expect("frozen ranges")
                .first()
                .expect("one frozen range");
            assert_eq!(ranges.ranges().len(), 1, "{label}: one frozen range");
            let range = &ranges.ranges()[0];
            assert_eq!(
                range
                    .lower()
                    .map(|bound| (bound.value().value().clone(), bound.inclusive())),
                frozen_bound(&frozen["lower"], &frozen["lower_inclusive"]),
                "{label}: lower bound"
            );
            assert_eq!(
                range
                    .upper()
                    .map(|bound| (bound.value().value().clone(), bound.inclusive())),
                frozen_bound(&frozen["upper"], &frozen["upper_inclusive"]),
                "{label}: upper bound"
            );
        }
        (ValueDomain::Empty, "empty") => {
            assert_eq!(expected["values"].as_array().expect("values").len(), 0);
            assert!(expected["lower"].is_null());
            assert!(expected["upper"].is_null());
        }
        (ValueDomain::Unbounded, "unbounded") => {}
        (other, expected_kind) => {
            panic!("{label}: domain {other:?} does not match frozen kind {expected_kind}")
        }
    }
    assert_eq!(
        domain.domain().admits_null(),
        expected["contains_null"].as_bool(),
        "{label}: NULL admission"
    );
}

fn frozen_plain_literal(value: &Value) -> LiteralValue {
    match value {
        Value::Null => LiteralValue::Null,
        Value::Number(number) => LiteralValue::Number(number.to_string()),
        Value::String(text) => LiteralValue::Text(text.clone()),
        Value::Bool(flag) => LiteralValue::Boolean(*flag),
        other => panic!("unsupported frozen literal {other}"),
    }
}

fn index_for(frozen_seed: &Value, terminal: &str) -> usize {
    let key = match terminal {
        "T1" => "t1_index",
        "T2" => "t2_index",
        other => panic!("unexpected terminal label {other}"),
    };
    frozen_seed[key].as_u64().expect("frozen seed index") as usize
}

fn assert_terminal_reachability(terminal: &TerminalSeededReachability, frozen: &Value) {
    let label = frozen["label"].as_str().expect("terminal label");
    assert_eq!(
        terminal.requested_rows(),
        frozen["requested_rows"].as_u64().unwrap(),
        "{label}"
    );
    assert_eq!(
        terminal.present_rows(),
        frozen["present_rows"].as_u64().unwrap(),
        "{label}"
    );
    assert_eq!(
        terminal.availability().as_str(),
        frozen["availability"].as_str().unwrap(),
        "{label}"
    );
    assert_eq!(
        terminal
            .referenced_source_columns()
            .iter()
            .map(qualified)
            .collect::<Vec<_>>(),
        frozen["reference_source_columns"]
            .as_array()
            .unwrap()
            .iter()
            .map(|column| column.as_str().unwrap().to_string())
            .collect::<Vec<_>>(),
        "{label}: referenced source columns"
    );
    assert_domains(
        terminal.source_domains(),
        &frozen["typed_source_domains"],
        &format!("{label}: source domains"),
    );
    assert_domains(
        terminal.output_domains(),
        &frozen["typed_output_domains"],
        &format!("{label}: output domains"),
    );
    let feasible = frozen["alternatives"]
        .as_array()
        .unwrap()
        .iter()
        .map(|alternative| alternative["alternative_id"].as_str().unwrap().to_string())
        .collect::<Vec<_>>();
    assert_eq!(
        terminal.feasible_alternative_ids(),
        feasible,
        "{label}: feasible ids"
    );
    assert_eq!(
        terminal.reached_alternative_ids(),
        feasible,
        "{label}: every feasible alternative is reached over 0..=15"
    );
    assert!(terminal.unreached_alternative_ids().is_empty(), "{label}");
    assert!(
        terminal.boundary().is_none(),
        "{label}: no selection boundary"
    );
    let impossible = terminal
        .impossible_outcomes()
        .iter()
        .map(|outcome| {
            json!({
                "leaf_path": outcome.leaf_path(),
                "column": qualified(outcome.column()),
                "outcome": outcome.outcome().as_str(),
                "reason": outcome.reason(),
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(
        impossible,
        frozen["impossible_outcomes"].as_array().unwrap().clone(),
        "{label}: impossible outcomes"
    );
}

/// Validate one emitted sidecar against the status-conditioned schema arms.
fn validate_sidecar(document: &Value) {
    let sidecar_schema: Value =
        serde_json::from_str(include_str!("../schema/seeded-reachability.schema.json"))
            .expect("valid seeded-reachability schema");
    let legacy: Value = serde_json::from_str(include_str!("../schema/protocol-v0.schema.json"))
        .expect("valid legacy domain schema");
    let validator = SchemaValidator::new(
        sidecar_schema,
        vec![("schema/protocol-v0.schema.json".to_string(), legacy)],
    );
    validator
        .validate(document)
        .unwrap_or_else(|error| panic!("sidecar violates its schema: {error}"));
}

fn assert_exact_case(case: &Value) {
    let label = case["id"].as_str().expect("case id");
    let (bundle, proof) = run(case, "postgresql");
    let document: Value =
        serde_json::from_str(&to_physical_seeded_reachability_json(&bundle, &proof)).unwrap();
    assert_eq!(document["kind"], "physical_seeded_reachability", "{label}");
    assert_eq!(document["status"], "exact", "{label}");
    assert_eq!(document["protocol_version"], env!("CARGO_PKG_VERSION"));
    assert!(document["reason"].is_null());
    assert!(document["terminal_id"].is_null());

    let exact = exact(proof);
    assert_eq!(exact.snapshot().relation(), task_171::RELATION);
    assert_eq!(exact.seeds(), seeds());
    let frozen_terminals = case["terminals"].as_array().expect("frozen terminals");
    assert_eq!(exact.terminals().len(), frozen_terminals.len());
    for (terminal, frozen) in exact.terminals().iter().zip(frozen_terminals) {
        assert_eq!(
            terminal.terminal_id(),
            layer_id(&bundle, frozen["input_id"].as_str().unwrap()),
            "{label}: terminal identity"
        );
        assert_eq!(
            terminal.predicate_id(),
            format!("{}/where", terminal.terminal_id()),
            "{label}: predicate identity"
        );
        assert_terminal_reachability(terminal, frozen);
    }

    let frozen_matrix = case["seed_matrix"].as_array().expect("frozen seed matrix");
    assert_eq!(exact.seed_assignments().len(), frozen_matrix.len());
    assert_eq!(
        document["seed_assignments"].as_array().unwrap().len(),
        frozen_matrix.len()
    );
    for (assignment, frozen_seed) in exact.seed_assignments().iter().zip(frozen_matrix) {
        assert_eq!(assignment.seed(), frozen_seed["seed"].as_u64().unwrap());
        assert_eq!(assignment.selections().len(), exact.terminals().len());
        for ((selection, terminal), frozen_terminal) in assignment
            .selections()
            .iter()
            .zip(exact.terminals())
            .zip(frozen_terminals)
        {
            let frozen_label = frozen_terminal["label"].as_str().unwrap();
            let index = index_for(frozen_seed, frozen_label);
            let alternative = &frozen_terminal["alternatives"][index];
            assert_eq!(selection.terminal_id(), terminal.terminal_id());
            assert_eq!(
                selection.alternative_id(),
                alternative["alternative_id"].as_str().unwrap(),
                "{label}/{frozen_label}/seed {}",
                assignment.seed()
            );
            assert_eq!(
                selection.goal().as_str(),
                alternative["goal"].as_str().unwrap()
            );
            assert_eq!(
                selection
                    .rejected_columns()
                    .iter()
                    .map(qualified)
                    .collect::<Vec<_>>(),
                alternative["rejected_columns"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|column| column.as_str().unwrap().to_string())
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                selection_sample_values(selection.sample_values()),
                frozen_sample_values(&alternative["sample_values"])
            );
        }
        match frozen_seed["compatibility"].as_str().unwrap() {
            "compatible" => {
                assert_eq!(assignment.compatibility().status(), "compatible");
                let mut expected = BTreeMap::new();
                for selection in assignment.selections() {
                    for (column, value) in selection.sample_values() {
                        expected.insert(column.clone(), value.clone());
                    }
                }
                assert_eq!(
                    assignment.compatibility().combined_sample_values(),
                    Some(&expected),
                    "{label}/seed {}",
                    assignment.seed()
                );
            }
            "incompatible" => {
                let GlobalCompatibility::Incompatible {
                    reason,
                    column,
                    terminal_ids,
                    values,
                } = assignment.compatibility()
                else {
                    panic!("{label}/seed {}: expected incompatible", assignment.seed());
                };
                assert_eq!(reason, "seeded_assignment_conflicting_shared_column");
                assert_eq!(
                    qualified(column),
                    frozen_seed["conflict_column"].as_str().unwrap()
                );
                assert_eq!(
                    terminal_ids,
                    &exact
                        .terminals()
                        .iter()
                        .map(|terminal| terminal.terminal_id().to_string())
                        .collect::<Vec<_>>()
                );
                assert_eq!(
                    values
                        .iter()
                        .map(|value| match value {
                            LiteralValue::Number(text) => text.parse::<i64>().unwrap(),
                            other => panic!("unexpected conflict literal {other:?}"),
                        })
                        .collect::<Vec<_>>(),
                    frozen_seed["conflict_values"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|value| value.as_i64().unwrap())
                        .collect::<Vec<_>>()
                );
            }
            other => panic!("{label}: unsupported frozen compatibility {other}"),
        }
    }

    validate_sidecar(&document);
}

#[test]
fn frozen_exact_cases_reproduce_every_seeded_selection_and_compatibility() {
    let freeze = freeze();
    for id in ["86-C171-P-seeded", "86-C171-N-incompatible"] {
        assert_exact_case(case(&freeze, id));
    }
}

#[test]
fn p_selections_cover_both_rejected_columns_and_the_two_valued_impossible_outcome() {
    let freeze = freeze();
    let frozen_case = case(&freeze, "86-C171-P-seeded");
    let (bundle, proof) = run(frozen_case, "postgresql");
    let exact = exact(proof);
    let t1 = exact
        .terminals()
        .iter()
        .find(|terminal| terminal.terminal_id() == layer_id(&bundle, "task-171-0"))
        .expect("T1 terminal");
    assert!(
        t1.impossible_outcomes().iter().any(|outcome| {
            outcome.column().name() == "a"
                && outcome.outcome().as_str() == "unknown"
                && outcome.reason() == "two_valued_predicate_has_no_unknown"
        }),
        "T1 must carry the two-valued impossible outcome"
    );
    let rejected = exact
        .seed_assignments()
        .iter()
        .flat_map(|assignment| assignment.selections())
        .filter(|selection| selection.terminal_id() == t1.terminal_id())
        .flat_map(|selection| selection.rejected_columns().iter().map(qualified))
        .collect::<std::collections::BTreeSet<_>>();
    assert!(rejected.contains("t.a"), "T1 selections reject t.a");
    assert!(rejected.contains("t.b"), "T1 selections reject t.b");
}

#[test]
fn n_incompatible_is_compatible_exactly_on_the_frozen_seed_set() {
    let freeze = freeze();
    let frozen_case = case(&freeze, "86-C171-N-incompatible");
    let (_, proof) = run(frozen_case, "postgresql");
    let exact = exact(proof);
    let compatible = exact
        .seed_assignments()
        .iter()
        .filter(|assignment| assignment.compatibility().status() == "compatible")
        .map(|assignment| assignment.seed())
        .collect::<Vec<_>>();
    assert_eq!(compatible, vec![0, 7, 12, 13]);
    for assignment in exact.seed_assignments() {
        if assignment.compatibility().status() == "incompatible" {
            assert_eq!(
                assignment.compatibility().column().map(qualified),
                Some("t.a".to_string())
            );
        }
    }
}

#[test]
fn required_row_deficit_propagates_the_plan_level_impossible_without_selections() {
    let freeze = freeze();
    let frozen_case = case(&freeze, "86-C171-P-seeded");
    let bundle = bundle_for(frozen_case, "postgresql");
    let goals =
        [OutcomeGoal::new(layer_id(&bundle, "task-171-0"), Some(6), None, Vec::new()).unwrap()];
    let proof = physical_seeded_reachability_plan(
        &bundle,
        &goals,
        &[snapshot(task_171::RELATION, frozen_case)],
        &seeds(),
    );
    assert!(
        matches!(
            &proof,
            PhysicalSeededReachabilityProof::Impossible {
                reason,
                terminal_id: None
            } if reason == "requested_rows_unreachable"
        ),
        "a requested-row deficit propagates as plan-level Impossible: {proof:?}"
    );
    let document: Value =
        serde_json::from_str(&to_physical_seeded_reachability_json(&bundle, &proof)).unwrap();
    assert_eq!(document["status"], "impossible");
    assert_eq!(document["reason"], "requested_rows_unreachable");
    assert_eq!(document["terminals"], json!([]));
    assert_eq!(document["seed_assignments"], json!([]));
    validate_sidecar(&document);
}

#[test]
fn opaque_residual_propagates_status_reason_and_no_selections() {
    let freeze = freeze();
    let frozen_case = case(&freeze, "86-C171-N-residual");
    let (bundle, proof) = run(frozen_case, "postgresql");
    let PhysicalSeededReachabilityProof::Residual {
        reason,
        terminal_id,
    } = &proof
    else {
        panic!("expected residual propagation, got {proof:?}");
    };
    assert_eq!(reason, "terminal_boolean_witness_not_exact");
    assert_eq!(terminal_id, &None);
    let document: Value =
        serde_json::from_str(&to_physical_seeded_reachability_json(&bundle, &proof)).unwrap();
    assert_eq!(document["status"], "residual");
    assert_eq!(document["reason"], "terminal_boolean_witness_not_exact");
    assert!(document["terminal_id"].is_null());
    assert_eq!(document["seeds"], json!([]));
    assert_eq!(document["terminals"], json!([]));
    assert_eq!(document["seed_assignments"], json!([]));
    validate_sidecar(&document);
}

#[test]
fn empty_seed_set_is_a_plan_level_residual() {
    let freeze = freeze();
    let frozen_case = case(&freeze, "86-C171-P-seeded");
    let bundle = bundle_for(frozen_case, "postgresql");
    let proof = physical_seeded_reachability_plan(
        &bundle,
        &goals(frozen_case, &bundle),
        &[snapshot(task_171::RELATION, frozen_case)],
        &[],
    );
    assert!(
        matches!(
            &proof,
            PhysicalSeededReachabilityProof::Residual {
                reason,
                terminal_id: None
            } if reason == "seeded_seed_set_empty"
        ),
        "an empty seed set is a typed residual: {proof:?}"
    );
}

fn enforced_evidence() -> Vec<ConstraintEvidence> {
    vec![ConstraintEvidence::new(
        ConstraintProvenance::new(ConstraintSourceKind::ExternalMetadata, "task-171-test").unwrap(),
        ConstraintEnforcement::Enforced,
    )]
}

#[test]
fn enforced_not_null_b_removes_null_samples_and_keeps_the_plan_deterministic() {
    let freeze = freeze();
    let frozen_case = case(&freeze, "86-C171-P-seeded");
    let mut bundle = bundle_for(frozen_case, "postgresql");
    let constraints = RelationConstraintSet::new(
        task_171::RELATION,
        vec![RelationConstraint::not_null("b", enforced_evidence()).unwrap()],
    )
    .unwrap();
    bundle.enrich_relation_constraints(&[constraints]);
    let goals = goals(frozen_case, &bundle);
    let snapshot = snapshot(task_171::RELATION, frozen_case);
    let first = physical_seeded_reachability_plan(
        &bundle,
        &goals,
        std::slice::from_ref(&snapshot),
        &seeds(),
    );
    let exact = exact(first);
    let t1 = exact
        .terminals()
        .iter()
        .find(|terminal| terminal.terminal_id() == layer_id(&bundle, "task-171-0"))
        .expect("T1 terminal");
    assert!(
        t1.impossible_outcomes().iter().any(|outcome| {
            outcome.column().name() == "b"
                && outcome.outcome().as_str() == "unknown"
                && outcome.reason() == "column_does_not_admit_null"
        }),
        "an enforced NOT NULL b has no UNKNOWN region"
    );
    for assignment in exact.seed_assignments() {
        for selection in assignment.selections() {
            if let Some(value) = selection
                .sample_values()
                .iter()
                .find(|(column, _)| column.name() == "b")
                .map(|(_, value)| value)
            {
                assert!(
                    !matches!(value, LiteralValue::Null),
                    "seed {} selected a NULL b",
                    assignment.seed()
                );
            }
        }
    }
    let first_json = to_physical_seeded_reachability_json(&bundle, &exact_proof(&exact));
    let second = physical_seeded_reachability_plan(&bundle, &goals, &[snapshot], &seeds());
    let second_json = to_physical_seeded_reachability_json(&bundle, &second);
    assert_eq!(first_json, second_json);
}

fn exact_proof(
    exact: &sql_semantic_protocol::PhysicalSeededReachability,
) -> PhysicalSeededReachabilityProof {
    PhysicalSeededReachabilityProof::Exact(exact.clone())
}

#[test]
fn sidecar_is_opt_in_deterministic_and_the_root_and_version_are_unchanged() {
    let freeze = freeze();
    let frozen_case = case(&freeze, "86-C171-P-seeded");
    let (bundle, proof) = run(frozen_case, "postgresql");
    let before = to_bundle_json(&bundle);
    let first = to_physical_seeded_reachability_json(&bundle, &proof);
    let second = to_physical_seeded_reachability_json(&bundle, &proof);
    assert_eq!(first, second);
    assert_eq!(before, to_bundle_json(&bundle));
    assert!(!before.contains("physical_seeded_reachability"));
    let document: Value = serde_json::from_str(&first).unwrap();
    assert_eq!(document["protocol_version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(PROTOCOL_VERSION, env!("CARGO_PKG_VERSION"));
    assert_eq!(document["kind"], "physical_seeded_reachability");
    let active_schema = include_str!("../schema/protocol.schema.json");
    assert!(!active_schema.contains("physical_seeded_reachability"));
}
