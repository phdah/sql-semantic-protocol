//! TASK-171: all 13 canonical parser dialects produce byte-identical
//! seeded-reachability sidecars for the three frozen cases. Semantics are never
//! gated on a dialect name.

mod common;

#[path = "common/dialects.rs"]
mod dialects;

#[path = "common/task_171.rs"]
mod task_171;
#[path = "common/task_171_input.rs"]
mod task_171_input;

use serde_json::Value;
use sql_semantic_protocol::{
    physical_seeded_reachability_plan, to_physical_seeded_reachability_json,
};
use task_171::{case, freeze, snapshot};
use task_171_input::{bundle_for, goals};

const FROZEN_CASE_IDS: [&str; 3] = [
    "86-C171-P-seeded",
    "86-C171-N-incompatible",
    "86-C171-N-residual",
];

fn sidecar(case: &Value, dialect: &str) -> String {
    let bundle = bundle_for(case, dialect);
    let seeds = (0..=15).collect::<Vec<_>>();
    let proof = physical_seeded_reachability_plan(
        &bundle,
        &goals(case, &bundle),
        &[snapshot(task_171::RELATION, case)],
        &seeds,
    );
    to_physical_seeded_reachability_json(&bundle, &proof)
}

#[test]
fn all_thirteen_canonical_dialects_emit_identical_seeded_sidecars() {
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
                "{label}/{dialect}: canonical seeded sidecar diverged"
            );
            cells += 1;
        }
    }
    assert_eq!(cells, 39, "three cases x 13 canonical dialects");
}
