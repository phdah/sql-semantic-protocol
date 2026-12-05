//! TASK-172: re-execute the TASK-169/170/171 parent evidence and map all nine
//! original TASK-86 acceptance criteria. This certifies child evidence only;
//! TASK-86 and TASK-91 stay open.

#[path = "common/layer.rs"]
pub mod layer;
#[path = "common/task_170_freeze.rs"]
pub mod task_170_freeze;
#[path = "common/task_172.rs"]
pub mod task_172;
#[path = "common/task_172_literal.rs"]
pub mod task_172_literal;

use std::collections::{BTreeMap, BTreeSet};

use layer::layer_id;
use serde_json::Value;
use sql_semantic_protocol::{
    physical_rejection_alternatives_plan, physical_seeded_reachability_plan,
    physical_terminal_outcome_vectors_plan, LiteralValue, OutcomeGoal,
    PhysicalRejectionAlternativesProof, PhysicalSeededReachabilityProof,
    PhysicalTerminalOutcomeVectorProof, PhysicalWriteRow, PhysicalWriteState,
};
use task_172_literal::literal;

const TASK_169_SQL: [&str; 4] = [
    "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 OR b > 0",
    "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 AND b > 0",
    "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0",
    "SELECT a AS a_out, b AS b_out FROM t WHERE b > 0",
];

fn task_169_snapshot() -> PhysicalWriteState {
    let rows = [
        (Some(1), Some(0)),
        (Some(-1), Some(1)),
        (Some(-1), Some(0)),
        (None, Some(0)),
        (Some(1), None),
        (Some(-1), Some(1)),
    ]
    .into_iter()
    .map(|(left, right)| {
        let value = |value: Option<i64>| {
            value.map_or(LiteralValue::Null, |value| {
                LiteralValue::Number(value.to_string())
            })
        };
        let values = BTreeMap::from([
            ("a".to_string(), value(left)),
            ("b".to_string(), value(right)),
        ]);
        PhysicalWriteRow::new(values).expect("nonempty row")
    })
    .collect::<Vec<_>>();
    PhysicalWriteState::new("t", rows).expect("TASK-169 source")
}

fn freeze_snapshot(relation: &str, node: &Value) -> PhysicalWriteState {
    let rows = node["source_snapshot"]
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
    PhysicalWriteState::new(relation, rows).expect("frozen source state")
}

#[test]
fn task_169_terminal_vectors_still_prove_the_shared_source() {
    let bundle = task_172::analyze_with_prefix(
        &TASK_169_SQL,
        "postgresql",
        &[("t", &[("a", "INTEGER"), ("b", "INTEGER")][..])],
        "task-169",
    )
    .expect("TASK-169 fixture analyzes");
    let goals = [4_u64, 0, 2, 2]
        .into_iter()
        .enumerate()
        .map(|(index, rows)| {
            OutcomeGoal::new(
                layer_id(&bundle, &format!("task-169-{index}")),
                Some(rows),
                None,
                Vec::new(),
            )
            .unwrap()
        })
        .collect::<Vec<_>>();
    let proof = physical_terminal_outcome_vectors_plan(&bundle, &goals, &[task_169_snapshot()]);
    let PhysicalTerminalOutcomeVectorProof::Exact(vectors) = proof else {
        panic!("TASK-169 re-execution must stay exact: {proof:?}");
    };
    let present = vectors
        .terminals()
        .iter()
        .map(|terminal| terminal.present_rows())
        .collect::<Vec<_>>();
    assert_eq!(present, vec![4, 0, 2, 2]);
    assert_eq!(vectors.rows().len(), 6);
}

#[test]
fn task_170_rejection_alternatives_still_match_the_frozen_classifications() {
    let freeze = task_170_freeze::freeze();
    let columns = freeze["typed_source_schema"]
        .as_array()
        .expect("typed source schema")
        .iter()
        .map(|column| column["column"].as_str().expect("column"))
        .collect::<Vec<_>>();
    let column_refs = columns
        .iter()
        .map(|column| (*column, "INTEGER"))
        .collect::<Vec<_>>();
    for entry in freeze["matrix"].as_array().expect("matrix") {
        let case = task_170_freeze::case(&freeze, entry["id"].as_str().expect("case id"));
        let sql = case["terminals"]
            .as_array()
            .expect("terminals")
            .iter()
            .map(|terminal| terminal["sql"].as_str().expect("SQL"))
            .collect::<Vec<_>>();
        let bundle = task_172::analyze_with_prefix(
            &sql,
            "postgresql",
            &[("t", column_refs.as_slice())],
            "task-170",
        )
        .expect("TASK-170 fixture analyzes");
        let goals = case["terminals"]
            .as_array()
            .expect("terminals")
            .iter()
            .enumerate()
            .map(|(index, terminal)| {
                OutcomeGoal::new(
                    layer_id(&bundle, &format!("task-170-{index}")),
                    Some(terminal["requested_rows"].as_u64().expect("requested rows")),
                    None,
                    Vec::new(),
                )
                .unwrap()
            })
            .collect::<Vec<_>>();
        let proof = physical_rejection_alternatives_plan(
            &bundle,
            &goals,
            &[task_170_freeze::snapshot("t", case)],
        );
        let actual = match proof {
            PhysicalRejectionAlternativesProof::Exact(_) => "Exact",
            PhysicalRejectionAlternativesProof::Impossible { .. } => "Impossible",
            PhysicalRejectionAlternativesProof::Residual { .. } => "Residual",
        };
        assert_eq!(
            actual,
            case["expected_classification"].as_str().unwrap(),
            "TASK-170 {}",
            case["id"]
        );
    }
}

#[test]
fn task_171_seeded_reachability_still_matches_the_frozen_classifications() {
    let freeze: Value =
        serde_json::from_str(include_str!("../docs/task-171-acceptance-freeze.json"))
            .expect("valid TASK-171 freeze");
    let seeds = (0..=15).collect::<Vec<_>>();
    for id in [
        "86-C171-P-seeded",
        "86-C171-N-incompatible",
        "86-C171-N-residual",
    ] {
        let case = freeze["matrix"]
            .as_array()
            .expect("matrix")
            .iter()
            .find(|case| case["id"] == id)
            .unwrap_or_else(|| panic!("missing TASK-171 case {id}"));
        let statements = case["terminals"]
            .as_array()
            .expect("terminals")
            .iter()
            .map(|terminal| terminal["sql"].as_str().expect("SQL"))
            .collect::<Vec<_>>();
        let columns = case["source_schema"]
            .as_array()
            .expect("source schema")
            .iter()
            .map(|column| column["column"].as_str().expect("column"))
            .collect::<Vec<_>>();
        let column_refs = columns
            .iter()
            .map(|column| (*column, "INTEGER"))
            .collect::<Vec<_>>();
        let bundle = task_172::analyze_with_prefix(
            &statements,
            "postgresql",
            &[("t", column_refs.as_slice())],
            "task-171",
        )
        .expect("TASK-171 fixture analyzes");
        let goals = case["terminals"]
            .as_array()
            .expect("terminals")
            .iter()
            .enumerate()
            .map(|(index, terminal)| {
                OutcomeGoal::new(
                    layer_id(&bundle, &format!("task-171-{index}")),
                    Some(terminal["requested_rows"].as_u64().expect("requested rows")),
                    None,
                    Vec::new(),
                )
                .unwrap()
            })
            .collect::<Vec<_>>();
        let snapshot = freeze_snapshot("t", case);
        let proof = physical_seeded_reachability_plan(&bundle, &goals, &[snapshot], &seeds);
        let actual = match proof {
            PhysicalSeededReachabilityProof::Exact(_) => "Exact",
            PhysicalSeededReachabilityProof::Impossible { .. } => "Impossible",
            PhysicalSeededReachabilityProof::Residual { .. } => "Residual",
        };
        assert_eq!(
            actual,
            case["expected_classification"].as_str().unwrap(),
            "TASK-171 {id}"
        );
    }
}

#[test]
fn verification_maps_all_nine_original_parent_acceptance_criteria() {
    let verification: Value = serde_json::from_str(include_str!(
        "../docs/task-172-acceptance-verification.json"
    ))
    .expect("valid TASK-172 verification");
    let map = verification["parent_task86_ac_map"]
        .as_object()
        .expect("parent AC map");
    let keys = map.keys().map(String::as_str).collect::<BTreeSet<_>>();
    assert_eq!(
        keys,
        ["1", "2", "3", "4", "5", "6", "7", "8", "9"]
            .into_iter()
            .collect::<BTreeSet<_>>()
    );
    for (ac, evidence) in map {
        let evidence = evidence.as_str().expect("AC evidence");
        assert!(!evidence.trim().is_empty(), "AC {ac} needs evidence");
    }
    assert_eq!(verification["parent_task86_signoff"], false);
    assert_eq!(verification["task91_release_gate"], "open");
    assert_eq!(
        verification["status"],
        "task_172_implementation_complete_pending_review_and_merge"
    );
}

#[test]
fn sibling_acceptance_artifacts_remain_present_and_bounded() {
    for (path, owner, parent) in [
        (
            include_str!("../docs/task-169-acceptance-freeze.json"),
            "TASK-169",
            "TASK-86",
        ),
        (
            include_str!("../docs/task-170-acceptance-freeze.json"),
            "TASK-170",
            "TASK-86",
        ),
        (
            include_str!("../docs/task-171-acceptance-freeze.json"),
            "TASK-171",
            "TASK-86",
        ),
    ] {
        let freeze: Value = serde_json::from_str(path).expect("valid sibling freeze");
        assert_eq!(freeze["owner"], owner);
        assert_eq!(freeze["parent"], parent);
        assert_eq!(freeze["frozen_before_semantic_changes"], true);
    }
}
