//! Deterministic project-wide terminal snapshot sidecar serialization (TASK-172).
//!
//! Only an already evaluated canonical project plan is serialized. The protocol
//! root document and the active `protocol.schema.json` contract are unchanged;
//! this is an opt-in evidence sidecar with
//! `kind: "physical_project_terminal_snapshots"`.

use super::joint_terminals::{exact_scalar, row_to_value};
use super::*;
use crate::physical_realization::{
    PhysicalProjectTerminalMembership, PhysicalProjectTerminalSnapshot,
    PhysicalProjectTerminalSnapshotProof,
};

fn number_value(value: i128) -> Value {
    literal_value_to_value(&LiteralValue::Number(value.to_string()))
}

fn row_membership_to_value(row: &crate::physical_realization::ProjectRowMembership) -> Value {
    json!({
        "row_id": row.row_id(),
        "truth": row.truth().as_str(),
    })
}

fn group_membership_to_value(group: &crate::physical_realization::ProjectGroupMembership) -> Value {
    json!({
        "key": group.key().map_or(Value::Null, number_value),
        "source_row_ids": group.source_row_ids(),
        "having_truth": group.having_truth().map(|truth| truth.as_str()),
        "survives": group.survives(),
    })
}

fn set_branch_to_value(branch: &crate::physical_realization::ProjectSetBranchMembership) -> Value {
    json!({
        "source": branch.source(),
        "selected_row_ids": branch.selected_row_ids(),
        "false_row_ids": branch.false_row_ids(),
        "unknown_row_ids": branch.unknown_row_ids(),
        "page_rejected_row_ids": branch.page_rejected_row_ids(),
    })
}

fn set_tuple_to_value(tuple: &crate::physical_realization::ProjectSetTupleMembership) -> Value {
    json!({
        "values": tuple
            .values()
            .iter()
            .map(|value| value.map_or(Value::Null, number_value))
            .collect::<Vec<_>>(),
        "output_count": tuple.output_count(),
    })
}

fn membership_to_value(membership: &PhysicalProjectTerminalMembership) -> Value {
    match membership {
        PhysicalProjectTerminalMembership::RowFilter { rows } => json!({
            "kind": "row_filter",
            "rows": rows.iter().map(row_membership_to_value).collect::<Vec<_>>(),
        }),
        PhysicalProjectTerminalMembership::Grouped { groups } => json!({
            "kind": "grouped",
            "groups": groups.iter().map(group_membership_to_value).collect::<Vec<_>>(),
        }),
        PhysicalProjectTerminalMembership::Window {
            source_row_ids,
            terminal_row_ids,
            rejected_row_ids,
        } => json!({
            "kind": "window",
            "source_row_ids": source_row_ids,
            "terminal_row_ids": terminal_row_ids,
            "rejected_row_ids": rejected_row_ids,
        }),
        PhysicalProjectTerminalMembership::Set { branches, tuples } => json!({
            "kind": "set",
            "branches": branches.iter().map(set_branch_to_value).collect::<Vec<_>>(),
            "tuples": tuples.iter().map(set_tuple_to_value).collect::<Vec<_>>(),
        }),
    }
}

fn terminal_to_value(terminal: &PhysicalProjectTerminalSnapshot) -> Value {
    json!({
        "terminal_id": terminal.terminal_id(),
        "shape": terminal.shape().as_str(),
        "source_relations": terminal.source_relations(),
        "output_columns": terminal.output_columns(),
        "output_domains": terminal
            .output_domains()
            .iter()
            .map(column_domain_to_value)
            .collect::<Vec<_>>(),
        "terminal": terminal
            .terminal()
            .iter()
            .map(row_to_value)
            .collect::<Vec<_>>(),
        "membership": membership_to_value(terminal.membership()),
    })
}

fn source_to_value(state: &crate::physical_realization::PhysicalWriteState) -> Value {
    json!({
        "relation": state.relation(),
        "rows": state
            .rows()
            .iter()
            .enumerate()
            .map(|(ordinal, row)| json!({
                "row_id": format!("{}#{ordinal}", state.relation()),
                "values": row.values()
                    .iter()
                    .map(|(column, value)| (column.clone(), exact_scalar(value)))
                    .collect::<BTreeMap<_, _>>(),
            }))
            .collect::<Vec<_>>(),
    })
}

/// Status-dependent sidecar fields, kept named so they cannot be transposed.
struct SidecarFields {
    status: &'static str,
    sources: Vec<Value>,
    terminals: Vec<Value>,
    reason: Value,
    terminal_id: Value,
}

/// Emit the opt-in project-wide terminal snapshot sidecar.
///
/// Exact proofs carry the complete source snapshots, every exact terminal's
/// full bag, aligned typed domains and shape-specific membership. `Impossible`
/// and `Residual` emit only their classification, reason and optional terminal
/// identity; they never contain fabricated sources or terminal rows.
pub fn to_physical_project_terminal_snapshots_json(
    bundle: &AnalysisBundle,
    proof: &PhysicalProjectTerminalSnapshotProof,
) -> String {
    let fields = match proof {
        PhysicalProjectTerminalSnapshotProof::Exact(exact) => SidecarFields {
            status: "exact",
            sources: exact.sources().iter().map(source_to_value).collect(),
            terminals: exact.terminals().iter().map(terminal_to_value).collect(),
            reason: Value::Null,
            terminal_id: Value::Null,
        },
        PhysicalProjectTerminalSnapshotProof::Impossible {
            reason,
            terminal_id,
        } => SidecarFields {
            status: "impossible",
            sources: Vec::new(),
            terminals: Vec::new(),
            reason: json!(reason),
            terminal_id: terminal_id.as_deref().map_or(Value::Null, |id| json!(id)),
        },
        PhysicalProjectTerminalSnapshotProof::Residual {
            reason,
            terminal_id,
        } => SidecarFields {
            status: "residual",
            sources: Vec::new(),
            terminals: Vec::new(),
            reason: json!(reason),
            terminal_id: terminal_id.as_deref().map_or(Value::Null, |id| json!(id)),
        },
    };
    json!({
        "protocol_version": bundle.protocol_version(),
        "kind": "physical_project_terminal_snapshots",
        "status": fields.status,
        "sources": fields.sources,
        "terminals": fields.terminals,
        "reason": fields.reason,
        "terminal_id": fields.terminal_id,
    })
    .to_string()
}
