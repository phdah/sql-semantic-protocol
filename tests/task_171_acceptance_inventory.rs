//! TASK-171 acceptance inventory: freeze shape, case/seed counts, manifest
//! linkage, schema shape, parent/child AC maps and verification completeness.

use std::collections::BTreeSet;

use serde_json::Value;

fn freeze() -> Value {
    serde_json::from_str(include_str!("../docs/task-171-acceptance-freeze.json"))
        .expect("valid TASK-171 freeze")
}

fn verification() -> Value {
    serde_json::from_str(include_str!(
        "../docs/task-171-acceptance-verification.json"
    ))
    .expect("valid TASK-171 verification")
}

fn manifest() -> Value {
    serde_json::from_str(include_str!("../docs/coverage-manifest.json"))
        .expect("valid coverage manifest")
}

fn schema() -> Value {
    serde_json::from_str(include_str!("../schema/seeded-reachability.schema.json"))
        .expect("valid seeded-reachability schema")
}

fn strings(value: &Value, key: &str) -> Vec<String> {
    value[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key} array"))
        .iter()
        .map(|item| item.as_str().expect("string item").to_string())
        .collect()
}

#[test]
fn freeze_is_immutable_versioned_and_bounded() {
    let freeze = freeze();
    assert_eq!(freeze["version"], 1);
    assert_eq!(freeze["owner"], "TASK-171");
    assert_eq!(freeze["parent"], "TASK-86");
    assert_eq!(freeze["frozen_before_semantic_changes"], true);
    let basis = freeze["frozen_basis_commit"]
        .as_str()
        .expect("frozen basis commit");
    assert!(
        !basis.is_empty() && basis.chars().all(|character| character.is_ascii_hexdigit()),
        "frozen basis commit must be a non-empty hex hash: {basis}"
    );
    let transcription = freeze["freeze_transcription"]
        .as_str()
        .expect("freeze transcription note");
    assert!(
        transcription.contains(basis),
        "freeze transcription must record the frozen basis commit {basis}"
    );
    assert_eq!(freeze["amendments"], serde_json::json!([]));
    let fixtures = strings(&freeze, "fixture_ids");
    assert_eq!(fixtures, vec!["86-C171-P", "86-C171-N"]);
    let dialects = strings(&freeze, "dialects");
    assert_eq!(dialects.len(), 13);
    assert_eq!(
        dialects.iter().collect::<BTreeSet<_>>().len(),
        13,
        "canonical dialects are distinct"
    );
    assert_eq!(freeze["total_parser_dialect_cells"], 39);
    assert_eq!(freeze["total_adapter_cells"], 9);
    assert_eq!(freeze["odcs_gated_adapter_cells"], 3);
    assert_eq!(freeze["native_engine"], "DuckDB only");
}

#[test]
fn three_mandatory_cases_carry_thirteen_dialect_cells_each() {
    let freeze = freeze();
    let matrix = freeze["matrix"].as_array().unwrap();
    assert_eq!(matrix.len(), 3);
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
                assert!(case["seed_matrix"].as_array().unwrap().is_empty());
                assert!(case["terminals"].as_array().unwrap().is_empty());
            }
            other => panic!("unexpected classification {other}"),
        }
    }
    assert_eq!(exact, 2);
    assert_eq!(residual, 1);
    assert_eq!(parser_cells, 39);
}

#[test]
fn exact_seed_matrices_are_complete_and_reach_every_alternative() {
    let freeze = freeze();
    let p = &freeze["matrix"][0];
    assert_eq!(p["id"], "86-C171-P-seeded");
    let n = &freeze["matrix"][1];
    assert_eq!(n["id"], "86-C171-N-incompatible");

    for case in [p, n] {
        let seeds = case["seed_matrix"].as_array().unwrap();
        assert_eq!(seeds.len(), 16, "{}", case["id"]);
        let seed_values = seeds
            .iter()
            .map(|seed| seed["seed"].as_u64().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(seed_values, (0..=15).collect::<Vec<_>>());
        let terminals = case["terminals"].as_array().unwrap();
        assert_eq!(terminals.len(), 2);
        for terminal in terminals {
            let alternatives = terminal["alternatives"].as_array().unwrap();
            let feasible = alternatives.len();
            assert!(feasible > 0);
            let reached = seeds
                .iter()
                .map(|seed| {
                    let index = match terminal["label"].as_str().unwrap() {
                        "T1" => seed["t1_index"].as_u64().unwrap(),
                        "T2" => seed["t2_index"].as_u64().unwrap(),
                        other => panic!("unexpected label {other}"),
                    };
                    assert!((index as usize) < feasible);
                    index as usize
                })
                .collect::<BTreeSet<_>>();
            assert_eq!(
                reached.len(),
                feasible,
                "{}: every feasible alternative is reached",
                terminal["label"]
            );
            for alternative in alternatives {
                assert!(alternative["alternative_id"].as_str().is_some());
                assert!(alternative["sample_values"].is_object());
            }
        }
    }

    let p_matrix = p["seed_matrix"].as_array().unwrap();
    assert!(p_matrix
        .iter()
        .all(|seed| seed["compatibility"] == "compatible"));
    let n_matrix = n["seed_matrix"].as_array().unwrap();
    let compatible = n_matrix
        .iter()
        .filter(|seed| seed["compatibility"] == "compatible")
        .map(|seed| seed["seed"].as_u64().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(compatible, vec![0, 7, 12, 13]);
    let incompatible = n_matrix
        .iter()
        .filter(|seed| seed["compatibility"] == "incompatible")
        .collect::<Vec<_>>();
    assert_eq!(incompatible.len(), 12);
    assert!(incompatible
        .iter()
        .all(|seed| seed["conflict_column"] == "t.a"));
    assert_eq!(
        p["terminals"][0]["impossible_outcomes"][0]["reason"],
        "two_valued_predicate_has_no_unknown"
    );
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
    assert_eq!(parent, [3, 5, 6, 7, 8, 9].into_iter().collect());
    let boundaries = freeze["conditional_boundaries"].as_array().unwrap();
    for reason in [
        "column_does_not_admit_null",
        "dbt_constraint_enforcement_unknown",
        "odcs_constraint_enforcement_unknown",
        "terminal_query_not_single_source_row_filter",
        "sql_tdg_external_consumer_not_claimed",
        "dbt_e2e_executable_absent",
    ] {
        assert!(
            boundaries
                .iter()
                .any(|boundary| boundary["reason"] == reason),
            "missing conditional boundary {reason}"
        );
    }
    let discrepancy = freeze["pre_implementation_discrepancies"]
        .as_array()
        .unwrap();
    assert_eq!(discrepancy.len(), 1);
    assert_eq!(discrepancy[0]["frozen_as"], "false");
    assert_eq!(discrepancy[0]["corrected_to"], "unknown");
}

#[test]
fn coverage_manifest_links_the_freeze_verification_audit_and_schema() {
    let manifest = manifest();
    let entry = &manifest["task_171_seeded_reachability"];
    assert_eq!(entry["owner"], "TASK-171");
    assert_eq!(entry["parent"], "TASK-86");
    assert_eq!(entry["freeze"], "docs/task-171-acceptance-freeze.json");
    assert_eq!(
        entry["verification"],
        "docs/task-171-acceptance-verification.json"
    );
    assert_eq!(
        entry["acceptance_audit"],
        "docs/task-171-acceptance-audit.md"
    );
    assert_eq!(
        entry["sidecar_schema"],
        "schema/seeded-reachability.schema.json"
    );
    assert_eq!(entry["canonical_dialects"], 13);
    assert_eq!(entry["parser_cells"], 39);
    assert_eq!(entry["adapter_cells"], 9);
    assert_eq!(entry["active_root_unchanged"], true);
    assert_eq!(entry["protocol_version_unchanged"], true);
    assert_eq!(entry["root_to_bundle_json_unchanged"], true);
    assert_eq!(entry["parent_task86_signoff"], false);
    assert_eq!(entry["native_engine_attested"], "DuckDB only");
    assert_eq!(
        entry["source_of_truth"],
        "src/physical_realization/seeded_reachability.rs"
    );
}

#[test]
fn sidecar_schema_is_closed_and_status_dependent() {
    let schema = schema();
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(
        schema["properties"]["kind"]["const"],
        "physical_seeded_reachability"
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
        "seeds",
        "terminals",
        "seed_assignments",
        "reason",
        "terminal_id",
    ] {
        assert!(required.contains(key), "missing required key {key}");
    }
    let terminal_required = schema["$defs"]["terminal"]["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|key| key.as_str().unwrap())
        .collect::<BTreeSet<_>>();
    for key in [
        "terminal_id",
        "feasible_alternative_ids",
        "reached_alternative_ids",
        "unreached_alternative_ids",
        "impossible_outcomes",
        "boundary",
    ] {
        assert!(
            terminal_required.contains(key),
            "missing terminal key {key}"
        );
    }
    assert_eq!(
        schema["$defs"]["compatibility"]["oneOf"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        schema["$defs"]["scalar"]["oneOf"].as_array().unwrap().len(),
        4
    );
    assert_eq!(
        schema["$defs"]["seedAssignment"]["additionalProperties"],
        false
    );
    assert_eq!(schema["$defs"]["selection"]["additionalProperties"], false);
    let active = include_str!("../schema/protocol.schema.json");
    assert!(!active.contains("physical_seeded_reachability"));
}

#[test]
fn verification_covers_every_declared_case_and_cell() {
    let verification = verification();
    let freeze = freeze();
    assert_eq!(verification["version"], 1);
    assert_eq!(verification["owner"], "TASK-171");
    assert_eq!(verification["parent"], "TASK-86");
    assert_eq!(verification["total_parser_dialect_cells"], 39);
    assert_eq!(verification["mandatory_parser_dialect_cells"], 39);
    assert_eq!(verification["conditional_parser_dialect_cells"], 0);
    assert_eq!(verification["total_adapter_cells"], 9);
    assert_eq!(verification["mandatory_adapter_cells"], 6);
    assert_eq!(verification["odcs_gated_adapter_cells"], 3);
    assert_eq!(verification["parent_task86_signoff"], false);
    assert_eq!(verification["task91_release_gate"], "open");
    let declared = verification["declared_case_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap().to_string())
        .collect::<BTreeSet<_>>();
    let frozen = freeze["matrix"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| case["id"].as_str().unwrap().to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(declared, frozen);
    let cases = verification["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 3);
    let parser: u64 = cases
        .iter()
        .map(|case| case["parser_cells"].as_u64().unwrap())
        .sum();
    let adapter: u64 = cases
        .iter()
        .map(|case| case["adapter_cells"].as_u64().unwrap())
        .sum();
    assert_eq!(parser, 39);
    assert_eq!(adapter, 9);
    for case in cases {
        assert_eq!(case["status"], "verified", "{}", case["case_id"]);
        assert_eq!(case["mandatory_parser_cells"], 13, "{}", case["case_id"]);
        assert!(!case["executed_commands"].as_array().unwrap().is_empty());
    }
    let commands = verification["verification_commands"].as_array().unwrap();
    for command in [
        "cargo fmt --check",
        "cargo clippy --all-targets --no-default-features -- -D warnings",
        "cargo test --no-default-features",
        "cargo doc --no-deps --no-default-features",
        "cargo clippy --all-targets --all-features -- -D warnings",
        "cargo test --no-default-features --test task_171_seeded_reachability --test task_171_duckdb_seeded --test task_171_dialect_matrix --test task_171_adapter_parity",
        "cargo test --all-features --test task_171_seeded_reachability --test task_171_duckdb_seeded --test task_171_dialect_matrix --test task_171_adapter_parity --test task_171_acceptance_inventory",
        "make check",
    ] {
        assert!(
            commands.iter().any(|entry| entry["command"] == command
                && (entry["status"] == "passed"
                    || entry["status"] == "passed_then_guard_tripped")),
            "missing verified command {command}"
        );
    }
    assert_eq!(
        verification["dbt_e2e"]["status"],
        "skipped_conditional_boundary"
    );
    assert_eq!(verification["dbt_e2e"]["owner"], "TASK-171");
    assert_eq!(verification["dbt_e2e"]["release_gate"], "TASK-91");
    assert_eq!(
        verification["pre_implementation_discrepancies"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
