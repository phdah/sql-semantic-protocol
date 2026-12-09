use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

const FREEZE: &str = include_str!("../docs/task-204-acceptance-freeze.json");
const SCOPE_SPLIT: &str = include_str!("../docs/task-180-scope-split.json");
const TASK_180_FREEZE: &str = include_str!("../docs/task-180-acceptance-freeze.json");
const TASK_194_FREEZE: &str = include_str!("../docs/task-194-acceptance-freeze.json");
const TASK_194_BAGS: &str = include_str!("../docs/task-194-independent-bag-review.json");
const TASK_197_ADAPTERS: &str = include_str!("../docs/task-197-acceptance-ledger-v2.json");
const UNION_ALL_FREEZE: &str = include_str!("../docs/task-204-union-all-acceptance-freeze.json");
const UNION_DISTINCT_FREEZE: &str =
    include_str!("../docs/task-204-union-distinct-acceptance-freeze.json");
const INTERSECT_FREEZE: &str = include_str!("../docs/task-204-intersect-acceptance-freeze.json");

fn json(source: &str) -> Value {
    serde_json::from_str(source).expect("fixture JSON is valid")
}

fn multiset(rows: &Value) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for row in rows.as_array().expect("bag is an array") {
        *counts
            .entry(serde_json::to_string(row).expect("row is serializable"))
            .or_insert(0) += 1;
    }
    counts
}

fn case_by_id<'a>(cases: &'a Value, id: &str, id_key: &str) -> &'a Value {
    cases
        .as_array()
        .expect("cases are an array")
        .iter()
        .find(|case| case[id_key] == id)
        .expect("case exists in authoritative inventory")
}

#[test]
fn representative_frozen_union_all_uses_public_analysis_api() {
    let dialect = sql_semantic_protocol::dialect_from_name("generic")
        .expect("generic dialect is available through the public API");
    let protocol = sql_semantic_protocol::analyze_sql(
        "SELECT id FROM orders UNION ALL SELECT id FROM customers",
        "generic",
        dialect.as_ref(),
    )
    .expect("representative frozen UNION ALL SQL analyzes");
    let [sql_semantic_protocol::ProtocolStatement::Query(query)] = protocol.statements() else {
        panic!("set-operation SQL produces one query statement");
    };

    assert_eq!(query.output().columns().len(), 1);
    assert_eq!(query.output().columns()[0].name(), "id");
    let operation = query
        .set_operation()
        .expect("UNION ALL is represented as a set operation");
    assert_eq!(
        operation.operator(),
        sql_semantic_protocol::SetOperator::Union
    );
    assert_eq!(
        operation.quantifier(),
        sql_semantic_protocol::SetQuantifier::All
    );
}

#[test]
fn task_204_freeze_preserves_scope_identity_and_unique_cells() {
    let freeze = json(FREEZE);
    let split = json(SCOPE_SPLIT);
    let task_194 = json(TASK_194_FREEZE);
    assert_eq!(freeze["schema_version"], 1);
    assert_eq!(freeze["task_id"], "TASK-204");
    assert_eq!(freeze["version"], "task-204-acceptance-freeze-v1");
    let scope_batch = split["batches"]
        .as_array()
        .expect("scope batches are an array")
        .iter()
        .find(|batch| batch["task"] == "TASK-204")
        .expect("TASK-204 scope batch exists");

    let expected_ids = scope_batch["case_ids"]
        .as_array()
        .expect("scope case ids are an array");
    let actual_ids = freeze["scope"]["case_ids"]
        .as_array()
        .expect("frozen case ids are an array");
    assert_eq!(actual_ids, expected_ids);
    assert_eq!(freeze["scope"]["case_count"], 11);
    assert_eq!(freeze["scope"]["dialect_count"], 13);
    assert_eq!(freeze["scope"]["cell_count"], 143);
    assert_eq!(freeze["cases"].as_array().unwrap().len(), 11);
    assert_eq!(freeze["scope"]["dialects"], task_194["dialects"]);
    assert_eq!(freeze["fixture_ids"]["positive"], "88-C204-P");
    assert_eq!(freeze["fixture_ids"]["negative"], "88-C204-N");

    let cases = freeze["cases"]
        .as_array()
        .expect("frozen cases are an array");
    let actual_case_ids: Vec<&str> = cases
        .iter()
        .map(|case| case["id"].as_str().expect("case id is a string"))
        .collect();
    let actual_case_id_set: BTreeSet<&str> = actual_case_ids.iter().copied().collect();
    let expected_case_id_set: BTreeSet<&str> = expected_ids
        .iter()
        .map(|id| id.as_str().expect("scope case id is a string"))
        .collect();
    assert_eq!(actual_case_ids.len(), 11);
    assert_eq!(actual_case_id_set.len(), actual_case_ids.len());
    assert_eq!(actual_case_id_set, expected_case_id_set);

    let expected_dialects: BTreeSet<&str> = freeze["scope"]["dialects"]
        .as_array()
        .expect("dialects are an array")
        .iter()
        .map(|dialect| dialect.as_str().expect("dialect is a string"))
        .collect();
    assert_eq!(expected_dialects.len(), 13);
    let mut seen_cells = BTreeSet::new();
    for case in cases {
        let id = case["id"].as_str().expect("case id is a string");
        let original = case_by_id(&task_194["cases"], id, "id");
        assert_eq!(case["sql"], original["sql"]);
        assert_eq!(case["feature_id"], original["feature_id"]);
        assert_eq!(case["variant"], original["variant"]);
        let cells = case["dialect_cells"]
            .as_array()
            .expect("TASK-204 dialect cells are an array");
        assert_eq!(cells.len(), 13);
        let actual_dialects: Vec<&str> = cells
            .iter()
            .map(|cell| cell["dialect"].as_str().expect("cell dialect is a string"))
            .collect();
        let actual_dialect_set: BTreeSet<&str> = actual_dialects.iter().copied().collect();
        assert_eq!(actual_dialect_set.len(), actual_dialects.len());
        assert_eq!(actual_dialect_set, expected_dialects);
        for cell in cells {
            let cell_id = cell["id"].as_str().expect("cell id is a string");
            let dialect = cell["dialect"].as_str().expect("cell dialect is a string");
            assert_eq!(cell_id, format!("{id}/{dialect}").as_str());
            assert!(seen_cells.insert(cell_id.to_owned()));
            assert_eq!(cell["expected_semantic_class"], "Exact");
            assert_eq!(cell["native_vendor_execution"], "unattested");
            assert_eq!(cell["implementation_signoff_required"], true);
            assert_eq!(
                cell["expected_typed_domain"],
                case["expected_output_columns"]
            );
        }
    }
    assert_eq!(seen_cells.len(), 143);
}

#[test]
fn task_204_freeze_enforces_adapter_default_deny_policy() {
    let freeze = json(FREEZE);
    assert!(freeze["adapter_default_deny_policy"]["rule"]
        .as_str()
        .unwrap()
        .contains("block cell promotion"));
    assert_eq!(
        freeze["adapter_default_deny_policy"]["missing_source_evidence_disposition"],
        "unknown_or_unsupported"
    );
    assert_eq!(
        freeze["adapter_default_deny_policy"]["unequal_source_evidence_disposition"],
        "unknown_or_unsupported"
    );
    assert_eq!(
        freeze["adapter_default_deny_policy"]
            ["promotion_allowed_without_all_applicable_source_evidence"],
        false
    );
    assert_eq!(
        freeze["adapter_default_deny_policy"]["cross_adapter_inference_allowed"],
        false
    );
    assert_eq!(
        freeze["adapter_default_deny_policy"]
            ["prior_review_status_sufficient_for_TASK_204_promotion"],
        false
    );
    assert_eq!(
        freeze["adapter_default_deny_policy"]["task_204_status"],
        "all adapter evidence must be independently reconciled by the owning TASK-204 certification child before promotion"
    );
}

#[test]
fn task_204_freeze_preserves_source_bags_and_typed_outcomes() {
    let freeze = json(FREEZE);
    let task_194 = json(TASK_194_FREEZE);
    let task_194_bags = json(TASK_194_BAGS);
    assert_eq!(freeze["source_setup"], task_194["source_setup"]);
    assert_eq!(
        freeze["complete_source_bags"],
        task_194["complete_source_bags"]
    );
    for case in freeze["cases"]
        .as_array()
        .expect("frozen cases are an array")
    {
        let id = case["id"].as_str().expect("case id is a string");
        let original = case_by_id(&task_194["cases"], id, "id");
        let native = case_by_id(&task_194_bags["cases"], id, "case_id");
        assert_eq!(
            multiset(&case["expected_terminal_bag"]),
            multiset(&native["independent_terminal_bag"])
        );
        assert_eq!(
            multiset(&case["expected_terminal_bag"]),
            multiset(&original["expected_terminal_bag"])
        );
        assert_eq!(
            case["expected_non_emitted_candidate_bag"],
            native["independent_non_emitted_candidate_bag"]
        );
        assert_eq!(
            case["expected_source_candidate_bag"],
            native["independent_source_candidate_bag"]
        );
        assert_eq!(
            case["impossible_count_control"],
            native["impossible_count_goal"]
        );
        assert_eq!(case["source_arm_instances"], native["source_arms"]);
        assert_eq!(
            case["oracle_status"],
            "frozen_expected_outcomes_not_TASK_204_certification"
        );
        assert_eq!(case["external_vendor_native_execution_attested"], false);
        for column in case["expected_output_columns"]
            .as_array()
            .expect("output columns are an array")
        {
            assert_eq!(column["sql_type"], "INTEGER");
            assert_eq!(column["nullable"], true);
            assert_eq!(column["domain_kind"], "unbounded_typed_domain");
            assert!(column["interval"]["lower"].is_null());
            assert!(column["interval"]["upper"].is_null());
        }
    }
}

#[test]
fn task_204_freeze_matches_dialect_classifications() {
    let freeze = json(FREEZE);
    let task_180 = json(TASK_180_FREEZE);
    let task_194 = json(TASK_194_FREEZE);
    for case in freeze["cases"]
        .as_array()
        .expect("frozen cases are an array")
    {
        let id = case["id"].as_str().expect("case id is a string");
        let original = case_by_id(&task_194["cases"], id, "id");
        let frozen_180 = case_by_id(&task_180["cases"], id, "id");
        for cell in case["dialect_cells"]
            .as_array()
            .expect("dialect cells are an array")
        {
            let cell_id = cell["id"].as_str().expect("cell id is a string");
            let source_cell = original["cells"]
                .as_array()
                .expect("original dialect cells are an array")
                .iter()
                .find(|source| source["id"] == cell_id)
                .expect("dialect cell exists in TASK-194 freeze");
            let frozen_cell = frozen_180["cells"]
                .as_array()
                .expect("TASK-180 dialect cells are an array")
                .iter()
                .find(|source| source["id"] == cell_id)
                .expect("dialect cell exists in TASK-180 freeze");
            assert_eq!(
                cell["original_parser_class"],
                source_cell["original_observed_status"]
            );
            assert_eq!(
                cell["original_parser_class"],
                frozen_cell["original_canonical_class"]
            );
        }
    }
}

#[test]
fn task_204_freeze_partitions_all_cases_into_child_freezes() {
    let freeze = json(FREEZE);
    let split = json(SCOPE_SPLIT);
    let scope_batch = split["batches"]
        .as_array()
        .expect("scope batches are an array")
        .iter()
        .find(|batch| batch["task"] == "TASK-204")
        .expect("TASK-204 scope batch exists");
    let expected_ids = scope_batch["case_ids"]
        .as_array()
        .expect("scope case ids are an array");
    let cases = freeze["cases"]
        .as_array()
        .expect("frozen cases are an array");
    let expected_case_id_set: BTreeSet<&str> = expected_ids
        .iter()
        .map(|id| id.as_str().expect("scope case id is a string"))
        .collect();
    let partitioned_ids: Vec<Value> = freeze["split_partition"]
        .as_array()
        .expect("split partition is an array")
        .iter()
        .flat_map(|batch| {
            assert_eq!(
                batch["cell_count"].as_u64().unwrap(),
                batch["case_ids"].as_array().unwrap().len() as u64 * 13
            );
            batch["case_ids"].as_array().unwrap().clone()
        })
        .collect();
    let partitioned_id_set: BTreeSet<&str> = partitioned_ids
        .iter()
        .map(|id| id.as_str().expect("partition case id is a string"))
        .collect();
    assert_eq!(partitioned_id_set.len(), partitioned_ids.len());
    assert_eq!(partitioned_id_set, expected_case_id_set);
    assert_eq!(partitioned_ids, expected_ids.to_vec());

    for (task_id, freeze_source) in [
        ("TASK-204.2", UNION_ALL_FREEZE),
        ("TASK-204.3", UNION_DISTINCT_FREEZE),
        ("TASK-204.4", INTERSECT_FREEZE),
    ] {
        let child_freeze = json(freeze_source);
        let partition = freeze["split_partition"]
            .as_array()
            .unwrap()
            .iter()
            .find(|batch| batch["task_id"] == task_id)
            .expect("certification task has a bounded partition");
        let child_case_ids = partition["case_ids"]
            .as_array()
            .expect("child case ids are an array");
        let child_case_id_set: BTreeSet<&str> = child_case_ids
            .iter()
            .map(|id| id.as_str().expect("child case id is a string"))
            .collect();
        assert_eq!(child_case_id_set.len(), child_case_ids.len());
        assert_eq!(child_freeze["task_id"], task_id);
        assert_eq!(
            child_freeze["scope"]["dialects"],
            freeze["scope"]["dialects"]
        );
        assert_eq!(child_freeze["scope"]["case_ids"], partition["case_ids"]);
        assert_eq!(child_freeze["scope"]["dialect_count"], 13);
        assert_eq!(child_freeze["scope"]["cell_count"], partition["cell_count"]);
        assert_eq!(child_freeze["source_setup"], freeze["source_setup"]);
        assert_eq!(
            child_freeze["complete_source_bags"],
            freeze["complete_source_bags"]
        );
        assert_eq!(child_freeze["fixture_ids"], freeze["fixture_ids"]);
        assert_eq!(
            child_freeze["adapter_default_deny_policy"],
            freeze["adapter_default_deny_policy"]
        );
        let expected_cases: Vec<Value> = cases
            .iter()
            .filter(|case| {
                partition["case_ids"]
                    .as_array()
                    .unwrap()
                    .contains(&case["id"])
            })
            .cloned()
            .collect();
        assert_eq!(child_freeze["cases"].as_array().unwrap(), &expected_cases);
    }
}

#[test]
fn task_204_freeze_assigns_acceptance_criteria_and_dependencies() {
    let freeze = json(FREEZE);
    assert_eq!(
        freeze["acceptance_mapping"]
            .as_object()
            .expect("acceptance mapping is an object")
            .len(),
        5
    );
    for criterion in ["1", "2", "3", "4", "5"] {
        assert!(freeze["acceptance_mapping"][criterion]["owner"]
            .as_str()
            .unwrap()
            .contains("TASK-204"));
        assert!(!freeze["acceptance_mapping"][criterion]["required"]
            .as_str()
            .unwrap()
            .is_empty());
    }
    assert!(freeze["acceptance_mapping"]["4"]["required"]
        .as_str()
        .unwrap()
        .contains("unknown/unsupported and blocks promotion"));
    assert_eq!(
        freeze["child_acceptance_criteria"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    for (index, criterion) in freeze["child_acceptance_criteria"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        assert_eq!(criterion["parent_criterion"], index + 1);
        assert!(!criterion["owner_task_ids"].as_array().unwrap().is_empty());
        assert!(!criterion["requirement"].as_str().unwrap().is_empty());
        let expected_owners = match index {
            0 => serde_json::json!(["TASK-204.1"]),
            1..=3 => serde_json::json!(["TASK-204.2", "TASK-204.3", "TASK-204.4"]),
            4 => serde_json::json!(["TASK-204.2", "TASK-204.3", "TASK-204.4", "TASK-204.5"]),
            _ => unreachable!("only five parent acceptance criteria are frozen"),
        };
        assert_eq!(criterion["owner_task_ids"], expected_owners);
    }
    let expected_requirements = serde_json::json!([
        "For this child’s exact case IDs, freeze every owned case across all 13 named dialects; verify the child slice against this TASK-204 freeze and the TASK-180 scope registry with no additions or omissions.",
        "Each named operator-family child owns its exact frozen case/dialect slice under its task-specific acceptance freeze; independently inspect implementation and typed outcomes for every owned cell.",
        "Each named operator-family child asserts public API outcome domains and executes its independent DuckDB source/terminal and Impossible oracles for the exact cases it owns.",
        "Each named operator-family child reconciles all 13 dialects and representable source adapters for its exact case slice, and promotes only individually verified owned cell IDs.",
        "Each certification child records independent review and exact-head CI for its slice; TASK-204.5 verifies the three children cover all 143 cells exactly once and that all reviews and CI passed before aggregate closure. TASK-204.5 does not replace child obligations or TASK-199."
    ]);
    for (index, criterion) in freeze["child_acceptance_criteria"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        assert_eq!(criterion["requirement"], expected_requirements[index]);
    }
    let expected_parent_owners = serde_json::json!({
        "1": "TASK-204.1",
        "2": "TASK-204.2 (S066-S069); TASK-204.3 (S070-S073); TASK-204.4 (S074-S076)",
        "3": "TASK-204.2 (S066-S069); TASK-204.3 (S070-S073); TASK-204.4 (S074-S076)",
        "4": "TASK-204.2 (S066-S069); TASK-204.3 (S070-S073); TASK-204.4 (S074-S076)",
        "5": "TASK-204.2, TASK-204.3, TASK-204.4 (independent review and exact-head CI per child); TASK-204.5 (aggregate closure)"
    });
    for (criterion, owners) in expected_parent_owners.as_object().unwrap() {
        assert_eq!(
            freeze["acceptance_mapping"][criterion]["owner"],
            owners.as_str().unwrap()
        );
    }
    let expected_child_cases = serde_json::json!({
        "TASK-204.1": [],
        "TASK-204.2": ["88-C177-S066", "88-C177-S067", "88-C177-S068", "88-C177-S069"],
        "TASK-204.3": ["88-C177-S070", "88-C177-S071", "88-C177-S072", "88-C177-S073"],
        "TASK-204.4": ["88-C177-S074", "88-C177-S075", "88-C177-S076"],
        "TASK-204.5": []
    });
    for child in freeze["child_dependency_graph"].as_array().unwrap() {
        let task_id = child["task_id"].as_str().unwrap();
        let assigned = expected_child_cases[task_id].as_array().unwrap();
        if !assigned.is_empty() {
            let partition = freeze["split_partition"]
                .as_array()
                .unwrap()
                .iter()
                .find(|batch| batch["task_id"] == task_id)
                .expect("case-owning child has an exact partition");
            let actual: Vec<Value> = partition["case_ids"].as_array().unwrap().clone();
            let expected: Vec<Value> = assigned.to_vec();
            assert_eq!(actual, expected);
            assert_eq!(partition["cell_count"], (expected.len() * 13) as u64);
        }
    }
    assert_eq!(
        freeze["child_dependency_graph"],
        serde_json::json!([
            {"task_id": "TASK-204.1", "dependencies": []},
            {"task_id": "TASK-204.2", "dependencies": ["TASK-204.1"]},
            {"task_id": "TASK-204.3", "dependencies": ["TASK-204.2"]},
            {"task_id": "TASK-204.4", "dependencies": ["TASK-204.3"]},
            {"task_id": "TASK-204.5", "dependencies": ["TASK-204.4"]}
        ])
    );
}

#[test]
fn task_204_freeze_preserves_adapter_evidence_and_boundaries() {
    let freeze = json(FREEZE);
    let adapters = json(TASK_197_ADAPTERS);
    let cases = freeze["cases"]
        .as_array()
        .expect("frozen cases are an array");
    for case in cases {
        let adapter_case = case_by_id(&adapters["cases"], case["id"].as_str().unwrap(), "id");
        assert_eq!(
            case["adapter_evidence_scope"]["fact_scope"],
            adapter_case["adapter_fact_scope"]
        );
        assert_eq!(
            case["adapter_evidence_scope"]["boundary"],
            adapter_case["adapter_source_fact_boundary"]
        );
        assert_eq!(
            case["adapter_evidence_scope"]["evidence"],
            adapter_case["evidence"]
        );
        assert_eq!(
            case["adapter_evidence_scope"]["task_204_reconciliation"],
            "required_before_cell_promotion"
        );
        assert_eq!(
            case["source_fact_adapters"]["direct_sql"]["evidence_paths"],
            adapter_case["evidence"]["direct_sql"]
        );
        assert_eq!(
            case["source_fact_adapters"]["dbt"]["manifest_evidence_paths"],
            adapter_case["evidence"]["compiled_dbt_manifest_catalog"]
        );
        assert_eq!(
            case["source_fact_adapters"]["dbt"]["manifest_authority"],
            "model SQL, identity, dependencies, declared constraints, and data tests"
        );
        assert_eq!(
            case["source_fact_adapters"]["dbt"]["catalog_authority"],
            "warehouse-introspected source columns and datatypes"
        );
        assert!(
            case["source_fact_adapters"]["dbt"]["catalog_evidence_status"]
                .as_str()
                .unwrap()
                .contains("does not provide catalog.json")
        );
        assert_eq!(
            case["source_fact_adapters"]["dbt"]["certification_disposition"],
            "unknown_or_unsupported_until_authoritative_catalog_evidence_is_tested"
        );
        assert_eq!(
            case["source_fact_adapters"]["odcs"]["evidence_paths"],
            adapter_case["evidence"]["odcs_source_metadata"]
        );
        for cell in case["dialect_cells"].as_array().unwrap() {
            let adapter_cell = adapter_case["cells"]
                .as_array()
                .unwrap()
                .iter()
                .find(|adapter| adapter["dialect"] == cell["dialect"])
                .expect("adapter cell exists");
            assert_eq!(
                cell["prior_adapter_evidence"]["reviewed_status"],
                adapter_cell["status"]
            );
            assert_eq!(
                cell["prior_adapter_evidence"]["certification_scope"],
                adapter_cell["certification_scope"]
            );
            assert_eq!(
                cell["prior_adapter_evidence"]["owner"],
                adapter_cell["owner"]
            );
            assert_eq!(
                cell["prior_adapter_evidence"]["task_204_reconciliation"],
                "required_not_yet_done"
            );
        }
    }
}
