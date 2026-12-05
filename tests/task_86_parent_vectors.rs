//! TASK-86 parent per-source membership and counterfactual evidence.
//!
//! These tests re-execute the merged TASK-169 and TASK-170 public planners over
//! the frozen child fixtures. The expected cells, alternatives and typed
//! impossible outcomes come from the child freezes and the parent freeze, never
//! from the implementation.

#[path = "common/task_86_freeze.rs"]
mod task_86_freeze;

#[path = "common/domain_assert.rs"]
mod domain_assert;

#[path = "common/task_169.rs"]
mod task_169;

#[path = "common/task_86_input.rs"]
pub mod task_86_input;

mod task_170 {
    pub use crate::task_86_input::task_170::*;
}

mod layer {
    pub use crate::task_169::layer_id;
}

mod frozen_reader {
    pub use crate::task_172_freeze::frozen_reader::*;
}

mod typed_analysis {
    pub use crate::task_172::typed_analysis::*;
}

#[path = "common/task_172.rs"]
pub mod task_172;

#[path = "common/task_172_freeze.rs"]
pub mod task_172_freeze;

#[path = "common/task_172_input.rs"]
pub mod task_172_input;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use sql_semantic_protocol::{
    physical_rejection_alternatives_plan, physical_terminal_outcome_vectors_plan, AnalysisBundle,
    ComparisonOperator, LiteralValue, OutcomeGoal, PhysicalProjectTerminalMembership,
    PhysicalProjectTerminalSnapshotProof, PhysicalRejectionAlternativesProof,
    PhysicalSourceRowVector, PhysicalTerminalOutcomeVectorProof, PhysicalTerminalSummary,
    PhysicalWriteState, RejectionLeafOutcome, RejectionRequirementCondition, SqlTruth,
};
use task_86_freeze::{case as parent_case, child_case};

fn qualified_name(column: &sql_semantic_protocol::ColumnRef) -> String {
    match column.relation() {
        Some(relation) => format!("{relation}.{}", column.name()),
        None => column.name().to_string(),
    }
}

fn truth(text: &str) -> SqlTruth {
    match text {
        "true" => SqlTruth::True,
        "false" => SqlTruth::False,
        "unknown" => SqlTruth::Unknown,
        other => panic!("unknown frozen truth {other}"),
    }
}

fn operator_name(operator: ComparisonOperator) -> &'static str {
    match operator {
        ComparisonOperator::Eq => "eq",
        ComparisonOperator::Neq => "neq",
        ComparisonOperator::Lt => "lt",
        ComparisonOperator::Lte => "lte",
        ComparisonOperator::Gt => "gt",
        ComparisonOperator::Gte => "gte",
        ComparisonOperator::IsDistinctFrom => "is_distinct_from",
        ComparisonOperator::IsNotDistinctFrom => "is_not_distinct_from",
    }
}

fn requirement_condition(condition: &RejectionRequirementCondition) -> Value {
    match condition {
        RejectionRequirementCondition::Comparison { operator, literal } => {
            serde_json::json!({
                "kind": "comparison",
                "operator": operator_name(*operator),
                "literal": literal,
            })
        }
        RejectionRequirementCondition::NullTest { negated } => {
            serde_json::json!({"kind": "null_test", "negated": negated})
        }
    }
}

fn terminal<'a>(
    vectors: &'a sql_semantic_protocol::PhysicalTerminalOutcomeVectors,
    id: &str,
) -> &'a PhysicalTerminalSummary {
    vectors
        .terminals()
        .iter()
        .find(|terminal| terminal.terminal_id() == id)
        .unwrap_or_else(|| panic!("missing terminal {id}"))
}

fn truth_for(row: &PhysicalSourceRowVector, terminal_id: &str) -> SqlTruth {
    row.truths()
        .iter()
        .find(|cell| cell.terminal_id() == terminal_id)
        .unwrap_or_else(|| panic!("missing cell for {terminal_id}"))
        .truth()
}

fn analyze_169(statements: &[&str]) -> AnalysisBundle {
    typed_analysis::analyze(statements, "postgresql", "t", &["a", "b"], "task-169")
}

fn goal(bundle: &AnalysisBundle, input_id: &str, rows: u64) -> OutcomeGoal {
    OutcomeGoal::new(
        task_169::layer_id(bundle, input_id),
        Some(rows),
        None,
        Vec::new(),
    )
    .expect("valid outcome goal")
}

fn snapshot_169() -> PhysicalWriteState {
    task_169::snapshot("t")
}

/// The frozen TASK-169 typed domains for one parent membership terminal label.
///
/// The two positive child cases split the four labels, so the label lookup keeps
/// the child freeze authoritative without copying a domain value.
fn task_169_domains(label: &str) -> (Value, Value) {
    for case_id in ["86-C169-P-vectors", "86-C169-P-columns"] {
        let case = child_case("TASK-169", case_id);
        if case["typed_output_domains"].get(label).is_some() {
            return (
                case["typed_source_domains"][label].clone(),
                case["typed_output_domains"][label].clone(),
            );
        }
    }
    panic!("missing TASK-169 typed domains for {label}");
}

#[test]
fn task_169_operand_vectors_keep_positive_false_unknown_and_proven_absence() {
    let parent = parent_case("86-PARENT-MEMBERSHIP-P");
    let expected = parent["expected_terminals"]
        .as_array()
        .expect("frozen parent terminals");
    assert_eq!(expected.len(), 4);
    assert_eq!(parent["source_rows"], 6);

    // The shared fixture builder and the frozen source agree on every row.
    let source = snapshot_169();
    let expected_rows = [
        task_169::physical_row(Some(1), Some(0)),
        task_169::physical_row(Some(-1), Some(1)),
        task_169::physical_row(Some(-1), Some(0)),
        task_169::physical_row(None, Some(0)),
        task_169::physical_row(Some(1), None),
        task_169::physical_row(Some(-1), Some(1)),
    ];
    assert_eq!(source.rows(), expected_rows.as_slice());

    let statements = [
        task_169::T_OR,
        task_169::T_AND,
        task_169::T_A,
        task_169::T_B,
    ];
    let bundle = analyze_169(&statements);
    let goals = [4_u64, 0, 2, 2]
        .into_iter()
        .enumerate()
        .map(|(index, rows)| goal(&bundle, &format!("task-169-{index}"), rows))
        .collect::<Vec<_>>();
    let proof = physical_terminal_outcome_vectors_plan(&bundle, &goals, &[snapshot_169()]);
    let PhysicalTerminalOutcomeVectorProof::Exact(vectors) = proof else {
        panic!("expected exact parent membership vectors, got {proof:?}");
    };
    assert_eq!(vectors.sources(), &[snapshot_169()]);
    assert_eq!(vectors.rows().len(), 6);

    let ids = (0..expected.len())
        .map(|index| task_169::layer_id(&bundle, &format!("task-169-{index}")))
        .collect::<Vec<_>>();
    assert_eq!(
        ids,
        vectors
            .terminals()
            .iter()
            .map(|terminal| terminal.terminal_id().to_string())
            .collect::<Vec<_>>(),
        "terminals are ordered by canonical identity"
    );

    for (index, frozen) in expected.iter().enumerate() {
        let summary = terminal(&vectors, &ids[index]);
        let label = frozen["label"].as_str().expect("terminal label");
        assert_eq!(
            summary.source_relation(),
            "t",
            "{label}: shared source relation"
        );
        assert_eq!(
            summary.requested_rows(),
            frozen["requested_rows"].as_u64().unwrap(),
            "{label}: requested rows"
        );
        assert_eq!(
            summary.present_rows(),
            frozen["present_rows"].as_u64().unwrap(),
            "{label}: present rows"
        );
        assert_eq!(
            summary.availability().as_str(),
            frozen["availability"].as_str().unwrap(),
            "{label}: availability"
        );
        assert_eq!(
            summary
                .availability()
                .reason()
                .map(|reason| reason.as_str()),
            frozen["absence_reason"].as_str(),
            "{label}: absence reason"
        );
        assert_eq!(
            summary
                .referenced_source_columns()
                .iter()
                .map(qualified_name)
                .collect::<Vec<_>>(),
            frozen["referenced_source_columns"]
                .as_array()
                .unwrap()
                .iter()
                .map(|column| column.as_str().unwrap().to_string())
                .collect::<Vec<_>>(),
            "{label}: shared lineage identity"
        );
        assert_eq!(
            summary.output_columns(),
            frozen["output_columns"]
                .as_array()
                .unwrap()
                .iter()
                .map(|column| column.as_str().unwrap().to_string())
                .collect::<Vec<_>>(),
            "{label}: output columns"
        );
        let (frozen_source_domains, frozen_output_domains) = task_169_domains(label);
        domain_assert::assert_domains(
            summary.source_domains(),
            &frozen_source_domains,
            &format!("{label}: source domains"),
            |domain| qualified_name(domain.column()),
            frozen_reader::literal,
        );
        domain_assert::assert_domains(
            summary.output_domains(),
            &frozen_output_domains,
            &format!("{label}: output domains"),
            |domain| domain.column().name().to_string(),
            frozen_reader::literal,
        );
        let expected_truths = frozen["truths"].as_array().unwrap();
        assert_eq!(expected_truths.len(), vectors.rows().len());
        for (ordinal, row) in vectors.rows().iter().enumerate() {
            assert_eq!(row.row_id(), format!("t#{ordinal}"));
            assert_eq!(
                truth_for(row, &ids[index]),
                truth(expected_truths[ordinal].as_str().unwrap()),
                "{label}/t#{ordinal}: complete-tree truth"
            );
        }
    }

    // The OR right arm: A=FALSE, B=TRUE is present through the complete tree.
    let or_id = &ids[0];
    let and_id = &ids[1];
    let right_arm = parent["or_right_arm_present_row"].as_str().unwrap();
    let right_arm_row = vectors
        .rows()
        .iter()
        .find(|row| row.row_id() == right_arm)
        .expect("right-arm source row");
    assert_eq!(truth_for(right_arm_row, or_id), SqlTruth::True);
    assert_eq!(truth_for(right_arm_row, and_id), SqlTruth::False);

    // NULL/FALSE is UNKNOWN, which is a distinct cell from FALSE.
    let unknown_row = parent["or_unknown_row"].as_str().unwrap();
    let unknown = vectors
        .rows()
        .iter()
        .find(|row| row.row_id() == unknown_row)
        .expect("unknown source row");
    assert_eq!(truth_for(unknown, or_id), SqlTruth::Unknown);
    assert_ne!(truth_for(unknown, or_id), SqlTruth::False);

    // Duplicate source values keep separate occurrence identities.
    let duplicates = parent["duplicate_occurrences"].as_array().unwrap();
    let first = vectors
        .rows()
        .iter()
        .find(|row| row.row_id() == duplicates[0].as_str().unwrap())
        .unwrap();
    let second = vectors
        .rows()
        .iter()
        .find(|row| row.row_id() == duplicates[1].as_str().unwrap())
        .unwrap();
    assert_eq!(first.values(), second.values());
    assert_ne!(first.row_id(), second.row_id());
}

#[test]
fn task_169_or_right_arm_pass_is_membership_not_rejection() {
    let parent = parent_case("86-PARENT-MEMBERSHIP-P");
    let bundle = analyze_169(&[task_169::T_OR, task_169::T_AND]);
    let goals = [
        goal(&bundle, "task-169-0", 4),
        goal(&bundle, "task-169-1", 0),
    ];
    let proof = physical_terminal_outcome_vectors_plan(&bundle, &goals, &[snapshot_169()]);
    let PhysicalTerminalOutcomeVectorProof::Exact(vectors) = proof else {
        panic!("expected exact vectors, got {proof:?}");
    };
    let or_id = task_169::layer_id(&bundle, "task-169-0");
    let and_id = task_169::layer_id(&bundle, "task-169-1");
    let or_terminal = terminal(&vectors, &or_id);
    let and_terminal = terminal(&vectors, &and_id);
    assert_eq!(or_terminal.availability().as_str(), "present");
    assert_eq!(or_terminal.present_rows(), 4);
    assert_eq!(or_terminal.present_rows(), or_terminal.requested_rows());

    let right_arm = parent["or_right_arm_present_row"].as_str().unwrap();
    let row = vectors
        .rows()
        .iter()
        .find(|row| row.row_id() == right_arm)
        .expect("right-arm source row");
    // The row is rejected by the AND terminal while the OR terminal admits it.
    assert_eq!(truth_for(row, &or_id), SqlTruth::True);
    assert_eq!(truth_for(row, &and_id), SqlTruth::False);
    assert!(
        and_terminal.present_rows() == 0 && and_terminal.availability().as_str() == "proven_absent",
        "the AND terminal is proven absent, not a rejection of the OR membership"
    );
}

fn run_169(case: &Value) -> (AnalysisBundle, PhysicalTerminalOutcomeVectorProof) {
    let statements = case["sql"]
        .as_array()
        .expect("frozen SQL")
        .iter()
        .map(|sql| sql.as_str().expect("frozen statement"))
        .collect::<Vec<_>>();
    let bundle = analyze_169(&statements);
    let goals = case["terminals"]
        .as_array()
        .expect("frozen terminals")
        .iter()
        .enumerate()
        .map(|(index, terminal)| {
            goal(
                &bundle,
                &format!("task-169-{index}"),
                terminal["requested_rows"].as_u64().expect("requested rows"),
            )
        })
        .collect::<Vec<_>>();
    let proof = physical_terminal_outcome_vectors_plan(
        &bundle,
        &goals,
        &[frozen_reader::snapshot("t", case)],
    );
    (bundle, proof)
}

#[test]
fn task_169_negative_cases_keep_impossible_absence_and_residual() {
    let impossible = child_case("TASK-169", "86-C169-N-impossible");
    let (_, proof) = run_169(&impossible);
    match &proof {
        PhysicalTerminalOutcomeVectorProof::Impossible { reason } => assert_eq!(
            reason.as_str(),
            impossible["expected_reason"].as_str().unwrap(),
            "requested rows beyond the closed world are impossible"
        ),
        other => panic!("expected impossible vectors, got {other:?}"),
    }

    let absence = child_case("TASK-169", "86-C169-N-absence");
    let (bundle, proof) = run_169(&absence);
    let PhysicalTerminalOutcomeVectorProof::Exact(vectors) = proof else {
        panic!("expected exact empty-source vectors, got {proof:?}");
    };
    assert!(vectors.rows().is_empty(), "no cell for a missing row");
    let terminals = absence["terminals"].as_array().unwrap();
    assert_eq!(vectors.terminals().len(), terminals.len());
    for (index, frozen) in terminals.iter().enumerate() {
        let label = frozen["label"].as_str().unwrap();
        let summary = &vectors.terminals()[index];
        assert_eq!(
            summary.terminal_id(),
            task_169::layer_id(&bundle, &format!("task-169-{index}")),
            "{label}: stable outcome identity"
        );
        assert_eq!(summary.present_rows(), 0, "{label}: no fabricated row");
        assert_eq!(
            summary.availability().as_str(),
            frozen["availability"].as_str().unwrap(),
            "{label}: availability"
        );
        assert_eq!(
            summary
                .availability()
                .reason()
                .map(|reason| reason.as_str()),
            frozen["absence_reason"].as_str(),
            "{label}: absence reason"
        );
        domain_assert::assert_domains(
            summary.output_domains(),
            &absence["typed_output_domains"][label],
            &format!("{label}: empty output domains"),
            |domain| domain.column().name().to_string(),
            frozen_reader::literal,
        );
    }

    let residual = child_case("TASK-169", "86-C169-N-residual");
    let (bundle, proof) = run_169(&residual);
    match &proof {
        PhysicalTerminalOutcomeVectorProof::Residual { reason } => assert_eq!(
            reason.as_str(),
            residual["expected_reason"].as_str().unwrap(),
            "the opaque branch keeps the stable residual reason"
        ),
        other => panic!("expected residual vectors, got {other:?}"),
    }
    assert_eq!(
        bundle.layers().len(),
        1,
        "the residual fixture keeps one opaque statement layer"
    );
}

fn task_170_columns(case: &Value) -> Vec<&'static str> {
    if case["id"].as_str().is_some_and(|id| id.contains("nested")) {
        vec!["a", "b", "c"]
    } else {
        vec!["a", "b"]
    }
}

fn task_170_bundle(case: &Value) -> AnalysisBundle {
    let sql = case["sql"].as_str().expect("frozen SQL");
    task_170::analyze(
        &[sql],
        "postgresql",
        task_170::RELATION,
        &task_170_columns(case),
    )
}

fn task_170_goal(case: &Value, bundle: &AnalysisBundle) -> Vec<OutcomeGoal> {
    let requested = case["terminals"][0]["requested_rows"]
        .as_u64()
        .expect("requested rows");
    vec![OutcomeGoal::new(
        task_170::layer_id(bundle, "task-170-0"),
        Some(requested),
        None,
        Vec::new(),
    )
    .expect("valid outcome goal")]
}

fn task_170_snapshot(case: &Value) -> PhysicalWriteState {
    task_170::snapshot(task_170::RELATION, case)
}

fn typed_scalar(value: &Value) -> LiteralValue {
    match value["kind"].as_str().expect("typed scalar kind") {
        "null" => LiteralValue::Null,
        "number" => LiteralValue::Number(
            value["lexical"]
                .as_str()
                .expect("number lexical")
                .to_string(),
        ),
        "text" => LiteralValue::Text(value["value"].as_str().expect("text").to_string()),
        "boolean" => LiteralValue::Boolean(value["value"].as_bool().expect("boolean")),
        other => panic!("unsupported typed frozen scalar {other}"),
    }
}

fn source_pairs(case: &Value) -> BTreeSet<(String, String)> {
    case["source_snapshot"]
        .as_array()
        .expect("frozen source snapshot")
        .iter()
        .map(|row| {
            (
                format!("{:?}", frozen_reader::literal(&row["a"])),
                format!("{:?}", frozen_reader::literal(&row["b"])),
            )
        })
        .collect()
}

fn sample_pair(
    sample: &BTreeMap<sql_semantic_protocol::ColumnRef, LiteralValue>,
) -> (String, String) {
    let a = sample
        .iter()
        .find(|(column, _)| column.name() == "a")
        .map(|(_, value)| format!("{value:?}"))
        .expect("sample a");
    let b = sample
        .iter()
        .find(|(column, _)| column.name() == "b")
        .map(|(_, value)| format!("{value:?}"))
        .expect("sample b");
    (a, b)
}

#[test]
fn task_170_counterfactual_samples_are_whole_tree_rejections_and_never_single_arm() {
    let parent = parent_case("86-PARENT-COUNTERFACTUAL-N");
    let exact_cases = parent["exact_child_cases"]
        .as_array()
        .expect("exact child cases");
    assert_eq!(exact_cases.len(), 5);

    for child_id in exact_cases {
        let id = child_id.as_str().expect("child case id");
        let case = child_case("TASK-170", id);
        let bundle = task_170_bundle(&case);
        let proof = physical_rejection_alternatives_plan(
            &bundle,
            &task_170_goal(&case, &bundle),
            &[task_170_snapshot(&case)],
        );
        let PhysicalRejectionAlternativesProof::Exact(alternatives) = proof else {
            panic!("{id}: expected exact alternatives, got {proof:?}");
        };
        let terminal = alternatives
            .terminals()
            .iter()
            .find(|terminal| terminal.terminal_id() == task_169::layer_id(&bundle, "task-170-0"))
            .unwrap_or_else(|| panic!("{id}: missing terminal"));
        assert_eq!(terminal.source_relation(), "t", "{id}");

        let frozen_alternatives = case["alternatives"].as_array().expect("alternatives");
        assert_eq!(
            terminal.alternatives().len(),
            frozen_alternatives.len(),
            "{id}: alternative count"
        );
        for (alternative, frozen) in terminal.alternatives().iter().zip(frozen_alternatives) {
            assert_eq!(
                alternative.alternative_id(),
                frozen["alternative_id"].as_str().unwrap(),
                "{id}: alternative identity"
            );
            assert_eq!(
                alternative.goal().as_str(),
                frozen["goal"].as_str().unwrap(),
                "{id}: alternative goal"
            );
            assert_eq!(
                alternative.sample_truth().as_str(),
                frozen["sample_truth"].as_str().unwrap(),
                "{id}: sample truth must equal the declared whole-tree goal"
            );
            assert_eq!(
                alternative.sample_truth().as_str(),
                alternative.goal().as_str(),
                "{id}: a sample never declares a different truth than its goal"
            );
            let frozen_requirements = frozen["requirements"].as_array().expect("requirements");
            assert_eq!(
                alternative.requirements().len(),
                frozen_requirements.len(),
                "{id}: every structural leaf keeps a requirement"
            );
            for (requirement, frozen_requirement) in
                alternative.requirements().iter().zip(frozen_requirements)
            {
                assert_eq!(
                    requirement.leaf_path(),
                    frozen_requirement["leaf_path"].as_str().unwrap(),
                    "{id}: leaf path"
                );
                assert_eq!(
                    qualified_name(requirement.column()),
                    frozen_requirement["column"].as_str().unwrap(),
                    "{id}: leaf column identity"
                );
                assert_eq!(
                    requirement.outcome().as_str(),
                    frozen_requirement["outcome"].as_str().unwrap(),
                    "{id}: leaf outcome"
                );
                assert_eq!(
                    requirement_condition(requirement.condition()),
                    frozen_requirement["condition"],
                    "{id}: typed leaf condition"
                );
            }
            let expected_sample = frozen["sample_values"]
                .as_object()
                .expect("sample values")
                .iter()
                .map(|(column, scalar)| (column.clone(), typed_scalar(scalar)))
                .collect::<BTreeMap<_, _>>();
            let actual_sample = alternative
                .sample_values()
                .iter()
                .map(|(column, value)| (qualified_name(column), value.clone()))
                .collect::<BTreeMap<_, _>>();
            assert_eq!(
                actual_sample, expected_sample,
                "{id}: complete joint sample"
            );
        }

        let frozen_impossible = case["impossible_outcomes"]
            .as_array()
            .expect("impossible outcomes");
        assert_eq!(
            terminal.impossible_outcomes().len(),
            frozen_impossible.len(),
            "{id}: impossible leaf count"
        );
        for (outcome, frozen) in terminal.impossible_outcomes().iter().zip(frozen_impossible) {
            assert_eq!(outcome.leaf_path(), frozen["leaf_path"].as_str().unwrap());
            assert_eq!(
                qualified_name(outcome.column()),
                frozen["column"].as_str().unwrap()
            );
            assert_eq!(
                outcome.outcome().as_str(),
                frozen["outcome"].as_str().unwrap()
            );
            assert_eq!(outcome.reason(), frozen["reason"].as_str().unwrap());
        }
    }

    // The OR fixture never treats a single falsified arm as a rejection.
    let or_case = child_case("TASK-170", "86-C170-P-or");
    let bundle = task_170_bundle(&or_case);
    let proof = physical_rejection_alternatives_plan(
        &bundle,
        &task_170_goal(&or_case, &bundle),
        &[task_170_snapshot(&or_case)],
    );
    let PhysicalRejectionAlternativesProof::Exact(alternatives) = proof else {
        panic!("expected exact OR alternatives, got {proof:?}");
    };
    let terminal = &alternatives.terminals()[0];
    let ids = terminal
        .alternatives()
        .iter()
        .map(|alternative| alternative.alternative_id().to_string())
        .collect::<Vec<_>>();
    let frozen_ids = parent["or_alternative_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap().to_string())
        .collect::<Vec<_>>();
    assert_eq!(ids, frozen_ids);
    let forbidden = parent["or_forbidden_alternative"].as_str().unwrap();
    assert!(
        ids.iter().all(|id| id != forbidden),
        "A=FALSE,B=TRUE is TRUE through the other arm and must never be rejected"
    );
    let source = source_pairs(&or_case);
    let present_sample = &parent["or_present_rejection_sample"];
    let present_pair = (
        format!("{:?}", frozen_reader::literal(&present_sample["t.a"])),
        format!("{:?}", frozen_reader::literal(&present_sample["t.b"])),
    );
    let expected_counterfactual = parent["or_counterfactual_samples"]
        .as_array()
        .unwrap()
        .iter()
        .map(|sample| {
            (
                format!("{:?}", frozen_reader::literal(&sample["t.a"])),
                format!("{:?}", frozen_reader::literal(&sample["t.b"])),
            )
        })
        .collect::<BTreeSet<_>>();
    let mut observed_counterfactual = BTreeSet::new();
    for alternative in terminal.alternatives() {
        let pair = sample_pair(alternative.sample_values());
        if pair == present_pair {
            assert!(
                source.contains(&pair),
                "the frozen whole-tree UNKNOWN rejection row must be present"
            );
            assert_eq!(alternative.goal().as_str(), "unknown");
        } else {
            assert!(
                !source.contains(&pair),
                "OR counterfactual sample unexpectedly present in the source"
            );
            observed_counterfactual.insert(pair);
        }
        assert!(
            alternative
                .requirements()
                .iter()
                .any(|requirement| requirement.outcome() != RejectionLeafOutcome::True),
            "every rejection has at least one non-TRUE leaf"
        );
    }
    assert_eq!(observed_counterfactual, expected_counterfactual);
    // The present rejection row is an existing whole-tree UNKNOWN occurrence.
    let truths = or_case["terminals"][0]["expected_truths"]
        .as_array()
        .expect("frozen OR truths");
    let source_rows = or_case["source_snapshot"].as_array().expect("source rows");
    let present_index = source_rows
        .iter()
        .position(|row| {
            (
                format!("{:?}", frozen_reader::literal(&row["a"])),
                format!("{:?}", frozen_reader::literal(&row["b"])),
            ) == present_pair
        })
        .expect("present rejection row");
    assert_eq!(truths[present_index].as_str(), Some("unknown"));

    // The two-valued leaf records a typed impossible UNKNOWN region.
    let two_valued = child_case("TASK-170", "86-C170-P-twovalued");
    let bundle = task_170_bundle(&two_valued);
    let proof = physical_rejection_alternatives_plan(
        &bundle,
        &task_170_goal(&two_valued, &bundle),
        &[task_170_snapshot(&two_valued)],
    );
    let PhysicalRejectionAlternativesProof::Exact(alternatives) = proof else {
        panic!("expected exact two-valued alternatives, got {proof:?}");
    };
    let expected = &parent["twovalued_impossible"];
    assert!(alternatives.terminals()[0]
        .impossible_outcomes()
        .iter()
        .any(|outcome| {
            qualified_name(outcome.column()) == expected["column"].as_str().unwrap()
                && outcome.outcome().as_str() == expected["outcome"].as_str().unwrap()
                && outcome.reason() == expected["reason"].as_str().unwrap()
        }));

    // TASK-172 set zero-count tuples are absent from the terminal bag.
    let set_case = child_case("TASK-172", "86-C172-P-set");
    let (set_bundle, set_proof) = task_172_input::plan(&set_case, "postgresql", "task-172-set");
    let PhysicalProjectTerminalSnapshotProof::Exact(exact) = set_proof else {
        panic!("expected exact project set snapshots, got {set_proof:?}");
    };
    let set_terminal = exact
        .terminals()
        .iter()
        .find(|terminal| {
            terminal.terminal_id() == task_169::layer_id(&set_bundle, "task-172-set-0")
        })
        .expect("set terminal");
    let PhysicalProjectTerminalMembership::Set { tuples, .. } = set_terminal.membership() else {
        panic!("S must be a set terminal");
    };
    for frozen in parent["set_zero_count_tuples"].as_array().unwrap() {
        let values = frozen
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_i64().map(|value| value as i128))
            .collect::<Vec<_>>();
        let tuple = tuples
            .iter()
            .find(|tuple| tuple.values() == values.as_slice())
            .unwrap_or_else(|| panic!("missing zero-count tuple {values:?}"));
        assert_eq!(tuple.output_count(), 0, "{values:?}: absent tuple");
    }
    let actual_bag = set_terminal
        .terminal()
        .iter()
        .map(|row| {
            ["k", "v"]
                .iter()
                .map(|column| format!("{:?}", row[*column]))
                .collect::<Vec<_>>()
        })
        .collect::<BTreeSet<_>>();
    let expected_bag = parent["set_terminal_bag"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            row.as_array()
                .unwrap()
                .iter()
                .map(|value| format!("{:?}", frozen_reader::literal(value)))
                .collect::<Vec<_>>()
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(actual_bag, expected_bag);
}
