//! TASK-169: all 13 canonical parser dialects produce identical outcome-vector
//! sidecars for the shared per-terminal P fixtures. Semantics are never gated
//! on a dialect name.

mod common;

#[path = "common/dialects.rs"]
mod dialects;

use std::collections::BTreeMap;

use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, dialect_from_name,
    physical_terminal_outcome_vectors_plan, to_physical_terminal_outcome_vectors_json,
    AnalysisBundle, ConfiguredSqlInput, LiteralValue, OutcomeGoal, PhysicalWriteRow,
    PhysicalWriteState, RelationCatalog, RelationSchema, SchemaColumn, SqlInput,
};

const T_OR: &str = "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 OR b > 0";
const T_AND: &str = "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 AND b > 0";
const T_A: &str = "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0";
const T_B: &str = "SELECT a AS a_out, b AS b_out FROM t WHERE b > 0";

fn analyze(statements: &[&str], dialect: &str) -> AnalysisBundle {
    let parser = dialect_from_name(dialect).expect("canonical dialect");
    let inputs = statements
        .iter()
        .map(|sql| SqlInput::inline(*sql))
        .collect::<Vec<_>>();
    let ids = (0..inputs.len())
        .map(|index| format!("task-169-dialect-{index}"))
        .collect::<Vec<_>>();
    let configured = inputs
        .iter()
        .zip(&ids)
        .map(|(input, id)| ConfiguredSqlInput::new(id, input, dialect, parser.as_ref()))
        .collect::<Vec<_>>();
    let schema = RelationSchema::new(
        "t",
        ["a", "b"]
            .into_iter()
            .map(|column| SchemaColumn::from_sql_type(column, "INTEGER", "postgresql").unwrap())
            .collect(),
    )
    .unwrap();
    analyze_configured_inputs_with_catalog(
        &configured,
        &RelationCatalog::from_schemas(&[schema]).unwrap(),
    )
    .unwrap_or_else(|error| panic!("{dialect}: fixture must analyze: {error}"))
}

fn layer_id(bundle: &AnalysisBundle, input_id: &str) -> String {
    bundle
        .layers()
        .iter()
        .find(|layer| layer.input_id() == input_id)
        .unwrap()
        .id()
        .to_string()
}

fn goals(bundle: &AnalysisBundle, requested: &[u64]) -> Vec<OutcomeGoal> {
    requested
        .iter()
        .enumerate()
        .map(|(index, rows)| {
            OutcomeGoal::new(
                layer_id(bundle, &format!("task-169-dialect-{index}")),
                Some(*rows),
                None,
                Vec::new(),
            )
            .unwrap()
        })
        .collect()
}

fn physical_row(a: Option<i64>, b: Option<i64>) -> PhysicalWriteRow {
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
    .unwrap()
}

fn snapshot() -> PhysicalWriteState {
    PhysicalWriteState::new(
        "t",
        vec![
            physical_row(Some(1), Some(0)),
            physical_row(Some(-1), Some(1)),
            physical_row(Some(-1), Some(0)),
            physical_row(None, Some(0)),
            physical_row(Some(1), None),
            physical_row(Some(-1), Some(1)),
        ],
    )
    .unwrap()
}

fn vectors(statements: &[&str], requested: &[u64], dialect: &str) -> String {
    let bundle = analyze(statements, dialect);
    let goals = goals(&bundle, requested);
    let proof = physical_terminal_outcome_vectors_plan(&bundle, &goals, &[snapshot()]);
    to_physical_terminal_outcome_vectors_json(&bundle, &proof)
}

#[test]
fn all_thirteen_canonical_dialects_emit_identical_p_vector_sidecars() {
    let mut canonical = dialects::canonical_dialects().collect::<Vec<_>>();
    assert_eq!(canonical.len(), 13);
    canonical.sort_unstable();
    let baseline = vectors(&[T_OR, T_AND], &[4, 0], "generic");
    for dialect in canonical {
        assert_eq!(
            vectors(&[T_OR, T_AND], &[4, 0], dialect),
            baseline,
            "{dialect}: canonical vectors diverged"
        );
    }
}

#[test]
fn all_thirteen_canonical_dialects_emit_identical_column_vector_sidecars() {
    let mut canonical = dialects::canonical_dialects().collect::<Vec<_>>();
    canonical.sort_unstable();
    let baseline = vectors(&[T_A, T_B], &[2, 2], "generic");
    for dialect in canonical {
        assert_eq!(
            vectors(&[T_A, T_B], &[2, 2], dialect),
            baseline,
            "{dialect}: shared-source column vectors diverged"
        );
    }
}
