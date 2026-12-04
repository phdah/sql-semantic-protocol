//! TASK-87 parent acceptance registry: reconcile the frozen parent inventory,
//! the mutable coverage manifest and the four authoritative child inventories
//! without reclassifying any child case or cell. Semantic oracles live in the
//! sibling parent fact and materialization targets.

mod common;

#[path = "common/dialects.rs"]
mod dialects;

#[path = "common/hash.rs"]
mod hash;

#[path = "common/task_87_freeze.rs"]
mod task_87_freeze;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use sql_semantic_protocol::PROTOCOL_VERSION;
use task_87_freeze::freeze as parent_freeze;

const CHILD_TASKS: [&str; 4] = ["TASK-173", "TASK-174", "TASK-175", "TASK-176"];

fn parse(path: &str, text: &str) -> Value {
    serde_json::from_str(text)
        .unwrap_or_else(|error| panic!("{path}: invalid JSON fixture: {error}"))
}

fn coverage_manifest() -> Value {
    parse(
        "docs/coverage-manifest.json",
        include_str!("../docs/coverage-manifest.json"),
    )
}

fn ticket() -> &'static str {
    include_str!("../.backlog/tasks/task-87 - enforce-legacy-adapter-and-metadata-parity.md")
}

fn child_freeze(task: &str) -> Value {
    match task {
        "TASK-173" => parse(
            "docs/task-173-acceptance-freeze.json",
            include_str!("../docs/task-173-acceptance-freeze.json"),
        ),
        "TASK-174" => parse(
            "docs/task-174-acceptance-freeze.json",
            include_str!("../docs/task-174-acceptance-freeze.json"),
        ),
        "TASK-175" => parse(
            "docs/task-175-acceptance-freeze.json",
            include_str!("../docs/task-175-acceptance-freeze.json"),
        ),
        "TASK-176" => parse(
            "docs/task-176-acceptance-freeze.json",
            include_str!("../docs/task-176-acceptance-freeze.json"),
        ),
        other => panic!("unknown child task {other}"),
    }
}

fn child_freeze_path(task: &str) -> String {
    format!("docs/task-{}-acceptance-freeze.json", &task[5..])
}

/// Each child owns its own immutable case field name.
fn child_case_field(task: &str) -> &'static str {
    match task {
        "TASK-173" | "TASK-175" | "TASK-176" => "cases",
        "TASK-174" => "variants",
        other => panic!("unknown child task {other}"),
    }
}

/// Each child owns its own pinned parser-cell field name.
fn child_parser_field(task: &str) -> &'static str {
    match task {
        "TASK-173" | "TASK-175" => "dialect_cells",
        "TASK-174" => "parser_equivalence_cells",
        "TASK-176" => "parser_cells",
        other => panic!("unknown child task {other}"),
    }
}

fn declared_case_ids(task: &str, child: &Value) -> BTreeSet<String> {
    child[child_case_field(task)]
        .as_array()
        .expect("child case array")
        .iter()
        .map(|case| case["id"].as_str().expect("case id").to_string())
        .collect()
}

fn declared_parser_cell_ids(task: &str, child: &Value) -> BTreeSet<String> {
    child[child_parser_field(task)]
        .as_array()
        .expect("child parser cell array")
        .iter()
        .map(|cell| cell["id"].as_str().expect("parser cell id").to_string())
        .collect()
}

fn declared_adapter_cell_ids(child: &Value) -> BTreeSet<String> {
    child["adapter_cells"]
        .as_array()
        .expect("child adapter cell array")
        .iter()
        .map(|cell| cell["id"].as_str().expect("adapter cell id").to_string())
        .collect()
}

fn child_manifest_entry<'a>(manifest: &'a Value, task: &str) -> &'a Value {
    let key = match task {
        "TASK-173" => "task_173_metadata_authority_acceptance",
        "TASK-174" => "task_174_dbt_materialization_acceptance",
        "TASK-175" => "task_175_schema_fk_acceptance",
        "TASK-176" => "task_176_paired_adapter_write_acceptance",
        other => panic!("unknown child task {other}"),
    };
    &manifest[key]
}

/// Each child records its supported parent acceptance criteria under its own
/// immutable field name. TASK-176 records them only in the coverage manifest.
fn child_parent_ac(task: &str, child: &Value, manifest: &Value) -> Vec<u64> {
    let field = match task {
        "TASK-173" => &child["original_parent_ac"],
        "TASK-174" => &child["parent_ac_mapping"],
        "TASK-175" => &child["parent_ac"],
        "TASK-176" => &child_manifest_entry(manifest, task)["original_parent_ac"],
        other => panic!("unknown child task {other}"),
    };
    field
        .as_array()
        .unwrap_or_else(|| panic!("{task}: missing parent acceptance mapping"))
        .iter()
        .map(|ac| ac.as_u64().expect("parent acceptance number"))
        .collect()
}

fn string_set(value: &Value, field: &str) -> BTreeSet<String> {
    value[field]
        .as_array()
        .unwrap_or_else(|| panic!("missing array field {field}"))
        .iter()
        .map(|item| item.as_str().expect("string member").to_string())
        .collect()
}

#[test]
fn parent_freeze_reconciles_every_child_case_and_parser_cell_without_reclassification() {
    let freeze = parent_freeze();
    assert_eq!(freeze["version"], 1);
    assert_eq!(freeze["owner"], "TASK-87");
    assert_eq!(freeze["kind"], "parent-independent-closure-verification");
    assert_eq!(freeze["parent_case_count"], 10);
    assert_eq!(freeze["parent_parser_cells"], 130);
    let declared_adapter_cells = freeze["parent_adapter_cells"]
        .as_u64()
        .expect("declared parent adapter cell count");
    assert_eq!(declared_adapter_cells, 31);

    let cases = freeze["cases"].as_array().expect("parent cases");
    assert_eq!(cases.len(), 10);
    let fixture_ids = string_set(&freeze, "fixture_ids");
    assert_eq!(fixture_ids.len(), 10);
    assert_eq!(
        cases
            .iter()
            .map(|case| case["id"].as_str().expect("fixture id"))
            .collect::<BTreeSet<_>>(),
        fixture_ids.iter().map(String::as_str).collect()
    );

    let mut strengths = BTreeMap::new();
    for case in cases {
        let id = case["id"].as_str().expect("fixture id");
        assert_eq!(
            task_87_freeze::case(id),
            *case,
            "{id}: shared freeze reader must return the frozen case"
        );
        assert_eq!(case["requirement"], "mandatory");
        assert!(case["expected"].as_str().is_some());
        assert!(!case["parent_ac"]
            .as_array()
            .expect("parent AC map")
            .is_empty());
        assert!(!case["adapters"].as_array().expect("adapters").is_empty());
        *strengths
            .entry(
                case["classification"]
                    .as_str()
                    .expect("classification")
                    .to_string(),
            )
            .or_insert(0usize) += 1;
    }
    assert_eq!(
        strengths,
        BTreeMap::from([
            ("Exact".to_string(), 7),
            ("Residual".to_string(), 2),
            ("Diagnostic".to_string(), 1),
        ])
    );

    let inventory = freeze["child_inventory"]
        .as_object()
        .expect("child inventory");
    assert_eq!(inventory.len(), 4);
    let mut child_cases = 0usize;
    let mut child_parser_cells = 0usize;
    let mut child_adapter_cells = 0usize;
    for task in CHILD_TASKS {
        let child = child_freeze(task);
        let entry = &inventory[task];
        assert_eq!(child["owner"], task);
        assert_eq!(child["parent"], "TASK-87");
        assert_eq!(entry["freeze"], child_freeze_path(task));
        assert_eq!(entry["version"], child["version"]);
        assert_eq!(entry["fixture_ids"], child["fixture_ids"]);
        assert_eq!(entry["dialects"], child["dialects"]);
        assert_eq!(entry["dialects"].as_array().unwrap().len(), 13);
        assert_eq!(entry["case_field"], child_case_field(task));
        assert_eq!(entry["parser_cell_field"], child_parser_field(task));
        assert_eq!(entry["adapter_cell_field"], "adapter_cells");

        let cases = child[child_case_field(task)]
            .as_array()
            .expect("child cases");
        let parser_cells = child[child_parser_field(task)]
            .as_array()
            .expect("child parser cells");
        let adapter_cells = child["adapter_cells"]
            .as_array()
            .expect("child adapter cells");
        assert_eq!(entry["case_count"], cases.len());
        assert_eq!(entry["parser_cell_count"], parser_cells.len());
        assert_eq!(entry["adapter_cell_count"], adapter_cells.len());
        assert_eq!(
            entry["case_ids"].as_array().unwrap().len(),
            cases.len(),
            "{task}: every child case stays inventoried"
        );

        let recorded_ids = entry["case_ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_str().expect("case id").to_string())
            .collect::<BTreeSet<_>>();
        assert_eq!(recorded_ids, declared_case_ids(task, &child), "{task}");
        assert_eq!(declared_case_ids(task, &child).len(), cases.len());
        assert_eq!(
            declared_parser_cell_ids(task, &child).len(),
            parser_cells.len(),
            "{task}: parser cell ids must be unique"
        );
        assert_eq!(
            declared_adapter_cell_ids(&child).len(),
            adapter_cells.len(),
            "{task}: adapter cell ids must be unique"
        );
        let prefix = format!("87-C{}-", &task[5..]);
        assert!(
            declared_case_ids(task, &child)
                .iter()
                .all(|id| id.starts_with(&prefix)),
            "{task}: child fixture prefix"
        );

        child_cases += cases.len();
        child_parser_cells += parser_cells.len();
        child_adapter_cells += adapter_cells.len();
    }
    assert_eq!(child_cases, 31);
    assert_eq!(child_parser_cells, 312);
    assert_eq!(child_adapter_cells, 78);

    let canonical = freeze["canonical_dialects"]
        .as_array()
        .expect("canonical dialects");
    assert_eq!(canonical.len(), 13);
    assert_eq!(
        canonical
            .iter()
            .map(|dialect| dialect.as_str().expect("dialect").to_string())
            .collect::<BTreeSet<_>>(),
        dialects::canonical_dialects()
            .map(str::to_string)
            .collect::<BTreeSet<_>>()
    );

    let parser_cells = freeze["parser_cells"]
        .as_array()
        .expect("parent parser cells");
    assert_eq!(parser_cells.len(), 130);
    let expected_parser_ids = fixture_ids
        .iter()
        .flat_map(|fixture| {
            canonical
                .iter()
                .map(move |dialect| format!("{fixture}::{}", dialect.as_str().unwrap()))
        })
        .collect::<BTreeSet<_>>();
    let observed_parser_ids = parser_cells
        .iter()
        .map(|cell| {
            cell["id"]
                .as_str()
                .expect("parent parser cell id")
                .to_string()
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(observed_parser_ids, expected_parser_ids);
    for cell in parser_cells {
        assert!(fixture_ids.contains(cell["fixture"].as_str().unwrap()));
        assert!(cell["expected"].as_str().is_some());
        match cell["catalog"].as_str().expect("catalog mode") {
            "typed_integer" => {
                assert_eq!(cell["expected_relation"], "raw.orders");
                assert_eq!(cell["expected_lower"]["value"], 1);
                assert_eq!(cell["expected_lower"]["inclusive"], true);
                assert!(cell["expected_upper"].is_null());
                assert_eq!(cell["expected_admits_null"], false);
            }
            "quoted_identity" => {
                assert_eq!(cell["expected_relation"], "\"Analytics\".\"Orders\"");
            }
            "untyped" => {
                assert_eq!(cell["expected_domain"], "ranges");
                assert_eq!(cell["expected_lower"]["value"], 1);
                assert_eq!(cell["expected_lower"]["inclusive"], true);
                assert!(cell["expected_upper"].is_null());
                assert_eq!(cell["expected_admits_null"], false);
                assert_eq!(
                    cell["expected_residual_reasons"]
                        .as_array()
                        .expect("residual reason list")
                        .len(),
                    0
                );
                assert_eq!(cell["expected_source_schemas"], 0);
                assert!(cell["expected_diagnostic"].is_null());
            }
            other => panic!("unknown parser cell catalog mode {other}"),
        }
    }

    let adapter_cells = freeze["adapter_cells"]
        .as_array()
        .expect("parent adapter cells");
    assert_eq!(
        adapter_cells.len() as u64,
        declared_adapter_cells,
        "parent_adapter_cells must match the enumerated adapter cells"
    );
    let mut adapter_ids = BTreeSet::new();
    let mut adapter_counts = BTreeMap::<String, usize>::new();
    for cell in adapter_cells {
        let id = cell["id"].as_str().expect("adapter cell id");
        assert!(
            adapter_ids.insert(id.to_string()),
            "duplicate adapter cell {id}"
        );
        let fixture = cell["fixture"].as_str().expect("adapter fixture");
        assert!(fixture_ids.contains(fixture));
        assert!(cell["adapter"].as_str().is_some());
        assert!(cell["expected_status"].as_str().is_some());
        assert!(cell["verification"].as_str().is_some());
        *adapter_counts.entry(fixture.to_string()).or_insert(0) += 1;
    }
    let recorded_counts = freeze["adapter_cell_counts"]
        .as_object()
        .expect("per-fixture adapter counts");
    assert_eq!(recorded_counts.len(), fixture_ids.len());
    for fixture in &fixture_ids {
        assert_eq!(
            adapter_counts.get(fixture).copied().unwrap_or(0),
            recorded_counts[fixture].as_u64().unwrap() as usize,
            "{fixture}: enumerated adapter cells"
        );
    }

    // The declared case adapter list is the inventory of that fixture's adapter
    // cells. Any extra or renamed adapter either way is drift and fails here
    // before it can become claimed evidence.
    let mut cell_adapters = BTreeMap::<String, BTreeSet<String>>::new();
    for cell in adapter_cells {
        let fixture = cell["fixture"].as_str().expect("adapter fixture");
        let adapter = cell["adapter"].as_str().expect("adapter name");
        assert!(
            cell_adapters
                .entry(fixture.to_string())
                .or_default()
                .insert(adapter.to_string()),
            "{fixture}: duplicate adapter cell adapter {adapter}"
        );
    }
    for case in cases {
        let fixture = case["id"].as_str().expect("fixture id");
        assert_eq!(
            case["adapters"]
                .as_array()
                .expect("adapters")
                .iter()
                .map(|adapter| adapter.as_str().expect("adapter name"))
                .collect::<BTreeSet<_>>()
                .len(),
            recorded_counts[fixture].as_u64().unwrap() as usize,
            "{fixture}: declared adapter list length"
        );
        assert_eq!(
            cell_adapters.get(fixture).cloned().unwrap_or_default(),
            string_set(case, "adapters"),
            "{fixture}: case adapters must match its adapter cells"
        );
    }

    let manifest = coverage_manifest();
    let mut derived_ac_to_child = BTreeMap::<String, BTreeSet<String>>::new();
    for task in CHILD_TASKS {
        for ac in child_parent_ac(task, &child_freeze(task), &manifest) {
            derived_ac_to_child
                .entry(ac.to_string())
                .or_default()
                .insert(task.to_string());
        }
    }
    let frozen_ac_to_child = freeze["ac_to_child"].as_object().expect("AC-to-child map");
    assert_eq!(frozen_ac_to_child.len(), 6);
    for number in 1..=6 {
        let key = number.to_string();
        let recorded = frozen_ac_to_child[&key]
            .as_array()
            .unwrap()
            .iter()
            .map(|task| task.as_str().unwrap().to_string())
            .collect::<BTreeSet<_>>();
        assert_eq!(
            recorded, derived_ac_to_child[&key],
            "AC #{number}: child attribution"
        );
        assert!(!recorded.is_empty());
    }

    let mut derived_ac_to_fixture = BTreeMap::<String, BTreeSet<String>>::new();
    for case in cases {
        for ac in case["parent_ac"].as_array().expect("fixture AC map") {
            derived_ac_to_fixture
                .entry(ac.as_u64().unwrap().to_string())
                .or_default()
                .insert(case["id"].as_str().unwrap().to_string());
        }
    }
    // Child-owned AC variants are named evidence, not parent classifications.
    // They participate in the AC map without changing the ten parent fixtures.
    let child_variants = freeze["child_owned_ac_variants"]
        .as_array()
        .expect("child-owned AC variants");
    assert_eq!(child_variants.len(), 1);
    for variant in child_variants {
        for ac in variant["parent_ac"].as_array().expect("variant AC map") {
            derived_ac_to_fixture
                .entry(ac.as_u64().unwrap().to_string())
                .or_default()
                .insert(variant["id"].as_str().unwrap().to_string());
        }
    }
    let frozen_ac_to_fixture = freeze["ac_to_fixture"]
        .as_object()
        .expect("AC-to-fixture map");
    assert_eq!(frozen_ac_to_fixture.len(), 6);
    for number in 1..=6 {
        let key = number.to_string();
        let recorded = frozen_ac_to_fixture[&key]
            .as_array()
            .unwrap()
            .iter()
            .map(|fixture| fixture.as_str().unwrap().to_string())
            .collect::<BTreeSet<_>>();
        assert_eq!(
            recorded, derived_ac_to_fixture[&key],
            "AC #{number}: fixture attribution"
        );
        assert!(!recorded.is_empty());
    }

    let variant = &child_variants[0];
    assert_eq!(variant["id"], "87-PARENT-IMPOSSIBLE-CHILD");
    assert_eq!(variant["classification"], "Impossible");
    assert_eq!(variant["requirement"], "mandatory");
    assert_eq!(variant["owner"], "TASK-176");
    assert_eq!(variant["parent_ac"], serde_json::json!([6]));
    assert_eq!(variant["parent_reowned"], false);
    assert_eq!(variant["source"], "tests/task_176_adapter_write_parity.rs");
    assert_eq!(
        variant["test"],
        "impossible_transition_and_unattested_session_law_remain_distinct"
    );
    assert_eq!(
        variant["proof_type"],
        "PhysicalTransactionScriptProof::Impossible"
    );
    assert_eq!(variant["dialect"], "duckdb");
    assert!(variant["statement"]
        .as_str()
        .expect("child-owned statement")
        .contains("Child-owned executable evidence"));
    let child_test = include_str!("task_176_adapter_write_parity.rs");
    assert!(
        child_test.contains(variant["test"].as_str().unwrap()),
        "the cited child test must exist"
    );
    assert!(
        child_test.contains(variant["proof_type"].as_str().unwrap()),
        "the cited child test must assert the registered Impossible proof"
    );

    let criteria = freeze["original_acceptance_criteria"]
        .as_array()
        .expect("six frozen acceptance criteria");
    assert_eq!(criteria.len(), 6);
    for (index, criterion) in criteria.iter().enumerate() {
        assert_eq!(criterion["number"].as_u64().unwrap(), index as u64 + 1);
        let text = format!(
            "#{} {}",
            criterion["number"].as_u64().unwrap(),
            criterion["text"].as_str().expect("criterion text")
        );
        assert!(ticket().contains(&text), "ticket no longer contains {text}");
    }
}

#[test]
fn parent_signoff_cannot_be_claimed_before_final_ci_and_release_approval() {
    let freeze = parent_freeze();
    assert_eq!(freeze["independent_parent_signoff"], false);
    assert_eq!(freeze["parent_signed_off"], false);
    assert_eq!(freeze["release_approved"], false);
    assert_eq!(freeze["release_gate"], "TASK-91");
    assert!(!freeze["remaining_gates"].as_array().unwrap().is_empty());
    assert_eq!(
        freeze["verification_state"],
        "pending_pr_head_ci_and_parent_review"
    );

    let manifest = coverage_manifest();
    let parent = &manifest["task_87_parent_metadata_parity_acceptance"];
    assert_eq!(parent["owner"], "TASK-87");
    assert_eq!(parent["parent_verification_complete"], true);
    assert_eq!(parent["parent_signed_off"], false);
    assert_eq!(parent["release_approved"], false);
    assert_eq!(parent["release_gate"], "TASK-91");
    assert!(!parent["remaining_gates"].as_array().unwrap().is_empty());

    for task in CHILD_TASKS {
        let entry = child_manifest_entry(&manifest, task);
        assert_eq!(
            entry["parent_closed"], false,
            "{task}: a parent closure is not a child closure"
        );
        assert_eq!(
            entry["release_approved"], false,
            "{task}: a parent closure is not a release approval"
        );
    }
}

#[test]
fn active_protocol_schema_matches_recorded_golden_digest() {
    let freeze = parent_freeze();
    let golden = &freeze["protocol_schema_golden"];
    assert_eq!(golden["path"], "schema/protocol.schema.json");
    assert_eq!(
        golden["fnv1a64"].as_str().unwrap(),
        format!(
            "{:016x}",
            hash::fnv1a64(include_bytes!("../schema/protocol.schema.json"))
        ),
        "the active schema digest must match the frozen golden"
    );
    assert_eq!(golden["protocol_version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(golden["protocol_version"], PROTOCOL_VERSION);
    assert_eq!(freeze["emitted_protocol_shape_unchanged"], true);
}

#[test]
fn coverage_manifest_records_parent_verification_without_claiming_signoff() {
    let freeze = parent_freeze();
    let manifest = coverage_manifest();
    let parent = &manifest["task_87_parent_metadata_parity_acceptance"];
    assert_eq!(parent["freeze"], "docs/task-87-acceptance-freeze.json");
    assert_eq!(parent["freeze_version"], freeze["version"]);
    assert_eq!(parent["fixture_ids"], freeze["fixture_ids"]);
    assert_eq!(parent["parent_ac"], serde_json::json!([1, 2, 3, 4, 5, 6]));
    assert_eq!(
        parent["children"],
        serde_json::json!(["TASK-173", "TASK-174", "TASK-175", "TASK-176"])
    );
    assert_eq!(parent["children_done_and_merged"], true);
    assert_eq!(parent["child_cases_preserved"], 31);
    assert_eq!(parent["parser_cells_preserved"], 312);
    assert_eq!(parent["adapter_cells_preserved"], 78);
    assert_eq!(parent["canonical_dialects"], 13);
    assert_eq!(parent["parent_case_count"], 10);
    assert_eq!(parent["parent_parser_cells"], 130);
    assert_eq!(parent["parent_adapter_cells"], 31);
    assert_eq!(
        parent["parent_facts_oracle"],
        "tests/task_87_parent_facts.rs"
    );
    assert_eq!(
        parent["parent_materializations_oracle"],
        "tests/task_87_parent_materializations.rs"
    );
    assert_eq!(
        parent["parent_inventory_oracle"],
        "tests/task_87_parent_acceptance.rs"
    );
    assert_eq!(
        parent["acceptance_audit"],
        "docs/task-87-acceptance-audit.md"
    );
    assert_eq!(parent["child_matrix_reconciliation_verified"], true);
    assert_eq!(parent["child_adapter_dialect_oracles_verified"], true);
    assert_eq!(parent["native_duckdb_verified"], true);
    assert_eq!(parent["conditional_boundaries_accepted"], true);
    assert_eq!(parent["implementation_and_protocol_shape_unchanged"], true);
}
