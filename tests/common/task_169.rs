//! Shared closed-world physical fixtures for the TASK-169 suites.

use std::collections::BTreeMap;

use sql_semantic_protocol::{AnalysisBundle, LiteralValue, PhysicalWriteRow, PhysicalWriteState};

/// One complete two-column source occurrence with explicit NULLs.
pub fn physical_row(a: Option<i64>, b: Option<i64>) -> PhysicalWriteRow {
    PhysicalWriteRow::new(BTreeMap::from([
        (
            "a".into(),
            a.map_or(LiteralValue::Null, |value| {
                LiteralValue::Number(value.to_string())
            }),
        ),
        (
            "b".into(),
            b.map_or(LiteralValue::Null, |value| {
                LiteralValue::Number(value.to_string())
            }),
        ),
    ]))
    .expect("nonempty column identities")
}

/// The frozen six-occurrence source snapshot for `relation`.
pub fn snapshot(relation: &str) -> PhysicalWriteState {
    PhysicalWriteState::new(
        relation,
        vec![
            physical_row(Some(1), Some(0)),
            physical_row(Some(-1), Some(1)),
            physical_row(Some(-1), Some(0)),
            physical_row(None, Some(0)),
            physical_row(Some(1), None),
            physical_row(Some(-1), Some(1)),
        ],
    )
    .expect("nonempty relation identity")
}

/// The canonical layer identity for one configured input id.
pub fn layer_id(bundle: &AnalysisBundle, input_id: &str) -> String {
    bundle
        .layers()
        .iter()
        .find(|layer| layer.input_id() == input_id)
        .expect("layer for input id")
        .id()
        .to_string()
}
