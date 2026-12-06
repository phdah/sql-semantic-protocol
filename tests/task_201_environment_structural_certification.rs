//! TASK-201: independently certify the seven remaining original scalar
//! environment and structural-type cases across all thirteen public parser
//! dialects. A parsed statement is not a proof: these tests require an explicit
//! typed outcome and an independent DuckDB source/terminal partition. The
//! evidence remains source-bounded; no external vendor/session execution is
//! attested.

mod common;

#[path = "common/dialects.rs"]
mod dialects;

use std::collections::BTreeSet;

use duckdb::Connection;
use serde_json::Value;
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, analyze_inputs, analyze_sql, dialect_from_name,
    to_json, BooleanTruthCase, BooleanWitnessDirection, ComparisonAssumption, ComposedSemantics,
    ConditionExactnessStatus, ConfiguredSqlInput, RelationCatalog, SqlInput, ValueDomain,
};

const FREEZE: &str = include_str!("../docs/task-201-acceptance-freeze.json");
const LEDGER: &str = include_str!("../docs/task-201-independent-semantic-review.json");
const SCOPE: &str = include_str!("../docs/task-180-scope-split.json");
const TASK_180_FREEZE: &str = include_str!("../docs/task-180-acceptance-freeze.json");
const TASK_200_FREEZE: &str = include_str!("../docs/task-200-acceptance-freeze.json");
const TASK_202_FREEZE: &str = include_str!("../docs/task-202-acceptance-freeze.json");
const TASK_203_FREEZE: &str = include_str!("../docs/task-203-acceptance-freeze.json");
const NATIVE: &str = include_str!("../docs/task-192-native-partitions.json");
const ENV: &str = include_str!("../docs/task-177-predicate-environment-oracles.json");
const NAN_SOURCE: &str = include_str!("../docs/task-177-final-native-deterministic.json");
const ORDERING_SOURCE: &str = include_str!("../docs/task-177-native-expansion.json");
const SIGNOFF: &str = include_str!("../docs/task-180-final-signoff-evidence.json");
const MANIFEST: &str = include_str!("../docs/coverage-manifest.json");
/// The reviewed tree commit (the TASK-200 merge on `main`). TASK-201 adds no
/// `src/` change, so this tree is the semantic implementation under review. A
/// plan-commit reference must never return here.
const REVIEWED_COMMIT: &str = "6ef6f503b80911a20b568e7570b785052516f2a7";

const OWNED_CASES: [&str; 7] = [
    "88-C177-S037",
    "88-C177-S038",
    "88-C177-S039",
    "88-C177-S040",
    "88-C177-S041",
    "88-C177-S042",
    "88-C177-S179",
];

fn read(raw: &str) -> Value {
    serde_json::from_str(raw).expect("versioned TASK-201 evidence")
}

/// Expected semantic token inside each cited implementation span. The span
/// bounds alone do not prove that the cited lines carry the claimed law, and
/// the working tree is the reviewed tree because TASK-201 changes no `src/`
/// file after the pinned commit.
const IMPLEMENTATION_ANCHORS: &[(&str, &str)] = &[
    (
        "src/analysis/exactness.rs:6-66",
        "ComparisonAssumption::BinaryCollation",
    ),
    ("src/analysis/exactness.rs:156-167", "predicate_exactness"),
    (
        "src/analysis/exactness.rs:291-315",
        "requires_unproved_nan_text_coercion",
    ),
    (
        "src/analysis/exactness.rs:355-368",
        "where:nan_implicit_cast",
    ),
    ("src/analysis/exactness.rs:469-490", "AnalysisDiagnostic"),
    ("src/analysis/exactness.rs:498-512", "unsupported_order_by"),
    ("src/analysis/exactness.rs:709-733", "ComputedExpression"),
    ("src/analysis/exactness.rs:806-817", "Predicate::Between"),
    ("src/analysis/exactness.rs:826-831", "BooleanExpression"),
    ("src/analysis/expressions.rs:365-399", "cast to STRUCT"),
    (
        "src/analysis/expressions.rs:422-428",
        "unsupported_expression",
    ),
    ("src/analysis/features.rs:99-110", "unsupported_order_by"),
    (
        "src/analysis/functions.rs:429-455",
        "analyze_unary_expression",
    ),
    (
        "src/analysis/functions.rs:495-508",
        "unsupported_expression",
    ),
    (
        "src/analysis/functions.rs:524-535",
        "unsupported_expression_with_canonical_reason",
    ),
    ("src/analysis/predicates.rs:390-399", "Expr::Between"),
    ("src/analysis/predicates.rs:442-455", "BooleanExpression"),
    (
        "src/analysis/queries.rs:371-382",
        "comparison_domain_exactness",
    ),
    ("src/analysis/queries.rs:448-458", "StringEvidence"),
    ("src/boolean_witness.rs:825-855", "recheck_truth_directions"),
    ("src/boolean_witness.rs:1430-1470", "Predicate::Between"),
];

/// Resolve a `path:start` or `path:start-end` implementation reference against
/// the file at `CARGO_MANIFEST_DIR`, asserting a non-empty in-bounds span that
/// contains the registered semantic anchor.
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

/// Resolve one ledger evidence reference against the reviewed tree. A test
/// reference (`path::test_name`) must name a real test function, a document
/// anchor (`path#anchor`) must appear in the file, and a bare path must exist.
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

fn freeze_case<'a>(freeze: &'a Value, id: &str) -> &'a Value {
    freeze["cases"]
        .as_array()
        .expect("frozen TASK-201 cases")
        .iter()
        .find(|case| case["id"] == id)
        .unwrap_or_else(|| panic!("{id}: missing frozen owned case"))
}

fn sorted_ids(db: &Connection, sql: &str) -> Vec<i64> {
    let mut statement = db.prepare(sql).expect("native source or truth SQL");
    let rows = statement
        .query_map([], |row| row.get::<_, i64>(0))
        .expect("native integer rows");
    let mut values: Vec<_> = rows.map(|row| row.expect("native identity")).collect();
    values.sort();
    values
}

fn sorted_bag(db: &Connection, sql: &str) -> Vec<Option<i64>> {
    let mut statement = db.prepare(sql).expect("native terminal SQL");
    let rows = statement
        .query_map([], |row| row.get::<_, Option<i64>>(0))
        .expect("native nullable terminal rows");
    let mut values: Vec<_> = rows.map(|row| row.expect("native terminal")).collect();
    values.sort();
    values
}

fn ordered_bag(db: &Connection, sql: &str) -> Vec<Option<i64>> {
    let mut statement = db.prepare(sql).expect("native ordered terminal SQL");
    let rows = statement
        .query_map([], |row| row.get::<_, Option<i64>>(0))
        .expect("native ordered terminal rows");
    rows.map(|row| row.expect("native ordered terminal"))
        .collect()
}

fn scalar_bool(db: &Connection, sql: &str) -> bool {
    let mut statement = db.prepare(sql).expect("native scalar truth SQL");
    let mut rows = statement.query([]).expect("native scalar truth rows");
    let row = rows
        .next()
        .expect("native scalar truth row fetch")
        .expect("native scalar truth row");
    row.get::<_, bool>(0).expect("native boolean scalar")
}

fn frozen_ids(case: &Value, key: &str) -> Vec<i64> {
    let mut values: Vec<i64> =
        serde_json::from_value(case[key].clone()).expect("frozen rowid partition");
    values.sort();
    values
}

fn nullable_ids(value: &Value) -> Vec<Option<i64>> {
    let mut values: Vec<Option<i64>> = value
        .as_array()
        .expect("complete source/terminal bag")
        .iter()
        .map(|row| row[0].as_i64())
        .collect();
    values.sort();
    values
}

fn native_case<'a>(native: &'a Value, id: &str) -> &'a Value {
    native["predicates"]
        .as_array()
        .expect("native predicate cases")
        .iter()
        .find(|case| case["id"] == id)
        .unwrap_or_else(|| panic!("{id}: missing native partition case"))
}

fn source_catalog(name_type: &str, amount_type: &str) -> RelationCatalog {
    let dialect = dialect_from_name("duckdb").expect("DDL parser");
    let ddl = SqlInput::inline(format!(
        "CREATE TABLE customers (id INTEGER, name {name_type});
         CREATE TABLE orders (id INTEGER, created_at TIMESTAMP, amount {amount_type})"
    ));
    let source = analyze_inputs(&[ddl], "duckdb", dialect.as_ref()).expect("source schema");
    RelationCatalog::from_schemas(source.source_schemas()).expect("source catalog")
}

fn configured_outcome(
    sql: &str,
    dialect_name: &str,
    catalog: &RelationCatalog,
    laws: &[ComparisonAssumption],
) -> (bool, ConditionExactnessStatus, ValueDomain) {
    let dialect = dialect_from_name(dialect_name).expect("public SQL parser");
    let input = SqlInput::inline(sql);
    let configured = [ConfiguredSqlInput::new(
        "task201-environment-structural-certification",
        &input,
        dialect_name,
        dialect.as_ref(),
    )];
    let mut bundle =
        analyze_configured_inputs_with_catalog(&configured, catalog).expect("configured SQL");
    bundle.declare_comparison_assumptions(laws);
    let layer = bundle.layers().last().expect("query layer");
    let ComposedSemantics::Resolved(composed) = layer.composed_semantics() else {
        panic!("source-complete original must compose: {sql}");
    };
    let exact_witness = composed.boolean_witnesses().iter().any(|item| {
        matches!(
            item.witness().qualifying(),
            BooleanWitnessDirection::Exact(BooleanTruthCase::True)
        ) && matches!(
            item.witness().rejected(),
            BooleanWitnessDirection::Exact(BooleanTruthCase::NotTrue)
        )
    });
    (
        exact_witness,
        composed.condition_exactness().status(),
        composed.output().columns()[0].domain().clone(),
    )
}

fn source_free_document_result(sql: &str, dialect_name: &str) -> Result<Value, String> {
    let dialect = dialect_from_name(dialect_name).expect("public dialect parser");
    analyze_sql(sql, dialect_name, dialect.as_ref())
        .map(|protocol| read(&to_json(&protocol)))
        .map_err(|error| error.to_string())
}

fn assumption_names(statement: &Value) -> Vec<String> {
    let mut names: Vec<String> = statement["condition_exactness"]["comparison_assumptions"]
        .as_array()
        .expect("explicit comparison assumptions")
        .iter()
        .map(|requirement| {
            requirement["name"]
                .as_str()
                .expect("named assumption")
                .to_owned()
        })
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn frozen_91_owned_cells_match_scope_registry_and_task_180_freeze() {
    let freeze = read(FREEZE);
    assert_eq!(freeze["schema_version"], 1);
    assert_eq!(freeze["task_id"], "TASK-201");
    assert_eq!(freeze["parent"], "TASK-88");
    assert_eq!(freeze["scope_source"], "docs/task-180-scope-split.json");
    assert_eq!(
        freeze["task_180_freeze"],
        "docs/task-180-acceptance-freeze.json"
    );
    assert_eq!(
        freeze["pending_review_source"],
        "docs/task-180-pending-review-task-192.json"
    );
    assert_eq!(freeze["positive_fixture_id"], "88-C201-P");
    assert_eq!(freeze["negative_fixture_id"], "88-C201-N");
    assert_eq!(freeze["case_count"], 7);
    assert_eq!(freeze["cell_count"], 91);

    let dialects: Vec<_> = freeze["dialects"]
        .as_array()
        .expect("canonical dialect order")
        .iter()
        .map(|dialect| dialect.as_str().expect("dialect name"))
        .collect();
    assert_eq!(dialects.len(), 13);
    let freeze_dialects: BTreeSet<&str> = dialects.iter().copied().collect();
    assert_eq!(freeze_dialects, dialects::canonical_dialects().collect());

    let scope = read(SCOPE);
    let batch = scope["batches"]
        .as_array()
        .expect("scope split batches")
        .iter()
        .find(|batch| batch["task"] == "TASK-201")
        .expect("TASK-201 owned batch");
    assert_eq!(batch["owner"], "TASK-192");
    assert_eq!(batch["kind"], "original_independent_review");
    assert_eq!(batch["cell_count"], 91);
    let scope_cases: BTreeSet<String> = batch["case_ids"]
        .as_array()
        .expect("owned case ids")
        .iter()
        .map(|id| id.as_str().expect("case id").to_owned())
        .collect();
    assert_eq!(scope_cases.len(), 7);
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
    assert_eq!(expected_cells.len(), 91);

    let cases = freeze["cases"].as_array().expect("owned cases");
    assert_eq!(cases.len(), 7);
    let mut actual_cells = BTreeSet::new();
    for case in cases {
        let id = case["id"].as_str().expect("owned case id");
        assert!(scope_cases.contains(id), "{id}: not owned by TASK-201");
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
        assert_eq!(case["native_oracle"], global_case["typed_oracle"]["oracle"]);
        assert_eq!(
            case["typed_outcome_policy"]["projected_domain_kind"],
            global_case["typed_oracle"]["typed"]["projected_domain_kind"]
        );
        assert_eq!(
            case["typed_outcome_policy"]["condition_exactness"],
            global_case["typed_oracle"]["typed"]["condition_exactness"]
        );
        assert_eq!(
            case["typed_outcome_policy"]["residual_reason"],
            global_case["typed_oracle"]["typed"]["residual_reason"]
        );
        assert_eq!(
            case["typed_outcome_policy"]["undeclared_session_laws"],
            global_case["typed_oracle"]["typed"]["undeclared_session_laws"]
        );

        let cells = case["cells"].as_array().expect("13 owned cells");
        assert_eq!(cells.len(), 13);
        let cell_dialects: Vec<_> = cells
            .iter()
            .map(|cell| cell["dialect"].as_str().expect("cell dialect"))
            .collect();
        assert_eq!(cell_dialects.len(), 13);
        let cell_dialect_set: BTreeSet<&str> = cell_dialects.iter().copied().collect();
        assert_eq!(cell_dialect_set, dialects::canonical_dialects().collect());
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
            if id == "88-C177-S179" {
                let expected_status = match dialect {
                    "bigquery" | "generic" => "parser_rejected",
                    "duckdb" => "accepted_historical_drift_repaired",
                    _ => "accepted",
                };
                assert_eq!(cell["current_status"], expected_status, "{cell_id}");
                if expected_status == "parser_rejected" {
                    assert_eq!(cell["expected_error"], "SQL parse error", "{cell_id}");
                }
            } else {
                assert_eq!(cell["current_status"], "accepted", "{cell_id}");
            }
            assert!(
                actual_cells.insert(cell_id.to_owned()),
                "{cell_id}: duplicate"
            );
        }
    }
    assert_eq!(
        actual_cells, expected_cells,
        "TASK-201 must not add or omit a frozen original cell"
    );
}

#[test]
fn public_api_emits_strongest_sound_outcome_for_every_owned_cell() {
    let freeze = read(FREEZE);
    let variable = source_catalog("VARCHAR(64)", "DOUBLE");
    let fixed = source_catalog("CHAR(64)", "DOUBLE");
    let binary_laws = [
        ComparisonAssumption::BinaryCollation,
        ComparisonAssumption::NoCharPadding,
    ];
    let float_laws = [
        ComparisonAssumption::NoNan,
        ComparisonAssumption::SignedZeroEquivalent,
    ];
    let mut visited = BTreeSet::new();
    let mut accepted = 0;
    let mut rejected = 0;

    for case in freeze["cases"].as_array().expect("owned cases") {
        let id = case["id"].as_str().expect("case id");
        let sql = case["original_sql"].as_str().expect("original SQL");
        for dialect in case["cells"].as_array().expect("13 cells") {
            let name = dialect["dialect"].as_str().expect("dialect");
            let cell_id = dialect["id"].as_str().expect("cell id");
            assert!(visited.insert(cell_id.to_owned()));

            let wire = match source_free_document_result(sql, name) {
                Ok(wire) => wire,
                Err(error) => {
                    assert_eq!(id, "88-C177-S179", "{cell_id}: unexpected parser rejection");
                    assert!(
                        matches!(name, "bigquery" | "generic"),
                        "{cell_id}: unexpected rejected dialect"
                    );
                    assert!(
                        error.contains("SQL parse error"),
                        "{cell_id}: fail-closed parse error expected, got {error}"
                    );
                    assert_eq!(dialect["current_status"], "parser_rejected");
                    rejected += 1;
                    continue;
                }
            };
            accepted += 1;
            let statement = &wire["inputs"][0]["statements"][0];
            assert_eq!(statement["kind"], "query", "{cell_id}: must stay a Query");
            let columns = statement["output"]["columns"]
                .as_array()
                .expect("one explicit output column");
            assert_eq!(columns.len(), 1, "{cell_id}: one projected scalar");
            assert!(
                columns[0]["domain"].is_object(),
                "{cell_id}: output domain must stay explicit"
            );

            match id {
                "88-C177-S037" => {
                    assert_eq!(
                        statement["condition_exactness"]["status"], "conditional",
                        "{cell_id}: temporal BETWEEN requires a named session law"
                    );
                    assert_eq!(
                        assumption_names(statement),
                        vec!["session_time_zone"],
                        "{cell_id}: only the session timezone law is required"
                    );
                    assert_eq!(columns[0]["domain"]["kind"], "unbounded", "{cell_id}");
                    let (without, status, _) = configured_outcome(sql, name, &variable, &[]);
                    assert!(!without, "{cell_id}: no implicit session timezone");
                    assert_eq!(status, ConditionExactnessStatus::Conditional);
                    let (_, status, domain) = configured_outcome(
                        sql,
                        name,
                        &variable,
                        &[ComparisonAssumption::SessionTimeZone],
                    );
                    assert_eq!(
                        status,
                        ConditionExactnessStatus::Exact,
                        "{cell_id}: declared session timezone must complete the condition"
                    );
                    assert!(
                        matches!(domain, ValueDomain::Unbounded | ValueDomain::Unknown(_)),
                        "{cell_id}: temporal filtering cannot invent a finite projected id"
                    );
                }
                "88-C177-S038" => {
                    assert_eq!(
                        statement["condition_exactness"]["status"], "residual",
                        "{cell_id}: COLLATE stays an unsupported expression"
                    );
                    assert_eq!(
                        statement["condition_exactness"]["residual_conditions"][0]["reason"],
                        "computed_expression",
                        "{cell_id}: explicit residual reason"
                    );
                    let unsupported = statement["diagnostics"]
                        .as_array()
                        .expect("explicit diagnostics")
                        .iter()
                        .filter(|diagnostic| diagnostic["code"] == "unsupported_expression")
                        .count();
                    assert_eq!(
                        unsupported, 1,
                        "{cell_id}: COLLATE unsupported expression must be exactly one diagnostic"
                    );
                    assert_eq!(columns[0]["domain"]["kind"], "unbounded", "{cell_id}");
                    let (attested, status, _) =
                        configured_outcome(sql, name, &variable, &binary_laws);
                    assert!(
                        !attested,
                        "{cell_id}: COLLATE cannot borrow a binary string witness"
                    );
                    assert_eq!(status, ConditionExactnessStatus::Residual);
                }
                "88-C177-S039" => {
                    assert_eq!(
                        statement["condition_exactness"]["status"], "conditional",
                        "{cell_id}: trailing-space equality requires named string laws"
                    );
                    assert_eq!(
                        assumption_names(statement),
                        vec!["binary_collation", "no_char_padding"],
                        "{cell_id}: both string laws are required"
                    );
                    assert_eq!(columns[0]["domain"]["kind"], "unbounded", "{cell_id}");
                    assert!(
                        !configured_outcome(sql, name, &variable, &[]).0,
                        "{cell_id}: no implicit binary comparison environment"
                    );
                    assert!(
                        !configured_outcome(sql, name, &variable, &binary_laws[..1]).0,
                        "{cell_id}: binary collation alone does not attest CHAR trimming"
                    );
                    let (attested, status, _) =
                        configured_outcome(sql, name, &variable, &binary_laws);
                    assert!(
                        attested,
                        "{cell_id}: attested VARCHAR equality needs a typed witness"
                    );
                    assert_eq!(status, ConditionExactnessStatus::Exact);
                    assert!(
                        !configured_outcome(sql, name, &fixed, &binary_laws).0,
                        "{cell_id}: fixed CHAR padding remains an unproved source law"
                    );
                }
                "88-C177-S040" => {
                    assert_eq!(
                        statement["condition_exactness"]["status"], "residual",
                        "{cell_id}: implicit text-to-float NaN cast stays residual"
                    );
                    let residual = &statement["condition_exactness"]["residual_conditions"][0];
                    assert_eq!(residual["reason"], "comparison_semantics", "{cell_id}");
                    assert_eq!(
                        residual["identity"], "where:nan_implicit_cast",
                        "{cell_id}: named NaN cast boundary"
                    );
                    assert_eq!(columns[0]["domain"]["kind"], "unbounded", "{cell_id}");
                    let (attested, status, _) =
                        configured_outcome(sql, name, &variable, &float_laws);
                    assert!(
                        !attested,
                        "{cell_id}: float laws do not certify the text-to-float cast"
                    );
                    assert_eq!(status, ConditionExactnessStatus::Residual);
                }
                "88-C177-S041" => {
                    assert_eq!(
                        statement["condition_exactness"]["status"], "residual",
                        "{cell_id}: unary minus is a computed expression"
                    );
                    assert_eq!(
                        statement["condition_exactness"]["residual_conditions"][0]["reason"],
                        "computed_expression",
                        "{cell_id}: explicit residual reason"
                    );
                    assert_eq!(columns[0]["domain"]["kind"], "unbounded", "{cell_id}");
                    let (attested, status, _) =
                        configured_outcome(sql, name, &variable, &float_laws);
                    assert!(
                        !attested,
                        "{cell_id}: signed zero does not make the operand a literal"
                    );
                    assert_eq!(status, ConditionExactnessStatus::Residual);
                }
                "88-C177-S042" => {
                    assert_eq!(
                        statement["condition_exactness"]["status"], "exact",
                        "{cell_id}: the row filter has no WHERE residual"
                    );
                    assert_eq!(
                        statement["condition_exactness"]["residual_conditions"]
                            .as_array()
                            .map(Vec::len),
                        Some(0),
                        "{cell_id}: ORDER BY must not add a WHERE residual"
                    );
                    let warnings: Vec<_> = statement["diagnostics"]
                        .as_array()
                        .expect("warning list")
                        .iter()
                        .filter(|diagnostic| diagnostic["code"] == "unsupported_order_by")
                        .collect();
                    assert_eq!(warnings.len(), 1, "{cell_id}: exactly one ORDER BY warning");
                    assert_eq!(columns[0]["domain"]["kind"], "unbounded", "{cell_id}");
                }
                "88-C177-S179" => {
                    assert_eq!(
                        statement["condition_exactness"]["status"], "exact",
                        "{cell_id}: the structural cast itself is exact"
                    );
                    assert_eq!(columns[0]["domain"]["kind"], "unknown", "{cell_id}");
                    let warnings: Vec<_> = statement["diagnostics"]
                        .as_array()
                        .expect("warning list")
                        .iter()
                        .filter(|diagnostic| diagnostic["code"] == "unsupported_expression")
                        .collect();
                    assert_eq!(
                        warnings.len(),
                        1,
                        "{cell_id}: STRUCT cast must stay explicit and unsupported"
                    );
                }
                other => panic!("{other}: unreviewed case family"),
            }
        }
    }
    assert_eq!(accepted, 89);
    assert_eq!(rejected, 2);
    assert_eq!(visited.len(), 91);
}

#[test]
fn independent_duckdb_source_terminal_and_negative_bags_match_frozen_oracles() {
    let freeze = read(FREEZE);
    let native = read(NATIVE);
    let env = read(ENV);

    // S038 and S039 share the 10-row independent customers source, including
    // the NULL name at physical rowid 6 and the padding pair at rowids 5 and 8.
    let db = Connection::open_in_memory().expect("DuckDB customer source");
    db.execute_batch(
        env["customer_source_setup"]
            .as_str()
            .expect("pinned customer source"),
    )
    .expect("materialize customer source");
    assert_eq!(
        sorted_ids(&db, "SELECT rowid FROM customers"),
        vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
        "customer physical source identities"
    );
    assert_eq!(
        sorted_bag(&db, "SELECT id FROM customers"),
        nullable_ids(&env["customer_source_bag"]),
        "customer nullable source bag"
    );
    for id in ["88-C177-S038", "88-C177-S039"] {
        let case = native_case(&native, id);
        let predicate = case["predicate"].as_str().expect("original predicate");
        let true_ids = frozen_ids(case, "expected_true_rowids");
        let false_ids = frozen_ids(case, "expected_false_rowids");
        let unknown_ids = frozen_ids(case, "expected_unknown_rowids");
        for (suffix, expected) in [
            ("IS TRUE", &true_ids),
            ("IS FALSE", &false_ids),
            ("IS UNKNOWN", &unknown_ids),
        ] {
            assert_eq!(
                sorted_ids(
                    &db,
                    &format!("SELECT rowid FROM customers WHERE ({predicate}) {suffix}")
                ),
                *expected,
                "{id}: {suffix} row instances"
            );
        }
        let mut not_true = false_ids.clone();
        not_true.extend(unknown_ids.iter().copied());
        not_true.sort();
        assert_eq!(
            sorted_ids(
                &db,
                &format!("SELECT rowid FROM customers WHERE ({predicate}) IS NOT TRUE")
            ),
            not_true,
            "{id}: NOT TRUE row instances"
        );
        assert_eq!(unknown_ids, vec![6], "{id}: NULL name stays UNKNOWN");
        let mut complete = true_ids.clone();
        complete.extend(false_ids.iter().copied());
        complete.extend(unknown_ids.iter().copied());
        complete.sort();
        assert_eq!(
            complete,
            vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
            "{id}: complete partition"
        );
        let sql = freeze_case(&freeze, id)["original_sql"]
            .as_str()
            .expect("original SQL");
        let expected_terminal: Vec<Option<i64>> = true_ids.iter().copied().map(Some).collect();
        assert_eq!(
            sorted_bag(&db, sql),
            expected_terminal,
            "{id}: terminal bag"
        );
    }
    assert_eq!(
        sorted_ids(&db, "SELECT rowid FROM customers WHERE name = 'abc'"),
        vec![5],
        "padding counterexample: unpadded literal matches only rowid 5"
    );
    assert_eq!(
        sorted_ids(&db, "SELECT rowid FROM customers WHERE name = 'abc '"),
        vec![8],
        "padding counterexample: trailing-space literal matches only rowid 8"
    );

    // S037 uses the 7-row UTC orders source with one NULL timestamp and one
    // NULL id. Literal BETWEEN bounds are inclusive on both ends.
    let db = Connection::open_in_memory().expect("DuckDB temporal source");
    db.execute_batch(
        env["temporal_source_setup"]
            .as_str()
            .expect("pinned temporal source"),
    )
    .expect("materialize temporal source");
    assert_eq!(
        sorted_ids(&db, "SELECT rowid FROM orders"),
        vec![0, 1, 2, 3, 4, 5, 6],
        "temporal physical source identities"
    );
    let case = native_case(&native, "88-C177-S037");
    let predicate = case["predicate"].as_str().expect("original predicate");
    let true_ids = frozen_ids(case, "expected_true_rowids");
    let false_ids = frozen_ids(case, "expected_false_rowids");
    let unknown_ids = frozen_ids(case, "expected_unknown_rowids");
    let not_true_ids = frozen_ids(case, "expected_not_true_rowids");
    assert_eq!(true_ids, vec![3, 6]);
    assert_eq!(false_ids, vec![0, 1, 2, 4]);
    assert_eq!(unknown_ids, vec![5]);
    assert_eq!(not_true_ids, vec![0, 1, 2, 4, 5]);
    for (suffix, expected) in [
        ("IS TRUE", &true_ids),
        ("IS FALSE", &false_ids),
        ("IS UNKNOWN", &unknown_ids),
        ("IS NOT TRUE", &not_true_ids),
    ] {
        assert_eq!(
            sorted_ids(
                &db,
                &format!("SELECT rowid FROM orders WHERE ({predicate}) {suffix}")
            ),
            *expected,
            "88-C177-S037: {suffix} row instances"
        );
    }
    let lower = "TIMESTAMP '2020-03-08 01:00:00'";
    let upper = "TIMESTAMP '2020-03-08 03:00:00'";
    assert!(
        scalar_bool(&db, &format!("SELECT {lower} BETWEEN {lower} AND {upper}")),
        "lower inclusive boundary must be TRUE"
    );
    assert!(
        scalar_bool(&db, &format!("SELECT {upper} BETWEEN {lower} AND {upper}")),
        "upper inclusive boundary must be TRUE"
    );
    assert!(
        !scalar_bool(
            &db,
            &format!("SELECT TIMESTAMP '2020-03-08 03:00:01' BETWEEN {lower} AND {upper}")
        ),
        "one second beyond the upper bound must be FALSE"
    );
    let sql = freeze_case(&freeze, "88-C177-S037")["original_sql"]
        .as_str()
        .expect("original SQL");
    assert_eq!(
        sorted_bag(&db, sql),
        vec![None, Some(3)],
        "88-C177-S037: terminal id bag preserves the NULL id at true rowid 6"
    );

    // S040 uses the 5-row NaN source with duplicate NaN identities. DuckDB
    // treats NaN as equal to itself, a native counterexample to IEEE equality.
    let nan = read(NAN_SOURCE);
    let db = Connection::open_in_memory().expect("DuckDB NaN source");
    db.execute_batch(nan["nan_source_setup"].as_str().expect("pinned NaN source"))
        .expect("materialize NaN source");
    assert_eq!(
        sorted_ids(&db, "SELECT rowid FROM orders"),
        vec![0, 1, 2, 3, 4],
        "NaN physical source identities"
    );
    assert_eq!(
        sorted_bag(&db, "SELECT id FROM orders"),
        nullable_ids(&nan["nan_source_id_bag"]),
        "NaN nullable source bag"
    );
    let case = native_case(&native, "88-C177-S040");
    let predicate = case["predicate"].as_str().expect("original predicate");
    let true_ids = frozen_ids(case, "expected_true_rowids");
    let false_ids = frozen_ids(case, "expected_false_rowids");
    let unknown_ids = frozen_ids(case, "expected_unknown_rowids");
    for (suffix, expected) in [
        ("IS TRUE", &true_ids),
        ("IS FALSE", &false_ids),
        ("IS UNKNOWN", &unknown_ids),
    ] {
        assert_eq!(
            sorted_ids(
                &db,
                &format!("SELECT rowid FROM orders WHERE ({predicate}) {suffix}")
            ),
            *expected,
            "88-C177-S040: {suffix} row instances"
        );
    }
    assert_eq!(true_ids, vec![0, 1]);
    assert_eq!(false_ids, vec![2, 4]);
    assert_eq!(unknown_ids, vec![3]);
    assert_eq!(
        sorted_bag(
            &db,
            freeze_case(&freeze, "88-C177-S040")["original_sql"]
                .as_str()
                .expect("original SQL")
        ),
        vec![Some(1), Some(1)],
        "88-C177-S040: duplicate terminal bag"
    );
    assert!(
        scalar_bool(&db, "SELECT CAST('NaN' AS DOUBLE) = CAST('NaN' AS DOUBLE)"),
        "DuckDB NaN self-equality is a native counterexample, not a portable law"
    );

    // S041 uses the 4-row floating source where both +0.0 and -0.0 match.
    let db = Connection::open_in_memory().expect("DuckDB floating source");
    db.execute_batch(
        env["floating_source_setup"]
            .as_str()
            .expect("pinned floating source"),
    )
    .expect("materialize floating source");
    assert_eq!(
        sorted_ids(&db, "SELECT rowid FROM orders"),
        vec![0, 1, 2, 3],
        "floating physical source identities"
    );
    assert_eq!(
        sorted_bag(&db, "SELECT id FROM orders"),
        nullable_ids(&env["floating_source_bag"]),
        "floating nullable source bag"
    );
    let case = native_case(&native, "88-C177-S041");
    let predicate = case["predicate"].as_str().expect("original predicate");
    let true_ids = frozen_ids(case, "expected_true_rowids");
    let false_ids = frozen_ids(case, "expected_false_rowids");
    let unknown_ids = frozen_ids(case, "expected_unknown_rowids");
    for (suffix, expected) in [
        ("IS TRUE", &true_ids),
        ("IS FALSE", &false_ids),
        ("IS UNKNOWN", &unknown_ids),
    ] {
        assert_eq!(
            sorted_ids(
                &db,
                &format!("SELECT rowid FROM orders WHERE ({predicate}) {suffix}")
            ),
            *expected,
            "88-C177-S041: {suffix} row instances"
        );
    }
    assert_eq!(true_ids, vec![0, 1]);
    assert_eq!(false_ids, vec![2]);
    assert_eq!(unknown_ids, vec![3]);
    assert_eq!(
        sorted_bag(
            &db,
            freeze_case(&freeze, "88-C177-S041")["original_sql"]
                .as_str()
                .expect("original SQL")
        ),
        vec![Some(1), Some(2)],
        "88-C177-S041: terminal bag"
    );
    assert_eq!(
        sorted_ids(&db, "SELECT rowid FROM orders WHERE amount = 0.0"),
        vec![0, 1],
        "positive zero matches both signed zeros"
    );
    assert_eq!(
        sorted_ids(&db, "SELECT rowid FROM orders WHERE amount = -0.0"),
        vec![0, 1],
        "negative zero matches both signed zeros"
    );

    // S042 preserves the full native total order; ORDER BY is not represented
    // in the protocol, so the ordered native rows are the independent oracle.
    let ordering = read(ORDERING_SOURCE);
    let db = Connection::open_in_memory().expect("DuckDB ordering source");
    db.execute_batch(
        ordering["ordering_source_setup"]
            .as_str()
            .expect("pinned ordering source"),
    )
    .expect("materialize ordering source");
    assert_eq!(
        sorted_ids(&db, "SELECT rowid FROM orders"),
        vec![0, 1, 2, 3, 4, 5],
        "ordering physical source identities"
    );
    let ordering_case = &env["ordering_case"];
    assert_eq!(ordering_case["id"], "88-C177-S042");
    let expected: Vec<Vec<Option<i64>>> =
        serde_json::from_value(ordering_case["expected_terminal_rows"].clone())
            .expect("frozen ordered terminal");
    let expected: Vec<Option<i64>> = expected.into_iter().map(|row| row[0]).collect();
    assert_eq!(
        ordered_bag(
            &db,
            freeze_case(&freeze, "88-C177-S042")["original_sql"]
                .as_str()
                .expect("original SQL")
        ),
        expected,
        "88-C177-S042: native total order including NULLS LAST"
    );
    assert_eq!(
        expected,
        vec![Some(4), Some(1), Some(1), None, Some(2), Some(3)]
    );

    // S179 is one native STRUCT scalar; accepted dialects keep it Unknown.
    let db = Connection::open_in_memory().expect("DuckDB structural source");
    let struct_case = &native["other"]
        .as_array()
        .expect("non-predicate native cases")
        .iter()
        .find(|case| case["id"] == "88-C177-S179")
        .expect("frozen STRUCT control");
    assert_eq!(struct_case["expected_fields"]["a"], 1);
    assert_eq!(struct_case["expected_fields"]["b"], "a");
    let mut statement = db
        .prepare(
            "SELECT (v).a, (v).b FROM (SELECT CAST(ROW(1, 'a') AS STRUCT(a INT, b VARCHAR)) AS v)",
        )
        .expect("native STRUCT scalar");
    let mut rows = statement.query([]).expect("native STRUCT row");
    let row = rows
        .next()
        .expect("native STRUCT row fetch")
        .expect("native STRUCT row");
    assert_eq!(row.get::<_, i64>(0).expect("STRUCT field a"), 1);
    assert_eq!(row.get::<_, String>(1).expect("STRUCT field b"), "a");
}

#[test]
fn independent_review_ledger_and_signoff_promote_only_the_91_owned_cells() {
    let freeze = read(FREEZE);
    let ledger = read(LEDGER);
    assert_eq!(ledger["schema_version"], 1);
    assert_eq!(ledger["task_id"], "TASK-201");
    assert_eq!(ledger["parent"], "TASK-88");
    assert_eq!(ledger["case_count"], 7);
    assert_eq!(ledger["cell_count"], 91);
    assert_eq!(ledger["reviewed_commit"], REVIEWED_COMMIT);
    assert_eq!(ledger["reviewed_commit_role"], "reviewed_tree_commit");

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
    assert_eq!(frozen.len(), 91);

    let cases = ledger["cases"]
        .as_array()
        .expect("case-level review objects");
    assert_eq!(cases.len(), 7);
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
        assert_eq!(case["native_oracle"], frozen_case["native_oracle"]);
        assert_implementation_refs_resolve(case, "semantic_implementation_refs");
    }

    let records = ledger["cells"].as_array().expect("91 cell records");
    assert_eq!(records.len(), 91);
    let mut reviewed = BTreeSet::new();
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
        assert_eq!(record["proof_status"], "reviewed_conditional_residual");
        assert_eq!(record["native_execution_attested"], false);
        assert_eq!(record["reviewed_commit"], REVIEWED_COMMIT);
        assert_implementation_refs_resolve(record, "reviewed_implementation_refs");
        let evidence_refs = record["evidence_refs"]
            .as_array()
            .unwrap_or_else(|| panic!("{id}: evidence_refs must be an array"));
        assert!(
            !evidence_refs.is_empty(),
            "{id}: evidence_refs must not be empty"
        );
        for reference in evidence_refs {
            assert_evidence_ref_resolves(
                reference
                    .as_str()
                    .unwrap_or_else(|| panic!("{id}: evidence ref must be a string")),
            );
        }
    }
    assert_eq!(reviewed, frozen);

    let signoff = read(SIGNOFF);
    let approved = signoff["approved_cells"]
        .as_array()
        .expect("independent reviewed cells");
    assert_eq!(approved.len(), 884);
    let promoted: Vec<_> = approved
        .iter()
        .filter(|record| record["id"].as_str().is_some_and(|id| frozen.contains(id)))
        .collect();
    assert_eq!(promoted.len(), 91);
    let mut promoted_ids = BTreeSet::new();
    for record in promoted {
        let id = record["id"].as_str().expect("promoted cell id");
        assert!(
            promoted_ids.insert(id.to_owned()),
            "{id}: duplicate promotion"
        );
        let ledger_record = records
            .iter()
            .find(|record| record["id"] == id)
            .expect("promotion must come from the TASK-201 ledger");
        assert_eq!(record["dialect"], ledger_record["dialect"]);
        assert_eq!(
            record["task_201_evidence_ref"],
            format!("docs/task-201-independent-semantic-review.json#{id}")
        );
        assert_eq!(
            record["source_review_cell"],
            format!("docs/task-180-pending-review-task-192.json#{id}")
        );
        let frozen_cell = freeze["cases"]
            .as_array()
            .expect("owned cases")
            .iter()
            .find(|case| {
                case["cells"]
                    .as_array()
                    .expect("13 cells")
                    .iter()
                    .any(|cell| cell["id"] == id)
            })
            .expect("owned source case")["cells"]
            .as_array()
            .expect("13 cells")
            .iter()
            .find(|cell| cell["id"] == id)
            .expect("frozen cell");
        assert_eq!(
            record["original_canonical_class"],
            frozen_cell["historical_canonical_class"]
        );
        assert_eq!(record["dialect"], frozen_cell["dialect"]);
        assert_eq!(record["proof_status"], "reviewed_conditional_residual");
        assert_eq!(record["native_execution_attested"], false);
        assert_eq!(record["reviewed_commit"], REVIEWED_COMMIT);
        assert!(record["native_execution_evidence"].is_null());
    }
    assert_eq!(promoted_ids, frozen);

    // Prior TASK-200 approvals must survive untouched.
    let prior = read(TASK_200_FREEZE);
    let prior_cells: BTreeSet<String> = prior["cases"]
        .as_array()
        .expect("TASK-200 cases")
        .iter()
        .flat_map(|case| {
            case["cells"]
                .as_array()
                .expect("13 cells")
                .iter()
                .map(|cell| cell["id"].as_str().expect("cell id").to_owned())
        })
        .collect();
    assert_eq!(prior_cells.len(), 143);
    let approved_ids: BTreeSet<&str> = approved
        .iter()
        .map(|record| record["id"].as_str().expect("approved id"))
        .collect();
    assert!(
        prior_cells
            .iter()
            .all(|id| approved_ids.contains(id.as_str())),
        "TASK-200 approvals must remain in the signoff evidence"
    );

    let task_202_cells: BTreeSet<String> = read(TASK_202_FREEZE)["cases"]
        .as_array()
        .expect("TASK-202 cases")
        .iter()
        .flat_map(|case| {
            case["cells"]
                .as_array()
                .expect("13 cells")
                .iter()
                .map(|cell| cell["id"].as_str().expect("cell id").to_owned())
        })
        .collect();
    assert_eq!(task_202_cells.len(), 156);

    let task_203_cells: BTreeSet<String> = read(TASK_203_FREEZE)["cases"]
        .as_array()
        .expect("TASK-203 cases")
        .iter()
        .flat_map(|case| {
            case["cells"]
                .as_array()
                .expect("13 cells")
                .iter()
                .map(|cell| cell["id"].as_str().expect("cell id").to_owned())
        })
        .collect();
    assert_eq!(task_203_cells.len(), 156);

    // The remaining 338 historical approvals belong to no certification target
    // and must be preserved untouched.
    let prior_approved: Vec<_> = approved
        .iter()
        .filter(|record| {
            record["id"].as_str().is_some_and(|id| {
                !prior_cells.contains(id)
                    && !frozen.contains(id)
                    && !task_202_cells.contains(id)
                    && !task_203_cells.contains(id)
            })
        })
        .collect();
    assert_eq!(prior_approved.len(), 338);
    let mut prior_approved_ids = BTreeSet::new();
    for record in prior_approved {
        let id = record["id"].as_str().expect("prior approved cell id");
        assert!(
            prior_approved_ids.insert(id.to_owned()),
            "{id}: duplicate prior approval"
        );
        assert!(
            !prior_cells.contains(id),
            "{id}: prior approval overlaps TASK-200"
        );
        assert!(
            !frozen.contains(id),
            "{id}: prior approval overlaps TASK-201"
        );
        assert!(
            !task_202_cells.contains(id),
            "{id}: prior approval overlaps TASK-202"
        );
        assert!(
            record["task_201_evidence_ref"].is_null(),
            "{id}: prior approval must not carry a TASK-201 promotion field"
        );
        assert!(
            record["task_202_evidence_ref"].is_null(),
            "{id}: prior approval must not carry a TASK-202 promotion field"
        );
        assert!(
            record["task_203_evidence_ref"].is_null(),
            "{id}: prior approval must not carry a TASK-203 promotion field"
        );
    }
    assert_eq!(prior_approved_ids.len(), 338);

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
    let certification = &manifest["task_201_environment_and_structural_certification"];
    assert_eq!(certification["owner"], "TASK-201");
    assert_eq!(certification["parent"], "TASK-88");
    assert_eq!(
        certification["freeze"],
        "docs/task-201-acceptance-freeze.json"
    );
    assert_eq!(
        certification["independent_review"],
        "docs/task-201-independent-semantic-review.json"
    );
    assert_eq!(certification["case_count"], 7);
    assert_eq!(certification["cell_count"], 91);
    assert_eq!(certification["dialect_count"], 13);
    assert_eq!(certification["native_engine"], "DuckDB");
    assert_eq!(
        certification["adapter_test"],
        "tests/task_192_adapter_parity.rs::task_201_owned_environment_and_structural_cases_compare_direct_dbt_and_odcs"
    );
    assert_eq!(
        certification["external_vendor_native_execution_attested"],
        false
    );
    assert_eq!(certification["parent_task88_signed_off"], false);
    assert_eq!(certification["release_approved"], false);
}
