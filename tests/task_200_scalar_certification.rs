//! TASK-200: independently certify the eleven remaining original scalar
//! comparison/arithmetic cases across all thirteen public parser dialects.
//! A parsed statement is not a proof: these tests require an explicit typed
//! outcome and an independent DuckDB source/terminal partition. The evidence
//! remains source-bounded; no external vendor/session execution is attested.

use std::collections::BTreeSet;

use duckdb::Connection;
use serde_json::Value;
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, analyze_inputs, analyze_sql, dialect_from_name,
    to_json, BooleanTruthCase, BooleanWitnessDirection, ComparisonAssumption, ComposedSemantics,
    ConditionExactnessStatus, ConfiguredSqlInput, RelationCatalog, SqlInput, ValueDomain,
};

const FREEZE: &str = include_str!("../docs/task-200-acceptance-freeze.json");
const LEDGER: &str = include_str!("../docs/task-200-independent-semantic-review.json");
const SCOPE: &str = include_str!("../docs/task-180-scope-split.json");
const TASK_180_FREEZE: &str = include_str!("../docs/task-180-acceptance-freeze.json");
const STRING_ORACLES: &str = include_str!("../docs/task-192-acceptance-freeze.json");
const NATIVE: &str = include_str!("../docs/task-192-native-partitions.json");
const ENV: &str = include_str!("../docs/task-177-predicate-environment-oracles.json");
const SIGNOFF: &str = include_str!("../docs/task-180-final-signoff-evidence.json");
const MANIFEST: &str = include_str!("../docs/coverage-manifest.json");
/// The evidence commit that introduced the TASK-200 freeze, ledger and promoted
/// signoff entries. A plan-commit reference (`e5df27e`) must never return.
const EVIDENCE_COMMIT: &str = "a55dc6cc2bde00f3d5d869e5a1b7ae26f32d4827";

const OWNED_CASES: [&str; 11] = [
    "88-C177-S020",
    "88-C177-S021",
    "88-C177-S022",
    "88-C177-S023",
    "88-C177-S024",
    "88-C177-S025",
    "88-C177-S026",
    "88-C177-S033",
    "88-C177-S034",
    "88-C177-S035",
    "88-C177-S036",
];

const SAFE_PREFIX_CASES: [&str; 3] = ["88-C177-S020", "88-C177-S022", "88-C177-S025"];
const UNSUPPORTED_CASES: [&str; 7] = [
    "88-C177-S021",
    "88-C177-S023",
    "88-C177-S024",
    "88-C177-S026",
    "88-C177-S034",
    "88-C177-S035",
    "88-C177-S036",
];

const DIALECTS: [&str; 13] = [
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

fn read(raw: &str) -> Value {
    serde_json::from_str(raw).expect("versioned TASK-200 evidence")
}

/// Resolve a `path:start` or `path:start-end` implementation reference against
/// the file at `CARGO_MANIFEST_DIR`, asserting a non-empty in-bounds span.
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

fn freeze_case<'a>(freeze: &'a Value, id: &str) -> &'a Value {
    freeze["cases"]
        .as_array()
        .expect("frozen TASK-200 cases")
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

fn expected_terminal<'a>(env: &'a Value, group: &str, id: &str) -> &'a Value {
    let key = match group {
        "customer" => "customer_cases",
        "temporal" => "temporal_cases",
        other => panic!("unexpected source group {other}"),
    };
    env[key]
        .as_array()
        .expect("frozen source terminal bag")
        .iter()
        .find(|case| case["id"] == id)
        .unwrap_or_else(|| panic!("{id}: missing independent native terminal"))
        .get("expected_terminal_bag")
        .expect("frozen terminal bag")
}

fn source_catalog(name_type: &str) -> RelationCatalog {
    let dialect = dialect_from_name("duckdb").expect("DDL parser");
    let ddl = SqlInput::inline(format!(
        "CREATE TABLE customers (id INTEGER, name {name_type})"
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
        "task200-scalar-certification",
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

fn source_free_document(sql: &str, dialect_name: &str) -> Value {
    let dialect = dialect_from_name(dialect_name).expect("public dialect parser");
    let protocol = analyze_sql(sql, dialect_name, dialect.as_ref())
        .unwrap_or_else(|error| panic!("{dialect_name}: public analyzer failed: {error}"));
    read(&to_json(&protocol))
}

#[test]
fn frozen_143_owned_cells_match_scope_registry_and_task_180_freeze() {
    let freeze = read(FREEZE);
    assert_eq!(freeze["schema_version"], 1);
    assert_eq!(freeze["task_id"], "TASK-200");
    assert_eq!(freeze["parent"], "TASK-88");
    assert_eq!(freeze["scope_source"], "docs/task-180-scope-split.json");
    assert_eq!(
        freeze["task_180_freeze"],
        "docs/task-180-acceptance-freeze.json"
    );
    assert_eq!(freeze["positive_fixture_id"], "88-C200-P");
    assert_eq!(freeze["negative_fixture_id"], "88-C200-N");
    assert_eq!(freeze["case_count"], 11);
    assert_eq!(freeze["cell_count"], 143);

    let dialects: Vec<_> = freeze["dialects"]
        .as_array()
        .expect("canonical dialect order")
        .iter()
        .map(|dialect| dialect.as_str().expect("dialect name"))
        .collect();
    assert_eq!(dialects, DIALECTS);

    let scope = read(SCOPE);
    let batch = scope["batches"]
        .as_array()
        .expect("scope split batches")
        .iter()
        .find(|batch| batch["task"] == "TASK-200")
        .expect("TASK-200 owned batch");
    assert_eq!(batch["owner"], "TASK-192");
    assert_eq!(batch["kind"], "original_independent_review");
    assert_eq!(batch["cell_count"], 143);
    let scope_cases: BTreeSet<String> = batch["case_ids"]
        .as_array()
        .expect("owned case ids")
        .iter()
        .map(|id| id.as_str().expect("case id").to_owned())
        .collect();
    assert_eq!(scope_cases.len(), 11);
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
    assert_eq!(expected_cells.len(), 143);

    let cases = freeze["cases"].as_array().expect("owned cases");
    assert_eq!(cases.len(), 11);
    let mut actual_cells = BTreeSet::new();
    for case in cases {
        let id = case["id"].as_str().expect("owned case id");
        assert!(scope_cases.contains(id), "{id}: not owned by TASK-200");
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

        let cells = case["cells"].as_array().expect("13 owned cells");
        assert_eq!(cells.len(), 13);
        let cell_dialects: Vec<_> = cells
            .iter()
            .map(|cell| cell["dialect"].as_str().expect("cell dialect"))
            .collect();
        assert_eq!(cell_dialects, DIALECTS);
        for cell in cells {
            let cell_id = cell["id"].as_str().expect("cell identity");
            let dialect = cell["dialect"].as_str().expect("cell dialect");
            assert_eq!(cell_id, format!("{id}/{dialect}"));
            assert!(
                actual_cells.insert(cell_id.to_owned()),
                "{cell_id}: duplicate"
            );
        }
    }
    assert_eq!(
        actual_cells, expected_cells,
        "TASK-200 must not add or omit a frozen original cell"
    );
}

#[test]
fn public_api_emits_strongest_sound_scalar_outcome_for_every_owned_cell() {
    let freeze = read(FREEZE);
    let variable = source_catalog("VARCHAR(64)");
    let fixed = source_catalog("CHAR(64)");
    let binary_laws = [
        ComparisonAssumption::BinaryCollation,
        ComparisonAssumption::NoCharPadding,
    ];
    let mut visited = BTreeSet::new();

    for case in freeze["cases"].as_array().expect("owned cases") {
        let id = case["id"].as_str().expect("case id");
        let sql = case["original_sql"].as_str().expect("original SQL");
        for dialect in case["cells"].as_array().expect("13 cells") {
            let name = dialect["dialect"].as_str().expect("dialect");
            let cell_id = dialect["id"].as_str().expect("cell id");
            assert!(visited.insert(cell_id.to_owned()));

            let wire = source_free_document(sql, name);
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

            if SAFE_PREFIX_CASES.contains(&id) {
                let (without_laws, _, _) = configured_outcome(sql, name, &variable, &[]);
                assert!(!without_laws, "{cell_id}: no implicit LIKE law");
                for law in binary_laws.iter() {
                    let (partial, _, _) = configured_outcome(sql, name, &variable, &[*law]);
                    assert!(!partial, "{cell_id}: both string laws are mandatory");
                }
                let (attested, status, domain) =
                    configured_outcome(sql, name, &variable, &binary_laws);
                assert!(
                    attested,
                    "{cell_id}: attested safe prefix lacks a typed witness"
                );
                assert_eq!(status, ConditionExactnessStatus::Residual);
                assert!(
                    matches!(domain, ValueDomain::Unbounded | ValueDomain::Unknown(_)),
                    "{cell_id}: filtering cannot invent a finite projected id"
                );
                assert!(
                    !configured_outcome(sql, name, &fixed, &binary_laws).0,
                    "{cell_id}: CHAR padding remains an unproved source law"
                );
                let (_, _, fixed_width) = configured_outcome(sql, name, &fixed, &binary_laws);
                assert!(
                    matches!(
                        fixed_width,
                        ValueDomain::Unbounded | ValueDomain::Unknown(_)
                    ),
                    "{cell_id}: fixed-width source cannot invent a finite projected id"
                );
            } else if id == "88-C177-S033" {
                assert_eq!(
                    statement["condition_exactness"]["status"], "exact",
                    "{cell_id}: the arithmetic expression itself is exact"
                );
                assert_eq!(columns[0]["domain"]["kind"], "unknown", "{cell_id}");
                assert!(
                    !columns[0]["domain"]
                        .as_object()
                        .expect("unknown domain object")
                        .contains_key("values"),
                    "{cell_id}: no finite set may be emitted"
                );
                assert!(
                    !columns[0]["domain"]
                        .as_object()
                        .expect("unknown domain object")
                        .contains_key("ranges"),
                    "{cell_id}: no finite range may be emitted"
                );
            } else {
                assert!(
                    UNSUPPORTED_CASES.contains(&id),
                    "{cell_id}: unreviewed case family"
                );
                assert_eq!(
                    statement["condition_exactness"]["status"], "residual",
                    "{cell_id}: unsupported scalar law must remain residual"
                );
                assert_eq!(
                    statement["condition_exactness"]["residual_conditions"][0]["reason"],
                    "computed_expression",
                    "{cell_id}: explicit residual reason"
                );
                assert_eq!(columns[0]["domain"]["kind"], "unbounded", "{cell_id}");
            }
        }
    }
    assert_eq!(visited.len(), 143);
}

#[test]
fn independent_duckdb_source_terminal_and_negative_bags_match_frozen_oracles() {
    let freeze = read(FREEZE);
    let strings = read(STRING_ORACLES);
    let native = read(NATIVE);
    let env = read(ENV);

    // Four string patterns share the independent 7-row customers source,
    // including the duplicate 'A_foo' occurrences (ids 3 and 7) and the NULL
    // name at id 6.
    let string_oracle = &strings["task_owned_string_pattern_duckdb_oracles"];
    let db = Connection::open_in_memory().expect("DuckDB string source");
    db.execute_batch(
        string_oracle["source_setup"]
            .as_str()
            .expect("pinned string source"),
    )
    .expect("materialize string source");
    assert_eq!(
        sorted_ids(&db, "SELECT id FROM customers"),
        vec![1, 2, 3, 4, 5, 6, 7],
        "string source identities"
    );

    for id in [
        "88-C177-S020",
        "88-C177-S021",
        "88-C177-S022",
        "88-C177-S025",
    ] {
        let case = string_oracle["cases"]
            .as_array()
            .expect("four frozen string patterns")
            .iter()
            .find(|case| case["id"] == id)
            .unwrap_or_else(|| panic!("{id}: missing string oracle"));
        let predicate = case["predicate"].as_str().expect("original predicate");
        let selected = frozen_ids(case, "selected_ids");
        let false_ids = frozen_ids(case, "false_ids");
        let unknown_ids = frozen_ids(case, "unknown_ids");
        assert_eq!(
            sorted_ids(
                &db,
                &format!("SELECT id FROM customers WHERE ({predicate}) IS TRUE")
            ),
            selected,
            "{id}: native TRUE bag"
        );
        assert_eq!(
            sorted_ids(
                &db,
                &format!("SELECT id FROM customers WHERE ({predicate}) IS FALSE")
            ),
            false_ids,
            "{id}: native FALSE bag"
        );
        assert_eq!(
            sorted_ids(
                &db,
                &format!("SELECT id FROM customers WHERE ({predicate}) IS UNKNOWN")
            ),
            unknown_ids,
            "{id}: native UNKNOWN bag"
        );
        let mut not_true = false_ids.clone();
        not_true.extend(unknown_ids.iter().copied());
        not_true.sort();
        assert_eq!(
            sorted_ids(
                &db,
                &format!("SELECT id FROM customers WHERE ({predicate}) IS NOT TRUE")
            ),
            not_true,
            "{id}: NOT TRUE is exactly FALSE plus UNKNOWN"
        );
        let mut complete = selected.clone();
        complete.extend(false_ids.iter().copied());
        complete.extend(unknown_ids.iter().copied());
        complete.sort();
        assert_eq!(
            complete,
            vec![1, 2, 3, 4, 5, 6, 7],
            "{id}: complete partition"
        );
        assert_eq!(unknown_ids, vec![6], "{id}: NULL name stays UNKNOWN");
        if id != "88-C177-S025" {
            assert!(selected.contains(&3), "{id}: first duplicate A_foo row");
            assert!(selected.contains(&7), "{id}: second duplicate A_foo row");
        }

        let sql = freeze_case(&freeze, id)["original_sql"]
            .as_str()
            .expect("original SQL");
        let mut expected_terminal: Vec<Option<i64>> = selected.iter().copied().map(Some).collect();
        expected_terminal.sort();
        assert_eq!(
            sorted_bag(&db, sql),
            expected_terminal,
            "{id}: terminal bag"
        );
    }

    // SIMILAR TO, POSIX regex and COLLATE come from the 10-row customer source.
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
    for id in ["88-C177-S023", "88-C177-S024", "88-C177-S026"] {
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
        let mut complete = true_ids.clone();
        complete.extend(false_ids.iter().copied());
        complete.extend(unknown_ids.iter().copied());
        complete.sort();
        assert_eq!(
            complete,
            vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
            "{id}: partition"
        );
    }

    // Interval arithmetic, AT TIME ZONE and temporal CAST share the 7-row
    // UTC orders source with one NULL timestamp and a midnight boundary.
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
    assert_eq!(
        sorted_bag(&db, "SELECT id FROM orders"),
        nullable_ids(&env["temporal_source_bag"]),
        "temporal nullable source bag"
    );
    for id in ["88-C177-S034", "88-C177-S035", "88-C177-S036"] {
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
                    &format!("SELECT rowid FROM orders WHERE ({predicate}) {suffix}")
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
                &format!("SELECT rowid FROM orders WHERE ({predicate}) IS NOT TRUE")
            ),
            not_true,
            "{id}: NOT TRUE row instances"
        );
        let sql = freeze_case(&freeze, id)["original_sql"]
            .as_str()
            .expect("original SQL");
        assert_eq!(
            sorted_bag(&db, sql),
            nullable_ids(expected_terminal(&env, "temporal", id)),
            "{id}: independent original terminal bag"
        );
    }

    // S033 has no successful terminal. DuckDB reports a native evaluation
    // error for signed fixed-width overflow.
    let overflow = freeze_case(&freeze, "88-C177-S033");
    let overflow_sql = overflow["original_sql"].as_str().expect("overflow SQL");
    let frozen_overflow = native["other"]
        .as_array()
        .expect("non-predicate native cases")
        .iter()
        .find(|case| case["id"] == "88-C177-S033")
        .expect("frozen overflow control");
    assert_eq!(frozen_overflow["expected"], "evaluation_error");
    let db = Connection::open_in_memory().expect("DuckDB overflow control");
    let error = db
        .prepare(overflow_sql)
        .and_then(|mut statement| {
            statement
                .query([])
                .and_then(|mut rows| rows.next().map(|_| ()))
        })
        .expect_err("signed overflow must not produce a successful row");
    let message = error.to_string().to_lowercase();
    assert!(
        message.contains("out of range") && message.contains("overflow"),
        "unexpected DuckDB overflow error: {message}"
    );

    // Every successfully emitted native row is admitted by the public domain.
    for case in freeze["cases"].as_array().expect("owned cases") {
        let id = case["id"].as_str().expect("case id");
        if id == "88-C177-S033" {
            continue;
        }
        let sql = case["original_sql"].as_str().expect("original SQL");
        let wire = source_free_document(sql, "duckdb");
        let domain = &wire["inputs"][0]["statements"][0]["output"]["columns"][0]["domain"];
        assert!(
            matches!(domain["kind"].as_str(), Some("unbounded" | "unknown")),
            "{id}: strongest sound outcome is unbounded/unknown, so every native row is admitted"
        );
    }
}

#[test]
fn independent_review_ledger_and_signoff_promote_only_the_143_owned_cells() {
    let freeze = read(FREEZE);
    let ledger = read(LEDGER);
    assert_eq!(ledger["schema_version"], 1);
    assert_eq!(ledger["task_id"], "TASK-200");
    assert_eq!(ledger["parent"], "TASK-88");
    assert_eq!(ledger["case_count"], 11);
    assert_eq!(ledger["cell_count"], 143);
    assert_eq!(ledger["reviewed_commit"], EVIDENCE_COMMIT);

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
    assert_eq!(frozen.len(), 143);

    let cases = ledger["cases"]
        .as_array()
        .expect("case-level review objects");
    assert_eq!(cases.len(), 11);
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

    let records = ledger["cells"].as_array().expect("143 cell records");
    assert_eq!(records.len(), 143);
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
        assert_eq!(record["reviewed_commit"], EVIDENCE_COMMIT);
        assert_implementation_refs_resolve(record, "reviewed_implementation_refs");
    }
    assert_eq!(reviewed, frozen);

    let signoff = read(SIGNOFF);
    let approved = signoff["approved_cells"]
        .as_array()
        .expect("independent reviewed cells");
    assert_eq!(approved.len(), 572);
    let promoted: Vec<_> = approved
        .iter()
        .filter(|record| record["id"].as_str().is_some_and(|id| frozen.contains(id)))
        .collect();
    assert_eq!(promoted.len(), 143);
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
            .expect("promotion must come from the TASK-200 ledger");
        assert_eq!(record["dialect"], ledger_record["dialect"]);
        assert_eq!(
            record["task_200_evidence_ref"],
            format!("docs/task-200-independent-semantic-review.json#{id}")
        );
        let source_case = id.split_once('/').expect("case/dialect").0;
        assert_eq!(
            record["source_review_cell"],
            format!("docs/task-180-pending-review-task-192.json#{id}")
        );
        let frozen_cell = freeze["cases"]
            .as_array()
            .expect("owned cases")
            .iter()
            .find(|case| case["id"] == source_case)
            .expect("owned source case")["cells"]
            .as_array()
            .expect("13 cells")
            .iter()
            .find(|cell| cell["id"] == id)
            .expect("frozen cell");
        assert_eq!(record["original_canonical_class"], "C");
        assert_eq!(record["dialect"], frozen_cell["dialect"]);
        assert_eq!(record["proof_status"], "reviewed_conditional_residual");
        assert_eq!(record["native_execution_attested"], false);
        assert_eq!(record["reviewed_commit"], EVIDENCE_COMMIT);
        assert!(record["native_execution_evidence"].is_null());
    }
    assert_eq!(promoted_ids, frozen);
    assert_eq!(signoff["task180_signed_off"], false);
    assert_eq!(signoff["parent88_signed_off"], false);
    assert_eq!(signoff["release91_approved"], false);

    let manifest = read(MANIFEST);
    let gate = &manifest["task_180_complete_dialect_gate"];
    assert_eq!(
        approved.len()
            + gate["original_cells_still_awaiting_individual_release_review"]
                .as_u64()
                .expect("awaiting count") as usize,
        signoff["required_dialect_cells"]
            .as_u64()
            .expect("required dialect cells") as usize,
        "approved plus awaiting must reconcile the complete original matrix"
    );
    assert_eq!(gate["task_200_certified_cells"], 143);
    assert_eq!(gate["approved_cells_after_task_200"], 481);
    let certification = &manifest["task_200_scalar_certification"];
    assert_eq!(certification["owner"], "TASK-200");
    assert_eq!(certification["parent"], "TASK-88");
    assert_eq!(
        certification["freeze"],
        "docs/task-200-acceptance-freeze.json"
    );
    assert_eq!(
        certification["independent_review"],
        "docs/task-200-independent-semantic-review.json"
    );
    assert_eq!(certification["case_count"], 11);
    assert_eq!(certification["cell_count"], 143);
    assert_eq!(certification["native_engine"], "DuckDB");
    assert_eq!(
        certification["external_vendor_native_execution_attested"],
        false
    );
    assert_eq!(certification["parent_task88_signed_off"], false);
    assert_eq!(certification["release_approved"], false);
}
