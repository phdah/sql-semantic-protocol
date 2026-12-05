//! TASK-172: re-execute the TASK-169/170/171 parent evidence and map all nine
//! original TASK-86 acceptance criteria. This certifies child evidence only;
//! TASK-86 and TASK-91 stay open.

#[path = "common/frozen_reader.rs"]
pub mod frozen_reader;
#[path = "common/task_169.rs"]
pub mod task_169;
#[path = "common/task_170_freeze.rs"]
pub mod task_170_freeze;
#[path = "common/task_171_freeze.rs"]
pub mod task_171_freeze;
#[path = "common/task_172.rs"]
pub mod task_172;

use std::collections::BTreeSet;

use serde_json::Value;
use sql_semantic_protocol::{
    physical_rejection_alternatives_plan, physical_seeded_reachability_plan,
    physical_terminal_outcome_vectors_plan, OutcomeGoal, PhysicalRejectionAlternativesProof,
    PhysicalSeededReachabilityProof, PhysicalTerminalOutcomeVectorProof,
};
use task_169::layer_id;

#[test]
fn task_169_terminal_vectors_still_prove_the_shared_source() {
    let statements = [
        task_169::T_OR,
        task_169::T_AND,
        task_169::T_A,
        task_169::T_B,
    ];
    let bundle = task_172::analyze_with_prefix(
        &statements,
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
    let proof = physical_terminal_outcome_vectors_plan(&bundle, &goals, &[task_169::snapshot("t")]);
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
    let freeze = task_171_freeze::freeze();
    let seeds = (0..=15).collect::<Vec<_>>();
    for id in [
        "86-C171-P-seeded",
        "86-C171-N-incompatible",
        "86-C171-N-residual",
    ] {
        let case = task_171_freeze::case(&freeze, id);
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
        let snapshot = task_171_freeze::snapshot("t", case);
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
    let parent = include_str!(
        "../.backlog/tasks/task-86 - prove-multioutcome-positive-and-negative-classification.md"
    );
    let acceptance = parent
        .split("<!-- AC:BEGIN -->")
        .nth(1)
        .expect("TASK-86 acceptance section")
        .split("<!-- AC:END -->")
        .next()
        .expect("TASK-86 acceptance section end");
    let plain = acceptance.replace(['*', '_'], "");
    for (ac, entry) in map {
        let criterion = entry["criterion"].as_str().expect("AC criterion identity");
        let criterion = criterion.replace(['*', '_'], "");
        assert!(
            plain.contains(&criterion),
            "AC {ac} must name the real TASK-86 criterion: {criterion}"
        );
        let evidence = entry["evidence"].as_str().expect("AC evidence");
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
