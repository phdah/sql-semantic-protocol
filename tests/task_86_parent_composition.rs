//! TASK-86 parent seeded reachability, project composition and negative evidence.
//!
//! These tests re-execute the merged TASK-171 and TASK-172 public planners over
//! the frozen child fixtures. Expected selections, compatibility, terminal bags
//! and negative classifications come from the child freezes and the parent
//! freeze, never from the implementation.

#[path = "common/domain_assert.rs"]
mod domain_assert;

#[path = "common/task_86_freeze.rs"]
mod task_86_freeze;

#[path = "common/frozen_reader.rs"]
mod frozen_reader;

#[path = "common/typed_analysis.rs"]
mod typed_analysis;

#[path = "common/layer.rs"]
mod layer;

use std::collections::BTreeSet;

use serde_json::{json, Value};
use sql_semantic_protocol::{
    physical_project_terminal_snapshot_plan, physical_rejection_alternatives_plan,
    physical_seeded_reachability_plan, to_physical_project_terminal_snapshots_json,
    to_physical_rejection_alternatives_json, AnalysisBundle, ColumnRef, ConstraintEnforcement,
    ConstraintEvidence, ConstraintProvenance, ConstraintSourceKind, GlobalCompatibility,
    LiteralValue, OutcomeGoal, PhysicalProjectTerminalMembership,
    PhysicalProjectTerminalSnapshotProof, PhysicalRejectionAlternativesProof,
    PhysicalSeededReachability, PhysicalSeededReachabilityProof, PhysicalWriteState,
    RelationConstraint, RelationConstraintSet, SqlTruth,
};
use task_86_freeze::{case as parent_case, child_case};

fn qualified(column: &ColumnRef) -> String {
    match column.relation() {
        Some(relation) => format!("{relation}.{}", column.name()),
        None => column.name().to_string(),
    }
}

fn seeds(parent: &Value) -> Vec<u64> {
    parent["seeds"]
        .as_array()
        .expect("frozen seeds")
        .iter()
        .map(|seed| seed.as_u64().expect("seed"))
        .collect()
}

fn analyze_171(node: &Value) -> AnalysisBundle {
    let sql = if let Some(statements) = node["statements"]
        .as_array()
        .filter(|items| !items.is_empty())
    {
        statements
            .iter()
            .map(|statement| statement["sql"].as_str().expect("statement SQL"))
            .collect::<Vec<_>>()
    } else {
        node["terminals"]
            .as_array()
            .expect("frozen terminals")
            .iter()
            .map(|terminal| terminal["sql"].as_str().expect("terminal SQL"))
            .collect::<Vec<_>>()
    };
    let columns = node["source_schema"]
        .as_array()
        .expect("frozen source schema")
        .iter()
        .map(|column| column["column"].as_str().expect("column"))
        .collect::<Vec<_>>();
    typed_analysis::analyze(&sql, "postgresql", "t", &columns, "task-171")
}

fn goals_171(node: &Value, bundle: &AnalysisBundle) -> Vec<OutcomeGoal> {
    let nodes = if let Some(statements) = node["statements"]
        .as_array()
        .filter(|items| !items.is_empty())
    {
        statements.as_slice()
    } else {
        node["terminals"].as_array().expect("frozen terminals")
    };
    nodes
        .iter()
        .enumerate()
        .map(|(index, node)| {
            let input_id = node["input_id"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| format!("task-171-{index}"));
            OutcomeGoal::new(
                layer::layer_id(bundle, &input_id),
                Some(node["requested_rows"].as_u64().expect("requested rows")),
                None,
                Vec::new(),
            )
            .expect("valid outcome goal")
        })
        .collect()
}

fn run_171(node: &Value, seeds: &[u64]) -> (AnalysisBundle, PhysicalSeededReachabilityProof) {
    let bundle = analyze_171(node);
    let goals = goals_171(node, &bundle);
    let proof = physical_seeded_reachability_plan(
        &bundle,
        &goals,
        &[frozen_reader::snapshot("t", node)],
        seeds,
    );
    (bundle, proof)
}

fn exact_171(proof: PhysicalSeededReachabilityProof) -> PhysicalSeededReachability {
    match proof {
        PhysicalSeededReachabilityProof::Exact(exact) => exact,
        other => panic!("expected exact seeded reachability, got {other:?}"),
    }
}

fn enforced_not_null() -> Vec<ConstraintEvidence> {
    vec![ConstraintEvidence::new(
        ConstraintProvenance::new(ConstraintSourceKind::ExternalMetadata, "task-86-parent")
            .expect("valid provenance"),
        ConstraintEnforcement::Enforced,
    )]
}

fn terminal_171<'a>(
    exact: &'a PhysicalSeededReachability,
    terminal_id: &str,
) -> &'a sql_semantic_protocol::TerminalSeededReachability {
    exact
        .terminals()
        .iter()
        .find(|terminal| terminal.terminal_id() == terminal_id)
        .unwrap_or_else(|| panic!("missing terminal {terminal_id}"))
}

#[test]
fn task_171_seeded_selection_reaches_every_feasible_alternative_with_distinct_columns() {
    let parent = parent_case("86-PARENT-CONFLICT-P");
    let case = child_case("TASK-171", "86-C171-P-seeded");
    let frozen_seeds = seeds(&parent);
    assert_eq!(frozen_seeds, (0..=15).collect::<Vec<_>>());

    let (bundle, proof) = run_171(&case, &frozen_seeds);
    let exact = exact_171(proof);
    assert_eq!(exact.seeds(), frozen_seeds.as_slice());
    let frozen_terminals = case["terminals"].as_array().expect("frozen terminals");
    assert_eq!(exact.terminals().len(), frozen_terminals.len());
    assert_eq!(exact.seed_assignments().len(), frozen_seeds.len());

    let mut rejected_columns = BTreeSet::new();
    for frozen in frozen_terminals {
        let input_id = frozen["input_id"].as_str().expect("input id");
        let terminal_id = layer::layer_id(&bundle, input_id);
        let terminal = terminal_171(&exact, &terminal_id);
        let label = frozen["label"].as_str().expect("label");
        assert_eq!(
            terminal.requested_rows(),
            frozen["requested_rows"].as_u64().unwrap(),
            "{label}"
        );
        assert_eq!(
            terminal.present_rows(),
            frozen["present_rows"].as_u64().unwrap(),
            "{label}"
        );
        assert_eq!(
            terminal.availability().as_str(),
            frozen["availability"].as_str().unwrap(),
            "{label}"
        );
        let feasible = frozen["alternatives"]
            .as_array()
            .unwrap()
            .iter()
            .map(|alternative| alternative["alternative_id"].as_str().unwrap().to_string())
            .collect::<Vec<_>>();
        assert_eq!(
            terminal.feasible_alternative_ids(),
            feasible,
            "{label}: feasible order"
        );
        assert_eq!(
            terminal.reached_alternative_ids(),
            feasible,
            "{label}: seeds 0..=15 reach every feasible alternative"
        );
        assert!(
            terminal.unreached_alternative_ids().is_empty(),
            "{label}: no unreached alternative"
        );
        assert!(terminal.boundary().is_none(), "{label}");
        domain_assert::assert_domains(
            terminal.source_domains(),
            &frozen["typed_source_domains"],
            &format!("{label}: source domains"),
            |domain| qualified(domain.column()),
            frozen_reader::literal,
        );
        domain_assert::assert_domains(
            terminal.output_domains(),
            &frozen["typed_output_domains"],
            &format!("{label}: output domains"),
            |domain| domain.column().name().to_string(),
            frozen_reader::literal,
        );
        let frozen_impossible = frozen["impossible_outcomes"].as_array().unwrap();
        assert_eq!(
            terminal.impossible_outcomes().len(),
            frozen_impossible.len()
        );
        for (outcome, frozen) in terminal.impossible_outcomes().iter().zip(frozen_impossible) {
            assert_eq!(outcome.leaf_path(), frozen["leaf_path"].as_str().unwrap());
            assert_eq!(
                qualified(outcome.column()),
                frozen["column"].as_str().unwrap()
            );
            assert_eq!(
                outcome.outcome().as_str(),
                frozen["outcome"].as_str().unwrap()
            );
            assert_eq!(outcome.reason(), frozen["reason"].as_str().unwrap());
        }
    }

    let t1 = terminal_171(&exact, &layer::layer_id(&bundle, "task-171-0"));
    for assignment in exact.seed_assignments() {
        for selection in assignment.selections() {
            if selection.terminal_id() == t1.terminal_id() {
                rejected_columns.extend(selection.rejected_columns().iter().map(qualified));
            }
        }
    }
    let expected_columns = parent["p_rejected_columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|column| column.as_str().unwrap().to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(rejected_columns, expected_columns);
    assert!(t1.impossible_outcomes().iter().any(|outcome| {
        qualified(outcome.column()) == "t.a"
            && outcome.outcome().as_str() == "unknown"
            && outcome.reason() == parent["p_two_valued_impossible_reason"].as_str().unwrap()
    }));

    // An enforced NOT NULL on t.b keeps the shared source constraint, removes
    // NULL samples and remains deterministic.
    let not_null = parent["enforced_not_null_column"].as_str().unwrap();
    assert_eq!(not_null, "t.b");
    let mut enriched = bundle.clone();
    let constraints = RelationConstraintSet::new(
        "t",
        vec![RelationConstraint::not_null("b", enforced_not_null()).expect("valid constraint")],
    )
    .expect("valid constraint set");
    enriched.enrich_relation_constraints(&[constraints]);
    let goals = goals_171(&case, &enriched);
    let snapshot = frozen_reader::snapshot("t", &case);
    let first_proof = physical_seeded_reachability_plan(
        &enriched,
        &goals,
        std::slice::from_ref(&snapshot),
        &frozen_seeds,
    );
    let first_json =
        sql_semantic_protocol::to_physical_seeded_reachability_json(&enriched, &first_proof);
    let first = exact_171(first_proof);
    let t1 = terminal_171(&first, &layer::layer_id(&enriched, "task-171-0"));
    assert!(
        t1.impossible_outcomes().iter().any(|outcome| {
            qualified(outcome.column()) == not_null
                && outcome.outcome().as_str() == "unknown"
                && outcome.reason()
                    == parent["enforced_not_null_impossible_reason"]
                        .as_str()
                        .unwrap()
        }),
        "an enforced NOT NULL t.b has no UNKNOWN region"
    );
    for assignment in first.seed_assignments() {
        for selection in assignment.selections() {
            if let Some(value) = selection
                .sample_values()
                .iter()
                .find(|(column, _)| column.name() == "b")
                .map(|(_, value)| value)
            {
                assert!(
                    !matches!(value, LiteralValue::Null),
                    "NULL b sample survived"
                );
            }
        }
        assert_eq!(assignment.compatibility().status(), "compatible");
    }
    for terminal in first.terminals() {
        assert_eq!(
            terminal.reached_alternative_ids(),
            terminal.feasible_alternative_ids(),
            "enforced NOT NULL keeps full reachability"
        );
    }
    let second = physical_seeded_reachability_plan(&enriched, &goals, &[snapshot], &frozen_seeds);
    let second_json =
        sql_semantic_protocol::to_physical_seeded_reachability_json(&enriched, &second);
    assert_eq!(
        first_json, second_json,
        "the enriched seeded plan is deterministic"
    );
    assert_eq!(
        first,
        exact_171(second),
        "the enriched seeded plan is deterministic"
    );
}

#[test]
fn task_171_conflicting_terminal_filters_preserve_shared_constraints() {
    let parent = parent_case("86-PARENT-CONFLICT-P");
    let case = child_case("TASK-171", "86-C171-N-incompatible");
    let (bundle, proof) = run_171(&case, &seeds(&parent));
    let exact = exact_171(proof);
    let terminal_ids = exact
        .terminals()
        .iter()
        .map(|terminal| terminal.terminal_id().to_string())
        .collect::<Vec<_>>();
    assert_eq!(terminal_ids.len(), 2);

    let compatible = exact
        .seed_assignments()
        .iter()
        .filter(|assignment| assignment.compatibility().status() == "compatible")
        .map(|assignment| assignment.seed())
        .collect::<Vec<_>>();
    let expected_compatible = parent["n_compatible_seeds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|seed| seed.as_u64().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(compatible, expected_compatible);

    for assignment in exact.seed_assignments() {
        match assignment.compatibility() {
            GlobalCompatibility::Compatible {
                combined_sample_values,
            } => {
                let mut expected = std::collections::BTreeMap::new();
                for selection in assignment.selections() {
                    for (column, value) in selection.sample_values() {
                        expected.insert(column.clone(), value.clone());
                    }
                }
                assert_eq!(combined_sample_values, &expected);
            }
            GlobalCompatibility::Incompatible {
                reason,
                column,
                terminal_ids: conflict_terminals,
                values,
            } => {
                assert_eq!(reason, "seeded_assignment_conflicting_shared_column");
                assert_eq!(
                    qualified(column),
                    parent["n_conflict_column"].as_str().unwrap()
                );
                assert_eq!(conflict_terminals, terminal_ids.as_slice());
                assert_eq!(values.len(), 2);
                let conflict_name = qualified(column);
                for (selection, value) in assignment.selections().iter().zip(values) {
                    let selected = selection
                        .sample_values()
                        .iter()
                        .find(|(selected, _)| qualified(selected) == conflict_name)
                        .map(|(_, value)| value.clone())
                        .unwrap_or_else(|| panic!("missing selected {conflict_name}"));
                    assert_eq!(&selected, value);
                }
                assert!(
                    assignment
                        .compatibility()
                        .combined_sample_values()
                        .is_none(),
                    "an incompatible seed never fabricates a combined row"
                );
            }
        }
    }
    assert!(bundle.layers().len() >= exact.terminals().len());
}

fn scalar_json(value: &LiteralValue) -> Value {
    match value {
        LiteralValue::Null => Value::Null,
        LiteralValue::Number(text) => json!(text
            .parse::<i64>()
            .unwrap_or_else(|_| panic!("non-integer frozen fixture value {text}"))),
        LiteralValue::Text(text) => json!(text),
        LiteralValue::Boolean(flag) => json!(flag),
        other => panic!("unsupported non-exhaustive literal {other:?}"),
    }
}

fn bag_json(
    rows: &[std::collections::BTreeMap<String, LiteralValue>],
    columns: &[String],
) -> Vec<Vec<Value>> {
    let mut bag = rows
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|column| scalar_json(&row[column]))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    bag.sort_by_key(|row| format!("{row:?}"));
    bag
}

fn membership_json(membership: &PhysicalProjectTerminalMembership) -> Value {
    match membership {
        PhysicalProjectTerminalMembership::RowFilter { rows } => json!({
            "kind": "row_filter",
            "rows": rows
                .iter()
                .map(|row| json!({"row_id": row.row_id(), "truth": row.truth().as_str()}))
                .collect::<Vec<_>>(),
        }),
        PhysicalProjectTerminalMembership::Grouped { groups } => json!({
            "kind": "grouped",
            "groups": groups
                .iter()
                .map(|group| json!({
                    "key": group.key(),
                    "source_row_ids": group.source_row_ids(),
                    "having_truth": group.having_truth().map(SqlTruth::as_str),
                    "survives": group.survives(),
                }))
                .collect::<Vec<_>>(),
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
            "branches": branches
                .iter()
                .map(|branch| json!({
                    "source": branch.source(),
                    "selected_row_ids": branch.selected_row_ids(),
                    "false_row_ids": branch.false_row_ids(),
                    "unknown_row_ids": branch.unknown_row_ids(),
                    "page_rejected_row_ids": branch.page_rejected_row_ids(),
                }))
                .collect::<Vec<_>>(),
            "tuples": tuples
                .iter()
                .map(|tuple| json!({
                    "values": tuple.values(),
                    "output_count": tuple.output_count(),
                }))
                .collect::<Vec<_>>(),
        }),
    }
}

fn relation_columns(node: &Value) -> Vec<(String, Vec<(String, String)>)> {
    node["source_schema"]
        .as_array()
        .expect("frozen source schema")
        .iter()
        .map(|relation| {
            (
                relation["relation"].as_str().expect("relation").to_string(),
                relation["columns"]
                    .as_array()
                    .expect("columns")
                    .iter()
                    .map(|column| {
                        (
                            column["column"].as_str().unwrap().to_string(),
                            column["type"].as_str().unwrap().to_string(),
                        )
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect()
}

fn plan_172(node: &Value, prefix: &str) -> (AnalysisBundle, PhysicalProjectTerminalSnapshotProof) {
    let sql = node["terminals"]
        .as_array()
        .expect("frozen terminals")
        .iter()
        .map(|terminal| terminal["sql"].as_str().expect("terminal SQL"))
        .collect::<Vec<_>>();
    let declared = relation_columns(node);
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
    let bundle = typed_analysis::analyze_relations(&sql, "postgresql", &relations, prefix)
        .expect("TASK-172 fixture analyzes");
    let goals = node["terminals"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(index, terminal)| {
            OutcomeGoal::new(
                layer::layer_id(&bundle, &format!("{prefix}-{index}")),
                Some(terminal["requested_rows"].as_u64().expect("requested rows")),
                None,
                Vec::new(),
            )
            .expect("valid outcome goal")
        })
        .collect::<Vec<_>>();
    let mut snapshots = node["source_snapshots"]
        .as_object()
        .expect("source snapshots")
        .iter()
        .map(|(relation, rows)| {
            frozen_reader::state(relation, rows.as_array().expect("frozen rows"))
        })
        .collect::<Vec<PhysicalWriteState>>();
    snapshots.sort_by(|left, right| left.relation().cmp(right.relation()));
    let proof = physical_project_terminal_snapshot_plan(&bundle, &goals, &snapshots);
    (bundle, proof)
}

fn child_terminal<'a>(node: &'a Value, input_id: &str) -> &'a Value {
    node["terminals"]
        .as_array()
        .expect("child terminals")
        .iter()
        .find(|terminal| terminal["input_id"] == input_id)
        .unwrap_or_else(|| panic!("missing child terminal {input_id}"))
}

fn project_prefix(case_id: &str) -> String {
    case_id
        .strip_prefix("86-C172-P-")
        .map(|suffix| format!("task-172-{suffix}"))
        .unwrap_or_else(|| panic!("unexpected project case {case_id}"))
}

#[test]
fn task_172_project_snapshots_show_exact_presence_and_absence_in_every_terminal() {
    let parent = parent_case("86-PARENT-PROJECT-P");
    let case_ids = parent["project_case_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| case.as_str().unwrap().to_string())
        .collect::<Vec<_>>();
    assert_eq!(case_ids.len(), 4);
    let expected_terminals = parent["expected_terminals"].as_array().unwrap();
    assert_eq!(expected_terminals.len(), 9);

    let mut seen = 0;
    for case_id in &case_ids {
        let node = child_case("TASK-172", case_id);
        let prefix = project_prefix(case_id);
        let (bundle, proof) = plan_172(&node, &prefix);
        let PhysicalProjectTerminalSnapshotProof::Exact(exact) = proof else {
            panic!("expected exact project snapshots for {case_id}, got {proof:?}");
        };
        for frozen in expected_terminals
            .iter()
            .filter(|terminal| terminal["case"].as_str() == Some(case_id.as_str()))
        {
            seen += 1;
            let input_id = frozen["input_id"].as_str().unwrap();
            let expected_id = layer::layer_id(&bundle, input_id);
            let terminal = exact
                .terminals()
                .iter()
                .find(|terminal| terminal.terminal_id() == expected_id)
                .unwrap_or_else(|| panic!("{case_id}: missing terminal {input_id}"));
            let child = child_terminal(&node, input_id);
            let label = frozen["label"].as_str().unwrap();
            assert_eq!(
                terminal.shape().as_str(),
                frozen["shape"].as_str().unwrap(),
                "{case_id}/{label}: shape"
            );
            assert_eq!(
                terminal.output_columns(),
                child["output_columns"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|column| column.as_str().unwrap().to_string())
                    .collect::<Vec<_>>(),
                "{case_id}/{label}: output columns"
            );
            assert_eq!(
                bag_json(terminal.terminal(), terminal.output_columns()),
                bag_json(
                    &child["terminal_bag"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|row| {
                            row.as_object()
                                .unwrap()
                                .iter()
                                .map(|(column, value)| {
                                    (column.clone(), frozen_reader::literal(value))
                                })
                                .collect::<std::collections::BTreeMap<_, _>>()
                        })
                        .collect::<Vec<_>>(),
                    terminal.output_columns()
                ),
                "{case_id}/{label}: complete terminal bag"
            );
            let expected_bag = frozen["bag"]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| {
                    row.as_array()
                        .unwrap()
                        .iter()
                        .map(frozen_reader::literal)
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();
            assert_eq!(
                bag_json(terminal.terminal(), terminal.output_columns()),
                bag_json(
                    &expected_bag
                        .iter()
                        .map(|row| {
                            terminal
                                .output_columns()
                                .iter()
                                .zip(row)
                                .map(|(column, value)| (column.clone(), value.clone()))
                                .collect::<std::collections::BTreeMap<_, _>>()
                        })
                        .collect::<Vec<_>>(),
                    terminal.output_columns()
                ),
                "{case_id}/{label}: parent frozen bag"
            );
            assert_eq!(
                membership_json(terminal.membership()),
                child["membership"],
                "{case_id}/{label}: membership"
            );
            domain_assert::assert_domains(
                terminal.output_domains(),
                &child["typed_output_domains"],
                &format!("{case_id}/{label}: output domains"),
                |domain| domain.column().name().to_string(),
                frozen_reader::literal,
            );
            assert_eq!(
                terminal.terminal().len() as u64,
                frozen["present_rows"].as_u64().unwrap(),
                "{case_id}/{label}: present rows"
            );
        }
    }
    assert_eq!(seen, 9, "every frozen project terminal was re-executed");

    // Named parent-level semantic anchors.
    let window = child_case("TASK-172", "86-C172-P-window");
    let (bundle, proof) = plan_172(&window, "task-172-window");
    let PhysicalProjectTerminalSnapshotProof::Exact(exact) = proof else {
        panic!("expected exact window snapshots, got {proof:?}");
    };
    let window_terminal = exact
        .terminals()
        .iter()
        .find(|terminal| terminal.terminal_id() == layer::layer_id(&bundle, "task-172-window-0"))
        .unwrap();
    let PhysicalProjectTerminalMembership::Window {
        terminal_row_ids,
        rejected_row_ids,
        ..
    } = window_terminal.membership()
    else {
        panic!("W must be a window terminal");
    };
    assert_eq!(terminal_row_ids, &vec!["w#0", "w#2", "w#4"]);
    assert_eq!(rejected_row_ids, &vec!["w#1", "w#3", "w#5"]);

    let grouped = child_case("TASK-172", "86-C172-P-grouped");
    let (bundle, proof) = plan_172(&grouped, "task-172-grouped");
    let PhysicalProjectTerminalSnapshotProof::Exact(exact) = proof else {
        panic!("expected exact grouped snapshots, got {proof:?}");
    };
    let absent = exact
        .terminals()
        .iter()
        .find(|terminal| terminal.terminal_id() == layer::layer_id(&bundle, "task-172-grouped-1"))
        .unwrap();
    assert!(absent.terminal().is_empty(), "G_abs has no output row");
    let PhysicalProjectTerminalMembership::Grouped { groups } = absent.membership() else {
        panic!("G_abs is grouped");
    };
    assert!(groups.iter().all(|group| !group.survives()));
}

#[test]
fn task_172_negative_oracles_distinguish_impossible_from_residual() {
    let parent = parent_case("86-PARENT-NEGATIVE-N");
    let impossible = &parent["impossible"];
    let node = child_case("TASK-172", impossible["case"].as_str().unwrap());
    let (bundle, proof) = plan_172(&node, "task-172-impossible");
    let expected_terminal =
        layer::layer_id(&bundle, impossible["terminal_input_id"].as_str().unwrap());
    match &proof {
        PhysicalProjectTerminalSnapshotProof::Impossible {
            reason,
            terminal_id,
        } => {
            assert_eq!(reason, impossible["reason"].as_str().unwrap());
            assert_eq!(terminal_id.as_deref(), Some(expected_terminal.as_str()));
        }
        other => panic!("expected impossible project proof, got {other:?}"),
    }
    let document: Value = serde_json::from_str(&to_physical_project_terminal_snapshots_json(
        &bundle, &proof,
    ))
    .unwrap();
    assert_eq!(document["status"], "impossible");
    assert_eq!(document["reason"], impossible["reason"].clone());
    assert_eq!(document["sources"], json!([]));
    assert_eq!(document["terminals"], json!([]));

    let residual = &parent["residual_project"];
    let node = child_case("TASK-172", residual["case"].as_str().unwrap());
    let (bundle, proof) = plan_172(&node, "task-172-residual");
    let expected_terminal =
        layer::layer_id(&bundle, residual["terminal_input_id"].as_str().unwrap());
    match &proof {
        PhysicalProjectTerminalSnapshotProof::Residual {
            reason,
            terminal_id,
        } => {
            assert_eq!(reason, residual["reason"].as_str().unwrap());
            assert_eq!(terminal_id.as_deref(), Some(expected_terminal.as_str()));
        }
        other => panic!("expected residual project proof, got {other:?}"),
    }
    let document: Value = serde_json::from_str(&to_physical_project_terminal_snapshots_json(
        &bundle, &proof,
    ))
    .unwrap();
    assert_eq!(document["status"], "residual");
    assert_eq!(document["reason"], residual["reason"].clone());
    assert_eq!(document["terminals"], json!([]));

    let task_170_residual = &parent["residual_task_170"];
    let case = child_case("TASK-170", task_170_residual["case"].as_str().unwrap());
    let sql = case["sql"].as_str().unwrap();
    let bundle = typed_analysis::analyze(&[sql], "postgresql", "t", &["a", "b"], "task-170");
    let requested = case["terminals"][0]["requested_rows"].as_u64().unwrap();
    let goal = OutcomeGoal::new(
        layer::layer_id(&bundle, "task-170-0"),
        Some(requested),
        None,
        Vec::new(),
    )
    .unwrap();
    let proof = physical_rejection_alternatives_plan(
        &bundle,
        std::slice::from_ref(&goal),
        &[frozen_reader::snapshot("t", &case)],
    );
    match &proof {
        PhysicalRejectionAlternativesProof::Residual {
            reason,
            terminal_id,
        } => {
            assert_eq!(reason, task_170_residual["reason"].as_str().unwrap());
            assert_eq!(
                terminal_id.as_deref(),
                task_170_residual["terminal_id"].as_str()
            );
        }
        other => panic!("expected TASK-170 residual, got {other:?}"),
    }
    let document: Value =
        serde_json::from_str(&to_physical_rejection_alternatives_json(&bundle, &proof)).unwrap();
    assert_eq!(document["status"], "residual");
    assert_eq!(document["terminals"], json!([]));

    let task_171_residual = &parent["residual_task_171"];
    let case = child_case("TASK-171", task_171_residual["case"].as_str().unwrap());
    let (bundle, proof) = run_171(&case, &(0..=15).collect::<Vec<_>>());
    match &proof {
        PhysicalSeededReachabilityProof::Residual {
            reason,
            terminal_id,
        } => {
            assert_eq!(reason, task_171_residual["reason"].as_str().unwrap());
            assert_eq!(
                terminal_id.as_deref(),
                task_171_residual["terminal_id"].as_str()
            );
        }
        other => panic!("expected TASK-171 residual, got {other:?}"),
    }
    assert_eq!(
        bundle.layers().len(),
        1,
        "the residual fixture keeps its one opaque statement layer"
    );
}
