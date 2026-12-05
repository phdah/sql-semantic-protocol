//! TASK-86 parent acceptance registry: reconcile the frozen parent inventory,
//! the mutable coverage manifest and the four authoritative child inventories
//! without reclassifying any child case or cell. Semantic oracles live in the
//! sibling parent vector and composition targets.

mod common;

#[path = "common/dialects.rs"]
mod dialects;

#[path = "common/hash.rs"]
mod hash;

#[path = "common/task_86_freeze.rs"]
mod task_86_freeze;

#[path = "common/typed_analysis.rs"]
mod typed_analysis;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde_json::Value;
use sql_semantic_protocol::{to_bundle_json, PROTOCOL_VERSION};
use task_86_freeze::{case as parent_case, child_case, child_freeze, freeze as parent_freeze};

const CHILD_TASKS: [&str; 4] = ["TASK-169", "TASK-170", "TASK-171", "TASK-172"];

fn repo_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn parse(path: &str, text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|error| panic!("{path}: invalid JSON: {error}"))
}

fn coverage_manifest() -> Value {
    parse(
        "docs/coverage-manifest.json",
        include_str!("../docs/coverage-manifest.json"),
    )
}

fn ticket() -> &'static str {
    include_str!(
        "../.backlog/tasks/task-86 - prove-multioutcome-positive-and-negative-classification.md"
    )
}

fn string_set(value: &Value, field: &str) -> BTreeSet<String> {
    value[field]
        .as_array()
        .unwrap_or_else(|| panic!("missing array field {field}"))
        .iter()
        .map(|item| item.as_str().expect("string member").to_string())
        .collect()
}

/// The bare test function name from a `path::test` evidence string.
fn test_name(evidence: &str) -> &str {
    evidence
        .rsplit("::")
        .next()
        .unwrap_or_else(|| panic!("invalid test evidence {evidence}"))
}

/// The acceptance section of a Backlog.md task file.
fn acceptance_section(document: &str) -> &str {
    document
        .split("<!-- AC:BEGIN -->")
        .nth(1)
        .expect("acceptance begin")
        .split("<!-- AC:END -->")
        .next()
        .expect("acceptance end")
}

/// The numbered criteria in an acceptance section as `(number, text)` pairs.
///
/// Both the checked and unchecked Backlog.md checkbox forms are accepted so the
/// guard tracks the immutable acceptance contract rather than the current,
/// mutable completion status.
fn criterion_entries(section: &str) -> Vec<(u32, &str)> {
    section
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("- [")?;
            let (_, rest) = rest.split_once("] ")?;
            let rest = rest.strip_prefix('#')?;
            let (number, text) = rest.split_once(' ')?;
            Some((number.parse().ok()?, text))
        })
        .collect()
}

fn child_case_ids(child: &Value) -> BTreeSet<String> {
    child["matrix"]
        .as_array()
        .expect("child matrix")
        .iter()
        .map(|case| case["id"].as_str().expect("child case id").to_string())
        .collect()
}

fn child_parser_cell_ids(child: &Value) -> BTreeSet<String> {
    child["matrix"]
        .as_array()
        .expect("child matrix")
        .iter()
        .flat_map(|case| {
            case["dialect_cells"]
                .as_array()
                .expect("child dialect cells")
                .iter()
                .map(|cell| {
                    format!(
                        "{}::{}",
                        case["id"].as_str().expect("case id"),
                        cell["dialect"].as_str().expect("dialect")
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Count the adapter cells a child case records as executed.
///
/// A `verified_*` adapter status is a cell with evidence; the remaining
/// `not_*` statuses are explicit unclaimed boundaries, not cells. This keeps the
/// TASK-169 count derived from the frozen per-case policy instead of a fixed
/// three-adapter assumption.
fn verified_adapter_cells(case: &Value) -> usize {
    case["adapters"]
        .as_object()
        .unwrap_or_else(|| panic!("missing adapters for {}", case["id"]))
        .values()
        .filter(|status| {
            status
                .as_str()
                .expect("adapter status")
                .starts_with("verified_")
        })
        .count()
}

fn relation_columns(value: &Value) -> Vec<(String, Vec<(String, String)>)> {
    value
        .as_array()
        .expect("frozen source schema")
        .iter()
        .map(|relation| {
            (
                relation["relation"]
                    .as_str()
                    .expect("relation name")
                    .to_string(),
                relation["columns"]
                    .as_array()
                    .expect("relation columns")
                    .iter()
                    .map(|column| {
                        (
                            column[0].as_str().expect("column name").to_string(),
                            column[1].as_str().expect("column type").to_string(),
                        )
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect()
}

#[test]
fn parent_freeze_reconciles_nine_original_ac_and_all_child_cells_without_reclassification() {
    let freeze = parent_freeze();
    assert_eq!(freeze["version"], 1);
    assert_eq!(freeze["owner"], "TASK-86");
    assert_eq!(freeze["kind"], "parent-independent-closure-verification");
    assert_eq!(freeze["frozen_basis_commit"], "561fc5e");
    assert_eq!(freeze["parent_case_count"], 5);
    assert_eq!(freeze["parent_parser_cells"], 65);
    assert_eq!(freeze["parent_adapter_cells"], 0);
    assert_eq!(freeze["child_cases_preserved"], 19);
    assert_eq!(freeze["child_parser_cells_preserved"], 247);
    assert_eq!(freeze["child_adapter_cells_preserved"], 57);

    let cases = freeze["cases"].as_array().expect("parent cases");
    assert_eq!(cases.len(), 5);
    let fixture_ids = string_set(&freeze, "fixture_ids");
    assert_eq!(fixture_ids.len(), 5);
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
            parent_case(id),
            *case,
            "{id}: shared freeze reader must return the frozen case"
        );
        assert_eq!(case["requirement"], "mandatory");
        assert!(case["expected"].as_str().is_some());
        assert!(!case["parent_ac"].as_array().unwrap().is_empty());
        assert!(!case["child_sources"].as_array().unwrap().is_empty());
        assert!(!case["source_schema"].as_array().unwrap().is_empty());
        assert!(!case["parser_sql"].as_array().unwrap().is_empty());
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
        BTreeMap::from([("Exact".to_string(), 4), ("Mixed".to_string(), 1)])
    );
    let negative = parent_case("86-PARENT-NEGATIVE-N");
    assert_eq!(
        negative["classifications"],
        serde_json::json!(["Impossible", "Residual"])
    );

    let boundaries = freeze["conditional_boundaries"]
        .as_array()
        .expect("conditional boundaries");
    let dbt = boundaries
        .iter()
        .find(|boundary| boundary["reason"] == "dbt_e2e_executable_absent")
        .expect("dbt E2E conditional boundary");
    assert_eq!(dbt["classification"], "external executable absent");
    assert_eq!(dbt["owner"], "TASK-86");
    assert_eq!(dbt["release_gate"], "TASK-91");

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
        assert_eq!(child["parent"], "TASK-86");
        assert_eq!(child["version"], entry["version"]);
        assert_eq!(child["frozen_before_semantic_changes"], true);
        assert_eq!(
            entry["freeze"],
            format!("docs/task-{}-acceptance-freeze.json", &task[5..])
        );
        assert_eq!(entry["case_field"], "matrix");
        assert_eq!(entry["parser_cell_field"], "dialect_cells");
        assert_eq!(entry["fixture_ids"], child["fixture_ids"]);
        assert_eq!(entry["dialects"], child["dialects"]);
        assert_eq!(entry["dialects"].as_array().unwrap().len(), 13);

        let matrix = child["matrix"].as_array().expect("child matrix");
        assert_eq!(entry["case_count"], matrix.len());
        assert_eq!(entry["case_ids"].as_array().unwrap().len(), matrix.len());
        assert_eq!(
            entry["case_ids"]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| id.as_str().unwrap().to_string())
                .collect::<BTreeSet<_>>(),
            child_case_ids(&child),
            "{task}: child case identities"
        );
        let parser_cells = matrix
            .iter()
            .map(|case| {
                case["dialect_cells"]
                    .as_array()
                    .expect("dialect cells")
                    .len()
            })
            .sum::<usize>();
        assert_eq!(entry["parser_cell_count"], parser_cells);
        assert_eq!(
            child_parser_cell_ids(&child).len(),
            parser_cells,
            "{task}: unique parser cells"
        );
        for case in matrix {
            let dialects = case["dialect_cells"]
                .as_array()
                .unwrap()
                .iter()
                .map(|cell| cell["dialect"].as_str().unwrap())
                .collect::<BTreeSet<_>>();
            assert_eq!(dialects.len(), 13, "{task}: canonical dialect set");
        }
        let derived_adapters = match child.get("total_adapter_cells").and_then(Value::as_u64) {
            Some(declared) => declared as usize,
            None => {
                assert_eq!(task, "TASK-169", "only TASK-169 omits total_adapter_cells");
                matrix.iter().map(verified_adapter_cells).sum::<usize>()
            }
        };
        assert_eq!(entry["adapter_cell_count"], derived_adapters);
        let prefix = format!("86-C{}-", &task[5..]);
        assert!(
            child_case_ids(&child)
                .iter()
                .all(|id| id.starts_with(&prefix)),
            "{task}: child fixture prefix"
        );
        let digest = format!(
            "{:016x}",
            hash::fnv1a64(
                &std::fs::read(repo_path(entry["freeze"].as_str().unwrap()))
                    .unwrap_or_else(|error| panic!("{task}: freeze file: {error}"))
            )
        );
        assert_eq!(digest, entry["freeze_fnv1a64"], "{task}: freeze digest");

        child_cases += matrix.len();
        child_parser_cells += parser_cells;
        child_adapter_cells += derived_adapters;
    }
    assert_eq!(child_cases, 19);
    assert_eq!(child_parser_cells, 247);
    assert_eq!(child_adapter_cells, 57);

    let canonical = freeze["canonical_dialects"]
        .as_array()
        .expect("canonical dialects");
    assert_eq!(canonical.len(), 13);
    assert_eq!(
        canonical
            .iter()
            .map(|dialect| dialect.as_str().unwrap().to_string())
            .collect::<BTreeSet<_>>(),
        dialects::canonical_dialects()
            .map(str::to_string)
            .collect::<BTreeSet<_>>()
    );
    let parser_cells = freeze["parser_cells"]
        .as_array()
        .expect("parent parser cells");
    assert_eq!(parser_cells.len(), 65);
    let expected_parser_ids = fixture_ids
        .iter()
        .flat_map(|fixture| {
            canonical
                .iter()
                .map(move |dialect| format!("{fixture}::{}", dialect.as_str().unwrap()))
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(
        parser_cells
            .iter()
            .map(|cell| cell["id"].as_str().unwrap().to_string())
            .collect::<BTreeSet<_>>(),
        expected_parser_ids
    );
    for cell in parser_cells {
        assert!(fixture_ids.contains(cell["fixture"].as_str().unwrap()));
        assert_eq!(cell["expected"], "accepted_and_analyzed");
        assert!(dialects::canonical_dialects()
            .any(|dialect| { Some(dialect) == cell["dialect"].as_str() }));
    }

    let oracles = freeze["parent_oracles"].as_array().expect("parent oracles");
    assert_eq!(oracles.len(), 7);
    assert_eq!(
        oracles
            .iter()
            .map(|oracle| oracle["id"].as_str().unwrap())
            .collect::<BTreeSet<_>>()
            .len(),
        7
    );
    for oracle in oracles {
        assert!(fixture_ids.contains(oracle["fixture"].as_str().unwrap()));
        let verification = oracle["verification"]
            .as_str()
            .expect("oracle verification");
        assert!(
            verification.starts_with("tests/task_86_parent_"),
            "{verification}: parent oracle target"
        );
        let test = oracle["test"].as_str().expect("oracle test");
        assert!(!test.is_empty(), "{verification}: named oracle test");
        let source = std::fs::read_to_string(repo_path(verification))
            .unwrap_or_else(|error| panic!("{verification}: {error}"));
        assert!(
            source.contains(test_name(test)),
            "{verification} must define {}",
            test_name(test)
        );
    }

    let mut derived_ac_to_child = BTreeMap::<String, BTreeSet<String>>::new();
    for task in CHILD_TASKS {
        for ac in child_freeze(task)["original_parent_ac"]
            .as_array()
            .expect("child parent AC")
        {
            derived_ac_to_child
                .entry(ac.as_u64().unwrap().to_string())
                .or_default()
                .insert(task.to_string());
        }
    }
    let frozen_ac_to_child = freeze["ac_to_child"].as_object().expect("AC-to-child map");
    assert_eq!(frozen_ac_to_child.len(), 9);
    for number in 1..=9 {
        let key = number.to_string();
        let recorded = frozen_ac_to_child[&key]
            .as_array()
            .unwrap()
            .iter()
            .map(|task| task.as_str().unwrap().to_string())
            .collect::<BTreeSet<_>>();
        assert_eq!(
            recorded, derived_ac_to_child[&key],
            "AC #{number}: child owner"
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
    let variants = freeze["child_owned_ac_variants"]
        .as_array()
        .expect("child-owned AC variants");
    assert_eq!(variants.len(), 1);
    for variant in variants {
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
    assert_eq!(frozen_ac_to_fixture.len(), 9);
    for number in 1..=9 {
        let key = number.to_string();
        let recorded = frozen_ac_to_fixture[&key]
            .as_array()
            .unwrap()
            .iter()
            .map(|fixture| fixture.as_str().unwrap().to_string())
            .collect::<BTreeSet<_>>();
        assert_eq!(
            recorded, derived_ac_to_fixture[&key],
            "AC #{number}: fixture"
        );
        assert!(!recorded.is_empty());
    }

    let variant = &variants[0];
    assert_eq!(variant["id"], "86-C172-T35-DECISION");
    assert_eq!(variant["owner"], "TASK-172");
    assert_eq!(variant["parent_ac"], serde_json::json!([1]));
    assert_eq!(variant["parent_reowned"], false);
    assert_eq!(variant["source"], "docs/task-172-acceptance-freeze.json");
    assert!(include_str!("task_172_acceptance_inventory.rs")
        .contains(test_name(variant["test"].as_str().unwrap())));

    let criteria = freeze["original_acceptance_criteria"]
        .as_array()
        .expect("nine frozen acceptance criteria");
    assert_eq!(criteria.len(), 9);
    for (index, criterion) in criteria.iter().enumerate() {
        assert_eq!(criterion["number"].as_u64().unwrap(), index as u64 + 1);
        assert!(
            ticket().contains(criterion["text"].as_str().expect("criterion text")),
            "ticket no longer contains AC #{}",
            index + 1
        );
    }
}

#[test]
fn parent_parser_cells_cover_every_fixture_and_canonical_dialect() {
    let freeze = parent_freeze();
    let fixture_ids = string_set(&freeze, "fixture_ids");
    let canonical = string_set(&freeze, "canonical_dialects");
    let cells = freeze["parser_cells"]
        .as_array()
        .expect("parent parser cells");
    assert_eq!(cells.len(), fixture_ids.len() * canonical.len());
    assert_eq!(cells.len(), 65);
    let mut ids = BTreeSet::new();
    for cell in cells {
        let id = cell["id"].as_str().expect("cell id");
        assert!(ids.insert(id.to_string()), "duplicate parser cell {id}");
        let fixture = cell["fixture"].as_str().expect("fixture");
        let dialect = cell["dialect"].as_str().expect("dialect");
        assert_eq!(id, &format!("{fixture}::{dialect}"));
        assert!(fixture_ids.contains(fixture));
        assert!(canonical.contains(dialect));
        assert_eq!(cell["expected"], "accepted_and_analyzed");
    }

    for fixture in &fixture_ids {
        let case = parent_case(fixture);
        let declared = relation_columns(&case["source_schema"]);
        let column_refs = declared
            .iter()
            .map(|(_, columns)| {
                columns
                    .iter()
                    .map(|(column, sql_type)| (column.as_str(), sql_type.as_str()))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let relations = declared
            .iter()
            .zip(&column_refs)
            .map(|((relation, _), columns)| (relation.as_str(), columns.as_slice()))
            .collect::<Vec<_>>();
        let sql = case["parser_sql"]
            .as_array()
            .expect("parser SQL")
            .iter()
            .map(|sql| sql.as_str().unwrap())
            .collect::<Vec<_>>();
        for dialect in &canonical {
            let bundle =
                typed_analysis::analyze_relations(&sql, dialect, &relations, "task-86-parent")
                    .unwrap_or_else(|error| {
                        panic!("{fixture}/{dialect}: frozen parser cell must analyze: {error}")
                    });
            assert_eq!(
                bundle.layers().len(),
                sql.len(),
                "{fixture}/{dialect}: one layer per frozen statement"
            );
            let _ = to_bundle_json(&bundle);
        }
        if fixture == "86-PARENT-MEMBERSHIP-P" {
            // One single-relation fixture also exercises the simpler shared
            // analyzer helper, so both helpers stay covered by the registry.
            let single =
                typed_analysis::analyze(&sql, "postgresql", "t", &["a", "b"], "task-86-parent");
            assert_eq!(single.layers().len(), sql.len());
        }
    }
}

#[test]
fn parent_signoff_cannot_be_claimed_before_final_ci_and_review() {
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
    let parent = &manifest["task_86_parent_multioutcome_acceptance"];
    assert_eq!(parent["owner"], "TASK-86");
    assert_eq!(
        parent["status"],
        "parent_evidence_verified_pending_final_ci_and_parent_review"
    );
    assert_eq!(parent["freeze"], "docs/task-86-acceptance-freeze.json");
    assert_eq!(parent["freeze_version"], freeze["version"]);
    assert_eq!(parent["fixture_ids"], freeze["fixture_ids"]);
    assert_eq!(
        parent["parent_ac"],
        serde_json::json!([1, 2, 3, 4, 5, 6, 7, 8, 9])
    );
    assert_eq!(
        parent["children"],
        serde_json::json!(["TASK-169", "TASK-170", "TASK-171", "TASK-172"])
    );
    assert_eq!(parent["children_done_and_merged"], true);
    assert_eq!(parent["child_cases_preserved"], 19);
    assert_eq!(parent["parser_cells_preserved"], 247);
    assert_eq!(parent["adapter_cells_preserved"], 57);
    assert_eq!(parent["canonical_dialects"], 13);
    assert_eq!(parent["parent_case_count"], 5);
    assert_eq!(parent["parent_parser_cells"], 65);
    assert_eq!(parent["parent_adapter_cells"], 0);
    assert_eq!(
        parent["parent_vectors_oracle"],
        "tests/task_86_parent_vectors.rs"
    );
    assert_eq!(
        parent["parent_composition_oracle"],
        "tests/task_86_parent_composition.rs"
    );
    assert_eq!(
        parent["parent_inventory_oracle"],
        "tests/task_86_parent_acceptance.rs"
    );
    assert_eq!(
        parent["acceptance_audit"],
        "docs/task-86-acceptance-audit.md"
    );
    assert_eq!(parent["child_matrix_reconciliation_verified"], true);
    assert_eq!(parent["child_adapter_dialect_oracles_verified"], true);
    assert_eq!(parent["native_duckdb_verified"], true);
    assert_eq!(parent["conditional_boundaries_accepted"], true);
    assert_eq!(parent["implementation_and_protocol_shape_unchanged"], true);
    assert_eq!(parent["parent_verification_complete"], true);
    assert_eq!(parent["parent_signed_off"], false);
    assert_eq!(parent["release_approved"], false);
    assert_eq!(parent["release_gate"], "TASK-91");
    assert!(!parent["remaining_gates"].as_array().unwrap().is_empty());

    for key in [
        "task_169_terminal_outcome_vectors",
        "task_170_rejection_alternatives",
        "task_171_seeded_reachability",
        "task_172_project_snapshots",
    ] {
        let entry = &manifest[key];
        assert_eq!(entry["parent"], "TASK-86", "{key}");
        assert_eq!(entry["parent_task86_signoff"], false, "{key}");
    }
}

#[test]
fn active_protocol_schema_and_sidecar_schemas_match_recorded_goldens() {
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

    for (path, kind) in [
        (
            "schema/terminal-outcome-vectors.schema.json",
            "physical_terminal_outcome_vectors",
        ),
        (
            "schema/rejection-alternatives.schema.json",
            "physical_rejection_alternatives",
        ),
        (
            "schema/seeded-reachability.schema.json",
            "physical_seeded_reachability",
        ),
        (
            "schema/project-terminal-snapshots.schema.json",
            "physical_project_terminal_snapshots",
        ),
    ] {
        let schema: Value =
            serde_json::from_str(&std::fs::read_to_string(repo_path(path)).unwrap())
                .unwrap_or_else(|error| panic!("{path}: invalid schema: {error}"));
        assert_eq!(schema["properties"]["kind"]["const"], kind, "{path}");
        assert_eq!(schema["additionalProperties"], false, "{path}");
    }
    let active = include_str!("../schema/protocol.schema.json");
    for kind in [
        "physical_terminal_outcome_vectors",
        "physical_rejection_alternatives",
        "physical_seeded_reachability",
        "physical_project_terminal_snapshots",
    ] {
        assert!(!active.contains(kind), "sidecar leaked into active schema");
    }
}

#[test]
fn every_original_parent_ac_is_mapped_to_parent_or_child_owned_evidence() {
    let freeze = parent_freeze();
    let ac_to_fixture = freeze["ac_to_fixture"].as_object().unwrap();
    let ac_to_child = freeze["ac_to_child"].as_object().unwrap();
    assert_eq!(
        ac_to_fixture.keys().cloned().collect::<BTreeSet<String>>(),
        (1..=9)
            .map(|number| number.to_string())
            .collect::<BTreeSet<String>>()
    );
    assert_eq!(
        ac_to_child.keys().cloned().collect::<BTreeSet<String>>(),
        (1..=9)
            .map(|number| number.to_string())
            .collect::<BTreeSet<String>>()
    );
    assert_eq!(ac_to_child["1"], serde_json::json!(["TASK-172"]));
    let fixture_ids = string_set(&freeze, "fixture_ids");
    for number in 2..=9 {
        let key = number.to_string();
        let mapped = ac_to_fixture[&key]
            .as_array()
            .unwrap()
            .iter()
            .map(|fixture| fixture.as_str().unwrap().to_string())
            .collect::<BTreeSet<_>>();
        assert!(!mapped.is_empty(), "AC #{number} needs parent evidence");
        assert!(
            mapped.iter().all(|fixture| fixture_ids.contains(fixture)),
            "AC #{number}: parent fixture ownership"
        );
    }
    let variant = &ac_to_fixture["1"].as_array().unwrap()[0];
    assert_eq!(variant, "86-C172-T35-DECISION");
    let child_variant = &freeze["child_owned_ac_variants"].as_array().unwrap()[0];
    assert_eq!(child_variant["parent_reowned"], false);
    assert!(include_str!("task_172_acceptance_inventory.rs")
        .contains(test_name(child_variant["test"].as_str().unwrap())));
}

#[test]
fn ticket_ac_guard_keeps_the_nine_original_criteria_verbatim() {
    let freeze = parent_freeze();
    let criteria = freeze["original_acceptance_criteria"].as_array().unwrap();
    assert_eq!(criteria.len(), 9);
    // The acceptance contract is the numbered criterion text, not the mutable
    // Backlog.md checkbox state: the reviewer checks #2..#9 and marks the task
    // Done after this lands, and that must not turn the guard red.
    let entries = criterion_entries(acceptance_section(ticket()));
    assert_eq!(
        entries.len(),
        9,
        "ticket must keep exactly nine numbered criteria"
    );
    for (index, criterion) in criteria.iter().enumerate() {
        assert_eq!(criterion["number"].as_u64().unwrap(), index as u64 + 1);
        assert_eq!(
            entries[index],
            (index as u32 + 1, criterion["text"].as_str().unwrap()),
            "ticket AC #{} changed",
            index + 1
        );
    }

    // No child freeze or child ticket was edited by this parent closure.
    let inventory = freeze["child_inventory"].as_object().unwrap();
    for task in CHILD_TASKS {
        let entry = &inventory[task];
        let bytes = std::fs::read(repo_path(entry["freeze"].as_str().unwrap())).unwrap();
        assert_eq!(
            format!("{:016x}", hash::fnv1a64(&bytes)),
            entry["freeze_fnv1a64"],
            "{task}: child freeze digest"
        );
        let directory = std::fs::read_dir(repo_path(".backlog/tasks")).unwrap();
        let name = directory
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .find(|name| name.starts_with(&format!("task-{} ", &task[5..])))
            .unwrap_or_else(|| panic!("{task}: missing child ticket"));
        let document =
            std::fs::read_to_string(repo_path(&format!(".backlog/tasks/{name}"))).unwrap();
        assert!(document.contains("status: Done"), "{task}: child is Done");
        assert!(
            !acceptance_section(&document).contains("- [ ] #"),
            "{task}: child AC complete"
        );
    }

    let verification = parse(
        "docs/task-172-acceptance-verification.json",
        include_str!("../docs/task-172-acceptance-verification.json"),
    );
    assert_eq!(verification["parent_task86_signoff"], false);
    assert_eq!(verification["task91_release_gate"], "open");

    // Every parent oracle target still exists and the child case identities
    // still resolve through their authoritative freezes.
    for task in CHILD_TASKS {
        for case_id in string_set(&inventory[task], "case_ids") {
            let _ = child_case(task, &case_id);
        }
    }
}
