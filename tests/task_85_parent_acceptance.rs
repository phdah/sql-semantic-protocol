//! TASK-85 parent acceptance registry: reconcile the parent freeze, the mutable
//! coverage manifest and the four authoritative child inventories. Native shared
//! source and cross-operator oracles live in the sibling parent test targets.

#[path = "common/hash.rs"]
mod hash;

#[path = "common/task_85_freeze.rs"]
mod task_85_freeze;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};
use task_85_freeze::{case, freeze};

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn child_freezes() -> [Value; 4] {
    [
        parse(include_str!("../docs/task-165-acceptance-freeze.json")),
        parse(include_str!("../docs/task-166-acceptance-freeze.json")),
        parse(include_str!("../docs/task-167-acceptance-freeze.json")),
        parse(include_str!("../docs/task-168-acceptance-freeze.json")),
    ]
}

fn child_task(index: usize) -> &'static str {
    match index {
        0 => "TASK-165",
        1 => "TASK-166",
        2 => "TASK-167",
        3 => "TASK-168",
        other => panic!("unknown child index {other}"),
    }
}

fn child_fixture_ids(task: &str, child: &Value) -> Value {
    if task == "TASK-168" {
        child["fixtures"].clone()
    } else {
        child["fixture_ids"].clone()
    }
}

/// Normalize each child's own immutable case shape without reclassifying it.
fn child_cases(task: &str, child: &Value) -> Vec<Value> {
    match task {
        "TASK-165" | "TASK-166" => child["cases"]
            .as_array()
            .unwrap()
            .iter()
            .map(|case| {
                json!({
                    "id": case["id"],
                    "classification": case["expected"]["classification"],
                    "requirement": case["requirement"],
                })
            })
            .collect(),
        "TASK-167" => child["matrix"]
            .as_array()
            .unwrap()
            .iter()
            .map(|case| {
                json!({
                    "id": case["id"],
                    "classification": case["expected"],
                    "requirement": case["requirement"],
                })
            })
            .collect(),
        "TASK-168" => child["matrix"]
            .as_array()
            .unwrap()
            .iter()
            .map(|case| {
                json!({
                    "id": case["id"],
                    "classification": case["expectation"],
                    "required": case["required"],
                })
            })
            .collect(),
        other => panic!("unknown child {other}"),
    }
}

/// Parser cells are the child's own pinned count. TASK-167 and TASK-168 pin one
/// cell per matrix case in each case's `dialect_cells` array; the total is the
/// sum of those arrays, with the matrix-times-dialect shape as a second guard.
fn child_parser_cells(task: &str, child: &Value) -> u64 {
    match task {
        "TASK-165" => child["dialect_cells"].as_u64().unwrap(),
        "TASK-166" => child["dialect_cell_count"].as_u64().unwrap(),
        "TASK-167" | "TASK-168" => {
            let canonical = child["dialects"].as_array().unwrap().len() as u64;
            child["matrix"]
                .as_array()
                .unwrap()
                .iter()
                .map(|case| {
                    let cells = case["dialect_cells"].as_array().unwrap();
                    assert_eq!(
                        cells.len() as u64,
                        canonical,
                        "{task}/{}: each case pins one cell per canonical dialect",
                        case["id"]
                    );
                    cells.len() as u64
                })
                .sum()
        }
        other => panic!("unknown child {other}"),
    }
}

fn requirement_totals(task: &str, cases: &[Value]) -> (u64, u64) {
    match task {
        "TASK-165" | "TASK-166" | "TASK-167" => {
            cases.iter().fold((0, 0), |(mandatory, conditional), case| {
                match case["requirement"].as_str().unwrap() {
                    "mandatory" => (mandatory + 1, conditional),
                    "conditional" => (mandatory, conditional + 1),
                    other => panic!("{task}: unknown requirement {other}"),
                }
            })
        }
        "TASK-168" => cases.iter().fold((0, 0), |(required, conditional), case| {
            if case["required"].as_bool().unwrap() {
                (required + 1, conditional)
            } else {
                (required, conditional + 1)
            }
        }),
        other => panic!("unknown child {other}"),
    }
}

/// Derive whether a merged child freeze carries its own required or verified
/// SQL/dbt/ODCS adapter records in that child's authoritative shape.
///
/// The parent never authors adapter evidence; it only reconciles what each child
/// freeze already claims for the representable sources.
fn child_adapter_evidence_verified(task: &str, child: &Value) -> bool {
    match task {
        "TASK-165" => {
            let adapters = child["source_adapters"]
                .as_object()
                .expect("TASK-165 source adapter records");
            [
                ("sql", "evidence"),
                ("dbt", "evidence"),
                ("odcs", "evidence"),
            ]
            .iter()
            .all(|(adapter, evidence_key)| {
                adapters.get(*adapter).is_some_and(|record| {
                    record["required"].as_bool() == Some(true)
                        && !record["fact_source"]
                            .as_str()
                            .unwrap_or_default()
                            .is_empty()
                        && !record[*evidence_key]
                            .as_str()
                            .unwrap_or_default()
                            .is_empty()
                })
            })
        }
        "TASK-166" => child["cases"]
            .as_array()
            .expect("TASK-166 cases")
            .iter()
            .all(|case| {
                let evidence = case["adapter_evidence"]
                    .as_object()
                    .expect("TASK-166 per-case adapter evidence");
                ["sql", "dbt", "odcs"].iter().all(|adapter| {
                    !evidence
                        .get(*adapter)
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .is_empty()
                })
            }),
        "TASK-167" => {
            let policy = child["adapter_policy"]
                .as_object()
                .expect("TASK-167 adapter policy");
            ["sql", "dbt", "odcs"].iter().all(|adapter| {
                policy
                    .get(*adapter)
                    .and_then(Value::as_str)
                    .is_some_and(|text| text.starts_with("mandatory"))
            })
        }
        "TASK-168" => child["matrix"]
            .as_array()
            .expect("TASK-168 matrix")
            .iter()
            .all(|case| {
                let cells = case["adapter_cells"]
                    .as_array()
                    .expect("TASK-168 per-case adapter cells");
                let adapters = cells
                    .iter()
                    .map(|cell| cell["adapter"].as_str().unwrap_or_default())
                    .collect::<BTreeSet<_>>();
                ["direct_sql", "compiled_dbt_catalog", "odcs"]
                    .iter()
                    .all(|adapter| adapters.contains(adapter))
                    && cells.iter().all(|cell| {
                        cell["verified"].as_bool() == Some(true)
                            && !cell["evidence_test"]
                                .as_str()
                                .unwrap_or_default()
                                .is_empty()
                    })
            }),
        other => panic!("unknown child {other}"),
    }
}

fn child_supports(child: &Value, ac: u64) -> bool {
    child["original_parent_ac"]
        .as_array()
        .unwrap()
        .iter()
        .any(|criterion| criterion.as_u64() == Some(ac))
}

#[test]
fn parent_registry_preserves_every_child_case_and_parser_cell_without_reclassification() {
    let freeze = freeze();
    assert_eq!(freeze["version"], 1);
    assert_eq!(freeze["owner"], "TASK-85");
    assert_eq!(freeze["kind"], "parent-independent-closure-verification");
    assert_eq!(freeze["independent_parent_signoff"], false);
    assert_eq!(
        freeze["release_gate"],
        "TASK-91 retains independent release approval"
    );
    assert_eq!(freeze["protocol_shape"], "unchanged_active_root_and_schema");
    assert_eq!(freeze["emitted_protocol_shape_unchanged"], true);

    let parent_cases = freeze["cases"].as_array().unwrap();
    assert_eq!(parent_cases.len(), 12);
    assert_eq!(freeze["parent_parser_cells"], 156);
    assert_eq!(
        freeze["parent_parser_cells"].as_u64().unwrap(),
        parent_cases.len() as u64 * 13,
        "every parent fixture runs the 13 canonical dialect loop"
    );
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
            .collect(),
        "parent fixture ids and cases must be the same twelve fixtures"
    );
    let mut parent_strengths = BTreeMap::new();
    for case in parent_cases {
        assert!(
            matches!(
                case["requirement"].as_str(),
                Some("mandatory" | "conditional")
            ),
            "{}: explicit requirement",
            case["id"]
        );
        *parent_strengths
            .entry(case["classification"].as_str().unwrap().to_string())
            .or_insert(0usize) += 1;
    }
    assert_eq!(
        parent_strengths,
        BTreeMap::from([
            ("Exact".to_string(), 7),
            ("Impossible".to_string(), 3),
            ("Residual".to_string(), 2),
        ])
    );

    let fanout = case("85-PARENT-FANOUT-R");
    assert_eq!(
        fanout["conditional_release_disposition"]["source"],
        "docs/task-168-acceptance-freeze.json"
    );
    assert_eq!(
        fanout["conditional_release_disposition"]["case_id"],
        "85-C168-N-qualify-fanout"
    );
    assert_eq!(
        fanout["conditional_release_disposition"]["owner"],
        "TASK-168"
    );

    let children = child_freezes();
    let inventory = freeze["child_inventory"].as_object().unwrap();
    assert_eq!(inventory.len(), children.len());
    let mut all_case_ids = BTreeSet::new();
    let mut total_cases = 0u64;
    let mut total_parser_cells = 0u64;
    let mut all_dialects: Option<Value> = None;

    for (index, child) in children.iter().enumerate() {
        let task = child_task(index);
        let entry = &inventory[task];
        assert_eq!(child["owner"], task);
        assert_eq!(child["parent"], "TASK-85");
        assert_eq!(
            entry["freeze"],
            format!("docs/task-{}-acceptance-freeze.json", index + 165)
        );
        assert_eq!(entry["version"], child["version"]);
        assert_eq!(entry["fixture_ids"], child_fixture_ids(task, child));
        assert_eq!(entry["dialects"], child["dialects"]);
        assert_eq!(child["dialects"].as_array().unwrap().len(), 13);
        if let Some(dialects) = &all_dialects {
            assert_eq!(dialects, &child["dialects"], "{task}: aliased dialect list");
        } else {
            all_dialects = Some(child["dialects"].clone());
        }

        let parser_cells = child_parser_cells(task, child);
        if matches!(task, "TASK-167" | "TASK-168") {
            let expected_cells = if task == "TASK-167" { 78 } else { 91 };
            assert_eq!(parser_cells, expected_cells, "{task}: pinned parser cells");
            assert_eq!(
                parser_cells,
                child["matrix"].as_array().unwrap().len() as u64
                    * child["dialects"].as_array().unwrap().len() as u64,
                "{task}: matrix-times-dialect shape guard"
            );
        }
        assert_eq!(
            entry["parser_cells"].as_u64().unwrap(),
            parser_cells,
            "{task}: pinned parser cells"
        );
        total_parser_cells += parser_cells;

        let normalized = child_cases(task, child);
        let frozen_cases = entry["cases"].as_array().unwrap();
        assert_eq!(
            normalized.len(),
            frozen_cases.len(),
            "{task}: exact child case inventory"
        );
        let (required, conditional) = requirement_totals(task, &normalized);
        assert_eq!(
            entry["mandatory_cases"].as_u64().unwrap(),
            required,
            "{task}"
        );
        assert_eq!(
            entry["conditional_cases"].as_u64().unwrap(),
            conditional,
            "{task}"
        );
        let mut strengths = BTreeMap::<String, u64>::new();
        for (case, contract) in normalized.iter().zip(frozen_cases) {
            let id = case["id"].as_str().unwrap();
            assert!(all_case_ids.insert(id.to_string()), "{id}: duplicate case");
            assert!(
                id.starts_with(&format!("85-C{}-", &task[5..])),
                "{id}: does not belong to the {task} case namespace"
            );
            assert_eq!(
                contract, case,
                "{id}: raw child classification was rewritten"
            );
            *strengths
                .entry(case["classification"].as_str().unwrap().to_string())
                .or_default() += 1;
            total_cases += 1;
        }
        assert_eq!(
            serde_json::to_value(&strengths).unwrap(),
            entry["case_strengths"],
            "{task}: classification counts"
        );
    }

    assert_eq!(
        total_cases, 27,
        "all four child case inventories are preserved"
    );
    assert_eq!(total_parser_cells, 351, "all child parser cells are pinned");

    let mapping = freeze["parent_ac_mapping"].as_object().unwrap();
    assert_eq!(mapping.len(), 6);
    let mut derived = BTreeMap::<String, Vec<String>>::new();
    for index in 1..=6 {
        derived.insert(index.to_string(), Vec::new());
    }
    for (index, child) in children.iter().enumerate() {
        let task = child_task(index);
        for criterion in child["original_parent_ac"].as_array().unwrap() {
            let ac = criterion.as_u64().unwrap().to_string();
            derived.get_mut(&ac).unwrap().push(task.to_string());
        }
    }
    for (ac, owners) in derived {
        let recorded = mapping[&ac]
            .as_array()
            .unwrap()
            .iter()
            .map(|owner| owner.as_str().unwrap().to_string())
            .collect::<Vec<_>>();
        assert_eq!(recorded, owners, "parent AC #{ac}: child attribution");
        for owner in recorded {
            let child = children
                .iter()
                .find(|child| child["owner"] == owner)
                .unwrap();
            assert!(
                child_supports(child, ac.parse().unwrap()),
                "{owner} cannot support parent AC #{ac}"
            );
        }
    }
}

#[test]
fn parent_freeze_and_coverage_manifest_are_mutually_consistent() {
    let freeze = freeze();
    let manifest = parse(include_str!("../docs/coverage-manifest.json"));
    let parent = &manifest["task_85_parent_cardinality_distribution_acceptance"];
    assert_eq!(parent["owner"], "TASK-85");
    assert_eq!(
        parent["freeze"],
        "docs/task-85-parent-acceptance-freeze.json"
    );
    assert_eq!(parent["freeze_version"], freeze["version"]);
    assert_eq!(parent["fixture_ids"], freeze["fixture_ids"]);
    assert_eq!(parent["parent_ac"], json!([1, 2, 3, 4, 5, 6]));
    assert_eq!(
        parent["children"],
        json!(["TASK-165", "TASK-166", "TASK-167", "TASK-168"])
    );
    assert_eq!(parent["child_cases_preserved"], 27);
    assert_eq!(parent["parser_cells_preserved"], 351);
    assert_eq!(parent["parent_case_count"], 12);
    assert_eq!(parent["parent_parser_cells"], 156);
    assert_eq!(
        parent["canonical_dialects"],
        json!(13),
        "the postgres alias is not a separate canonical dialect"
    );
    assert_eq!(
        parent["shared_source_oracle"],
        "tests/task_85_parent_shared.rs"
    );
    assert_eq!(
        parent["cross_operator_oracle"],
        "tests/task_85_parent_terminals.rs"
    );
    assert_eq!(
        parent["parent_inventory_oracle"],
        "tests/task_85_parent_acceptance.rs"
    );
    assert_eq!(
        parent["acceptance_audit"],
        "docs/task-85-parent-acceptance-audit.md"
    );
    assert_eq!(
        parent["status"],
        "parent_evidence_verified_pending_final_ci_and_parent_review"
    );
    assert_eq!(parent["parent_verification_complete"], true);
    assert_eq!(parent["parent_signed_off"], false);
    assert_eq!(parent["release_approved"], false);
    assert_eq!(parent["implementation_and_protocol_shape_unchanged"], true);
    let children = child_freezes();
    let mut adapter_evidence = BTreeMap::new();
    for (index, child) in children.iter().enumerate() {
        let task = child_task(index);
        let verified = child_adapter_evidence_verified(task, child);
        assert!(
            verified,
            "{task}: the child freeze must carry required or verified SQL/dbt/ODCS adapter records"
        );
        adapter_evidence.insert(task, verified);
    }
    assert_eq!(
        parent["child_adapter_dialect_oracles_verified"],
        adapter_evidence.values().all(|verified| *verified),
        "the manifest flag must be derived from the child freeze adapter records, not asserted as a constant"
    );
    assert_eq!(parent["conditional_boundaries_accepted"], true);
    assert!(
        !parent["remaining_gates"].as_array().unwrap().is_empty(),
        "the pending signoff gates must stay explicit"
    );

    let records = [
        ("TASK-165", "task_165_standalone_output_goal_acceptance"),
        ("TASK-166", "task_166_shared_terminal_goals_acceptance"),
        ("TASK-167", "task_167_joint_terminal_bags_acceptance"),
        ("TASK-168", "task_168_correlated_tuple_goals_acceptance"),
    ];
    for (task, key) in records {
        let record = &manifest[key];
        assert_eq!(record["owner"], task);
        assert_eq!(record["parent"], "TASK-85");
        assert_eq!(
            record["parent_signed_off"], false,
            "{task}: the parent signoff stays false until this closure passes"
        );
        assert!(
            record["child_signed_off"] == true || record["mandatory_cells_verified"] == true,
            "{task}: merged child evidence"
        );
        assert!(
            freeze["child_inventory"][task]["dialects"]
                .as_array()
                .unwrap()
                .len()
                == 13
        );
    }
}

#[test]
fn active_protocol_schema_matches_the_recorded_golden_digest() {
    let freeze = freeze();
    let golden = &freeze["protocol_schema_golden"];
    assert_eq!(golden["path"], "schema/protocol.schema.json");
    let schema = include_bytes!("../schema/protocol.schema.json");
    assert_eq!(
        golden["fnv1a64"].as_str().unwrap(),
        format!("{:016x}", hash::fnv1a64(schema)),
        "the active protocol schema must match the recorded golden digest"
    );
    assert_eq!(
        golden["protocol_version"].as_str().unwrap(),
        sql_semantic_protocol::PROTOCOL_VERSION,
        "the golden schema digest belongs to the shared protocol version"
    );
}
