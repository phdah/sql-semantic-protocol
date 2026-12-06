//! TASK-203: independently certify the twelve remaining original join,
//! semi/anti, subquery, non-equi, repeated-source and LATERAL cases S055-S065
//! and S152 across all thirteen public parser dialects. Each of the 156 cells
//! requires the strongest sound typed outcome, a complete DuckDB
//! source/terminal and TRUE/FALSE/UNKNOWN bag, and an explicit negative
//! boundary. No production semantic change is expected: anti joins,
//! EXISTS/NOT EXISTS, non-equi predicates, computed predicates, repeated
//! sources and LATERAL stay explicit residuals or keep only the proven
//! ordinary-equality NULL exclusion. All vendor/native execution remains
//! unattested.

mod common;

#[path = "common/dialects.rs"]
mod dialects;

use std::collections::BTreeSet;

use duckdb::Connection;
use serde_json::Value;
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, analyze_inputs, analyze_sql, dialect_from_name,
    to_json, ComposedSemantics, ConditionExactnessStatus, ConfiguredSqlInput, JoinKind, JoinSide,
    JoinWitnessDirection, LiteralValue, RelationCatalog, ResidualConditionReason, SetMode,
    SqlInput, SubqueryMembershipKind, ValueDomain,
};

const FREEZE: &str = include_str!("../docs/task-203-acceptance-freeze.json");
const LEDGER: &str = include_str!("../docs/task-203-independent-semantic-review.json");
const SCOPE: &str = include_str!("../docs/task-180-scope-split.json");
const TASK_180_FREEZE: &str = include_str!("../docs/task-180-acceptance-freeze.json");
const PENDING_193: &str = include_str!("../docs/task-180-pending-review-task-193.json");
const TASK_193_FREEZE: &str = include_str!("../docs/task-193-acceptance-freeze.json");
const TASK_193_MATRIX: &str = include_str!("../docs/task-193-source-instance-matrix-v2.json");
const SIGNOFF: &str = include_str!("../docs/task-180-final-signoff-evidence.json");
const MANIFEST: &str = include_str!("../docs/coverage-manifest.json");

const OWNED_CASES: [&str; 12] = [
    "88-C177-S055",
    "88-C177-S056",
    "88-C177-S057",
    "88-C177-S058",
    "88-C177-S059",
    "88-C177-S060",
    "88-C177-S061",
    "88-C177-S062",
    "88-C177-S063",
    "88-C177-S064",
    "88-C177-S065",
    "88-C177-S152",
];

const CANONICAL_DIALECTS: [&str; 13] = [
    "ansi",
    "bigquery",
    "clickhouse",
    "databricks",
    "duckdb",
    "generic",
    "hive",
    "mssql",
    "mysql",
    "postgresql",
    "redshift",
    "snowflake",
    "sqlite",
];

const IMPLEMENTATION_ANCHORS: &[(&str, &str)] = &[
    ("src/analysis/joins.rs:5-22", "analyze_join"),
    ("src/analysis/joins.rs:217-244", "analyze_join_operator"),
    ("src/analysis/domains.rs:173-191", "JoinKind::LeftSemi"),
    ("src/analysis/domains.rs:193-230", "ComparisonOperator::Eq"),
    ("src/analysis/output.rs:893-931", "coalesced_output_domain"),
    ("src/join_witness.rs:165-180", "JoinKind::LeftAnti"),
    ("src/composition.rs:448-461", "compose_query_join_witnesses"),
    ("src/composition.rs:460-472", "computed_join_comparison"),
    (
        "src/analysis/exactness.rs:408-418",
        "ResidualConditionReason::UnsupportedJoinKind",
    ),
    (
        "src/analysis/exactness.rs:816-818",
        "ResidualConditionReason::SubqueryPredicate",
    ),
    (
        "src/analysis/exactness.rs:724-727",
        "ResidualConditionReason::ColumnComparison",
    ),
    (
        "src/analysis/exactness.rs:727-728",
        "ResidualConditionReason::ComputedExpression",
    ),
    (
        "src/analysis/exactness.rs:729-736",
        "ResidualConditionReason::UnsupportedPredicate",
    ),
    (
        "src/analysis/exactness.rs:428-436",
        "ResidualConditionReason::RepeatedSourceInstance",
    ),
    (
        "src/analysis/exactness.rs:474-493",
        "ResidualConditionReason::AnalysisDiagnostic",
    ),
    (
        "src/analysis/relations.rs:954-965",
        "unsupported_lateral_row_scope",
    ),
    ("src/subquery_witness.rs:180-200", "fn residual"),
];

fn read(raw: &str) -> Value {
    serde_json::from_str(raw).expect("versioned TASK-203 evidence")
}

fn freeze_case<'a>(freeze: &'a Value, id: &str) -> &'a Value {
    freeze["cases"]
        .as_array()
        .expect("frozen TASK-203 cases")
        .iter()
        .find(|case| case["id"] == id)
        .unwrap_or_else(|| panic!("{id}: missing frozen owned case"))
}

fn catalog() -> RelationCatalog {
    let dialect = dialect_from_name("duckdb").expect("DDL parser");
    let source = analyze_inputs(
        &[SqlInput::inline(
            "CREATE TABLE orders(id INTEGER, amount INTEGER);
             CREATE TABLE customers(id INTEGER, amount INTEGER);
             CREATE TABLE products(id INTEGER)",
        )],
        "duckdb",
        dialect.as_ref(),
    )
    .expect("typed physical schemas");
    RelationCatalog::from_schemas(source.source_schemas()).expect("source catalog")
}

fn excludes_null(domain: &ValueDomain) -> bool {
    match domain {
        ValueDomain::Empty => true,
        ValueDomain::Set(set) if set.mode() == SetMode::Exclude => set
            .values()
            .iter()
            .any(|literal| matches!(literal.value(), LiteralValue::Null)),
        ValueDomain::Set(set) if set.mode() == SetMode::Include => !set
            .values()
            .iter()
            .any(|literal| matches!(literal.value(), LiteralValue::Null)),
        _ => false,
    }
}

fn join_kind_name(kind: JoinKind) -> &'static str {
    match kind {
        JoinKind::Inner => "inner",
        JoinKind::Left => "left",
        JoinKind::Right => "right",
        JoinKind::Full => "full",
        JoinKind::Cross => "cross",
        JoinKind::LeftSemi => "left_semi",
        JoinKind::RightSemi => "right_semi",
        JoinKind::LeftAnti => "left_anti",
        JoinKind::RightAnti => "right_anti",
        JoinKind::Unknown => "unknown",
    }
}

fn direction_status(direction: &JoinWitnessDirection) -> &'static str {
    match direction {
        JoinWitnessDirection::Exact(_) => "exact",
        JoinWitnessDirection::Impossible => "impossible",
        JoinWitnessDirection::Residual { .. } => "residual",
    }
}

fn direction_reason(direction: &JoinWitnessDirection) -> Option<&str> {
    match direction {
        JoinWitnessDirection::Residual { reason } => Some(reason.as_str()),
        _ => None,
    }
}

fn exact_cases(
    direction: &JoinWitnessDirection,
) -> Option<Vec<(&'static str, Option<&'static str>)>> {
    let JoinWitnessDirection::Exact(cases) = direction else {
        return None;
    };
    Some(
        cases
            .iter()
            .map(|case| {
                (
                    case.shape().as_str(),
                    case.null_extended_side().map(JoinSide::as_str),
                )
            })
            .collect(),
    )
}

fn reason_name(reason: ResidualConditionReason) -> &'static str {
    match reason {
        ResidualConditionReason::CrossColumnDisjunction => "cross_column_disjunction",
        ResidualConditionReason::LogicalNot => "logical_not",
        ResidualConditionReason::ColumnComparison => "column_comparison",
        ResidualConditionReason::ComputedExpression => "computed_expression",
        ResidualConditionReason::ComparisonSemantics => "comparison_semantics",
        ResidualConditionReason::LiteralTypeMismatch => "literal_type_mismatch",
        ResidualConditionReason::LossyCoercion => "lossy_coercion",
        ResidualConditionReason::OutOfRangeLiteral => "out_of_range_literal",
        ResidualConditionReason::UnknownSchemaColumn => "unknown_schema_column",
        ResidualConditionReason::SubqueryPredicate => "subquery_predicate",
        ResidualConditionReason::UnsupportedPredicate => "unsupported_predicate",
        ResidualConditionReason::ConstantFalseOrNull => "constant_false_or_null",
        ResidualConditionReason::Having => "having",
        ResidualConditionReason::Qualify => "qualify",
        ResidualConditionReason::OuterJoin => "outer_join",
        ResidualConditionReason::UnsupportedJoinKind => "unsupported_join_kind",
        ResidualConditionReason::RepeatedSourceInstance => "repeated_source_instance",
        ResidualConditionReason::Limit => "limit",
        ResidualConditionReason::Offset => "offset",
        ResidualConditionReason::Fetch => "fetch",
        ResidualConditionReason::DistinctOn => "distinct_on",
        ResidualConditionReason::TableSample => "table_sample",
        ResidualConditionReason::SetOperation => "set_operation",
        ResidualConditionReason::Top => "top",
        ResidualConditionReason::Prewhere => "prewhere",
        ResidualConditionReason::ConnectBy => "connect_by",
        ResidualConditionReason::AnalysisDiagnostic => "analysis_diagnostic",
        ResidualConditionReason::CorrelatedSubquery => "correlated_subquery",
    }
}

fn subquery_kind_name(kind: SubqueryMembershipKind) -> &'static str {
    match kind {
        SubqueryMembershipKind::Exists => "exists",
        SubqueryMembershipKind::NotExists => "not_exists",
        SubqueryMembershipKind::In => "in",
        SubqueryMembershipKind::NotIn => "not_in",
    }
}

fn expected_lineage(case: &Value) -> Vec<BTreeSet<(String, String)>> {
    case["projection_lineage"]
        .as_array()
        .expect("projection lineage")
        .iter()
        .map(|columns| {
            columns
                .as_array()
                .expect("lineage column list")
                .iter()
                .map(|column| {
                    let (relation, name) = column
                        .as_str()
                        .expect("physical column identity")
                        .split_once('.')
                        .expect("relation.column lineage");
                    (relation.to_owned(), name.to_owned())
                })
                .collect()
        })
        .collect()
}

fn assert_implementation_ref_resolves(reference: &str) {
    let (path, span) = reference
        .rsplit_once(':')
        .unwrap_or_else(|| panic!("{reference}: implementation ref lacks path:start[-end]"));
    let (start, end) = match span.split_once('-') {
        Some((start, end)) => (start, end),
        None => (span, span),
    };
    let start: usize = start
        .parse()
        .unwrap_or_else(|_| panic!("{reference}: non-numeric start line"));
    let end: usize = end
        .parse()
        .unwrap_or_else(|_| panic!("{reference}: non-numeric end line"));
    let full_path = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    let contents = std::fs::read_to_string(&full_path)
        .unwrap_or_else(|error| panic!("{reference}: unreadable implementation ref: {error}"));
    let line_count = contents.lines().count();
    assert!(
        start >= 1 && start <= end && end <= line_count,
        "{reference}: span {start}..={end} outside 1..={line_count}"
    );
    let anchor = IMPLEMENTATION_ANCHORS
        .iter()
        .find(|(registered, _)| *registered == reference)
        .unwrap_or_else(|| panic!("{reference}: no semantic anchor registered"))
        .1;
    let span = contents
        .lines()
        .skip(start - 1)
        .take(end - start + 1)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        span.contains(anchor),
        "{reference}: span does not contain the {anchor:?} semantic anchor"
    );
}

fn assert_implementation_refs_resolve(record: &Value, field: &str) {
    let refs = record[field]
        .as_array()
        .unwrap_or_else(|| panic!("{}: missing {field}", record["id"]));
    assert!(
        !refs.is_empty(),
        "{}: {field} must cite actual implementation",
        record["id"]
    );
    for reference in refs {
        assert_implementation_ref_resolves(
            reference
                .as_str()
                .unwrap_or_else(|| panic!("{}: {field} must be a string", record["id"])),
        );
    }
}

fn assert_evidence_ref_resolves(reference: &str) {
    let (path, needle) = if let Some((path, test_name)) = reference.split_once("::") {
        (path, Some(format!("fn {test_name}")))
    } else if let Some((path, anchor)) = reference.split_once('#') {
        (path, Some(anchor.to_owned()))
    } else {
        (reference, None)
    };
    let full_path = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    let contents = std::fs::read_to_string(&full_path)
        .unwrap_or_else(|error| panic!("{reference}: unreadable evidence ref: {error}"));
    if let Some(needle) = needle {
        assert!(
            contents.contains(&needle),
            "{reference}: {path} does not contain {needle:?}"
        );
    }
}

fn integer_bag(db: &Connection, sql: &str, columns: usize) -> Vec<Vec<Option<i64>>> {
    let mut statement = db.prepare(sql).expect("certified native DuckDB SQL");
    let rows = statement
        .query_map([], |row| {
            (0..columns)
                .map(|column| row.get::<usize, Option<i64>>(column))
                .collect::<Result<Vec<_>, _>>()
        })
        .expect("complete native rowset");
    let mut result: Vec<_> = rows
        .map(|row| row.expect("native integer/NULL row"))
        .collect();
    result.sort();
    result
}

fn scalar_i64(db: &Connection, sql: &str) -> i64 {
    db.query_row(sql, [], |row| row.get::<usize, i64>(0))
        .expect("native scalar count")
}

fn expected_bag(value: &Value) -> Vec<Vec<Option<i64>>> {
    let mut result: Vec<Vec<Option<i64>>> =
        serde_json::from_value(value.clone()).expect("frozen complete integer/NULL bag");
    result.sort();
    result
}

fn null_count(bag: &[Vec<Option<i64>>]) -> usize {
    bag.iter()
        .flat_map(|row| row.iter())
        .filter(|value| value.is_none())
        .count()
}

fn terminal_bag(db: &Connection, case: &Value) -> Vec<Vec<Option<i64>>> {
    integer_bag(
        db,
        case["native_duckdb_sql"]
            .as_str()
            .expect("native executable SQL"),
        case["expected_columns"].as_u64().expect("projection arity") as usize,
    )
}

#[test]
fn frozen_156_owned_cells_match_scope_registry_and_task_180_freeze() {
    let freeze = read(FREEZE);
    assert_eq!(freeze["schema_version"], 1);
    assert_eq!(freeze["task_id"], "TASK-203");
    assert_eq!(freeze["parent"], "TASK-88");
    assert_eq!(freeze["scope_source"], "docs/task-180-scope-split.json");
    assert_eq!(
        freeze["task_180_freeze"],
        "docs/task-180-acceptance-freeze.json"
    );
    assert_eq!(
        freeze["pending_review_source"],
        "docs/task-180-pending-review-task-193.json"
    );
    assert_eq!(
        freeze["native_oracle"],
        "docs/task-193-acceptance-freeze.json"
    );
    assert_eq!(
        freeze["source_instance_matrix"],
        "docs/task-193-source-instance-matrix-v2.json"
    );
    assert_eq!(freeze["positive_fixture_id"], "88-C203-P");
    assert_eq!(freeze["negative_fixture_id"], "88-C203-N");
    assert_eq!(freeze["case_count"], 12);
    assert_eq!(freeze["dialect_count"], 13);
    assert_eq!(freeze["cell_count"], 156);
    assert_eq!(freeze["native_vendor_execution_attested"], false);

    let dialects: Vec<_> = freeze["dialects"]
        .as_array()
        .expect("canonical dialect order")
        .iter()
        .map(|dialect| dialect.as_str().expect("dialect name"))
        .collect();
    assert_eq!(dialects, CANONICAL_DIALECTS);
    let dialect_set: BTreeSet<&str> = dialects.iter().copied().collect();
    assert_eq!(dialect_set, dialects::canonical_dialects().collect());

    let scope = read(SCOPE);
    let batch = scope["batches"]
        .as_array()
        .expect("scope split batches")
        .iter()
        .find(|batch| batch["task"] == "TASK-203")
        .expect("TASK-203 owned batch");
    assert_eq!(batch["owner"], "TASK-193");
    assert_eq!(batch["kind"], "original_independent_review");
    assert_eq!(batch["cell_count"], 156);
    let scope_cases: BTreeSet<String> = batch["case_ids"]
        .as_array()
        .expect("owned case ids")
        .iter()
        .map(|id| id.as_str().expect("case id").to_owned())
        .collect();
    assert_eq!(scope_cases.len(), 12);
    assert_eq!(
        scope_cases,
        OWNED_CASES.iter().map(|id| id.to_string()).collect()
    );

    let global = read(TASK_180_FREEZE);
    let global_cases = global["cases"].as_array().expect("TASK-180 cases");
    let expected_cells: BTreeSet<String> = global_cases
        .iter()
        .filter(|case| {
            case["id"]
                .as_str()
                .is_some_and(|id| scope_cases.contains(id))
        })
        .flat_map(|case| {
            case["cells"]
                .as_array()
                .expect("TASK-180 dialect cells")
                .iter()
                .map(|cell| cell["id"].as_str().expect("cell identity").to_owned())
        })
        .collect();
    assert_eq!(expected_cells.len(), 156);

    let pending = read(PENDING_193);
    let cases = freeze["cases"].as_array().expect("owned cases");
    assert_eq!(cases.len(), 12);
    let mut actual_cells = BTreeSet::new();
    let mut exact = 0;
    let mut residual = 0;
    let mut condition_exact = 0;
    let mut condition_residual = 0;
    let mut excluding_null = 0;
    let mut unbounded = 0;
    let mut class_d_cells = 0;
    for case in cases {
        let id = case["id"].as_str().expect("owned case id");
        assert!(scope_cases.contains(id), "{id}: not owned by TASK-203");
        let global_case = global_cases
            .iter()
            .find(|candidate| candidate["id"] == id)
            .expect("owned case in TASK-180 freeze");
        assert_eq!(case["original_sql"], global_case["sql"]);
        assert_eq!(case["feature_id"], global_case["feature_id"]);
        assert_eq!(case["owner"], global_case["owner"]);
        assert_eq!(case["owner_review_ref"], global_case["owner_review_ref"]);
        assert_eq!(
            case["adapter_review_ref"],
            global_case["adapter_review_ref"]
        );
        assert_eq!(case["original_canonical_class"], "C");
        assert_eq!(case["positive_fixture_id"], "88-C180-P");
        assert_eq!(case["negative_fixture_id"], "88-C180-N");
        assert_eq!(
            case["adapter_classification"],
            "direct_dbt_odcs_source_facts_equal"
        );
        assert_eq!(case["native_execution_attested"], false);
        match case["condition_exactness"]
            .as_str()
            .expect("condition status")
        {
            "exact" => condition_exact += 1,
            "residual" => condition_residual += 1,
            other => panic!("{id}: unexpected condition status {other}"),
        }
        match case["projected_domain_kind"]
            .as_str()
            .expect("projected domain kind")
        {
            "set_exclude_null" => excluding_null += 1,
            "unbounded" => unbounded += 1,
            other => panic!("{id}: unexpected projected domain {other}"),
        }
        let pending_case = pending["cases"]
            .as_array()
            .expect("pending TASK-193 cases")
            .iter()
            .find(|candidate| candidate["id"] == id)
            .expect("pending owned case");

        let cells = case["cells"].as_array().expect("13 owned cells");
        assert_eq!(cells.len(), 13);
        let cell_dialects: Vec<_> = cells
            .iter()
            .map(|cell| cell["dialect"].as_str().expect("cell dialect"))
            .collect();
        assert_eq!(cell_dialects, CANONICAL_DIALECTS);
        for cell in cells {
            let cell_id = cell["id"].as_str().expect("cell identity");
            let dialect = cell["dialect"].as_str().expect("cell dialect");
            assert_eq!(cell_id, format!("{id}/{dialect}"));
            let global_cell = global_case["cells"]
                .as_array()
                .expect("TASK-180 cells")
                .iter()
                .find(|candidate| candidate["dialect"] == dialect)
                .expect("frozen dialect cell");
            assert_eq!(
                cell["historical_canonical_class"], global_cell["original_canonical_class"],
                "{cell_id}: historical class must match the TASK-180 freeze"
            );
            if global_cell["original_canonical_class"] == "D" {
                class_d_cells += 1;
                assert_eq!(cell_id, "88-C177-S152/mssql");
            }
            let pending_cell = pending_case["cells"]
                .as_array()
                .expect("pending TASK-193 cells")
                .iter()
                .find(|candidate| candidate["id"] == cell_id)
                .expect("pending review cell");
            assert_eq!(
                cell["source_review_status"], pending_cell["review_status"],
                "{cell_id}: source review status must match TASK-193"
            );
            assert_eq!(cell["current_status"], "accepted", "{cell_id}");
            match cell["source_review_status"]
                .as_str()
                .expect("source review status")
            {
                "Exact" => exact += 1,
                "reviewed_conditional_residual" => residual += 1,
                other => panic!("{cell_id}: unexpected review status {other}"),
            }
            assert!(
                actual_cells.insert(cell_id.to_owned()),
                "{cell_id}: duplicate"
            );
        }
    }
    assert_eq!(
        actual_cells, expected_cells,
        "TASK-203 must not add or omit a frozen original cell"
    );
    assert_eq!((exact, residual), (130, 26));
    assert_eq!((condition_exact * 13, condition_residual * 13), (13, 143));
    assert_eq!((excluding_null * 13, unbounded * 13), (52, 104));
    assert_eq!(class_d_cells, 1, "only S152/mssql is historical class D");
}

#[test]
fn public_api_emits_strongest_sound_join_and_lateral_outcome_for_every_owned_cell() {
    let freeze = read(FREEZE);
    let catalog = catalog();
    let mut visited = BTreeSet::new();

    for case in freeze["cases"].as_array().expect("owned cases") {
        let id = case["id"].as_str().expect("case id");
        let sql = case["original_sql"].as_str().expect("original SQL");
        let arity = case["arity"].as_u64().expect("projected arity") as usize;
        let join_kinds: BTreeSet<&str> = case["join_kinds"]
            .as_array()
            .expect("join kinds")
            .iter()
            .map(|kind| kind.as_str().expect("join kind"))
            .collect();
        let expected_condition = case["condition_exactness"]
            .as_str()
            .expect("condition status");
        let expected_reason = case["condition_residual_reason"].as_str();
        let expected_domain = case["projected_domain_kind"].as_str().expect("domain kind");
        let expected_equalities = case["equality_count"].as_u64().expect("equality count") as usize;
        let expected_lineage = expected_lineage(case);
        let expected_witness_kind = case["join_witness_kind"].as_str();
        let expected_subquery = case["subquery_witness_kind"].as_str();

        for cell in case["cells"].as_array().expect("13 cells") {
            let name = cell["dialect"].as_str().expect("dialect");
            let cell_id = cell["id"].as_str().expect("cell id");
            assert!(visited.insert(cell_id.to_owned()));

            let dialect = dialect_from_name(name).expect("public parser");
            let input = SqlInput::inline(sql);
            let configured = [ConfiguredSqlInput::new(
                "task203-join-lateral-certification",
                &input,
                name,
                dialect.as_ref(),
            )];
            let bundle = analyze_configured_inputs_with_catalog(&configured, &catalog)
                .unwrap_or_else(|error| panic!("{cell_id}: configured analysis: {error}"));
            let ComposedSemantics::Resolved(composed) = bundle
                .layers()
                .last()
                .expect("one joined output")
                .composed_semantics()
            else {
                panic!("{cell_id}: join may not silently lose its typed output");
            };

            let columns = composed.output().columns();
            assert_eq!(columns.len(), arity, "{cell_id}: projection arity");
            for (column, expected) in columns.iter().zip(&expected_lineage) {
                let actual: BTreeSet<(String, String)> = column
                    .lineage()
                    .iter()
                    .map(|source| (source.relation().to_owned(), source.column().to_owned()))
                    .collect();
                assert_eq!(&actual, expected, "{cell_id}: physical lineage");
                match expected_domain {
                    "set_exclude_null" => assert!(
                        excludes_null(column.domain()),
                        "{cell_id}: strongest sound key domain must exclude NULL: {:?}",
                        column.domain()
                    ),
                    "unbounded" => assert!(
                        matches!(column.domain(), ValueDomain::Unbounded),
                        "{cell_id}: anti/subquery/non-equi/lateral boundary must stay Unbounded: {:?}",
                        column.domain()
                    ),
                    other => panic!("{cell_id}: unexpected domain kind {other}"),
                }
            }

            let status = match expected_condition {
                "exact" => ConditionExactnessStatus::Exact,
                "residual" => ConditionExactnessStatus::Residual,
                other => panic!("{cell_id}: unexpected condition status {other}"),
            };
            assert_eq!(
                composed.condition_exactness().status(),
                status,
                "{cell_id}: condition exactness"
            );
            let residual = composed.condition_exactness().residual_conditions();
            match expected_reason {
                None => assert!(residual.is_empty(), "{cell_id}: unexpected residual"),
                Some(reason) => assert!(
                    residual
                        .iter()
                        .any(|condition| reason_name(condition.reason()) == reason),
                    "{cell_id}: expected explicit residual {reason}, got {:?}",
                    residual
                        .iter()
                        .map(|condition| reason_name(condition.reason()))
                        .collect::<Vec<_>>()
                ),
            }

            let equalities = composed.join_equalities();
            assert_eq!(
                equalities.len(),
                expected_equalities,
                "{cell_id}: canonical equality list"
            );
            for equality in equalities {
                assert!(
                    join_kinds.contains(join_kind_name(equality.join_kind())),
                    "{cell_id}: equality join kind {} outside the frozen join kinds",
                    join_kind_name(equality.join_kind())
                );
            }

            let witnesses = composed.join_witnesses();
            match expected_witness_kind {
                None => {
                    assert!(
                        witnesses.is_empty(),
                        "{cell_id}: subquery-only shape carries no join witness"
                    );
                    let subqueries = composed.subquery_witnesses();
                    assert_eq!(
                        subqueries.len(),
                        1,
                        "{cell_id}: exactly one subquery membership witness"
                    );
                    assert_eq!(
                        subquery_kind_name(subqueries[0].witness().kind()),
                        expected_subquery.expect("frozen subquery kind"),
                        "{cell_id}: subquery membership kind"
                    );
                }
                Some(kind) => {
                    assert_eq!(witnesses.len(), 1, "{cell_id}: exactly one join witness");
                    let witness = &witnesses[0];
                    assert_eq!(
                        join_kind_name(witness.kind()),
                        kind,
                        "{cell_id}: join witness kind"
                    );
                    let qualifying_status = case["join_witness_qualifying_status"]
                        .as_str()
                        .expect("qualifying status");
                    let rejected_status = case["join_witness_rejected_status"]
                        .as_str()
                        .expect("rejected status");
                    assert_eq!(
                        direction_status(witness.qualifying()),
                        qualifying_status,
                        "{cell_id}: qualifying witness direction"
                    );
                    assert_eq!(
                        direction_status(witness.rejected()),
                        rejected_status,
                        "{cell_id}: rejected witness direction"
                    );
                    let expected_witness_reason = cell["join_witness_residual_reason_override"]
                        .as_str()
                        .or_else(|| case["join_witness_residual_reason"].as_str());
                    match expected_witness_reason {
                        None => {
                            assert_eq!(direction_reason(witness.qualifying()), None, "{cell_id}");
                            assert_eq!(direction_reason(witness.rejected()), None, "{cell_id}");
                        }
                        Some(reason) => {
                            assert_eq!(
                                direction_reason(witness.qualifying()),
                                Some(reason),
                                "{cell_id}: qualifying residual reason"
                            );
                            assert_eq!(
                                direction_reason(witness.rejected()),
                                Some(reason),
                                "{cell_id}: rejected residual reason"
                            );
                        }
                    }
                    if id == "88-C177-S055" {
                        assert_eq!(
                            exact_cases(witness.qualifying()),
                            Some(vec![("left_unmatched", None)]),
                            "{cell_id}: ANTI qualifies unmatched left rows"
                        );
                        assert_eq!(
                            exact_cases(witness.rejected()),
                            Some(vec![("matched", None)]),
                            "{cell_id}: ANTI rejects matched LEFT rows"
                        );
                    }
                }
            }
        }
    }
    assert_eq!(visited.len(), 156);
}

#[test]
fn independent_duckdb_source_terminal_and_negative_bags_match_frozen_oracles() {
    let freeze = read(FREEZE);
    let native = read(TASK_193_FREEZE);
    let matrix = read(TASK_193_MATRIX);
    let db = Connection::open_in_memory().expect("DuckDB in-memory source");
    db.execute_batch(
        native["source_setup"]
            .as_str()
            .expect("pinned complete source setup"),
    )
    .expect("materialize closed source population");
    for (relation, columns) in [("orders", 2), ("customers", 2), ("products", 1)] {
        assert_eq!(
            integer_bag(&db, &format!("SELECT * FROM {relation}"), columns),
            expected_bag(&native["complete_source_bags"][relation]),
            "{relation} source retains duplicate rows and SQL NULL"
        );
    }

    let rows = matrix["rows"].as_array().expect("TASK-193 matrix rows");
    let natives = native["cases"].as_array().expect("TASK-193 frozen cases");
    for case in freeze["cases"].as_array().expect("owned cases") {
        let id = case["id"].as_str().expect("case id");
        let original_sql = case["original_sql"].as_str().expect("original SQL");
        let native_case = natives
            .iter()
            .find(|candidate| candidate["id"] == id)
            .unwrap_or_else(|| panic!("{id}: missing TASK-193 native case"));
        let row = rows
            .iter()
            .find(|candidate| candidate["case_id"] == id)
            .unwrap_or_else(|| panic!("{id}: missing source-instance row"));
        assert_eq!(row["original_sql"], original_sql, "{id}: SQL drift");
        assert_eq!(native_case["sql"], original_sql, "{id}: SQL drift");
        assert_eq!(
            row["expected_original_terminal_bag"], native_case["expected_terminal_bag"],
            "{id}: independent terminal bags disagree"
        );
        assert_eq!(
            row["expected_source_instance_count"], case["expected_source_occurrences"],
            "{id}: frozen source occurrence count"
        );
        assert_eq!(
            native_case["expected_terminal_bag"]
                .as_array()
                .expect("terminal bag")
                .len(),
            case["expected_terminal_occurrences"]
                .as_u64()
                .expect("terminal occurrences") as usize,
            "{id}: frozen terminal occurrence count"
        );

        let terminal = terminal_bag(&db, native_case);
        assert_eq!(
            terminal,
            expected_bag(&native_case["expected_terminal_bag"]),
            "{id}: complete terminal bag with NULLs and duplicate multiplicity"
        );
        assert_eq!(
            null_count(&terminal),
            null_count(&expected_bag(&native_case["expected_terminal_bag"])),
            "{id}: explicit terminal NULL occurrences"
        );

        let instance_columns = row["expected_source_instance_bag"]
            .as_array()
            .expect("source-instance bag")
            .first()
            .and_then(|entry| entry.as_array())
            .map_or(1, Vec::len);
        assert_eq!(
            integer_bag(
                &db,
                row["source_instance_sql"]
                    .as_str()
                    .expect("source-instance SQL"),
                instance_columns
            ),
            expected_bag(&row["expected_source_instance_bag"]),
            "{id}: complete source-instance bag"
        );

        let probe = &row["truth_probe"];
        if !probe["predicate"].is_null() {
            let cartesian = probe["cartesian_source_sql"]
                .as_str()
                .expect("cartesian source");
            let mut sides = cartesian.split(" CROSS JOIN ");
            let left_alias = sides
                .next()
                .expect("left Cartesian source")
                .split_whitespace()
                .last()
                .expect("left source alias");
            let right_alias = sides
                .next()
                .expect("right Cartesian source")
                .split_whitespace()
                .last()
                .expect("right source alias");
            let predicate = probe["predicate"].as_str().expect("join predicate");
            let true_pairs = expected_bag(&probe["expected_true_pairs"]);
            let false_pairs = expected_bag(&probe["expected_false_pairs"]);
            let unknown_pairs = expected_bag(&probe["expected_unknown_pairs"]);
            for (suffix, expected) in [
                ("IS TRUE", &true_pairs),
                ("IS FALSE", &false_pairs),
                ("IS UNKNOWN", &unknown_pairs),
            ] {
                assert_eq!(
                    integer_bag(
                        &db,
                        &format!(
                            "SELECT {left_alias}.rowid, {right_alias}.rowid FROM {cartesian} WHERE ({predicate}) {suffix}"
                        ),
                        2
                    ),
                    *expected,
                    "{id}: {suffix} source-instance partition"
                );
            }
            let mut complete = true_pairs.clone();
            complete.extend(false_pairs.iter().cloned());
            complete.extend(unknown_pairs.iter().cloned());
            complete.sort();
            let pair_count = probe["expected_pair_count"].as_u64().expect("pair count") as usize;
            assert_eq!(
                complete.len(),
                pair_count,
                "{id}: frozen complete pair count"
            );
            let cartesian_count = scalar_i64(&db, &format!("SELECT COUNT(*) FROM {cartesian}"));
            assert_eq!(
                cartesian_count as usize, pair_count,
                "{id}: frozen pair count must equal the native Cartesian population"
            );
            assert_eq!(
                complete,
                ok_pairs(&true_pairs, &false_pairs, &unknown_pairs),
                "{id}: every source pair is TRUE, FALSE or UNKNOWN exactly once"
            );
        }
    }
}

fn ok_pairs(
    true_pairs: &[Vec<Option<i64>>],
    false_pairs: &[Vec<Option<i64>>],
    unknown_pairs: &[Vec<Option<i64>>],
) -> Vec<Vec<Option<i64>>> {
    let mut complete = true_pairs.to_vec();
    complete.extend(false_pairs.iter().cloned());
    complete.extend(unknown_pairs.iter().cloned());
    complete.sort();
    complete
}

#[test]
fn independent_review_ledger_and_signoff_promote_only_the_156_owned_cells() {
    let freeze = read(FREEZE);
    let ledger = read(LEDGER);
    assert_eq!(ledger["schema_version"], 1);
    assert_eq!(ledger["task_id"], "TASK-203");
    assert_eq!(ledger["parent"], "TASK-88");
    assert_eq!(ledger["case_count"], 12);
    assert_eq!(ledger["cell_count"], 156);
    assert_eq!(
        ledger["reviewed_commit_role"],
        "semantic_implementation_commit"
    );
    assert!(
        ledger["reviewed_commit_pending_exact_head_pin"].is_boolean(),
        "the exact-head pin disposition must stay explicit"
    );
    let reviewed_commit = ledger["reviewed_commit"]
        .as_str()
        .expect("reviewed commit identity");
    assert_eq!(
        reviewed_commit.len(),
        40,
        "reviewed commit must be a full SHA"
    );

    let frozen: BTreeSet<String> = freeze["cases"]
        .as_array()
        .expect("owned cases")
        .iter()
        .flat_map(|case| {
            case["cells"]
                .as_array()
                .expect("13 cells")
                .iter()
                .map(|cell| cell["id"].as_str().expect("cell id").to_owned())
        })
        .collect();
    assert_eq!(frozen.len(), 156);

    let cases = ledger["cases"].as_array().expect("12 case records");
    assert_eq!(cases.len(), 12);
    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let frozen_case = freeze_case(&freeze, id);
        assert_eq!(case["original_sql"], frozen_case["original_sql"]);
        assert_eq!(case["feature_id"], frozen_case["feature_id"]);
        assert_eq!(case["owner"], frozen_case["owner"]);
        assert_eq!(case["owner_review_ref"], frozen_case["owner_review_ref"]);
        assert_eq!(
            case["adapter_review_ref"],
            frozen_case["adapter_review_ref"]
        );
        assert_eq!(
            case["typed_outcome_policy"]["join_kinds"],
            frozen_case["join_kinds"]
        );
        assert_eq!(
            case["typed_outcome_policy"]["condition_exactness"],
            frozen_case["condition_exactness"]
        );
        assert_eq!(
            case["typed_outcome_policy"]["condition_residual_reason"],
            frozen_case["condition_residual_reason"]
        );
        assert_eq!(
            case["typed_outcome_policy"]["projected_domain_kind"],
            frozen_case["projected_domain_kind"]
        );
        assert_eq!(
            case["typed_outcome_policy"]["join_witness_kind"],
            frozen_case["join_witness_kind"]
        );
        assert_implementation_refs_resolve(case, "semantic_implementation_refs");
    }

    let records = ledger["cells"].as_array().expect("156 cell records");
    assert_eq!(records.len(), 156);
    let mut reviewed = BTreeSet::new();
    let mut exact = 0;
    let mut residual = 0;
    for record in records {
        let id = record["id"].as_str().expect("reviewed cell id");
        assert!(reviewed.insert(id.to_owned()), "{id}: duplicate review");
        assert!(
            frozen.contains(id),
            "{id}: review outside the frozen matrix"
        );
        for field in [
            "dialect",
            "reviewed_implementation_refs",
            "public_api_outcome",
            "native_evidence_ref",
            "negative_control",
            "adapter_classification",
            "proof_status",
            "evidence_refs",
            "reviewed_commit",
            "reviewer",
        ] {
            assert!(
                !record[field].is_null() && record[field] != "",
                "{id}: missing review field {field}"
            );
        }
        assert_eq!(record["reviewed_commit"], reviewed_commit);
        assert_eq!(record["native_execution_attested"], false);
        assert_implementation_refs_resolve(record, "reviewed_implementation_refs");
        let source_case = id.split_once('/').expect("case/dialect").0;
        let frozen_case = freeze_case(&freeze, source_case);
        let frozen_cell = frozen_case["cells"]
            .as_array()
            .expect("13 cells")
            .iter()
            .find(|cell| cell["id"] == id)
            .expect("frozen cell");
        assert_eq!(record["dialect"], frozen_cell["dialect"]);
        assert_eq!(record["proof_status"], frozen_cell["source_review_status"]);
        let expected_witness_reason = frozen_cell["join_witness_residual_reason_override"]
            .as_str()
            .or_else(|| frozen_case["join_witness_residual_reason"].as_str());
        let public_api_outcome = record["public_api_outcome"]
            .as_str()
            .expect("public API outcome");
        match expected_witness_reason {
            Some(reason) => assert!(
                public_api_outcome.contains(&format!("residual={reason}")),
                "{id}: public API outcome must carry frozen witness reason {reason}: {public_api_outcome}"
            ),
            None => assert!(
                !public_api_outcome.contains("residual="),
                "{id}: public API outcome must not invent a witness reason: {public_api_outcome}"
            ),
        }
        match record["proof_status"].as_str().expect("proof status") {
            "Exact" => exact += 1,
            "reviewed_conditional_residual" => residual += 1,
            other => panic!("{id}: unexpected proof status {other}"),
        }
        let evidence_refs = record["evidence_refs"]
            .as_array()
            .expect("evidence refs array");
        assert!(!evidence_refs.is_empty(), "{id}: no evidence refs");
        for reference in evidence_refs {
            assert_evidence_ref_resolves(
                reference
                    .as_str()
                    .unwrap_or_else(|| panic!("{id}: evidence ref must be a string")),
            );
        }
    }
    assert_eq!(reviewed, frozen);
    assert_eq!((exact, residual), (130, 26));

    let signoff = read(SIGNOFF);
    let approved = signoff["approved_cells"]
        .as_array()
        .expect("independently reviewed cells");
    assert_eq!(approved.len(), 884);
    assert_eq!(
        approved.len() - 156,
        728,
        "exactly the prior 728 approvals precede TASK-203"
    );
    for prior in &approved[..728] {
        assert!(
            prior["task_203_evidence_ref"].is_null(),
            "{}: prior approval must not carry a TASK-203 field",
            prior["id"]
        );
    }

    let promoted = &approved[728..];
    let mut promoted_ids = BTreeSet::new();
    let mut expected_order = Vec::new();
    for case in freeze["cases"].as_array().expect("owned cases") {
        for dialect in case["cells"].as_array().expect("13 cells") {
            expected_order.push(dialect["id"].as_str().expect("cell id").to_owned());
        }
    }
    let promoted_order: Vec<_> = promoted
        .iter()
        .map(|record| record["id"].as_str().expect("promoted id").to_owned())
        .collect();
    assert_eq!(
        promoted_order, expected_order,
        "promotions must stay in case and canonical dialect order"
    );
    for record in promoted {
        let id = record["id"].as_str().expect("promoted cell id");
        assert!(
            promoted_ids.insert(id.to_owned()),
            "{id}: duplicate promotion"
        );
        let ledger_record = records
            .iter()
            .find(|record| record["id"] == id)
            .expect("promotion must come from the TASK-203 ledger");
        assert_eq!(record["dialect"], ledger_record["dialect"]);
        assert_eq!(
            record["task_203_evidence_ref"],
            format!("docs/task-203-independent-semantic-review.json#{id}")
        );
        assert_eq!(
            record["source_review_cell"],
            format!("docs/task-180-pending-review-task-193.json#{id}")
        );
        assert_eq!(
            record["proof_status"], ledger_record["proof_status"],
            "{id}: promotion must match the reviewed ledger"
        );
        let frozen_cell = freeze["cases"]
            .as_array()
            .expect("owned cases")
            .iter()
            .flat_map(|case| case["cells"].as_array().expect("13 cells"))
            .find(|cell| cell["id"] == id)
            .expect("frozen promoted cell");
        assert_eq!(
            record["original_canonical_class"], frozen_cell["historical_canonical_class"],
            "{id}: promotion must keep the frozen historical class"
        );
        assert_eq!(record["native_execution_attested"], false);
        assert!(
            record["native_execution_evidence"].is_null(),
            "{id}: no native vendor execution is attested"
        );
        assert_eq!(record["reviewed_commit"], reviewed_commit);
    }
    assert_eq!(promoted_ids, frozen);

    assert_eq!(signoff["task180_signed_off"], false);
    assert_eq!(signoff["parent88_signed_off"], false);
    assert_eq!(signoff["release91_approved"], false);

    let manifest = read(MANIFEST);
    let gate = &manifest["task_180_complete_dialect_gate"];
    assert_eq!(
        gate["original_cells_still_awaiting_individual_release_review"],
        1235
    );
    assert_eq!(gate["task_200_certified_cells"], 143);
    assert_eq!(gate["approved_cells_after_task_200"], 481);
    assert_eq!(gate["task_201_certified_cells"], 91);
    assert_eq!(gate["approved_cells_after_task_201"], 572);
    assert_eq!(gate["task_202_certified_cells"], 156);
    assert_eq!(gate["approved_cells_after_task_202"], 728);
    assert_eq!(gate["task_203_certified_cells"], 156);
    assert_eq!(gate["approved_cells_after_task_203"], 884);
    assert_eq!(
        approved.len() as u64
            + gate["original_cells_still_awaiting_individual_release_review"]
                .as_u64()
                .expect("awaiting count"),
        signoff["required_dialect_cells"]
            .as_u64()
            .expect("required dialect cells")
    );
    assert_eq!(gate["complete_matrix_release_approved"], false);
    assert_eq!(gate["all_mandatory_cells_signed_off"], false);

    let certification = &manifest["task_203_join_and_lateral_certification"];
    assert_eq!(certification["owner"], "TASK-203");
    assert_eq!(certification["parent"], "TASK-88");
    assert_eq!(
        certification["freeze"],
        "docs/task-203-acceptance-freeze.json"
    );
    assert_eq!(
        certification["independent_review"],
        "docs/task-203-independent-semantic-review.json"
    );
    assert_eq!(certification["case_count"], 12);
    assert_eq!(certification["dialect_count"], 13);
    assert_eq!(certification["cell_count"], 156);
    assert_eq!(certification["exact_cells"], 130);
    assert_eq!(certification["reviewed_conditional_residual_cells"], 26);
    assert_eq!(certification["set_exclude_null_cells"], 52);
    assert_eq!(certification["unbounded_cells"], 104);
    assert_eq!(certification["condition_exact_cells"], 13);
    assert_eq!(certification["condition_residual_cells"], 143);
    assert_eq!(
        certification["external_vendor_native_execution_attested"],
        false
    );
    assert_eq!(certification["parent_task88_signed_off"], false);
    assert_eq!(certification["release_approved"], false);
}

#[test]
fn exists_not_exists_anti_non_equi_repeated_and_lateral_keep_their_frozen_nullable_bounds() {
    let freeze = read(FREEZE);
    let catalog = catalog();
    let db = Connection::open_in_memory().expect("DuckDB in-memory source");
    db.execute_batch(
        read(TASK_193_FREEZE)["source_setup"]
            .as_str()
            .expect("pinned source setup"),
    )
    .expect("closed source population");
    let natives = read(TASK_193_FREEZE);
    let native_cases = natives["cases"].as_array().expect("native cases");

    for case in freeze["cases"].as_array().expect("owned cases") {
        let id = case["id"].as_str().expect("case id");
        let sql = case["original_sql"].as_str().expect("SQL");
        let expected_domain = case["projected_domain_kind"].as_str().expect("domain kind");
        let dialect = dialect_from_name("duckdb").expect("DuckDB dialect");
        let input = SqlInput::inline(sql);
        let configured = [ConfiguredSqlInput::new(
            "task203-null-bounds",
            &input,
            "duckdb",
            dialect.as_ref(),
        )];
        let bundle = analyze_configured_inputs_with_catalog(&configured, &catalog)
            .unwrap_or_else(|error| panic!("{id}: configured analysis: {error}"));
        let ComposedSemantics::Resolved(composed) = bundle
            .layers()
            .last()
            .expect("one output layer")
            .composed_semantics()
        else {
            panic!("{id}: nullable boundary must keep a resolved output");
        };
        let [column] = composed.output().columns() else {
            panic!("{id}: expected one projected column");
        };
        let domain_allows_null = column.domain().admits_null() != Some(false);
        match expected_domain {
            "set_exclude_null" => assert!(
                !domain_allows_null,
                "{id}: ordinary equality must exclude the NULL key: {:?}",
                column.domain()
            ),
            "unbounded" => assert!(
                matches!(column.domain(), ValueDomain::Unbounded),
                "{id}: NULL-preserving boundary must stay Unbounded: {:?}",
                column.domain()
            ),
            other => panic!("{id}: unexpected domain kind {other}"),
        }

        let native_case = native_cases
            .iter()
            .find(|candidate| candidate["id"] == id)
            .expect("native case");
        let terminal = terminal_bag(&db, native_case);
        match id {
            "88-C177-S055" => {
                assert_eq!(
                    native_case["original_duckdb_syntax_boundary"],
                    "original_LEFT_ANTI_rejected_by_duckdb_parser"
                );
                assert!(
                    db.prepare(sql).is_err(),
                    "88-C177-S055: DuckDB rejects the original LEFT ANTI spelling"
                );
                assert_eq!(
                    terminal,
                    vec![vec![None], vec![Some(3)], vec![Some(4)]],
                    "88-C177-S055: ANTI preserves the unmatched NULL-key left row"
                );
                assert_eq!(null_count(&terminal), 1);
            }
            "88-C177-S056" => {
                assert_eq!(
                    null_count(&terminal),
                    0,
                    "{id}: EXISTS rejects the NULL key"
                );
                assert_eq!(
                    terminal.iter().filter(|row| row[0] == Some(1)).count(),
                    2,
                    "{id}: duplicate matching left rows survive separately"
                );
            }
            "88-C177-S057" => {
                assert_eq!(
                    null_count(&terminal),
                    1,
                    "{id}: NOT EXISTS preserves the NULL-key left row"
                );
            }
            "88-C177-S058" => {
                assert_eq!(
                    null_count(&terminal),
                    1,
                    "{id}: a non-equi TRUE match keeps the NULL-id source row"
                );
            }
            "88-C177-S059" => {
                assert_eq!(
                    null_count(&terminal),
                    4,
                    "{id}: <= keeps the NULL-id source rows as explicit output NULLs"
                );
            }
            "88-C177-S060" => {
                assert!(
                    terminal.is_empty(),
                    "{id}: the frozen computed join is empty"
                );
            }
            "88-C177-S061" => {
                assert_eq!(
                    null_count(&terminal),
                    1,
                    "{id}: the disjunction TRUE region keeps the NULL-id source row"
                );
            }
            "88-C177-S062" | "88-C177-S065" => {
                assert_eq!(null_count(&terminal), 0, "{id}: equality excludes NULL");
                assert_eq!(
                    terminal.iter().filter(|row| row[0] == Some(1)).count(),
                    4,
                    "{id}: 2 x 2 duplicate matches stay as four output rows"
                );
            }
            "88-C177-S063" => {
                assert_eq!(null_count(&terminal), 0, "{id}: equality excludes NULL");
                assert_eq!(
                    terminal.iter().filter(|row| row[0] == Some(1)).count(),
                    8,
                    "{id}: chained duplicate matches stay as eight output rows"
                );
            }
            "88-C177-S064" => {
                assert_eq!(null_count(&terminal), 0, "{id}: equality excludes NULL");
                assert_eq!(
                    terminal.iter().filter(|row| row[0] == Some(1)).count(),
                    4,
                    "{id}: chained duplicate matches stay as four output rows"
                );
            }
            "88-C177-S152" => {
                assert_eq!(
                    native_case["original_duckdb_syntax_boundary"],
                    "MSSQL_different_AST_requires_TASK_179_TASK_191_adjudication"
                );
                assert_eq!(
                    null_count(&terminal),
                    1,
                    "{id}: the correlated NULL id still yields one NULL terminal row"
                );
                assert_eq!(
                    terminal,
                    vec![
                        vec![None],
                        vec![Some(1)],
                        vec![Some(1)],
                        vec![Some(2)],
                        vec![Some(3)],
                        vec![Some(4)],
                    ],
                    "{id}: LATERAL keeps every outer row exactly once"
                );
            }
            other => panic!("{other}: unexpected owned case"),
        }
    }

    // The public source-free analyzer must not silently drop any parser-accepted
    // original SQL; the source-typed configuration owns the strongest domain.
    for case in freeze["cases"].as_array().expect("owned cases") {
        let id = case["id"].as_str().expect("case id");
        let sql = case["original_sql"].as_str().expect("original SQL");
        for dialect in case["cells"].as_array().expect("13 cells") {
            let name = dialect["dialect"].as_str().expect("dialect");
            let public = analyze_sql(
                sql,
                name,
                dialect_from_name(name)
                    .expect("canonical dialect parser")
                    .as_ref(),
            )
            .unwrap_or_else(|error| panic!("{id}/{name}: public analysis: {error}"));
            let wire = read(&to_json(&public));
            let columns = wire["inputs"][0]["statements"][0]["output"]["columns"]
                .as_array()
                .expect("explicit output columns");
            assert_eq!(
                columns.len(),
                case["arity"].as_u64().expect("frozen projection arity") as usize,
                "{id}/{name}: public projection arity"
            );
            for column in columns {
                assert!(
                    column["domain"].is_object(),
                    "{id}/{name}: every output domain stays explicit"
                );
            }
        }
    }
}
