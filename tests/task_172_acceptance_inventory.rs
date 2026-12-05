//! TASK-172 acceptance inventory: freeze shape, case/oracle/dialect/adapter
//! counts, manifest linkage, schema shape, parent/child AC maps, TASK-35
//! citation and verification completeness.

use std::collections::BTreeSet;

use serde_json::Value;

fn freeze() -> Value {
    serde_json::from_str(include_str!("../docs/task-172-acceptance-freeze.json"))
        .expect("valid TASK-172 freeze")
}

fn verification() -> Value {
    serde_json::from_str(include_str!(
        "../docs/task-172-acceptance-verification.json"
    ))
    .expect("valid TASK-172 verification")
}

fn manifest() -> Value {
    serde_json::from_str(include_str!("../docs/coverage-manifest.json"))
        .expect("valid coverage manifest")
}

fn schema() -> Value {
    serde_json::from_str(include_str!(
        "../schema/project-terminal-snapshots.schema.json"
    ))
    .expect("valid project terminal snapshot schema")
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
    assert_eq!(freeze["owner"], "TASK-172");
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
        .expect("freeze transcription");
    assert!(transcription.contains(basis));
    let amendments = freeze["amendments"].as_array().expect("amendments");
    assert_eq!(amendments.len(), 1);
    assert_eq!(
        amendments[0]["kind"],
        "review_driven_row_target_enforcement"
    );
    assert_eq!(amendments[0]["frozen_values_changed"], false);
    assert_eq!(amendments[0]["counts_changed"], false);
    let discrepancies = freeze["pre_implementation_discrepancies"]
        .as_array()
        .expect("pre-implementation discrepancies");
    assert_eq!(discrepancies.len(), 1);
    assert_eq!(discrepancies[0]["corrected_to"], "ORDER BY id NULLS FIRST");
    assert_eq!(
        strings(&freeze, "fixture_ids"),
        vec!["86-C172-P", "86-C172-N"]
    );
    let dialects = strings(&freeze, "dialects");
    assert_eq!(dialects.len(), 13);
    assert_eq!(dialects.iter().collect::<BTreeSet<_>>().len(), 13);
    assert_eq!(freeze["total_parser_dialect_cells"], 65);
    assert_eq!(freeze["total_adapter_cells"], 15);
    assert_eq!(freeze["mandatory_adapter_cells"], 10);
    assert_eq!(freeze["odcs_gated_adapter_cells"], 5);
    assert_eq!(freeze["native_engine"], "DuckDB only");
}

#[test]
fn five_counted_cases_own_the_six_named_oracles_and_sixty_five_cells() {
    let freeze = freeze();
    assert_eq!(
        strings(&freeze, "case_ids"),
        vec![
            "86-C172-P-complementary",
            "86-C172-P-grouped",
            "86-C172-P-window",
            "86-C172-P-set",
            "86-C172-N"
        ]
    );
    assert_eq!(
        strings(&freeze, "oracle_ids"),
        vec![
            "86-C172-P-complementary",
            "86-C172-P-grouped",
            "86-C172-P-window",
            "86-C172-P-set",
            "86-C172-N-impossible",
            "86-C172-N-residual"
        ]
    );
    let matrix = freeze["matrix"].as_array().unwrap();
    assert_eq!(matrix.len(), 5);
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
        if case["id"] == "86-C172-N" {
            let oracles = case["oracles"].as_array().unwrap();
            assert_eq!(oracles.len(), 2);
            assert_eq!(oracles[0]["id"], "86-C172-N-impossible");
            assert_eq!(oracles[0]["expected_classification"], "Impossible");
            assert_eq!(oracles[0]["expected_reason"], "requested_rows_unreachable");
            assert_eq!(oracles[1]["id"], "86-C172-N-residual");
            assert_eq!(oracles[1]["expected_classification"], "Residual");
            assert_eq!(
                oracles[1]["expected_reason"],
                "terminal_boolean_witness_not_exact"
            );
        } else {
            assert_eq!(case["expected_classification"], "Exact");
        }
    }
    assert_eq!(parser_cells, 65);
}

#[test]
fn frozen_exact_oracles_carry_complete_snapshots_domains_and_membership() {
    let freeze = freeze();
    let mut exact_oracles = 0;
    for case in freeze["matrix"].as_array().unwrap() {
        let nodes = match case["oracles"].as_array() {
            Some(oracles) => oracles.iter().collect::<Vec<_>>(),
            None => vec![case],
        };
        for node in nodes {
            if node["expected_classification"] == "Exact" {
                exact_oracles += 1;
                assert!(node["source_snapshots"].is_object(), "{}", node["id"]);
                assert!(!node["source_schema"].as_array().unwrap().is_empty());
                for terminal in node["terminals"].as_array().unwrap() {
                    assert!(terminal["terminal_bag"].is_array(), "{}", terminal["label"]);
                    assert!(terminal["typed_output_domains"].is_object());
                    assert!(terminal["membership"]["kind"].is_string());
                }
            }
        }
    }
    assert_eq!(exact_oracles, 4);
}

#[test]
fn task_35_decision_is_cited_not_redecided() {
    let freeze = freeze();
    let decision = &freeze["task_35_decision"];
    assert_eq!(decision["source"], "docs/coverage-signoff.md");
    assert_eq!(decision["section"], 1);
    assert_eq!(decision["status"], "already_approved_not_redecided");
    assert!(decision["transcription"]
        .as_str()
        .unwrap()
        .contains("FALSE or UNKNOWN"));
}

#[test]
fn child_and_parent_acceptance_maps_are_complete() {
    let freeze = freeze();
    let child = freeze["original_child_ac_map"].as_object().unwrap();
    assert_eq!(
        child.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        ["1", "2", "3", "4", "5"]
            .into_iter()
            .collect::<BTreeSet<_>>()
    );
    let parent = freeze["original_parent_ac"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_u64().unwrap())
        .collect::<BTreeSet<_>>();
    assert_eq!(parent, (1..=9).collect::<BTreeSet<_>>());
    let boundaries = freeze["conditional_boundaries"].as_array().unwrap();
    for reason in [
        "column_does_not_admit_null",
        "dbt_constraint_enforcement_unknown",
        "odcs_constraint_enforcement_unknown",
        "project_terminal_join_or_cte_not_supported",
        "terminal_boolean_witness_not_exact",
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
}

#[test]
fn coverage_manifest_links_the_freeze_verification_audit_and_schema() {
    let manifest = manifest();
    let entry = &manifest["task_172_project_snapshots"];
    assert_eq!(entry["owner"], "TASK-172");
    assert_eq!(entry["parent"], "TASK-86");
    assert_eq!(entry["freeze"], "docs/task-172-acceptance-freeze.json");
    assert_eq!(
        entry["verification"],
        "docs/task-172-acceptance-verification.json"
    );
    assert_eq!(
        entry["acceptance_audit"],
        "docs/task-172-acceptance-audit.md"
    );
    assert_eq!(
        entry["sidecar_schema"],
        "schema/project-terminal-snapshots.schema.json"
    );
    assert_eq!(entry["canonical_dialects"], 13);
    assert_eq!(entry["parser_cells"], 65);
    assert_eq!(entry["adapter_cells"], 15);
    assert_eq!(entry["active_root_unchanged"], true);
    assert_eq!(entry["protocol_version_unchanged"], true);
    assert_eq!(entry["root_to_bundle_json_unchanged"], true);
    assert_eq!(entry["parent_task86_signoff"], false);
    assert_eq!(entry["native_engine_attested"], "DuckDB only");
    assert_eq!(
        entry["source_of_truth"],
        "src/physical_realization/project_snapshots.rs"
    );
}

#[test]
fn sidecar_schema_is_closed_and_status_dependent() {
    let schema = schema();
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(
        schema["properties"]["kind"]["const"],
        "physical_project_terminal_snapshots"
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
    let terminal_required = schema["$defs"]["terminal"]["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|key| key.as_str().unwrap())
        .collect::<BTreeSet<_>>();
    for key in [
        "terminal_id",
        "shape",
        "source_relations",
        "output_columns",
        "output_domains",
        "terminal",
        "membership",
    ] {
        assert!(
            terminal_required.contains(key),
            "missing terminal key {key}"
        );
    }
    assert_eq!(
        schema["$defs"]["membership"]["oneOf"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    assert_eq!(schema["$defs"]["source"]["additionalProperties"], false);
    assert_eq!(schema["$defs"]["rowTruth"]["additionalProperties"], false);
    assert_eq!(schema["$defs"]["setTuple"]["additionalProperties"], false);
    let active = include_str!("../schema/protocol.schema.json");
    assert!(!active.contains("physical_project_terminal_snapshots"));
}

#[test]
fn verification_covers_every_declared_case_and_cell() {
    let verification = verification();
    let freeze = freeze();
    assert_eq!(verification["version"], 1);
    assert_eq!(verification["owner"], "TASK-172");
    assert_eq!(verification["parent"], "TASK-86");
    assert_eq!(verification["total_parser_dialect_cells"], 65);
    assert_eq!(verification["mandatory_parser_dialect_cells"], 65);
    assert_eq!(verification["conditional_parser_dialect_cells"], 0);
    assert_eq!(verification["total_adapter_cells"], 15);
    assert_eq!(verification["mandatory_adapter_cells"], 10);
    assert_eq!(verification["odcs_gated_adapter_cells"], 5);
    assert_eq!(verification["parent_task86_signoff"], false);
    assert_eq!(verification["task91_release_gate"], "open");
    let declared_cases = verification["declared_case_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap().to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        declared_cases,
        strings(&freeze, "case_ids").into_iter().collect()
    );
    let declared_oracles = verification["declared_oracle_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap().to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        declared_oracles,
        strings(&freeze, "oracle_ids").into_iter().collect()
    );
    let cases = verification["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 5);
    let parser: u64 = cases
        .iter()
        .map(|case| case["parser_cells"].as_u64().unwrap())
        .sum();
    let adapter: u64 = cases
        .iter()
        .map(|case| case["adapter_cells"].as_u64().unwrap())
        .sum();
    assert_eq!(parser, 65);
    assert_eq!(adapter, 15);
    for case in cases {
        assert_eq!(case["status"], "verified", "{}", case["case_id"]);
        assert_eq!(case["mandatory_parser_cells"], 13, "{}", case["case_id"]);
        assert!(!case["executed_commands"].as_array().unwrap().is_empty());
    }
    let commands = verification["verification_commands"].as_array().unwrap();
    for command in [
        "cargo fmt --check",
        "cargo clippy --all-targets --no-default-features -- -D warnings",
        "cargo doc --no-deps --no-default-features",
        "cargo clippy --all-targets --all-features -- -D warnings",
    ] {
        assert!(
            commands.iter().any(|entry| entry["command"] == command
                && (entry["status"] == "passed" || entry["status"] == "passed_then_guard_tripped")),
            "missing verified command {command}"
        );
    }
    for command in [
        "cargo test --no-default-features",
        "cargo test --all-features",
    ] {
        let entry = commands
            .iter()
            .find(|entry| entry["command"] == command)
            .unwrap_or_else(|| panic!("missing command {command}"));
        assert_eq!(entry["status"], "passed", "{command} must pass");
    }
    let make_check = commands
        .iter()
        .find(|entry| entry["command"] == "make check")
        .expect("missing make check");
    assert_eq!(make_check["status"], "skipped_disk_guard");
    let make_note = make_check["note"].as_str().unwrap();
    assert!(
        make_note.contains("disk guard") && make_note.contains("31457280"),
        "make check must record the disk-guard disposition"
    );
    assert!(
        !commands
            .iter()
            .any(|entry| entry["status"] == "failed_pre_existing_unrelated"),
        "the corrected final head has no pre-existing failure disposition"
    );
    assert!(
        verification.get("pre_existing_failures").is_none(),
        "the stale pre-existing failure inventory must be removed"
    );
    let repair = &verification["task_171_board_repair"];
    assert_eq!(repair["commit"], "a67ce97");
    assert_eq!(repair["repair_kind"], "bookkeeping_checkboxes_only");
    assert!(repair["what_was_stale"]
        .as_str()
        .unwrap()
        .contains("unchecked"));
    assert!(repair["existing_evidence"]
        .as_str()
        .unwrap()
        .contains("docs/task-171-acceptance-audit.md"));
    assert_eq!(
        repair["resolution"],
        "resolved; tests/backlog_queue_contracts.rs passes at the final head"
    );
    assert!(verification["final_head_status"]
        .as_str()
        .unwrap()
        .contains("no check fails"));
    let suites = verification["task_172_suites"].as_array().unwrap();
    for runner in [
        "task_172_project_snapshots",
        "task_172_duckdb_snapshots",
        "task_172_dialect_matrix",
        "task_172_adapter_parity",
        "task_172_parent_certification",
        "task_172_acceptance_inventory",
    ] {
        assert!(
            suites
                .iter()
                .any(|suite| suite["command"].as_str().unwrap().ends_with(runner)
                    && suite["status"] == "passed"),
            "missing passing TASK-172 suite {runner}"
        );
    }
    let guards = verification["regression_guards"].as_array().unwrap();
    assert!(guards.iter().any(|guard| guard["test"]
        .as_str()
        .unwrap()
        .contains("backlog_queue_contracts")
        && guard["status"] == "passed"));
    let task_171 = include_str!(
        "../.backlog/tasks/task-171 - specify-seeded-reachability-and-global-compatibility.md"
    );
    assert!(task_171.contains("status: Done"));
    let acceptance = task_171
        .split("<!-- AC:BEGIN -->")
        .nth(1)
        .unwrap()
        .split("<!-- AC:END -->")
        .next()
        .unwrap();
    assert!(
        !acceptance.contains("- [ ] #"),
        "the TASK-171 board must not keep unchecked criteria while Done"
    );
    assert_eq!(
        verification["dbt_e2e"]["status"],
        "skipped_conditional_boundary"
    );
    assert_eq!(verification["dbt_e2e"]["owner"], "TASK-172");
    assert_eq!(verification["dbt_e2e"]["release_gate"], "TASK-91");
    assert_eq!(verification["sql_tdg"]["status"], "not_claimed");
    let parent = verification["parent_task86_ac_map"].as_object().unwrap();
    assert_eq!(
        parent.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        ["1", "2", "3", "4", "5", "6", "7", "8", "9"]
            .into_iter()
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn active_root_and_shared_version_identity_are_unchanged() {
    assert_eq!(
        sql_semantic_protocol::PROTOCOL_VERSION,
        env!("CARGO_PKG_VERSION")
    );
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains(&format!("version = \"{}\"", env!("CARGO_PKG_VERSION"))),
        "Cargo package version must be the shared identity"
    );
    let active = include_str!("../schema/protocol.schema.json");
    assert!(!active.contains("physical_project_terminal_snapshots"));
    let freeze = freeze();
    assert_eq!(freeze["original_parent_ac"].as_array().unwrap().len(), 9);
}
