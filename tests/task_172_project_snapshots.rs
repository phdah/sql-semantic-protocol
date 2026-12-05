//! TASK-172: project-wide positive and negative terminal snapshots.
//!
//! Expected SQL, complete source bags, terminal bags, typed domains and
//! membership are authored by hand in `docs/task-172-acceptance-freeze.json`,
//! never reconstructed from the implementation.

#[path = "common/domain_assert.rs"]
pub mod domain_assert;
#[path = "common/layer.rs"]
pub mod layer;
#[path = "common/schema.rs"]
pub mod schema_validator;
#[path = "common/task_172.rs"]
pub mod task_172;
#[path = "common/task_172_freeze.rs"]
pub mod task_172_freeze;
#[path = "common/task_172_input.rs"]
pub mod task_172_input;

use std::collections::BTreeMap;

use domain_assert::assert_domains;
use schema_validator::SchemaValidator;
use serde_json::{json, Value};
use sql_semantic_protocol::{
    physical_project_terminal_snapshot_plan, to_bundle_json,
    to_physical_project_terminal_snapshots_json, ColumnDomain, LiteralValue, OutcomeGoal,
    PhysicalProjectTerminalMembership, PhysicalProjectTerminalSnapshot,
    PhysicalProjectTerminalSnapshotProof, PhysicalProjectTerminalSnapshots, PhysicalWriteRow,
    PhysicalWriteState, SqlTruth, PROTOCOL_VERSION,
};
use task_172_freeze::{case, freeze, literal, oracle, snapshots, terminals};

fn output_column_key(domain: &ColumnDomain) -> String {
    domain.column().name().to_string()
}

fn row_key(row: &BTreeMap<String, LiteralValue>) -> Vec<(String, String)> {
    row.iter()
        .map(|(column, value)| (column.clone(), format!("{value:?}")))
        .collect()
}

fn sorted_bag(rows: &[BTreeMap<String, LiteralValue>]) -> Vec<Vec<(String, String)>> {
    let mut bag = rows.iter().map(row_key).collect::<Vec<_>>();
    bag.sort();
    bag
}

fn frozen_bag(terminal: &Value) -> Vec<BTreeMap<String, LiteralValue>> {
    terminal["terminal_bag"]
        .as_array()
        .expect("frozen terminal bag")
        .iter()
        .map(|row| {
            row.as_object()
                .expect("frozen terminal row")
                .iter()
                .map(|(column, value)| (column.clone(), literal(value)))
                .collect()
        })
        .collect()
}

fn exact_scalar_json(value: &Value) -> Value {
    match value {
        Value::Null => json!({"kind": "null"}),
        Value::Number(number) => json!({"kind": "number", "lexical": number.to_string()}),
        Value::String(text) => json!({"kind": "text", "value": text}),
        Value::Bool(flag) => json!({"kind": "boolean", "value": flag}),
        other => panic!("unsupported frozen scalar {other}"),
    }
}

fn frozen_values(value: &Value) -> Value {
    Value::Object(
        value
            .as_object()
            .expect("frozen row")
            .iter()
            .filter(|(column, _)| column.as_str() != "row_id")
            .map(|(column, value)| (column.clone(), exact_scalar_json(value)))
            .collect(),
    )
}

fn assert_sidecar_sources(document: &Value, node: &Value, label: &str) {
    let relations = task_172_freeze::source_relations(node);
    let sources = document["sources"].as_array().expect("sidecar sources");
    assert_eq!(
        sources.len(),
        relations.len(),
        "{label}: sidecar source set"
    );
    for (source, relation) in sources.iter().zip(&relations) {
        assert_eq!(source["relation"], *relation, "{label}: sidecar relation");
        let frozen_rows = node["source_snapshots"][relation]
            .as_array()
            .expect("frozen source rows");
        let rows = source["rows"].as_array().expect("sidecar source rows");
        assert_eq!(rows.len(), frozen_rows.len(), "{label}/{relation}: rows");
        for (row, frozen) in rows.iter().zip(frozen_rows) {
            assert_eq!(
                row["row_id"], frozen["row_id"],
                "{label}/{relation}: source row identity"
            );
            assert_eq!(
                row["values"],
                frozen_values(frozen),
                "{label}/{relation}: source row values"
            );
        }
    }
}

fn assert_sidecar_membership(actual: &Value, frozen: &Value, label: &str) {
    assert_eq!(
        actual["kind"], frozen["kind"],
        "{label}: sidecar membership kind"
    );
    match frozen["kind"].as_str().expect("membership kind") {
        "row_filter" => {
            let actual = actual["rows"].as_array().expect("sidecar truth rows");
            let frozen = frozen["rows"].as_array().expect("frozen truth rows");
            assert_eq!(actual.len(), frozen.len(), "{label}: sidecar truth rows");
            for (row, frozen) in actual.iter().zip(frozen) {
                assert_eq!(row["row_id"], frozen["row_id"], "{label}: row id");
                assert_eq!(row["truth"], frozen["truth"], "{label}: truth");
            }
        }
        "grouped" => {
            let actual = actual["groups"].as_array().expect("sidecar groups");
            let frozen = frozen["groups"].as_array().expect("frozen groups");
            assert_eq!(actual.len(), frozen.len(), "{label}: sidecar groups");
            for (group, frozen) in actual.iter().zip(frozen) {
                assert_eq!(group["key"], frozen["key"], "{label}: group key");
                assert_eq!(
                    group["source_row_ids"], frozen["source_row_ids"],
                    "{label}: group source rows"
                );
                assert_eq!(
                    group["having_truth"], frozen["having_truth"],
                    "{label}: having truth"
                );
                assert_eq!(group["survives"], frozen["survives"], "{label}: survives");
            }
        }
        "window" => {
            for key in ["source_row_ids", "terminal_row_ids", "rejected_row_ids"] {
                assert_eq!(actual[key], frozen[key], "{label}: {key}");
            }
        }
        "set" => {
            let actual_branches = actual["branches"].as_array().expect("sidecar branches");
            let frozen_branches = frozen["branches"].as_array().expect("frozen branches");
            assert_eq!(
                actual_branches.len(),
                frozen_branches.len(),
                "{label}: sidecar branches"
            );
            for (branch, frozen) in actual_branches.iter().zip(frozen_branches) {
                assert_eq!(branch["source"], frozen["source"], "{label}: branch");
                for key in [
                    "selected_row_ids",
                    "false_row_ids",
                    "unknown_row_ids",
                    "page_rejected_row_ids",
                ] {
                    assert_eq!(branch[key], frozen[key], "{label}: branch {key}");
                }
            }
            let actual_tuples = actual["tuples"].as_array().expect("sidecar tuples");
            let frozen_tuples = frozen["tuples"].as_array().expect("frozen tuples");
            assert_eq!(
                actual_tuples.len(),
                frozen_tuples.len(),
                "{label}: sidecar tuples"
            );
            for (tuple, frozen) in actual_tuples.iter().zip(frozen_tuples) {
                assert_eq!(tuple["values"], frozen["values"], "{label}: tuple values");
                assert_eq!(
                    tuple["output_count"], frozen["output_count"],
                    "{label}: tuple count"
                );
            }
        }
        other => panic!("{label}: unsupported sidecar membership {other}"),
    }
}

fn assert_sidecar_terminals(
    document: &Value,
    bundle: &sql_semantic_protocol::AnalysisBundle,
    node: &Value,
    label: &str,
) {
    let sidecar_terminals = document["terminals"].as_array().expect("sidecar terminals");
    let frozen_terminals = terminals(node);
    assert_eq!(
        sidecar_terminals.len(),
        frozen_terminals.len(),
        "{label}: sidecar terminal count"
    );
    let by_id = sidecar_terminals
        .iter()
        .map(|terminal| {
            (
                terminal["terminal_id"]
                    .as_str()
                    .expect("sidecar terminal id")
                    .to_string(),
                terminal,
            )
        })
        .collect::<BTreeMap<_, _>>();
    for frozen in frozen_terminals {
        let input_id = frozen["input_id"].as_str().expect("input id");
        let expected_id = layer::layer_id(bundle, input_id);
        let terminal = by_id
            .get(&expected_id)
            .unwrap_or_else(|| panic!("{label}: missing sidecar terminal {input_id}"));
        assert_eq!(terminal["shape"], frozen["shape"], "{label}: shape");
        assert_eq!(
            terminal["source_relations"], frozen["source_relations"],
            "{label}: source relations"
        );
        assert_eq!(
            terminal["output_columns"], frozen["output_columns"],
            "{label}: output columns"
        );
        let expected_bag = frozen["terminal_bag"]
            .as_array()
            .expect("frozen terminal bag")
            .iter()
            .map(frozen_values)
            .collect::<Vec<_>>();
        assert_eq!(
            terminal["terminal"],
            Value::Array(expected_bag),
            "{label}: complete terminal bag"
        );
        assert_sidecar_membership(
            &terminal["membership"],
            &frozen["membership"],
            &format!("{label}/{input_id}"),
        );
    }
}

fn assert_source_snapshots(exact: &PhysicalProjectTerminalSnapshots, node: &Value, label: &str) {
    let expected_relations = task_172_freeze::source_relations(node);
    let actual_relations = exact
        .sources()
        .iter()
        .map(|source| source.relation().to_string())
        .collect::<Vec<_>>();
    assert_eq!(actual_relations, expected_relations, "{label}: source set");
    for source in exact.sources() {
        let relation = source.relation();
        let frozen_rows = node["source_snapshots"][relation]
            .as_array()
            .expect("frozen source rows");
        assert_eq!(
            source.rows().len(),
            frozen_rows.len(),
            "{label}/{relation}: source row count"
        );
        for (row, frozen) in source.rows().iter().zip(frozen_rows) {
            let expected = frozen
                .as_object()
                .expect("frozen row")
                .iter()
                .filter(|(column, _)| column.as_str() != "row_id")
                .map(|(column, value)| (column.clone(), literal(value)))
                .collect::<BTreeMap<_, _>>();
            assert_eq!(row.values(), &expected, "{label}/{relation}: source row");
        }
    }
}

fn assert_terminal(actual: &PhysicalProjectTerminalSnapshot, frozen: &Value, label: &str) {
    assert_eq!(
        actual.shape().as_str(),
        frozen["shape"].as_str().expect("frozen shape"),
        "{label}: shape"
    );
    let expected_sources = frozen["source_relations"]
        .as_array()
        .expect("frozen source relations")
        .iter()
        .map(|relation| relation.as_str().expect("relation").to_string())
        .collect::<Vec<_>>();
    assert_eq!(
        actual.source_relations(),
        expected_sources,
        "{label}: terminal source relations"
    );
    let expected_columns = frozen["output_columns"]
        .as_array()
        .expect("frozen output columns")
        .iter()
        .map(|column| column.as_str().expect("column").to_string())
        .collect::<Vec<_>>();
    assert_eq!(
        actual.output_columns(),
        expected_columns,
        "{label}: columns"
    );
    assert_domains(
        actual.output_domains(),
        &frozen["typed_output_domains"],
        &format!("{label}: output domains"),
        output_column_key,
        literal,
    );
    assert_eq!(
        sorted_bag(actual.terminal()),
        sorted_bag(&frozen_bag(frozen)),
        "{label}: complete terminal bag and multiplicity"
    );
    assert_membership(actual.membership(), &frozen["membership"], label);
    let present = frozen["present_rows"].as_u64().expect("present rows");
    match actual.membership() {
        PhysicalProjectTerminalMembership::RowFilter { rows } => {
            let truth = rows
                .iter()
                .filter(|row| row.truth() == SqlTruth::True)
                .count() as u64;
            assert_eq!(truth, present, "{label}: present row count");
        }
        PhysicalProjectTerminalMembership::Window {
            terminal_row_ids, ..
        } => assert_eq!(
            terminal_row_ids.len() as u64,
            present,
            "{label}: present row count"
        ),
        PhysicalProjectTerminalMembership::Grouped { .. }
        | PhysicalProjectTerminalMembership::Set { .. } => assert_eq!(
            actual.terminal().len() as u64,
            present,
            "{label}: present row count"
        ),
    }
}

fn assert_membership(membership: &PhysicalProjectTerminalMembership, frozen: &Value, label: &str) {
    assert_eq!(
        membership.shape().as_str(),
        frozen["kind"].as_str().expect("membership kind"),
        "{label}: membership kind"
    );
    match (membership, frozen["kind"].as_str().unwrap()) {
        (PhysicalProjectTerminalMembership::RowFilter { rows }, "row_filter") => {
            let expected = frozen["rows"].as_array().expect("frozen rows");
            assert_eq!(rows.len(), expected.len(), "{label}: truth rows");
            for (row, expected) in rows.iter().zip(expected) {
                assert_eq!(row.row_id(), expected["row_id"].as_str().unwrap());
                assert_eq!(row.truth().as_str(), expected["truth"].as_str().unwrap());
            }
        }
        (PhysicalProjectTerminalMembership::Grouped { groups }, "grouped") => {
            let expected = frozen["groups"].as_array().expect("frozen groups");
            assert_eq!(groups.len(), expected.len(), "{label}: groups");
            for (group, expected) in groups.iter().zip(expected) {
                assert_eq!(
                    group.key(),
                    expected["key"].as_i64().map(|value| value as i128),
                    "{label}: group key"
                );
                assert_eq!(
                    group.source_row_ids(),
                    expected["source_row_ids"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|id| id.as_str().unwrap().to_string())
                        .collect::<Vec<_>>(),
                    "{label}: group source rows"
                );
                assert_eq!(
                    group.having_truth().map(SqlTruth::as_str),
                    expected["having_truth"].as_str(),
                    "{label}: having truth"
                );
                assert_eq!(
                    group.survives(),
                    expected["survives"].as_bool().unwrap(),
                    "{label}: survives"
                );
            }
        }
        (PhysicalProjectTerminalMembership::Window { .. }, "window") => {
            let PhysicalProjectTerminalMembership::Window {
                source_row_ids,
                terminal_row_ids,
                rejected_row_ids,
            } = membership
            else {
                unreachable!()
            };
            for (actual, key) in [
                (source_row_ids, "source_row_ids"),
                (terminal_row_ids, "terminal_row_ids"),
                (rejected_row_ids, "rejected_row_ids"),
            ] {
                assert_eq!(
                    actual,
                    &frozen[key]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|id| id.as_str().unwrap().to_string())
                        .collect::<Vec<_>>(),
                    "{label}: {key}"
                );
            }
        }
        (PhysicalProjectTerminalMembership::Set { branches, tuples }, "set") => {
            let expected_branches = frozen["branches"].as_array().expect("frozen branches");
            assert_eq!(branches.len(), expected_branches.len(), "{label}: branches");
            for (branch, expected) in branches.iter().zip(expected_branches) {
                assert_eq!(branch.source(), expected["source"].as_str().unwrap());
                for (actual, key) in [
                    (branch.selected_row_ids(), "selected_row_ids"),
                    (branch.false_row_ids(), "false_row_ids"),
                    (branch.unknown_row_ids(), "unknown_row_ids"),
                    (branch.page_rejected_row_ids(), "page_rejected_row_ids"),
                ] {
                    assert_eq!(
                        actual,
                        expected[key]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|id| id.as_str().unwrap().to_string())
                            .collect::<Vec<_>>(),
                        "{label}: {key}"
                    );
                }
            }
            let expected_tuples = frozen["tuples"].as_array().expect("frozen tuples");
            assert_eq!(tuples.len(), expected_tuples.len(), "{label}: tuples");
            for (tuple, expected) in tuples.iter().zip(expected_tuples) {
                assert_eq!(
                    tuple.values(),
                    expected["values"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|value| value.as_i64().map(|value| value as i128))
                        .collect::<Vec<_>>(),
                    "{label}: tuple values"
                );
                assert_eq!(
                    tuple.output_count(),
                    expected["output_count"].as_u64().unwrap(),
                    "{label}: tuple count"
                );
            }
        }
        (_, other) => panic!("{label}: unsupported membership {other}"),
    }
}

fn validate_sidecar(document: &Value) {
    let sidecar_schema: Value = serde_json::from_str(include_str!(
        "../schema/project-terminal-snapshots.schema.json"
    ))
    .expect("valid project snapshot schema");
    let legacy: Value = serde_json::from_str(include_str!("../schema/protocol-v0.schema.json"))
        .expect("valid legacy domain schema");
    let validator = SchemaValidator::new(
        sidecar_schema,
        vec![("schema/protocol-v0.schema.json".to_string(), legacy)],
    );
    validator
        .validate(document)
        .unwrap_or_else(|error| panic!("sidecar violates its schema: {error}"));
}

fn assert_exact_node(node: &Value, prefix: &str, label: &str) {
    let (bundle, proof) = task_172_input::plan(node, "postgresql", prefix);
    let document: Value = serde_json::from_str(&to_physical_project_terminal_snapshots_json(
        &bundle, &proof,
    ))
    .expect("valid sidecar JSON");
    assert_eq!(document["kind"], "physical_project_terminal_snapshots");
    assert_eq!(document["status"], "exact", "{label}");
    assert_eq!(document["protocol_version"], env!("CARGO_PKG_VERSION"));
    assert!(document["reason"].is_null());
    assert!(document["terminal_id"].is_null());
    assert_sidecar_sources(&document, node, label);
    let exact = task_172_input::exact(proof);
    assert_source_snapshots(&exact, node, label);
    assert_sidecar_terminals(&document, &bundle, node, label);
    let frozen_terminals = terminals(node);
    assert_eq!(exact.terminals().len(), frozen_terminals.len(), "{label}");
    for frozen_terminal in frozen_terminals {
        let input_id = frozen_terminal["input_id"].as_str().expect("input id");
        let expected_id = layer::layer_id(&bundle, input_id);
        let actual = exact
            .terminals()
            .iter()
            .find(|terminal| terminal.terminal_id() == expected_id)
            .unwrap_or_else(|| panic!("{label}: missing terminal {input_id}"));
        assert_terminal(
            actual,
            frozen_terminal,
            &format!(
                "{label}/{}",
                frozen_terminal["label"].as_str().expect("label")
            ),
        );
    }
    validate_sidecar(&document);
}

#[test]
fn frozen_positive_cases_reproduce_sources_terminals_domains_and_sidecar() {
    let freeze = freeze();
    for (id, prefix) in [
        ("86-C172-P-complementary", "task-172-complementary"),
        ("86-C172-P-grouped", "task-172-grouped"),
        ("86-C172-P-window", "task-172-window"),
        ("86-C172-P-set", "task-172-set"),
    ] {
        assert_exact_node(case(&freeze, id), prefix, id);
    }
}

#[test]
fn complementary_terminals_are_exact_row_filter_complements() {
    let freeze = freeze();
    let node = case(&freeze, "86-C172-P-complementary");
    let (_, proof) = task_172_input::plan(node, "postgresql", "task-172-complementary");
    let exact = task_172_input::exact(proof);
    let mut truth_by_row = BTreeMap::new();
    for terminal in exact.terminals() {
        let PhysicalProjectTerminalMembership::RowFilter { rows } = terminal.membership() else {
            panic!("complementary terminal must be a row filter");
        };
        for row in rows {
            truth_by_row
                .entry(row.row_id().to_string())
                .or_insert_with(Vec::new)
                .push(row.truth().as_str().to_string());
        }
    }
    assert_eq!(
        truth_by_row.get("t#0"),
        Some(&vec!["true".to_string(), "false".to_string()])
    );
    assert_eq!(
        truth_by_row.get("t#1"),
        Some(&vec!["false".to_string(), "true".to_string()])
    );
}

#[test]
fn grouped_having_is_group_correlated_and_an_impossible_group_count_is_proven_absent() {
    let freeze = freeze();
    let node = case(&freeze, "86-C172-P-grouped");
    let (bundle, proof) = task_172_input::plan(node, "postgresql", "task-172-grouped");
    let exact = task_172_input::exact(proof);
    let by_id = exact
        .terminals()
        .iter()
        .map(|terminal| (terminal.terminal_id().to_string(), terminal))
        .collect::<BTreeMap<_, _>>();
    let g_pos = by_id
        .get(&layer::layer_id(&bundle, "task-172-grouped-0"))
        .expect("G_pos");
    let PhysicalProjectTerminalMembership::Grouped { groups } = g_pos.membership() else {
        panic!("G_pos must be grouped");
    };
    let positive = groups
        .iter()
        .find(|group| group.key() == Some(1))
        .expect("key 1 group");
    assert_eq!(positive.having_truth(), Some(SqlTruth::True));
    assert!(positive.survives());
    let g_abs = by_id
        .get(&layer::layer_id(&bundle, "task-172-grouped-1"))
        .expect("G_abs");
    assert!(g_abs.terminal().is_empty(), "COUNT(*) > 100 has no group");
    let PhysicalProjectTerminalMembership::Grouped { groups } = g_abs.membership() else {
        panic!("G_abs must be grouped");
    };
    assert!(groups.iter().all(|group| !group.survives()));
}

#[test]
fn window_selected_and_not_true_identities_partition_the_source() {
    let freeze = freeze();
    let node = case(&freeze, "86-C172-P-window");
    let (bundle, proof) = task_172_input::plan(node, "postgresql", "task-172-window");
    let exact = task_172_input::exact(proof);
    let window = exact
        .terminals()
        .iter()
        .find(|terminal| terminal.terminal_id() == layer::layer_id(&bundle, "task-172-window-0"))
        .expect("window terminal");
    let PhysicalProjectTerminalMembership::Window {
        source_row_ids,
        terminal_row_ids,
        rejected_row_ids,
    } = window.membership()
    else {
        panic!("W must be a window terminal");
    };
    let mut combined = terminal_row_ids.clone();
    combined.extend(rejected_row_ids.iter().cloned());
    combined.sort();
    let mut expected = source_row_ids.clone();
    expected.sort();
    assert_eq!(combined, expected, "selected and NOT TRUE partition");
}

#[test]
fn set_multiplicity_preserves_nulls_and_duplicate_occurrences() {
    let freeze = freeze();
    let node = case(&freeze, "86-C172-P-set");
    let (bundle, proof) = task_172_input::plan(node, "postgresql", "task-172-set");
    let exact = task_172_input::exact(proof);
    let set = exact
        .terminals()
        .iter()
        .find(|terminal| terminal.terminal_id() == layer::layer_id(&bundle, "task-172-set-0"))
        .expect("set terminal");
    let PhysicalProjectTerminalMembership::Set { tuples, .. } = set.membership() else {
        panic!("S must be a set terminal");
    };
    let counts = tuples
        .iter()
        .map(|tuple| (tuple.values().to_vec(), tuple.output_count()))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(counts.get(&vec![Some(1), Some(10)]), Some(&1));
    assert_eq!(counts.get(&vec![Some(2), Some(5)]), Some(&1));
    assert_eq!(counts.get(&vec![Some(2), Some(6)]), Some(&0));
    assert_eq!(counts.get(&vec![None, Some(7)]), Some(&0));
}

#[test]
fn negative_impossible_oracle_names_the_terminal_and_fabricates_no_rows() {
    let freeze = freeze();
    let node = oracle(&freeze, "86-C172-N-impossible");
    let (bundle, proof) = task_172_input::plan(node, "postgresql", "task-172-impossible");
    let expected_terminal = layer::layer_id(&bundle, "task-172-impossible-0");
    match &proof {
        PhysicalProjectTerminalSnapshotProof::Impossible {
            reason,
            terminal_id,
        } => {
            assert_eq!(reason, "requested_rows_unreachable");
            assert_eq!(terminal_id.as_deref(), Some(expected_terminal.as_str()));
        }
        other => panic!("expected impossible, got {other:?}"),
    }
    let document: Value = serde_json::from_str(&to_physical_project_terminal_snapshots_json(
        &bundle, &proof,
    ))
    .unwrap();
    assert_eq!(document["status"], "impossible");
    assert_eq!(document["reason"], "requested_rows_unreachable");
    assert_eq!(document["sources"], json!([]));
    assert_eq!(document["terminals"], json!([]));
    validate_sidecar(&document);
}

#[test]
fn negative_residual_oracle_preserves_the_stable_reason_and_no_rows() {
    let freeze = freeze();
    let node = oracle(&freeze, "86-C172-N-residual");
    let (bundle, proof) = task_172_input::plan(node, "postgresql", "task-172-residual");
    let expected_terminal = layer::layer_id(&bundle, "task-172-residual-0");
    match &proof {
        PhysicalProjectTerminalSnapshotProof::Residual {
            reason,
            terminal_id,
        } => {
            assert_eq!(reason, "terminal_boolean_witness_not_exact");
            assert_eq!(terminal_id.as_deref(), Some(expected_terminal.as_str()));
        }
        other => panic!("expected residual, got {other:?}"),
    }
    let document: Value = serde_json::from_str(&to_physical_project_terminal_snapshots_json(
        &bundle, &proof,
    ))
    .unwrap();
    assert_eq!(document["status"], "residual");
    assert_eq!(document["reason"], "terminal_boolean_witness_not_exact");
    assert_eq!(document["terminals"], json!([]));
    validate_sidecar(&document);
}

#[test]
fn joins_and_ctes_fail_closed_without_inventing_a_terminal() {
    let relations = [
        ("t", &[("a", "INTEGER"), ("b", "INTEGER")][..]),
        ("u", &[("a", "INTEGER"), ("b", "INTEGER")][..]),
    ];
    let join_bundle = task_172::analyze_with_prefix(
        &["SELECT t.a, t.b FROM t JOIN u ON t.a = u.a WHERE t.a > 0"],
        "postgresql",
        &relations,
        "task-172-join",
    )
    .expect("fixture analyzes");
    let row = || {
        PhysicalWriteRow::new(BTreeMap::from([
            ("a".to_string(), LiteralValue::Number("1".to_string())),
            ("b".to_string(), LiteralValue::Number("1".to_string())),
        ]))
        .unwrap()
    };
    let join_snapshots = vec![
        PhysicalWriteState::new("t", vec![row()]).unwrap(),
        PhysicalWriteState::new("u", vec![row()]).unwrap(),
    ];
    let join_goal = [OutcomeGoal::new(
        layer::layer_id(&join_bundle, "task-172-join-0"),
        Some(1),
        None,
        Vec::new(),
    )
    .unwrap()];
    assert!(matches!(
        physical_project_terminal_snapshot_plan(&join_bundle, &join_goal, &join_snapshots),
        PhysicalProjectTerminalSnapshotProof::Residual { ref reason, ref terminal_id }
            if reason == "project_terminal_join_or_cte_not_supported"
                && terminal_id.as_deref()
                    == Some(layer::layer_id(&join_bundle, "task-172-join-0").as_str())
    ));

    let cte_bundle = task_172::analyze_with_prefix(
        &["WITH x AS (SELECT a, b FROM t) SELECT a, b FROM x WHERE a > 0"],
        "postgresql",
        &[("t", &[("a", "INTEGER"), ("b", "INTEGER")][..])],
        "task-172-cte",
    )
    .expect("fixture analyzes");
    let cte_goal = [OutcomeGoal::new(
        layer::layer_id(&cte_bundle, "task-172-cte-0"),
        Some(1),
        None,
        Vec::new(),
    )
    .unwrap()];
    assert!(matches!(
        physical_project_terminal_snapshot_plan(
            &cte_bundle,
            &cte_goal,
            &[PhysicalWriteState::new("t", vec![row()]).unwrap()]
        ),
        PhysicalProjectTerminalSnapshotProof::Residual { ref reason, .. }
            if reason == "project_terminal_join_or_cte_not_supported"
    ));
}

fn assert_residual(
    proof: PhysicalProjectTerminalSnapshotProof,
    expected_reason: &str,
    expected_terminal: Option<&str>,
) {
    match proof {
        PhysicalProjectTerminalSnapshotProof::Residual {
            reason,
            terminal_id,
        } => {
            assert_eq!(reason, expected_reason);
            assert_eq!(terminal_id.as_deref(), expected_terminal);
        }
        other => panic!("expected residual {expected_reason}, got {other:?}"),
    }
}

#[test]
fn empty_terminal_goals_fail_closed_with_a_stable_reason() {
    let freeze = freeze();
    let node = case(&freeze, "86-C172-P-complementary");
    let bundle = task_172_input::bundle_for(node, "postgresql", "task-172-complementary");
    assert_residual(
        physical_project_terminal_snapshot_plan(&bundle, &[], &snapshots(node)),
        "project_requires_at_least_one_terminal",
        None,
    );
}

#[test]
fn empty_source_snapshots_fail_closed_with_a_stable_reason() {
    let freeze = freeze();
    let node = case(&freeze, "86-C172-P-complementary");
    let bundle = task_172_input::bundle_for(node, "postgresql", "task-172-complementary");
    assert_residual(
        physical_project_terminal_snapshot_plan(
            &bundle,
            &task_172_input::goals(node, &bundle),
            &[],
        ),
        "project_requires_at_least_one_snapshot",
        None,
    );
}

#[test]
fn duplicate_snapshot_relations_fail_closed_with_a_stable_reason() {
    let freeze = freeze();
    let node = case(&freeze, "86-C172-P-complementary");
    let bundle = task_172_input::bundle_for(node, "postgresql", "task-172-complementary");
    let mut duplicated = snapshots(node);
    duplicated.push(duplicated[0].clone());
    assert_residual(
        physical_project_terminal_snapshot_plan(
            &bundle,
            &task_172_input::goals(node, &bundle),
            &duplicated,
        ),
        "project_snapshot_duplicate_relation",
        None,
    );
}

#[test]
fn duplicate_terminal_goal_identities_fail_closed_with_a_stable_reason() {
    let freeze = freeze();
    let node = case(&freeze, "86-C172-P-complementary");
    let bundle = task_172_input::bundle_for(node, "postgresql", "task-172-complementary");
    let mut goals = task_172_input::goals(node, &bundle);
    let duplicate_id = goals[0].layer_id().to_string();
    let duplicate = goals[0].clone();
    goals.push(duplicate);
    assert_residual(
        physical_project_terminal_snapshot_plan(&bundle, &goals, &snapshots(node)),
        "project_terminal_goal_layer_ids_not_distinct",
        Some(duplicate_id.as_str()),
    );
}

#[test]
fn terminal_layer_absent_from_the_bundle_fails_closed_with_a_stable_reason() {
    let freeze = freeze();
    let node = case(&freeze, "86-C172-P-complementary");
    let bundle = task_172_input::bundle_for(node, "postgresql", "task-172-complementary");
    let goal = [OutcomeGoal::new("missing-terminal-layer", Some(1), None, Vec::new()).unwrap()];
    assert_residual(
        physical_project_terminal_snapshot_plan(&bundle, &goal, &snapshots(node)),
        "terminal_layer_not_in_bundle",
        Some("missing-terminal-layer"),
    );
}

#[test]
fn grouped_window_and_set_row_targets_enforce_deficit_and_surplus() {
    let freeze = freeze();
    for (id, prefix) in [
        ("86-C172-P-grouped", "task-172-grouped"),
        ("86-C172-P-window", "task-172-window"),
        ("86-C172-P-set", "task-172-set"),
    ] {
        let node = case(&freeze, id);
        let bundle = task_172_input::bundle_for(node, "postgresql", prefix);
        let frozen = terminals(node).first().expect("frozen terminal");
        let input_id = frozen["input_id"].as_str().expect("input id");
        let terminal_id = layer::layer_id(&bundle, input_id);
        let present = frozen["requested_rows"].as_u64().expect("requested rows");
        let supplied = snapshots(node);
        let goal = |rows: u64| {
            [OutcomeGoal::new(terminal_id.clone(), Some(rows), None, Vec::new()).unwrap()]
        };
        match physical_project_terminal_snapshot_plan(&bundle, &goal(present + 1), &supplied) {
            PhysicalProjectTerminalSnapshotProof::Impossible {
                reason,
                terminal_id: reported,
            } => {
                assert_eq!(reason, "requested_rows_unreachable", "{id}");
                assert_eq!(reported.as_deref(), Some(terminal_id.as_str()), "{id}");
            }
            other => panic!("{id}: expected impossible row deficit, got {other:?}"),
        }
        assert_residual(
            physical_project_terminal_snapshot_plan(
                &bundle,
                &goal(present.saturating_sub(1)),
                &supplied,
            ),
            "requested_rows_below_present_occurrences",
            Some(terminal_id.as_str()),
        );
    }
}

#[test]
fn supplied_source_set_must_equal_the_terminal_source_union() {
    let freeze = freeze();
    let node = case(&freeze, "86-C172-P-complementary");
    let bundle = task_172_input::bundle_for(node, "postgresql", "task-172-complementary");
    let goals = task_172_input::goals(node, &bundle);
    let mut supplied = snapshots(node);
    supplied.push(PhysicalWriteState::new("extra", Vec::new()).unwrap());
    assert!(matches!(
        physical_project_terminal_snapshot_plan(&bundle, &goals, &supplied),
        PhysicalProjectTerminalSnapshotProof::Residual { ref reason, ref terminal_id }
            if reason == "project_snapshot_source_set_mismatch" && terminal_id.is_none()
    ));
}

#[test]
fn non_row_goal_shapes_fail_closed() {
    let freeze = freeze();
    let node = case(&freeze, "86-C172-P-complementary");
    let bundle = task_172_input::bundle_for(node, "postgresql", "task-172-complementary");
    let goal = [OutcomeGoal::new(
        layer::layer_id(&bundle, "task-172-complementary-0"),
        Some(1),
        Some(1),
        Vec::new(),
    )
    .unwrap()];
    assert!(matches!(
        physical_project_terminal_snapshot_plan(&bundle, &goal, &snapshots(node)),
        PhysicalProjectTerminalSnapshotProof::Residual { ref reason, .. }
            if reason == "terminal_goal_not_exact_row_target"
    ));
}

#[test]
fn sidecar_is_opt_in_deterministic_and_the_root_and_version_are_unchanged() {
    let freeze = freeze();
    let node = case(&freeze, "86-C172-P-complementary");
    let (bundle, proof) = task_172_input::plan(node, "postgresql", "task-172-complementary");
    let before = to_bundle_json(&bundle);
    let first = to_physical_project_terminal_snapshots_json(&bundle, &proof);
    let second = to_physical_project_terminal_snapshots_json(&bundle, &proof);
    assert_eq!(first, second, "deterministic sidecar");
    assert_eq!(before, to_bundle_json(&bundle), "root unchanged");
    assert!(!before.contains("physical_project_terminal_snapshots"));
    assert_eq!(PROTOCOL_VERSION, env!("CARGO_PKG_VERSION"));
    let active_schema = include_str!("../schema/protocol.schema.json");
    assert!(!active_schema.contains("physical_project_terminal_snapshots"));
    let document: Value = serde_json::from_str(&first).unwrap();
    validate_sidecar(&document);
}
