//! TASK-171: all 13 canonical parser dialects produce byte-identical
//! seeded-reachability sidecars for the three frozen cases. Semantics are never
//! gated on a dialect name.

mod common;

#[path = "common/dialects.rs"]
mod dialects;

#[path = "common/task_171.rs"]
mod task_171;

use serde_json::Value;
use sql_semantic_protocol::{
    physical_seeded_reachability_plan, to_physical_seeded_reachability_json, AnalysisBundle,
    OutcomeGoal,
};
use task_171::{case, freeze, layer_id, snapshot};

const FROZEN_CASE_IDS: [&str; 3] = [
    "86-C171-P-seeded",
    "86-C171-N-incompatible",
    "86-C171-N-residual",
];

fn statements(case: &Value) -> Vec<String> {
    if let Some(statements) = case["statements"]
        .as_array()
        .filter(|items| !items.is_empty())
    {
        return statements
            .iter()
            .map(|statement| {
                statement["sql"]
                    .as_str()
                    .expect("statement SQL")
                    .to_string()
            })
            .collect();
    }
    case["terminals"]
        .as_array()
        .expect("terminals")
        .iter()
        .map(|terminal| terminal["sql"].as_str().expect("terminal SQL").to_string())
        .collect()
}

fn columns(case: &Value) -> Vec<&str> {
    case["source_schema"]
        .as_array()
        .expect("source schema")
        .iter()
        .map(|column| column["column"].as_str().expect("column name"))
        .collect()
}

fn goals(case: &Value, bundle: &AnalysisBundle) -> Vec<OutcomeGoal> {
    if let Some(statements) = case["statements"]
        .as_array()
        .filter(|items| !items.is_empty())
    {
        return statements
            .iter()
            .map(|statement| {
                OutcomeGoal::new(
                    layer_id(bundle, statement["input_id"].as_str().expect("input id")),
                    Some(
                        statement["requested_rows"]
                            .as_u64()
                            .expect("requested rows"),
                    ),
                    None,
                    Vec::new(),
                )
                .unwrap()
            })
            .collect();
    }
    case["terminals"]
        .as_array()
        .expect("terminals")
        .iter()
        .map(|terminal| {
            OutcomeGoal::new(
                layer_id(bundle, terminal["input_id"].as_str().expect("input id")),
                Some(terminal["requested_rows"].as_u64().expect("requested rows")),
                None,
                Vec::new(),
            )
            .unwrap()
        })
        .collect()
}

fn bundle_for(case: &Value, dialect: &str) -> AnalysisBundle {
    let sql = statements(case);
    let sql = sql.iter().map(String::as_str).collect::<Vec<_>>();
    let columns = columns(case);
    task_171::analyze(&sql, dialect, task_171::RELATION, &columns)
}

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
