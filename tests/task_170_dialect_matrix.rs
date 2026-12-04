//! TASK-170: all 13 canonical parser dialects produce byte-identical
//! constructive rejection-alternative sidecars for the six frozen cases.
//! Semantics are never gated on a dialect name.

mod common;

#[path = "common/dialects.rs"]
mod dialects;

#[path = "common/task_170.rs"]
mod task_170;

use std::collections::BTreeMap;

use serde_json::Value;
use sql_semantic_protocol::{
    physical_rejection_alternatives_plan, to_physical_rejection_alternatives_json, LiteralValue,
    OutcomeGoal, PhysicalWriteRow, PhysicalWriteState,
};
use task_170::layer_id;

fn freeze() -> Value {
    serde_json::from_str(include_str!("../docs/task-170-acceptance-freeze.json"))
        .expect("valid TASK-170 freeze")
}

fn literal(value: &Value) -> LiteralValue {
    match value {
        Value::Null => LiteralValue::Null,
        Value::Number(number) => LiteralValue::Number(number.to_string()),
        Value::String(text) => LiteralValue::Text(text.clone()),
        Value::Bool(flag) => LiteralValue::Boolean(*flag),
        other => panic!("unsupported frozen literal: {other}"),
    }
}

fn snapshot(case: &Value) -> PhysicalWriteState {
    let rows = case["source_snapshot"]
        .as_array()
        .expect("frozen source snapshot")
        .iter()
        .map(|row| {
            let values = row
                .as_object()
                .expect("frozen source row")
                .iter()
                .filter(|(column, _)| column.as_str() != "row_id")
                .map(|(column, value)| (column.clone(), literal(value)))
                .collect::<BTreeMap<_, _>>();
            PhysicalWriteRow::new(values).expect("nonempty physical row")
        })
        .collect::<Vec<_>>();
    PhysicalWriteState::new(task_170::RELATION, rows).expect("nonempty relation identity")
}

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
    let proof = physical_rejection_alternatives_plan(&bundle, &goals, &[snapshot(case)]);
    to_physical_rejection_alternatives_json(&bundle, &proof)
}

#[test]
fn all_thirteen_canonical_dialects_emit_identical_rejection_sidecars() {
    let mut canonical = dialects::canonical_dialects().collect::<Vec<_>>();
    assert_eq!(canonical.len(), 13);
    canonical.sort_unstable();
    let freeze = freeze();
    let mut cells = 0;
    for case in freeze["matrix"].as_array().expect("frozen matrix") {
        let label = case["id"].as_str().expect("case id");
        let baseline = sidecar(case, "generic");
        for dialect in &canonical {
            assert_eq!(
                sidecar(case, dialect),
                baseline,
                "{label}/{dialect}: canonical rejection sidecar diverged"
            );
            cells += 1;
        }
    }
    assert_eq!(cells, 78, "six cases x 13 canonical dialects");
}
