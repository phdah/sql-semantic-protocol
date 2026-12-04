//! Shared TASK-87 parent freeze output-value helpers.

use std::collections::BTreeMap;

use sql_semantic_protocol::{LiteralValue, PhysicalWriteRow, PhysicalWriteState, ValueDomain};

/// Build one frozen integer or NULL row with a single `k` column.
pub fn row(k: Option<i64>) -> PhysicalWriteRow {
    PhysicalWriteRow::new(BTreeMap::from([(
        "k".to_string(),
        k.map_or(LiteralValue::Null, |value| {
            LiteralValue::Number(value.to_string())
        }),
    )]))
    .expect("one typed row")
}

/// Build the complete four-row source snapshot for `relation`.
pub fn source_state(relation: &str) -> PhysicalWriteState {
    PhysicalWriteState::new(
        relation,
        vec![row(Some(1)), row(Some(1)), row(None), row(Some(0))],
    )
    .expect("complete four-row source")
}

/// Assert the `k >= 1` domain: inclusive lower bound `1`, no upper bound and
/// no admitted SQL NULL.
pub fn assert_inclusive_lower_one(domain: &ValueDomain) {
    let ValueDomain::Ranges(ranges) = domain else {
        panic!("expected a provable range, got {domain:?}");
    };
    let [range] = ranges.ranges() else {
        panic!("expected one range, got {domain:?}");
    };
    let lower = range.lower().expect(">= 1 retains a lower bound");
    assert!(lower.inclusive());
    assert_eq!(lower.value().value(), &LiteralValue::Number("1".into()));
    assert!(range.upper().is_none(), "no upper bound is justified");
    assert_eq!(domain.admits_null(), Some(false));
}

/// Execute one scalar-integer query on the shared DuckDB surrogate.
pub fn duckdb_values(connection: &duckdb::Connection, sql: &str) -> Vec<Option<i32>> {
    let mut statement = connection.prepare(sql).expect("prepare");
    statement
        .query_map([], |row| row.get::<_, Option<i32>>(0))
        .expect("query")
        .collect::<Result<Vec<_>, _>>()
        .expect("rows")
}
