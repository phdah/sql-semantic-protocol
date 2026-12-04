//! TASK-170: all 13 canonical parser dialects produce byte-identical
//! constructive rejection-alternative sidecars for the six frozen cases.
//! Semantics are never gated on a dialect name.

mod common;

#[path = "common/dialects.rs"]
mod dialects;

#[path = "common/task_170.rs"]
mod task_170;

use serde_json::Value;
use sql_semantic_protocol::{
    physical_rejection_alternatives_plan, to_physical_rejection_alternatives_json, OutcomeGoal,
};
use task_170::{case, freeze, layer_id, snapshot};

const FROZEN_CASE_IDS: [&str; 6] = [
    "86-C170-P-and",
    "86-C170-P-or",
    "86-C170-P-nested",
    "86-C170-P-twovalued",
    "86-C170-N-absence",
    "86-C170-N-residual",
];

fn sidecar(case: &Value, dialect: &str) -> String {
    let sql = case["sql"].as_str().expect("frozen SQL");
    let nested = case["id"].as_str().is_some_and(|id| id.contains("nested"));
    let columns: &[&str] = if nested {
        &["a", "b", "c"]
    } else {
        &["a", "b"]
    };
    let bundle = task_170::analyze(&[sql], dialect, task_170::RELATION, columns);
    let goals = [OutcomeGoal::new(
        layer_id(&bundle, "task-170-0"),
        Some(
            case["terminals"][0]["requested_rows"]
                .as_u64()
                .expect("requested rows"),
        ),
        None,
        Vec::new(),
    )
    .unwrap()];
    let proof = physical_rejection_alternatives_plan(
        &bundle,
        &goals,
        &[snapshot(task_170::RELATION, case)],
    );
    to_physical_rejection_alternatives_json(&bundle, &proof)
}

#[test]
fn all_thirteen_canonical_dialects_emit_identical_rejection_sidecars() {
    let mut canonical = dialects::canonical_dialects().collect::<Vec<_>>();
    assert_eq!(canonical.len(), 13);
    canonical.sort_unstable();
    let freeze = freeze();
    let mut cells = 0;
    for id in FROZEN_CASE_IDS {
        let frozen_case = case(&freeze, id);
        let label = frozen_case["id"].as_str().expect("case id");
        let baseline = sidecar(frozen_case, "generic");
        for dialect in &canonical {
            assert_eq!(
                sidecar(frozen_case, dialect),
                baseline,
                "{label}/{dialect}: canonical rejection sidecar diverged"
            );
            cells += 1;
        }
    }
    assert_eq!(cells, 78, "six cases x 13 canonical dialects");
}
