//! TASK-172: all 13 canonical parser dialects produce byte-identical
//! project-snapshot sidecars for the five frozen cases and both negative
//! oracles. Semantics are never gated on a dialect name.

mod common;

#[path = "common/dialects.rs"]
pub mod dialects;
#[path = "common/layer.rs"]
pub mod layer;
#[path = "common/task_172.rs"]
pub mod task_172;
#[path = "common/task_172_freeze.rs"]
pub mod task_172_freeze;
#[path = "common/task_172_input.rs"]
pub mod task_172_input;
#[path = "common/task_172_literal.rs"]
pub mod task_172_literal;

use serde_json::Value;
use sql_semantic_protocol::{
    physical_project_terminal_snapshot_plan, to_physical_project_terminal_snapshots_json,
};
use task_172_freeze::{case, freeze, oracle};

const CASE_PREFIXES: [(&str, &str); 5] = [
    ("86-C172-P-complementary", "task-172-complementary"),
    ("86-C172-P-grouped", "task-172-grouped"),
    ("86-C172-P-window", "task-172-window"),
    ("86-C172-P-set", "task-172-set"),
    ("86-C172-N", "task-172-negative"),
];

fn dialect_status<'a>(node: &'a Value, dialect: &str) -> Option<&'a str> {
    node["dialect_cells"]
        .as_array()
        .expect("frozen dialect cells")
        .iter()
        .find(|cell| cell["dialect"] == dialect)
        .and_then(|cell| cell["status"].as_str())
}

const ORACLE_PREFIXES: [(&str, &str); 2] = [
    ("86-C172-N-impossible", "task-172-impossible"),
    ("86-C172-N-residual", "task-172-residual"),
];

fn sidecar(
    node: &Value,
    dialect: &str,
    prefix: &str,
) -> Result<String, sql_semantic_protocol::ConfiguredInputAnalysisError> {
    let bundle = task_172_input::try_bundle_for(node, dialect, prefix)?;
    let proof = physical_project_terminal_snapshot_plan(
        &bundle,
        &task_172_input::goals(node, &bundle),
        &task_172_freeze::snapshots(node),
    );
    Ok(to_physical_project_terminal_snapshots_json(&bundle, &proof))
}

fn oracles_of<'a>(freeze: &'a Value, id: &str) -> Vec<&'a Value> {
    let node = case(freeze, id);
    match node["oracles"].as_array() {
        Some(oracles) if !oracles.is_empty() => oracles.iter().collect(),
        _ => vec![node],
    }
}

#[test]
fn all_thirteen_canonical_dialects_emit_identical_project_sidecars() {
    let mut canonical = dialects::canonical_dialects().collect::<Vec<_>>();
    assert_eq!(canonical.len(), 13);
    canonical.sort_unstable();
    let freeze = freeze();
    let mut cells = 0;
    for (case_id, case_prefix) in CASE_PREFIXES {
        let node = case(&freeze, case_id);
        let labels = if node["oracles"].as_array().is_some() {
            Vec::new()
        } else {
            vec![(node, case_prefix)]
        };
        // Resolve the exact oracle nodes and their frozen prefixes for the N row.
        let oracles = if let Some(items) = node["oracles"].as_array() {
            items
                .iter()
                .map(|oracle| {
                    let id = oracle["id"].as_str().expect("oracle id");
                    let prefix = ORACLE_PREFIXES
                        .iter()
                        .find(|(oracle_id, _)| *oracle_id == id)
                        .map(|(_, prefix)| *prefix)
                        .unwrap_or_else(|| panic!("missing prefix for {id}"));
                    (oracle, prefix)
                })
                .collect::<Vec<_>>()
        } else {
            labels
        };
        let generics = oracles
            .iter()
            .map(|(node, prefix)| {
                sidecar(node, "generic", prefix)
                    .unwrap_or_else(|error| panic!("{case_id}/generic: {error}"))
            })
            .collect::<Vec<_>>();
        for dialect in &canonical {
            let status = dialect_status(node, dialect);
            if status != Some("parsed") {
                panic!("{case_id}/{dialect}: unexpected frozen parser status {status:?}");
            }
            for ((node, prefix), baseline) in oracles.iter().zip(&generics) {
                let label = node["id"].as_str().unwrap_or(case_id);
                let actual = sidecar(node, dialect, prefix).unwrap_or_else(|error| {
                    panic!("{label}/{dialect}: frozen cell is parsed but analysis failed: {error}")
                });
                assert_eq!(
                    &actual, baseline,
                    "{label}/{dialect}: canonical project sidecar diverged"
                );
            }
            cells += 1;
        }
    }
    assert_eq!(cells, 65, "five cases x 13 canonical dialects");
}

#[test]
fn both_negative_oracles_are_frozen_and_reachable() {
    let freeze = freeze();
    for (id, prefix) in ORACLE_PREFIXES {
        let node = oracle(&freeze, id);
        assert_eq!(node["id"], id);
        assert!(node["expected_classification"].is_string());
        let sidecar = sidecar(node, "generic", prefix).expect("negative oracle parses");
        let document: Value = serde_json::from_str(&sidecar).unwrap();
        assert_eq!(
            document["status"],
            node["expected_classification"]
                .as_str()
                .unwrap()
                .to_lowercase()
        );
    }
    assert_eq!(
        oracles_of(&freeze, "86-C172-N")
            .iter()
            .map(|oracle| oracle["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["86-C172-N-impossible", "86-C172-N-residual"]
    );
}
