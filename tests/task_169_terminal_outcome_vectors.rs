//! TASK-169: per-source, per-terminal TRUE/FALSE/UNKNOWN and absence vectors.
//!
//! The expected vectors are authored from SQL three-valued logic, not from the
//! implementation. Independent DuckDB rows are compared where the native
//! engine executes the same fixture.

#[path = "common/task_169.rs"]
mod task_169;

use std::collections::BTreeMap;

use duckdb::Connection;
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, dialect_from_name,
    physical_terminal_outcome_vectors_plan, to_bundle_json,
    to_physical_terminal_outcome_vectors_json, AnalysisBundle, ConfiguredSqlInput, LiteralType,
    LiteralValue, OutcomeGoal, PhysicalSourceRowVector, PhysicalTerminalOutcomeVectorProof,
    PhysicalTerminalSummary, PhysicalWriteRow, PhysicalWriteState, RelationCatalog, RelationSchema,
    SchemaColumn, SetMode, SqlInput, SqlTruth, TerminalAbsenceReason, TerminalAvailability,
    TerminalRowTruth, ValueDomain,
};
use task_169::{layer_id, physical_row};

const T_OR: &str = "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 OR b > 0";
const T_AND: &str = "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 AND b > 0";
const T_A: &str = "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0";
const T_B: &str = "SELECT a AS a_out, b AS b_out FROM t WHERE b > 0";
const T_OPAQUE: &str = "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 OR opaque(b) = 1";

fn schema() -> RelationSchema {
    RelationSchema::new(
        "t",
        ["a", "b"]
            .into_iter()
            .map(|column| SchemaColumn::from_sql_type(column, "INTEGER", "postgresql").unwrap())
            .collect(),
    )
    .unwrap()
}

fn analyze(statements: &[&str], dialect: &str) -> AnalysisBundle {
    let parser = dialect_from_name(dialect).expect("canonical dialect");
    let inputs = statements
        .iter()
        .map(|sql| SqlInput::inline(*sql))
        .collect::<Vec<_>>();
    let ids = (0..inputs.len())
        .map(|index| format!("task-169-{index}"))
        .collect::<Vec<_>>();
    let configured = inputs
        .iter()
        .zip(&ids)
        .map(|(input, id)| ConfiguredSqlInput::new(id, input, dialect, parser.as_ref()))
        .collect::<Vec<_>>();
    analyze_configured_inputs_with_catalog(
        &configured,
        &RelationCatalog::from_schemas(&[schema()]).unwrap(),
    )
    .unwrap()
}

fn goal(bundle: &AnalysisBundle, input_id: &str, rows: u64) -> OutcomeGoal {
    OutcomeGoal::new(layer_id(bundle, input_id), Some(rows), None, Vec::new()).unwrap()
}

fn snapshot() -> PhysicalWriteState {
    task_169::snapshot("t")
}

fn empty_snapshot() -> PhysicalWriteState {
    PhysicalWriteState::new("t", Vec::new()).unwrap()
}

fn row_with(a: LiteralValue, b: LiteralValue) -> PhysicalWriteRow {
    PhysicalWriteRow::new(BTreeMap::from([("a".into(), a), ("b".into(), b)])).unwrap()
}

fn snapshot_named(relation: &str, rows: Vec<PhysicalWriteRow>) -> PhysicalWriteState {
    PhysicalWriteState::new(relation, rows).unwrap()
}

fn column_names(columns: &[sql_semantic_protocol::ColumnRef]) -> Vec<(Option<String>, String)> {
    columns
        .iter()
        .map(|column| {
            (
                column.relation().map(str::to_string),
                column.name().to_string(),
            )
        })
        .collect()
}

fn truth_for<'a>(row: &'a PhysicalSourceRowVector, terminal_id: &str) -> &'a TerminalRowTruth {
    row.truths()
        .iter()
        .find(|cell| cell.terminal_id() == terminal_id)
        .unwrap_or_else(|| panic!("missing cell for {terminal_id}"))
}

fn terminal<'a>(
    vectors: &'a sql_semantic_protocol::PhysicalTerminalOutcomeVectors,
    id: &str,
) -> &'a PhysicalTerminalSummary {
    vectors
        .terminals()
        .iter()
        .find(|terminal| terminal.terminal_id() == id)
        .unwrap_or_else(|| panic!("missing terminal {id}"))
}

#[test]
fn exact_or_and_vectors_keep_true_false_unknown_distinct_per_ordinal() {
    let bundle = analyze(&[T_OR, T_AND], "postgresql");
    let or_id = layer_id(&bundle, "task-169-0");
    let and_id = layer_id(&bundle, "task-169-1");
    let goals = [
        goal(&bundle, "task-169-0", 4),
        goal(&bundle, "task-169-1", 0),
    ];
    let proof = physical_terminal_outcome_vectors_plan(&bundle, &goals, &[snapshot()]);
    let PhysicalTerminalOutcomeVectorProof::Exact(vectors) = proof else {
        panic!("expected complete per-row vectors, got {proof:?}");
    };
    assert_eq!(vectors.sources(), &[snapshot()]);

    let or_terminal = terminal(&vectors, &or_id);
    assert_eq!(or_terminal.source_relation(), "t");
    assert_eq!(or_terminal.requested_rows(), 4);
    assert_eq!(or_terminal.present_rows(), 4);
    assert_eq!(or_terminal.availability(), &TerminalAvailability::Present);
    assert_eq!(
        column_names(or_terminal.referenced_source_columns()),
        vec![
            (Some("t".to_string()), "a".to_string()),
            (Some("t".to_string()), "b".to_string()),
        ]
    );
    assert_eq!(
        or_terminal.output_columns(),
        &["a_out".to_string(), "b_out".to_string()]
    );

    let and_terminal = terminal(&vectors, &and_id);
    assert_eq!(and_terminal.requested_rows(), 0);
    assert_eq!(and_terminal.present_rows(), 0);
    assert_eq!(
        and_terminal.availability(),
        &TerminalAvailability::ProvenAbsent {
            reason: TerminalAbsenceReason::NoSourceRowSatisfiesPredicate
        }
    );

    let expected_or = [
        SqlTruth::True,
        SqlTruth::True,
        SqlTruth::False,
        SqlTruth::Unknown,
        SqlTruth::True,
        SqlTruth::True,
    ];
    let expected_and = [
        SqlTruth::False,
        SqlTruth::False,
        SqlTruth::False,
        SqlTruth::False,
        SqlTruth::Unknown,
        SqlTruth::False,
    ];
    assert_eq!(vectors.rows().len(), 6);
    for (ordinal, row) in vectors.rows().iter().enumerate() {
        assert_eq!(row.row_id(), format!("t#{ordinal}"));
        assert_eq!(truth_for(row, &or_id).truth(), expected_or[ordinal]);
        assert_eq!(truth_for(row, &and_id).truth(), expected_and[ordinal]);
    }

    // A=FALSE, B=TRUE must remain present: the OR is TRUE through the other arm.
    let present_case = truth_for(&vectors.rows()[1], &or_id);
    assert_eq!(present_case.truth(), SqlTruth::True);
    // NULL/FALSE is UNKNOWN, which is distinct from FALSE and rejected.
    let unknown_case = truth_for(&vectors.rows()[3], &or_id);
    assert_eq!(unknown_case.truth(), SqlTruth::Unknown);
    assert_ne!(unknown_case.truth(), SqlTruth::False);

    // Duplicate source values stay separate occurrences, not one collapsed cell.
    assert_eq!(vectors.rows()[1].values(), vectors.rows()[5].values());
    assert_ne!(vectors.rows()[1].row_id(), vectors.rows()[5].row_id());
}

#[test]
fn distinct_column_terminals_share_one_source_but_keep_their_own_rejection_column() {
    let bundle = analyze(&[T_A, T_B], "postgresql");
    let a_id = layer_id(&bundle, "task-169-0");
    let b_id = layer_id(&bundle, "task-169-1");
    let goals = [
        goal(&bundle, "task-169-0", 2),
        goal(&bundle, "task-169-1", 2),
    ];
    let proof = physical_terminal_outcome_vectors_plan(&bundle, &goals, &[snapshot()]);
    let PhysicalTerminalOutcomeVectorProof::Exact(vectors) = proof else {
        panic!("expected exact shared-source column vectors, got {proof:?}");
    };

    let a_terminal = terminal(&vectors, &a_id);
    let b_terminal = terminal(&vectors, &b_id);
    assert_eq!(a_terminal.source_relation(), "t");
    assert_eq!(b_terminal.source_relation(), "t");
    assert_eq!(a_terminal.referenced_source_columns().len(), 1);
    assert_eq!(
        column_names(a_terminal.referenced_source_columns()),
        vec![(Some("t".to_string()), "a".to_string())]
    );
    assert_eq!(b_terminal.referenced_source_columns().len(), 1);
    assert_eq!(
        column_names(b_terminal.referenced_source_columns()),
        vec![(Some("t".to_string()), "b".to_string())]
    );
    assert_eq!(a_terminal.present_rows(), 2);
    assert_eq!(b_terminal.present_rows(), 2);

    let expected_a = [
        SqlTruth::True,
        SqlTruth::False,
        SqlTruth::False,
        SqlTruth::Unknown,
        SqlTruth::True,
        SqlTruth::False,
    ];
    let expected_b = [
        SqlTruth::False,
        SqlTruth::True,
        SqlTruth::False,
        SqlTruth::False,
        SqlTruth::Unknown,
        SqlTruth::True,
    ];
    for (ordinal, row) in vectors.rows().iter().enumerate() {
        assert_eq!(truth_for(row, &a_id).truth(), expected_a[ordinal]);
        assert_eq!(truth_for(row, &b_id).truth(), expected_b[ordinal]);
    }
}

#[test]
fn grouped_limited_windowed_and_set_terminals_stay_explicit_residual() {
    for sql in [
        "SELECT a, COUNT(*) AS n FROM t GROUP BY a",
        "SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 LIMIT 1",
        "SELECT a AS a_out, COUNT(*) OVER () AS n FROM t",
        "SELECT a AS a_out FROM t UNION ALL SELECT a AS a_out FROM t",
    ] {
        let bundle = analyze(&[sql], "postgresql");
        let proof = physical_terminal_outcome_vectors_plan(
            &bundle,
            &[goal(&bundle, "task-169-0", 0)],
            &[snapshot()],
        );
        assert!(
            matches!(
                proof,
                PhysicalTerminalOutcomeVectorProof::Residual { ref reason } if !reason.is_empty()
            ),
            "{sql}: non-row-filtering terminal must stay Residual, got {proof:?}"
        );
        let document: serde_json::Value =
            serde_json::from_str(&to_physical_terminal_outcome_vectors_json(&bundle, &proof))
                .unwrap();
        assert_eq!(document["status"], "residual");
        assert_eq!(document["terminals"], serde_json::json!([]));
        assert_eq!(document["rows"], serde_json::json!([]));
    }
}

#[test]
fn independent_duckdb_oracle_attests_the_same_per_row_or_truths() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE t(a INTEGER, b INTEGER);
         INSERT INTO t VALUES (1,0),(-1,1),(-1,0),(NULL,0),(1,NULL),(-1,1);",
    )
    .unwrap();
    let actual = db
        .prepare(
            "SELECT CASE WHEN a > 0 OR b > 0 THEN 'true' WHEN NOT (a > 0 OR b > 0) THEN 'false' ELSE 'unknown' END FROM t",
        )
        .unwrap()
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        actual,
        vec!["true", "true", "false", "unknown", "true", "true"]
    );

    let bundle = analyze(&[T_OR], "duckdb");
    let id = layer_id(&bundle, "task-169-0");
    let proof = physical_terminal_outcome_vectors_plan(
        &bundle,
        &[goal(&bundle, "task-169-0", 4)],
        &[snapshot()],
    );
    let PhysicalTerminalOutcomeVectorProof::Exact(vectors) = proof else {
        panic!("expected exact OR vectors");
    };
    let emitted = vectors
        .rows()
        .iter()
        .map(|row| truth_for(row, &id).truth().as_str().to_string())
        .collect::<Vec<_>>();
    assert_eq!(emitted, actual);
}

#[test]
fn sidecar_is_opt_in_and_root_document_is_byte_identical() {
    let bundle = analyze(&[T_OR], "postgresql");
    let goals = [goal(&bundle, "task-169-0", 4)];
    let before = to_bundle_json(&bundle);
    let proof = physical_terminal_outcome_vectors_plan(&bundle, &goals, &[snapshot()]);
    let sidecar = to_physical_terminal_outcome_vectors_json(&bundle, &proof);
    assert_eq!(before, to_bundle_json(&bundle));
    assert!(!before.contains("physical_terminal_outcome_vectors"));
    assert_eq!(
        sidecar,
        to_physical_terminal_outcome_vectors_json(&bundle, &proof)
    );
    let document: serde_json::Value = serde_json::from_str(&sidecar).unwrap();
    assert_eq!(document["kind"], "physical_terminal_outcome_vectors");
    assert_eq!(document["status"], "exact");
    assert_eq!(document["protocol_version"], env!("CARGO_PKG_VERSION"));
    assert!(document.get("reason").is_some());
    assert!(document["reason"].is_null());
    assert_eq!(document["rows"].as_array().unwrap().len(), 6);
}

#[test]
fn impossible_and_absence_and_residual_never_emit_partial_cells() {
    // A requested-row deficit on a fixed complete source is Impossible.
    let bundle = analyze(&[T_OR], "postgresql");
    let goals = [goal(&bundle, "task-169-0", 5)];
    let proof = physical_terminal_outcome_vectors_plan(&bundle, &goals, &[snapshot()]);
    assert!(matches!(
        proof,
        PhysicalTerminalOutcomeVectorProof::Impossible { ref reason }
            if reason == "requested_rows_unreachable"
    ));
    let document: serde_json::Value =
        serde_json::from_str(&to_physical_terminal_outcome_vectors_json(&bundle, &proof)).unwrap();
    assert_eq!(document["status"], "impossible");
    assert_eq!(document["reason"], "requested_rows_unreachable");
    assert_eq!(document["terminals"], serde_json::json!([]));
    assert_eq!(document["rows"], serde_json::json!([]));

    // A closed-world empty source with zero requested rows is ProvenAbsent, not Impossible.
    let empty = analyze(&[T_OR], "postgresql");
    let empty_goals = [goal(&empty, "task-169-0", 0)];
    let proof = physical_terminal_outcome_vectors_plan(&empty, &empty_goals, &[empty_snapshot()]);
    let PhysicalTerminalOutcomeVectorProof::Exact(vectors) = proof else {
        panic!("empty snapshot with zero rows must be exact absence, got {proof:?}");
    };
    let id = layer_id(&empty, "task-169-0");
    assert_eq!(
        terminal(&vectors, &id).availability(),
        &TerminalAvailability::ProvenAbsent {
            reason: TerminalAbsenceReason::ClosedWorldEmptySource
        }
    );
    assert!(vectors.rows().is_empty());

    // An opaque predicate cannot be evaluated into fabricated FALSE cells.
    let opaque = analyze(&[T_OPAQUE], "postgresql");
    let opaque_goals = [goal(&opaque, "task-169-0", 4)];
    let proof = physical_terminal_outcome_vectors_plan(&opaque, &opaque_goals, &[snapshot()]);
    assert!(matches!(
        proof,
        PhysicalTerminalOutcomeVectorProof::Residual { ref reason }
            if reason == "terminal_boolean_witness_not_exact"
    ));
    let document: serde_json::Value =
        serde_json::from_str(&to_physical_terminal_outcome_vectors_json(&opaque, &proof)).unwrap();
    assert_eq!(document["status"], "residual");
    assert!(document["reason"]
        .as_str()
        .is_some_and(|reason| !reason.is_empty()));
    assert_eq!(document["terminals"], serde_json::json!([]));
    assert_eq!(document["rows"], serde_json::json!([]));
}

fn assert_residual_without_cells(
    bundle: &AnalysisBundle,
    goals: &[OutcomeGoal],
    snapshot: &PhysicalWriteState,
    expected: &str,
) {
    let proof =
        physical_terminal_outcome_vectors_plan(bundle, goals, std::slice::from_ref(snapshot));
    let PhysicalTerminalOutcomeVectorProof::Residual { ref reason } = proof else {
        panic!("expected residual {expected}, got {proof:?}");
    };
    assert_eq!(reason, expected);
    let document: serde_json::Value =
        serde_json::from_str(&to_physical_terminal_outcome_vectors_json(bundle, &proof)).unwrap();
    assert_eq!(document["status"], "residual");
    assert_eq!(document["reason"], expected);
    assert_eq!(document["terminals"], serde_json::json!([]));
    assert_eq!(document["rows"], serde_json::json!([]));
}

#[test]
fn a_surplus_requested_count_is_a_stable_residual_never_impossible() {
    // The complete source yields four present occurrences; asking for fewer is
    // not an impossibility claim, it is an exactness failure.
    let bundle = analyze(&[T_OR], "postgresql");
    let goals = [goal(&bundle, "task-169-0", 3)];
    assert_residual_without_cells(
        &bundle,
        &goals,
        &snapshot(),
        "requested_rows_below_present_occurrences",
    );
}

#[test]
fn join_and_cte_terminals_fail_closed_with_a_stable_reason() {
    let join = "SELECT t.a AS a_out, u.b AS b_out FROM t JOIN t AS u ON t.a = u.a WHERE t.a > 0";
    let bundle = analyze(&[join], "postgresql");
    let goals = [goal(&bundle, "task-169-0", 0)];
    assert_residual_without_cells(
        &bundle,
        &goals,
        &snapshot(),
        "terminal_query_not_single_source_row_filter",
    );

    let cte = "WITH c AS (SELECT a, b FROM t) SELECT a AS a_out, b AS b_out FROM c WHERE a > 0";
    let bundle = analyze(&[cte], "postgresql");
    let goals = [goal(&bundle, "task-169-0", 0)];
    assert_residual_without_cells(
        &bundle,
        &goals,
        &snapshot(),
        "terminal_query_not_single_source_row_filter",
    );
}

#[test]
fn a_mismatched_snapshot_relation_fails_closed() {
    let bundle = analyze(&[T_OR], "postgresql");
    let goals = [goal(&bundle, "task-169-0", 4)];
    let mismatched = snapshot_named("u", vec![physical_row(Some(1), Some(0))]);
    assert_residual_without_cells(
        &bundle,
        &goals,
        &mismatched,
        "terminal_query_source_mismatch",
    );
}

#[test]
fn unsupported_and_out_of_i64_source_scalars_fail_closed() {
    let bundle = analyze(&[T_A], "postgresql");
    let goals = [goal(&bundle, "task-169-0", 1)];

    let boolean = snapshot_named(
        "t",
        vec![row_with(
            LiteralValue::Boolean(true),
            LiteralValue::Number("0".to_string()),
        )],
    );
    assert_residual_without_cells(&bundle, &goals, &boolean, "unsupported_source_scalar");

    let out_of_i64 = snapshot_named(
        "t",
        vec![row_with(
            LiteralValue::Number("9223372036854775808".to_string()),
            LiteralValue::Number("0".to_string()),
        )],
    );
    assert_residual_without_cells(&bundle, &goals, &out_of_i64, "unsupported_source_scalar");
}

#[test]
fn decimal_output_values_are_classified_as_decimal_not_integer() {
    let bundle = analyze(&[T_A], "postgresql");
    let goals = [goal(&bundle, "task-169-0", 1)];
    let decimal_output = snapshot_named(
        "t",
        vec![row_with(
            LiteralValue::Number("1".to_string()),
            LiteralValue::Number("1.5".to_string()),
        )],
    );
    let proof = physical_terminal_outcome_vectors_plan(&bundle, &goals, &[decimal_output]);
    let PhysicalTerminalOutcomeVectorProof::Exact(vectors) = proof else {
        panic!("expected exact decimal output domains, got {proof:?}");
    };
    let id = layer_id(&bundle, "task-169-0");
    let summary = terminal(&vectors, &id);

    let output_domain = |name: &str| {
        summary
            .output_domains()
            .iter()
            .find(|domain| domain.column().relation().is_none() && domain.column().name() == name)
            .unwrap_or_else(|| panic!("missing output domain {name}"))
    };
    let ValueDomain::Set(b_out) = output_domain("b_out").domain() else {
        panic!("expected an inclusion set for b_out");
    };
    assert_eq!(b_out.mode(), SetMode::Include);
    let [literal] = b_out.values() else {
        panic!("expected exactly one b_out literal, got {b_out:?}");
    };
    assert_eq!(literal.literal_type(), LiteralType::Decimal);
    assert_eq!(literal.value(), &LiteralValue::Number("1.5".to_string()));

    let ValueDomain::Set(a_out) = output_domain("a_out").domain() else {
        panic!("expected an inclusion set for a_out");
    };
    assert_eq!(
        a_out
            .values()
            .iter()
            .map(|literal| literal.literal_type())
            .collect::<Vec<_>>(),
        vec![LiteralType::Integer]
    );
}

#[test]
fn decimal_predicate_source_values_fail_closed() {
    let bundle = analyze(&[T_A], "postgresql");
    let goals = [goal(&bundle, "task-169-0", 1)];
    let decimal_predicate = snapshot_named(
        "t",
        vec![row_with(
            LiteralValue::Number("1.5".to_string()),
            LiteralValue::Number("0".to_string()),
        )],
    );
    assert_residual_without_cells(
        &bundle,
        &goals,
        &decimal_predicate,
        "unsupported_source_scalar",
    );
}
