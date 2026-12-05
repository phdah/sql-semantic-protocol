//! Shared frozen-case input builders for the TASK-172 project-snapshot suites.
//!
//! The SQL, schema, requested rows and physical snapshots all come from the
//! frozen matrix so the project, DuckDB, dialect and adapter targets cannot
//! drift apart.

use serde_json::Value;
use sql_semantic_protocol::{
    physical_project_terminal_snapshot_plan, to_physical_project_terminal_snapshots_json,
    AnalysisBundle, ConfiguredInputAnalysisError, OutcomeGoal,
    PhysicalProjectTerminalSnapshotProof, PhysicalProjectTerminalSnapshots,
};

use crate::layer::layer_id;
use crate::task_172;
use crate::task_172_freeze;

/// Analyze one frozen case/oracle under one dialect.
pub fn try_bundle_for(
    node: &Value,
    dialect: &str,
    prefix: &str,
) -> Result<AnalysisBundle, ConfiguredInputAnalysisError> {
    let sql = task_172_freeze::sqls(node);
    let sql = sql.iter().map(String::as_str).collect::<Vec<_>>();
    let declared = task_172_freeze::relation_columns(node);
    let column_refs = declared
        .iter()
        .map(|(_, columns)| {
            columns
                .iter()
                .map(|(column, sql_type)| (column.as_str(), sql_type.as_str()))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let relations = declared
        .iter()
        .zip(&column_refs)
        .map(|((relation, _), columns)| (relation.as_str(), columns.as_slice()))
        .collect::<Vec<_>>();
    task_172::analyze_with_prefix(&sql, dialect, &relations, prefix)
}

/// Analyze one frozen case/oracle under one dialect, panicking on failure.
pub fn bundle_for(node: &Value, dialect: &str, prefix: &str) -> AnalysisBundle {
    try_bundle_for(node, dialect, prefix)
        .unwrap_or_else(|error| panic!("{dialect}: frozen fixture must analyze: {error}"))
}

/// Typed exact-row goals for the frozen terminals.
pub fn goals(node: &Value, bundle: &AnalysisBundle) -> Vec<OutcomeGoal> {
    let ids = task_172_freeze::input_ids(node);
    let rows = task_172_freeze::requested_rows(node);
    ids.iter()
        .zip(rows)
        .map(|(id, rows)| {
            OutcomeGoal::new(layer_id(bundle, id), Some(rows), None, Vec::new())
                .expect("valid outcome goal")
        })
        .collect()
}

/// Evaluate the frozen project plan.
pub fn plan(
    node: &Value,
    dialect: &str,
    prefix: &str,
) -> (AnalysisBundle, PhysicalProjectTerminalSnapshotProof) {
    let bundle = bundle_for(node, dialect, prefix);
    let proof = physical_project_terminal_snapshot_plan(
        &bundle,
        &goals(node, &bundle),
        &task_172_freeze::snapshots(node),
    );
    (bundle, proof)
}

/// Evaluate the frozen project plan and emit its deterministic sidecar.
pub fn sidecar(node: &Value, dialect: &str, prefix: &str) -> String {
    let (bundle, proof) = plan(node, dialect, prefix);
    to_physical_project_terminal_snapshots_json(&bundle, &proof)
}

/// Unwrap an exact project proof.
pub fn exact(proof: PhysicalProjectTerminalSnapshotProof) -> PhysicalProjectTerminalSnapshots {
    match proof {
        PhysicalProjectTerminalSnapshotProof::Exact(exact) => exact,
        other => panic!("expected exact project snapshots, got {other:?}"),
    }
}
