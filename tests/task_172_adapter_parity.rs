//! TASK-172: direct SQL, compiled dbt manifest+catalog and ODCS supply
//! equivalent canonical facts for the same project sources. The opt-in project
//! sidecar must be byte-identical across adapters for every frozen case.

#[path = "common/layer.rs"]
pub mod layer;
#[path = "common/task_172_adapter.rs"]
pub mod task_172_adapter;
#[path = "common/task_172_freeze.rs"]
pub mod task_172_freeze;
#[path = "common/task_172_literal.rs"]
pub mod task_172_literal;

use serde_json::Value;
use task_172_adapter::{dbt, direct, signature};
use task_172_freeze::{case, freeze, oracle};

const CASE_IDS: [&str; 5] = [
    "86-C172-P-complementary",
    "86-C172-P-grouped",
    "86-C172-P-window",
    "86-C172-P-set",
    "86-C172-N",
];

fn oracles_of<'a>(freeze: &'a Value, node: &'a Value) -> Vec<&'a Value> {
    match node["oracles"].as_array() {
        Some(oracles) if !oracles.is_empty() => oracles
            .iter()
            .map(|nested| oracle(freeze, nested["id"].as_str().expect("nested oracle id")))
            .collect(),
        _ => vec![node],
    }
}

fn compare_case(freeze: &Value, node: &Value) -> usize {
    let label = node["id"].as_str().expect("case id");
    for oracle in oracles_of(freeze, node) {
        let oracle_label = oracle["id"].as_str().expect("oracle id");
        let expected = signature(oracle, &direct(oracle));
        assert_eq!(
            signature(oracle, &dbt(oracle)),
            expected,
            "{label}/{oracle_label}: compiled dbt manifest plus catalog"
        );
        #[cfg(feature = "odcs")]
        {
            use task_172_adapter::odcs;
            assert_eq!(
                signature(oracle, &odcs(oracle)),
                expected,
                "{label}/{oracle_label}: ODCS physical schema"
            );
        }
    }
    // One adapter cell per case row and adapter, independent of nested oracles.
    if cfg!(feature = "odcs") {
        3
    } else {
        2
    }
}

#[test]
fn sql_dbt_and_odcs_emit_identical_project_snapshots() {
    let freeze = freeze();
    let mut mandatory_cells = 0;
    let mut odcs_cells = 0;
    for id in CASE_IDS {
        let cells = compare_case(&freeze, case(&freeze, id));
        if cfg!(feature = "odcs") {
            mandatory_cells += 2;
            odcs_cells += 1;
        } else {
            mandatory_cells += cells;
        }
    }
    assert_eq!(
        mandatory_cells, 10,
        "five cases x direct SQL and compiled dbt"
    );
    let expected_odcs = if cfg!(feature = "odcs") { 5 } else { 0 };
    assert_eq!(
        odcs_cells, expected_odcs,
        "the ODCS-gated path must run for every frozen case when the feature is enabled"
    );
    let expected_total = if cfg!(feature = "odcs") { 15 } else { 10 };
    assert_eq!(
        mandatory_cells + odcs_cells,
        expected_total,
        "the frozen adapter matrix is fifteen cells (ten under no-default-features)"
    );
}
