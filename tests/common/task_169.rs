//! Shared closed-world physical fixtures for the TASK-169 suites.

use std::collections::BTreeMap;

use sql_semantic_protocol::{LiteralValue, PhysicalWriteRow, PhysicalWriteState};

#[path = "layer.rs"]
mod layer;

pub use self::layer::layer_id;

/// The frozen OR terminal over the shared `t` fixture.
pub const T_OR: &str = "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 OR b > 0";
/// The frozen AND terminal over the shared `t` fixture.
pub const T_AND: &str = "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 AND b > 0";
/// The frozen `a > 0` terminal over the shared `t` fixture.
pub const T_A: &str = "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0";
/// The frozen `b > 0` terminal over the shared `t` fixture.
pub const T_B: &str = "SELECT a AS a_out, b AS b_out FROM t WHERE b > 0";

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
