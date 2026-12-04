//! Shared TASK-87 parent freeze output-value helpers.

use std::collections::BTreeMap;

use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, analyze_inputs, dialect_from_name,
    physical_ordered_lifecycle_plan, AnalysisBundle, ComposedSemantics, ConfiguredSqlInput,
    LiteralValue, PhysicalLifecycleRead, PhysicalOrderedLifecycleExact,
    PhysicalOrderedLifecycleProof, PhysicalWriteRow, PhysicalWriteState, RelationCatalog, SqlInput,
    ValueDomain,
};

/// The portable filter used by the parent read fixtures.
pub const FILTER: &str = "SELECT k FROM raw.orders WHERE k >= 1";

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

/// Create the shared `raw.orders(k INTEGER)` schema and seed its four rows
/// `(1, 1, NULL, 0)`.
pub fn seed_orders(connection: &duckdb::Connection) {
    connection
        .execute_batch(
            "CREATE SCHEMA raw;
             CREATE TABLE raw.orders(k INTEGER);
             INSERT INTO raw.orders VALUES (1),(1),(NULL),(0);",
        )
        .expect("seed raw.orders");
}

/// Analyze the direct-SQL `raw.orders(k INTEGER)` DDL into one bundle.
pub fn direct_read_bundle() -> AnalysisBundle {
    let dialect = dialect_from_name("duckdb").expect("duckdb dialect");
    analyze_inputs(
        &[SqlInput::inline("CREATE TABLE raw.orders(k INTEGER)")],
        "duckdb",
        dialect.as_ref(),
    )
    .expect("direct DDL must analyze")
}

/// Build the direct-SQL typed catalog shared by the parent read facts.
pub fn direct_read_catalog() -> RelationCatalog {
    RelationCatalog::from_schemas(direct_read_bundle().source_schemas()).expect("direct catalog")
}

/// Analyze `sql` over `catalog` in `dialect_name` and return the first output
/// column's composed domain.
pub fn filter_domain(catalog: &RelationCatalog, dialect_name: &str, sql: &str) -> ValueDomain {
    let dialect = dialect_from_name(dialect_name).expect("public dialect");
    let input = SqlInput::inline(sql);
    let configured = [ConfiguredSqlInput::new(
        "task87-filter",
        &input,
        dialect_name,
        dialect.as_ref(),
    )];
    let bundle = analyze_configured_inputs_with_catalog(&configured, catalog)
        .expect("typed filter must analyze");
    let ComposedSemantics::Resolved(semantics) = bundle.layers()[0].composed_semantics() else {
        panic!("typed filter must resolve for {dialect_name}");
    };
    semantics.output().columns()[0].domain().clone()
}

/// Prove the exact `k >= 1` read over the shared four-row source snapshot,
/// returning its composed domain, terminal read and final physical states.
/// Callers keep their own target-specific histogram and domain assertions.
pub fn exact_read_proof(
    catalog: &RelationCatalog,
    relation: &str,
) -> (ValueDomain, PhysicalLifecycleRead, Vec<PhysicalWriteState>) {
    let domain = filter_domain(catalog, "duckdb", FILTER);
    let bundle = analyzed_filter_bundle(catalog);
    let source = source_state(relation);
    let PhysicalOrderedLifecycleProof::Exact(exact) =
        physical_ordered_lifecycle_plan(&bundle, std::slice::from_ref(&source))
    else {
        panic!("complete typed source must prove an exact read");
    };
    let PhysicalOrderedLifecycleExact {
        mut reads,
        final_states,
        ..
    } = *exact;
    assert_eq!(reads.len(), 1, "one terminal read is required");
    let read = reads.pop().expect("one terminal read");
    (domain, read, final_states)
}

/// Analyze the shared portable filter over `catalog` once.
fn analyzed_filter_bundle(catalog: &RelationCatalog) -> AnalysisBundle {
    let dialect = dialect_from_name("duckdb").expect("duckdb dialect");
    let input = SqlInput::inline(FILTER);
    let configured = [ConfiguredSqlInput::new(
        "task87-read",
        &input,
        "duckdb",
        dialect.as_ref(),
    )];
    analyze_configured_inputs_with_catalog(&configured, catalog).expect("typed filter must analyze")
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
