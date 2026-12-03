//! TASK-84 parent acceptance registry: reconcile the parent freeze, the mutable
//! coverage manifest and the four authoritative child inventories. Native
//! script and transaction oracles live in the sibling parent test targets.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn freeze() -> Value {
    parse(include_str!(
        "../docs/task-84-parent-acceptance-freeze.json"
    ))
}

fn child_freezes() -> [Value; 4] {
    [
        parse(include_str!("../docs/task-161-acceptance-freeze.json")),
        parse(include_str!("../docs/task-162-acceptance-freeze.json")),
        parse(include_str!("../docs/task-163-acceptance-freeze.json")),
        parse(include_str!("../docs/task-164-acceptance-freeze.json")),
    ]
}

fn child_supports(task: &str, child: &Value, ac: u64) -> bool {
    match task {
        "TASK-161" => child["cases"].as_array().unwrap().iter().any(|case| {
            case["parent_ac"]
                .as_array()
                .unwrap()
                .iter()
                .any(|criterion| criterion.as_u64() == Some(ac))
        }),
        "TASK-162" => child["parent_ac_mapping"]
            .as_object()
            .unwrap()
            .contains_key(&ac.to_string()),
        "TASK-163" | "TASK-164" => child["original_parent_ac"]
            .as_array()
            .unwrap()
            .iter()
            .any(|criterion| criterion.as_u64() == Some(ac)),
        other => panic!("unknown child {other}"),
    }
}

fn raw_case(task: &str, case: &Value) -> Value {
    match task {
        "TASK-161" | "TASK-162" | "TASK-164" => {
            serde_json::json!({
                "id": case["id"],
                "classification": case["classification"],
            })
        }
        "TASK-163" => {
            serde_json::json!({
                "id": case["id"],
                "mandatory": case["mandatory"],
                "expected_proof": case["expected_proof"],
            })
        }
        other => panic!("unknown child {other}"),
    }
}

#[test]
fn parent_registry_preserves_every_child_case_without_reclassification() {
    let freeze = freeze();
    assert_eq!(freeze["version"], 1);
    assert_eq!(freeze["owner"], "TASK-84");
    assert_eq!(freeze["independent_parent_signoff"], false);
    assert_eq!(
        freeze["release_gate"],
        "TASK-91 retains independent release approval"
    );
    assert_eq!(freeze["protocol_shape"], "unchanged_active_root_and_schema");
    assert_eq!(freeze["emitted_protocol_shape_unchanged"], true);

    let parent_cases = freeze["cases"].as_array().unwrap();
    assert_eq!(parent_cases.len(), 7);
    let parent_ids = parent_cases
        .iter()
        .map(|case| case["id"].as_str().unwrap())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        parent_ids,
        freeze["fixture_ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_str().unwrap())
            .collect()
    );
    let mut parent_strengths = BTreeMap::new();
    for case in parent_cases {
        *parent_strengths
            .entry(case["classification"].as_str().unwrap().to_string())
            .or_insert(0usize) += 1;
    }
    assert_eq!(
        parent_strengths,
        BTreeMap::from([
            ("Exact".to_string(), 4),
            ("Impossible".to_string(), 1),
            ("Residual".to_string(), 2),
        ])
    );

    let savepoint = parent_cases
        .iter()
        .find(|case| case["id"] == "84-PARENT-SAVEPOINT-N")
        .unwrap();
    assert_eq!(
        savepoint["conditional_release_disposition"]["source"],
        "docs/task-162-acceptance-freeze.json"
    );
    assert_eq!(
        savepoint["conditional_release_disposition"]["case_id"],
        "84-C162-N-savepoint"
    );
    assert_eq!(
        savepoint["conditional_release_disposition"]["owner"],
        "TASK-162"
    );

    let children = child_freezes();
    let inventory = freeze["child_inventory"].as_object().unwrap();
    assert_eq!(inventory.len(), children.len());
    let mut all_case_ids = BTreeSet::new();
    let mut total_cases = 0usize;
    let mut all_dialects: Option<Value> = None;

    for (index, child) in children.iter().enumerate() {
        let task = format!("TASK-{}", index + 161);
        let entry = &inventory[&task];
        assert_eq!(child["owner"], task);
        assert_eq!(child["parent"], "TASK-84");
        assert_eq!(
            entry["freeze"],
            format!("docs/task-{}-acceptance-freeze.json", index + 161)
        );
        assert_eq!(entry["version"], child["version"]);
        assert_eq!(entry["fixture_ids"], child["fixture_ids"]);
        assert_eq!(entry["dialects"], child["dialects"]);
        assert_eq!(child["dialects"].as_array().unwrap().len(), 13);
        if let Some(dialects) = &all_dialects {
            assert_eq!(dialects, &child["dialects"], "{task}: aliased dialect list");
        } else {
            all_dialects = Some(child["dialects"].clone());
        }

        match task.as_str() {
            "TASK-161" => {
                assert_eq!(
                    entry["parser_statement_cells"].as_u64().unwrap(),
                    child["parser_statement_cells"].as_u64().unwrap()
                );
                assert_eq!(
                    entry["parser_dialect_cells"].as_u64().unwrap(),
                    child["parser_dialect_cells"].as_u64().unwrap()
                );
                assert_eq!(
                    entry["adapter_cells"].as_u64().unwrap(),
                    child["adapter_cells"].as_array().unwrap().len() as u64
                );
            }
            "TASK-162" | "TASK-163" | "TASK-164" => {
                assert_eq!(
                    entry["dialect_parser_cells"].as_u64().unwrap(),
                    child["dialect_parser_cells"].as_u64().unwrap(),
                    "{task}: pinned parser dialect cells"
                );
            }
            other => panic!("unknown child {other}"),
        }

        let child_cases = child["cases"].as_array().unwrap();
        let frozen_cases = entry["cases"].as_array().unwrap();
        assert_eq!(
            child_cases.len(),
            frozen_cases.len(),
            "{task}: exact child case inventory"
        );
        let mut strengths = BTreeMap::<String, usize>::new();
        for (case, contract) in child_cases.iter().zip(frozen_cases) {
            let id = case["id"].as_str().unwrap();
            assert!(all_case_ids.insert(id.to_string()), "{id}: duplicate case");
            assert!(
                id.starts_with(&format!("84-C{}-", &task[5..])),
                "{id}: does not belong to the {task} case namespace"
            );
            assert_eq!(
                contract,
                &raw_case(&task, case),
                "{id}: raw child classification was rewritten"
            );
            let strength = match task.as_str() {
                "TASK-161" | "TASK-164" => case["classification"].as_str().unwrap().to_string(),
                "TASK-162" => case["classification"].as_str().unwrap().to_string(),
                "TASK-163" => {
                    if case["mandatory"].as_bool().unwrap() {
                        "mandatory".to_string()
                    } else {
                        "conditional".to_string()
                    }
                }
                other => panic!("unknown child {other}"),
            };
            *strengths.entry(strength).or_default() += 1;
            total_cases += 1;
        }
        assert_eq!(
            serde_json::to_value(&strengths).unwrap(),
            entry["case_strengths"],
            "{task}: classification counts"
        );
    }

    assert_eq!(
        total_cases, 33,
        "all four child case inventories are preserved"
    );

    let mapping = freeze["parent_ac_mapping"].as_object().unwrap();
    assert_eq!(mapping.len(), 6);
    let expected = BTreeMap::from([
        ("1".to_string(), vec!["TASK-161", "TASK-163", "TASK-164"]),
        ("2".to_string(), vec!["TASK-162", "TASK-163", "TASK-164"]),
        (
            "3".to_string(),
            vec!["TASK-161", "TASK-162", "TASK-163", "TASK-164"],
        ),
        ("4".to_string(), vec!["TASK-161", "TASK-162", "TASK-164"]),
        (
            "5".to_string(),
            vec!["TASK-161", "TASK-162", "TASK-163", "TASK-164"],
        ),
        (
            "6".to_string(),
            vec!["TASK-161", "TASK-162", "TASK-163", "TASK-164"],
        ),
    ]);
    for (ac, owners) in expected {
        let recorded = mapping[&ac]
            .as_array()
            .unwrap()
            .iter()
            .map(|owner| owner.as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(recorded, owners, "parent AC #{ac}: child attribution");
        for owner in recorded {
            let child = children
                .iter()
                .find(|child| child["owner"] == owner)
                .unwrap();
            assert!(
                child_supports(owner, child, ac.parse().unwrap()),
                "{owner} cannot support parent AC #{ac}"
            );
        }
    }
}

#[test]
fn parent_freeze_and_coverage_manifest_are_mutually_consistent() {
    let freeze = freeze();
    let manifest = parse(include_str!("../docs/coverage-manifest.json"));
    let parent = &manifest["task_84_parent_script_acceptance"];
    assert_eq!(parent["owner"], "TASK-84");
    assert_eq!(
        parent["freeze"],
        "docs/task-84-parent-acceptance-freeze.json"
    );
    assert_eq!(parent["freeze_version"], freeze["version"]);
    assert_eq!(parent["fixture_ids"], freeze["fixture_ids"]);
    assert_eq!(parent["parent_ac"], serde_json::json!([1, 2, 3, 4, 5, 6]));
    assert_eq!(
        parent["children"],
        serde_json::json!(["TASK-161", "TASK-162", "TASK-163", "TASK-164"])
    );
    assert_eq!(parent["child_cases_preserved"], 33);
    assert_eq!(
        parent["public_api_native_full_bag_oracle"],
        "tests/task_84_parent_transactions.rs"
    );
    assert_eq!(
        parent["sequential_script_oracle"],
        "tests/task_84_parent_scripts.rs"
    );
    assert_eq!(
        parent["parent_inventory_oracle"],
        "tests/task_84_parent_acceptance.rs"
    );
    assert_eq!(
        parent["acceptance_audit"],
        "docs/task-84-parent-acceptance-audit.md"
    );
    assert_eq!(
        parent["status"],
        "parent_evidence_verified_pending_final_ci_and_parent_review"
    );
    assert_eq!(parent["parent_verification_complete"], true);
    assert_eq!(parent["parent_signed_off"], false);
    assert_eq!(parent["release_approved"], false);
    assert_eq!(parent["implementation_and_protocol_shape_unchanged"], true);
    assert_eq!(parent["child_adapter_dialect_oracles_verified"], true);
    assert!(
        !parent["remaining_gates"].as_array().unwrap().is_empty(),
        "the pending signoff gates must stay explicit"
    );

    let records = [
        ("TASK-161", "task_161_sequential_state_graph_acceptance"),
        ("TASK-162", "task_162_transaction_acceptance"),
        ("TASK-163", "task_163_transaction_session_acceptance"),
        ("TASK-164", "task_164_mixed_script_acceptance"),
    ];
    for (task, key) in records {
        let record = &manifest[key];
        assert_eq!(record["owner"], task);
        assert_eq!(record["adapter_parity_verified"], true, "{task}");
        assert!(
            record["dialect_matrix_verified"] == true
                || record["all_13_parser_dialects_verified"] == true,
            "{task}: 13-dialect matrix evidence"
        );
        assert!(
            freeze["child_inventory"][task]["dialects"]
                .as_array()
                .unwrap()
                .len()
                == 13
        );
    }
    assert_eq!(
        parent["conditional_boundaries_accepted"], true,
        "Residual laws must be explicit, not hidden"
    );
}

#[test]
fn child_manifest_signoff_flags_match_authoritative_child_freezes() {
    let children = child_freezes();
    let manifest = parse(include_str!("../docs/coverage-manifest.json"));

    // TASK-161 exposes the parent signoff in two places in its freeze; both
    // must agree with the manifest's mutable parent_signed_off flag.
    let task_161 = &manifest["task_161_sequential_state_graph_acceptance"];
    assert_eq!(
        task_161["parent_signed_off"],
        children[0]["gates"]["parent_ac_signed_off"]
    );
    assert_eq!(
        children[0]["gates"]["parent_ac_signed_off"],
        children[0]["closure_evidence"]["parent_ac_signoff"]
    );
    assert_eq!(children[0]["gates"]["parent_ac_signed_off"], false);

    // TASK-162 has no parent-closure claim in its freeze, so the manifest must
    // not invent a signed-off parent flag and its parent_closed stays false.
    let task_162 = &manifest["task_162_transaction_acceptance"];
    assert_eq!(task_162["parent_closed"], false);
    assert!(children[1].get("parent_closed").is_none());
    assert!(children[1].get("parent_signed_off").is_none());
    assert!(task_162.get("parent_signed_off").is_none());

    // TASK-163 owns an explicit parent_closed field.
    let task_163 = &manifest["task_163_transaction_session_acceptance"];
    assert_eq!(task_163["parent_closed"], children[2]["parent_closed"]);
    assert_eq!(children[2]["parent_closed"], false);
    assert!(task_163.get("parent_signed_off").is_none());

    // TASK-164 records the parent signoff under signoff.parent_signed_off while
    // the manifest carries the same fact as parent_closed.
    let task_164 = &manifest["task_164_mixed_script_acceptance"];
    assert_eq!(
        task_164["parent_closed"],
        children[3]["signoff"]["parent_signed_off"]
    );
    assert_eq!(children[3]["signoff"]["parent_signed_off"], false);
    assert!(task_164.get("parent_signed_off").is_none());
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}

#[test]
fn active_protocol_schema_matches_the_recorded_golden_digest() {
    let freeze = freeze();
    let golden = &freeze["protocol_schema_golden"];
    assert_eq!(golden["path"], "schema/protocol.schema.json");
    let schema = include_bytes!("../schema/protocol.schema.json");
    assert_eq!(
        golden["fnv1a64"].as_str().unwrap(),
        format!("{:016x}", fnv1a64(schema)),
        "the active protocol schema must match the recorded golden digest"
    );
    assert_eq!(
        golden["protocol_version"].as_str().unwrap(),
        sql_semantic_protocol::PROTOCOL_VERSION,
        "the golden schema digest belongs to the shared protocol version"
    );
}
