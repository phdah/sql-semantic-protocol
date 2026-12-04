//! TASK-170 acceptance inventory: freeze shape, fixture/cell counts, schema
//! shape, coverage-manifest linkage, parent AC map and verification completeness.

use std::collections::BTreeSet;

use serde_json::Value;

fn freeze() -> Value {
    serde_json::from_str(include_str!("../docs/task-170-acceptance-freeze.json"))
        .expect("valid TASK-170 freeze")
}

fn verification() -> Value {
    serde_json::from_str(include_str!(
        "../docs/task-170-acceptance-verification.json"
    ))
    .expect("valid TASK-170 verification")
}

fn manifest() -> Value {
    serde_json::from_str(include_str!("../docs/coverage-manifest.json"))
        .expect("valid coverage manifest")
}

fn schema() -> Value {
    serde_json::from_str(include_str!("../schema/rejection-alternatives.schema.json"))
        .expect("valid rejection-alternatives schema")
}

#[test]
fn freeze_is_immutable_versioned_and_bounded() {
    let freeze = freeze();
    assert_eq!(freeze["version"], 1);
    assert_eq!(freeze["owner"], "TASK-170");
    assert_eq!(freeze["parent"], "TASK-86");
    assert_eq!(freeze["frozen_before_semantic_changes"], true);
    assert_eq!(freeze["frozen_basis_commit"], "9ed6d15");
    let transcription = freeze["freeze_transcription"]
        .as_str()
        .expect("freeze transcription note");
    assert!(transcription.contains("9ed6d15"));
    assert!(transcription.contains("3639a5b"));
    assert_eq!(freeze["amendments"], serde_json::json!([]));
    let fixtures = freeze["fixture_ids"].as_array().unwrap();
    assert_eq!(fixtures.len(), 2);
    assert_eq!(
        fixtures
            .iter()
            .map(|fixture| fixture.as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["86-C170-P", "86-C170-N"]
    );
    let dialects = freeze["dialects"].as_array().unwrap();
    assert_eq!(dialects.len(), 13);
    let distinct = dialects
        .iter()
        .map(|dialect| dialect.as_str().unwrap())
        .collect::<BTreeSet<_>>();
    assert_eq!(distinct.len(), 13);
}

#[test]
fn six_mandatory_cases_carry_thirteen_dialect_cells_each() {
    let freeze = freeze();
    let matrix = freeze["matrix"].as_array().unwrap();
    assert_eq!(matrix.len(), 6);
    let mut exact = 0;
    let mut residual = 0;
    let mut parser_cells = 0;
    for case in matrix {
        let cells = case["dialect_cells"].as_array().unwrap();
        assert_eq!(cells.len(), 13, "{}", case["id"]);
        parser_cells += cells.len();
        let dialects = cells
            .iter()
            .map(|cell| cell["dialect"].as_str().unwrap())
            .collect::<BTreeSet<_>>();
        assert_eq!(dialects.len(), 13, "{}", case["id"]);
        match case["expected_classification"].as_str().unwrap() {
            "Exact" => exact += 1,
            "Residual" => {
                residual += 1;
                assert_eq!(
                    case["expected_reason"],
                    "terminal_boolean_witness_not_exact"
                );
            }
            other => panic!("unexpected classification {other}"),
        }
        // Every structurally enumerated alternative is either feasible with a
        // complete sample or an explicit impossible leaf outcome.
        for alternative in case["alternatives"].as_array().unwrap() {
            assert!(alternative["alternative_id"].as_str().is_some());
            let sample_values = alternative["sample_values"]
                .as_object()
                .expect("sample values object");
            for value in sample_values.values() {
                assert!(
                    value["kind"].is_string(),
                    "{}: sample values use canonical typed scalars",
                    case["id"]
                );
            }
            assert!(alternative["sample_truth"].is_string());
            assert_eq!(alternative["goal"], alternative["sample_truth"]);
        }
    }
    assert_eq!(exact, 5);
    assert_eq!(residual, 1);
    assert_eq!(parser_cells, 78);
    assert_eq!(freeze["total_parser_dialect_cells"], 78);
    assert_eq!(freeze["total_adapter_cells"], 18);
}

#[test]
fn child_and_parent_acceptance_maps_are_complete() {
    let freeze = freeze();
    let child = freeze["original_child_ac_map"].as_object().unwrap();
    assert_eq!(
        child.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        ["1", "2", "3", "4", "5", "6", "7"]
            .into_iter()
            .collect::<BTreeSet<_>>()
    );
    let parent = freeze["original_parent_ac"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_u64().unwrap())
        .collect::<BTreeSet<_>>();
    assert_eq!(parent, [2, 4, 5, 6, 7, 9].into_iter().collect());
    let boundaries = freeze["conditional_boundaries"].as_array().unwrap();
    assert!(boundaries
        .iter()
        .any(|boundary| { boundary["reason"] == "alternative_repeated_predicate_column" }));
    assert!(boundaries.iter().any(|boundary| {
        boundary["reason"] == "alternative_leaf_not_column_literal_comparison"
    }));
    assert!(boundaries
        .iter()
        .any(|boundary| { boundary["reason"] == "alternative_predicate_too_wide" }));
    assert!(boundaries
        .iter()
        .any(|boundary| { boundary["reason"] == "alternative_column_constraint_unproven" }));
    assert!(boundaries
        .iter()
        .any(|boundary| { boundary["reason"] == "column_does_not_admit_null" }));
    assert!(boundaries
        .iter()
        .any(|boundary| { boundary["reason"] == "alternative_integer_bounds_missing" }));
    let dbt_boundary = boundaries
        .iter()
        .find(|boundary| boundary["reason"] == "dbt_e2e_executable_absent")
        .expect("the dbt E2E disposition is a frozen conditional boundary");
    assert_eq!(dbt_boundary["owner"], "TASK-170");
    assert_eq!(dbt_boundary["release_gate"], "TASK-91");
    assert_eq!(verification()["dbt_e2e"]["owner"], "TASK-170");
    assert_eq!(verification()["dbt_e2e"]["release_gate"], "TASK-91");
}

#[test]
fn verification_covers_every_declared_case_and_cell() {
    let verification = verification();
    let freeze = freeze();
    assert_eq!(verification["version"], 1);
    assert_eq!(verification["owner"], "TASK-170");
    assert_eq!(verification["parent"], "TASK-86");
    assert_eq!(verification["total_parser_dialect_cells"], 78);
    assert_eq!(verification["total_adapter_cells"], 18);
    assert_eq!(verification["mandatory_parser_dialect_cells"], 78);
    assert_eq!(verification["conditional_parser_dialect_cells"], 0);
    assert_eq!(verification["parent_task86_signoff"], false);
    assert_eq!(verification["task91_release_gate"], "open");
    let declared = verification["declared_case_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap())
        .collect::<BTreeSet<_>>();
    let frozen = freeze["matrix"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| case["id"].as_str().unwrap())
        .collect::<BTreeSet<_>>();
    assert_eq!(declared, frozen);
    let cases = verification["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 6);
    let parser: u64 = cases
        .iter()
        .map(|case| case["parser_cells"].as_u64().unwrap())
        .sum();
    let adapter: u64 = cases
        .iter()
        .map(|case| case["adapter_cells"].as_u64().unwrap())
        .sum();
    assert_eq!(parser, 78);
    assert_eq!(adapter, 18);
    for case in cases {
        assert_eq!(case["status"], "verified", "{}", case["case_id"]);
        assert_eq!(case["mandatory_parser_cells"], 13, "{}", case["case_id"]);
        let commands = case["executed_commands"].as_array().unwrap();
        assert!(!commands.is_empty(), "{}", case["case_id"]);
    }
    let commands = verification["verification_commands"].as_array().unwrap();
    for command in [
        "cargo fmt --check",
        "cargo clippy --all-targets --all-features -- -D warnings",
        "cargo test --no-default-features",
        "cargo doc --no-deps --no-default-features",
    ] {
        assert!(
            commands.iter().any(|entry| entry["command"] == command
                && (entry["status"] == "passed" || entry["status"] == "passed_then_guard_tripped")),
            "missing verified command {command}"
        );
    }
}

#[test]
fn coverage_manifest_links_the_freeze_verification_audit_and_schema() {
    let manifest = manifest();
    let entry = &manifest["task_170_rejection_alternatives"];
    assert_eq!(entry["owner"], "TASK-170");
    assert_eq!(entry["parent"], "TASK-86");
    assert_eq!(entry["freeze"], "docs/task-170-acceptance-freeze.json");
    assert_eq!(
        entry["verification"],
        "docs/task-170-acceptance-verification.json"
    );
    assert_eq!(
        entry["acceptance_audit"],
        "docs/task-170-acceptance-audit.md"
    );
    assert_eq!(
        entry["sidecar_schema"],
        "schema/rejection-alternatives.schema.json"
    );
    assert_eq!(entry["canonical_dialects"], 13);
    assert_eq!(entry["parser_cells"], 78);
    assert_eq!(entry["adapter_cells"], 18);
    assert_eq!(entry["active_root_unchanged"], true);
    assert_eq!(entry["protocol_version_unchanged"], true);
    assert_eq!(entry["root_to_bundle_json_unchanged"], true);
    assert_eq!(entry["parent_task86_signoff"], false);
    assert_eq!(entry["native_engine_attested"], "DuckDB only");
    assert_eq!(
        entry["source_of_truth"],
        "src/physical_realization/rejection_alternatives.rs"
    );
}

#[test]
fn sidecar_schema_is_closed_and_status_dependent() {
    let schema = schema();
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(
        schema["properties"]["kind"]["const"],
        "physical_rejection_alternatives"
    );
    let statuses = schema["properties"]["status"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|status| status.as_str().unwrap())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        statuses,
        ["exact", "impossible", "residual"].into_iter().collect()
    );
    let required = schema["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|key| key.as_str().unwrap())
        .collect::<BTreeSet<_>>();
    for key in [
        "protocol_version",
        "kind",
        "status",
        "sources",
        "terminals",
        "reason",
        "terminal_id",
    ] {
        assert!(required.contains(key), "missing required key {key}");
    }
    let one_of = schema["$defs"]["condition"]["oneOf"].as_array().unwrap();
    assert_eq!(one_of.len(), 2);
    assert_eq!(one_of[0]["properties"]["kind"]["const"], "comparison");
    assert_eq!(one_of[1]["properties"]["kind"]["const"], "null_test");
    assert_eq!(
        schema["$defs"]["alternative"]["additionalProperties"],
        false
    );
    assert_eq!(schema["$defs"]["terminal"]["additionalProperties"], false);
    assert_eq!(
        schema["$defs"]["scalar"]["oneOf"].as_array().unwrap().len(),
        4
    );
    let active = include_str!("../schema/protocol.schema.json");
    assert!(!active.contains("physical_rejection_alternatives"));
}
