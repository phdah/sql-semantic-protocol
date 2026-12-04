//! TASK-169 acceptance inventory: every frozen mandatory case is executed
//! through the public API across all 13 canonical dialects, compared with the
//! authored row vectors and complete native DuckDB terminal bags, and linked
//! back to the schema, coverage manifest and parent acceptance criteria.

mod common;

#[path = "common/dialects.rs"]
mod dialects;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use duckdb::Connection;
use serde_json::{json, Value};
use sql_semantic_protocol::{
    analyze_configured_inputs_with_catalog, dialect_from_name,
    physical_terminal_outcome_vectors_plan, to_bundle_json,
    to_physical_terminal_outcome_vectors_json, AnalysisBundle, ConfiguredSqlInput, LiteralValue,
    OutcomeGoal, PhysicalTerminalOutcomeVectorProof, PhysicalWriteRow, PhysicalWriteState,
    RelationCatalog, RelationSchema, SchemaColumn, SetMode, SqlInput, SqlTruth,
    TerminalAbsenceReason, TerminalAvailability, ValueDomain, PROTOCOL_VERSION,
};

fn repo_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn freeze() -> Value {
    serde_json::from_str(include_str!("../docs/task-169-acceptance-freeze.json"))
        .expect("valid TASK-169 freeze")
}

fn verification() -> Value {
    serde_json::from_str(include_str!(
        "../docs/task-169-acceptance-verification.json"
    ))
    .expect("valid TASK-169 verification")
}

fn literal(value: &Value) -> LiteralValue {
    match value {
        Value::Null => LiteralValue::Null,
        Value::Number(number) => LiteralValue::Number(number.to_string()),
        Value::String(text) => LiteralValue::Text(text.clone()),
        Value::Bool(flag) => LiteralValue::Boolean(*flag),
        other => panic!("unsupported frozen literal: {other}"),
    }
}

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

fn analyze(case: &Value, dialect: &str) -> AnalysisBundle {
    let parser = dialect_from_name(dialect).expect("canonical dialect");
    let inputs = case["sql"]
        .as_array()
        .expect("frozen SQL array")
        .iter()
        .map(|sql| SqlInput::inline(sql.as_str().expect("SQL text")))
        .collect::<Vec<_>>();
    let ids = (0..inputs.len())
        .map(|index| format!("task-169-inventory-{index}"))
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
    .unwrap_or_else(|error| panic!("{}/{dialect}: {error}", case["id"]))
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

fn goals(case: &Value, bundle: &AnalysisBundle) -> Vec<OutcomeGoal> {
    case["terminals"]
        .as_array()
        .expect("frozen terminals")
        .iter()
        .enumerate()
        .map(|(index, terminal)| {
            OutcomeGoal::new(
                layer_id(bundle, &format!("task-169-inventory-{index}")),
                Some(terminal["requested_rows"].as_u64().expect("requested rows")),
                None,
                Vec::new(),
            )
            .unwrap()
        })
        .collect()
}

fn snapshot(case: &Value) -> PhysicalWriteState {
    let rows = case["source_snapshot"]
        .as_array()
        .expect("frozen source snapshot")
        .iter()
        .map(|row| {
            PhysicalWriteRow::new(BTreeMap::from([
                ("a".into(), literal(&row["a"])),
                ("b".into(), literal(&row["b"])),
            ]))
            .unwrap()
        })
        .collect::<Vec<_>>();
    PhysicalWriteState::new("t", rows).unwrap()
}

fn truth(text: &str) -> SqlTruth {
    match text {
        "true" => SqlTruth::True,
        "false" => SqlTruth::False,
        "unknown" => SqlTruth::Unknown,
        other => panic!("unknown frozen truth {other}"),
    }
}

fn bag(rows: &[BTreeMap<String, LiteralValue>]) -> Vec<String> {
    let mut output = rows
        .iter()
        .map(|row| format!("{row:?}"))
        .collect::<Vec<_>>();
    output.sort();
    output
}

fn expected_rows(value: &Value) -> Vec<BTreeMap<String, LiteralValue>> {
    value
        .as_array()
        .expect("frozen terminal bag")
        .iter()
        .map(|row| {
            row.as_object()
                .expect("terminal row")
                .iter()
                .map(|(column, value)| (column.clone(), literal(value)))
                .collect()
        })
        .collect()
}

fn emitted_rows(value: &Value) -> Vec<BTreeMap<String, LiteralValue>> {
    value
        .as_array()
        .expect("emitted rows")
        .iter()
        .map(|row| {
            row["values"]
                .as_object()
                .expect("emitted values")
                .iter()
                .map(|(column, scalar)| {
                    let value = match scalar["kind"].as_str().expect("scalar kind") {
                        "null" => LiteralValue::Null,
                        "number" => LiteralValue::Number(
                            scalar["lexical"]
                                .as_str()
                                .expect("number lexical")
                                .to_string(),
                        ),
                        "text" => {
                            LiteralValue::Text(scalar["value"].as_str().expect("text").to_string())
                        }
                        "boolean" => LiteralValue::Boolean(scalar["value"].as_bool().unwrap()),
                        other => panic!("unsupported emitted scalar {other}"),
                    };
                    (column.clone(), value)
                })
                .collect()
        })
        .collect()
}

fn qualified_values(
    values: &BTreeMap<sql_semantic_protocol::ColumnRef, LiteralValue>,
) -> BTreeMap<String, LiteralValue> {
    values
        .iter()
        .map(|(column, value)| {
            let key = match column.relation() {
                Some(relation) => format!("{relation}.{}", column.name()),
                None => column.name().to_string(),
            };
            (key, value.clone())
        })
        .collect()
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

fn split_column(qualified: &str) -> (Option<String>, String) {
    match qualified.rsplit_once('.') {
        Some((relation, name)) => (Some(relation.to_string()), name.to_string()),
        None => (None, qualified.to_string()),
    }
}

fn domain_key(column: &sql_semantic_protocol::ColumnRef) -> String {
    match column.relation() {
        Some(relation) => format!("{relation}.{}", column.name()),
        None => column.name().to_string(),
    }
}

/// Assert one emitted `ValueDomain` against its frozen descriptor. The frozen
/// values were authored from SQL three-valued logic, never from this output.
fn check_domain_descriptor(domain: &ValueDomain, frozen: &Value, case: &str, column: &str) {
    let contains_null = frozen["contains_null"]
        .as_bool()
        .unwrap_or_else(|| panic!("{case}/{column}: contains_null"));
    match (
        frozen["kind"].as_str().unwrap_or_else(|| {
            panic!("{case}/{column}: frozen domain kind");
        }),
        domain,
    ) {
        ("unbounded", ValueDomain::Unbounded) => {
            assert_eq!(domain.admits_null(), Some(contains_null), "{case}/{column}");
        }
        ("ranges", ValueDomain::Ranges(ranges)) => {
            assert_eq!(ranges.ranges().len(), 1, "{case}/{column}: one range");
            let range = &ranges.ranges()[0];
            match (range.lower(), frozen["lower"].as_i64()) {
                (Some(bound), Some(value)) => {
                    assert_eq!(
                        bound.value().value(),
                        &LiteralValue::Number(value.to_string()),
                        "{case}/{column}: lower value"
                    );
                    assert_eq!(
                        bound.inclusive(),
                        frozen["lower_inclusive"].as_bool().unwrap(),
                        "{case}/{column}: lower inclusivity"
                    );
                }
                (None, None) => assert_eq!(frozen["lower_inclusive"], false),
                _ => panic!("{case}/{column}: lower bound presence"),
            }
            match (range.upper(), frozen["upper"].as_i64()) {
                (Some(bound), Some(value)) => {
                    assert_eq!(
                        bound.value().value(),
                        &LiteralValue::Number(value.to_string()),
                        "{case}/{column}: upper value"
                    );
                    assert_eq!(
                        bound.inclusive(),
                        frozen["upper_inclusive"].as_bool().unwrap(),
                        "{case}/{column}: upper inclusivity"
                    );
                }
                (None, None) => assert_eq!(frozen["upper_inclusive"], false),
                _ => panic!("{case}/{column}: upper bound presence"),
            }
            assert_eq!(domain.admits_null(), Some(contains_null), "{case}/{column}");
        }
        ("set", ValueDomain::Set(set)) => {
            assert_eq!(set.mode(), SetMode::Include, "{case}/{column}: include set");
            check_set_values(set, frozen, case, column);
        }
        ("empty", ValueDomain::Empty) => {
            assert_empty_domain(frozen, case, column);
            assert_eq!(domain.admits_null(), Some(false), "{case}/{column}");
        }
        ("unknown", ValueDomain::Unknown(unknown)) => {
            assert_eq!(
                unknown.reason(),
                frozen["reason"].as_str().unwrap(),
                "{case}/{column}: unknown reason"
            );
            assert_eq!(domain.admits_null(), None, "{case}/{column}");
        }
        (kind, domain) => panic!("{case}/{column}: frozen {kind} does not match {domain:?}"),
    }
}

fn check_set_values(
    set: &sql_semantic_protocol::SetDomain,
    frozen: &Value,
    case: &str,
    column: &str,
) {
    let mut values = BTreeSet::new();
    let mut contains_null = false;
    for literal in set.values() {
        match literal.value() {
            LiteralValue::Null => contains_null = true,
            LiteralValue::Number(number) => {
                values.insert(number.parse::<i64>().expect("signed integer"));
            }
            other => panic!("{case}/{column}: unsupported domain value {other:?}"),
        }
    }
    let expected_values = frozen["values"]
        .as_array()
        .expect("frozen values")
        .iter()
        .filter_map(Value::as_i64)
        .collect::<BTreeSet<_>>();
    assert_eq!(values, expected_values, "{case}/{column}: exact values");
    assert_eq!(
        contains_null,
        frozen["contains_null"].as_bool().expect("contains_null"),
        "{case}/{column}: NULL membership"
    );
    let lower = values.iter().next().copied();
    let upper = values.iter().next_back().copied();
    assert_eq!(
        lower.map_or(Value::Null, |value| json!(value)),
        frozen["lower"],
        "{case}/{column}: lower bound"
    );
    assert_eq!(
        upper.map_or(Value::Null, |value| json!(value)),
        frozen["upper"],
        "{case}/{column}: upper bound"
    );
    assert_eq!(frozen["lower_inclusive"], lower.is_some());
    assert_eq!(frozen["upper_inclusive"], upper.is_some());
}

fn assert_empty_domain(frozen: &Value, case: &str, column: &str) {
    assert_eq!(frozen["values"], json!([]), "{case}/{column}: empty values");
    assert_eq!(frozen["contains_null"], false, "{case}/{column}: no NULL");
    assert_eq!(frozen["lower"], Value::Null, "{case}/{column}: no lower");
    assert_eq!(frozen["upper"], Value::Null, "{case}/{column}: no upper");
    assert_eq!(frozen["lower_inclusive"], false, "{case}/{column}");
    assert_eq!(frozen["upper_inclusive"], false, "{case}/{column}");
}

fn check_source_domains(
    domains: &[sql_semantic_protocol::ColumnDomain],
    expected: &Value,
    case: &str,
    label: &str,
) {
    let expected = expected
        .as_object()
        .unwrap_or_else(|| panic!("{case}/{label}: typed_source_domains"));
    assert_eq!(
        domains.len(),
        expected.len(),
        "{case}/{label}: every emitted source domain accounted for"
    );
    for (name, frozen) in expected {
        let domain = domains
            .iter()
            .find(|domain| domain_key(domain.column()) == *name)
            .unwrap_or_else(|| panic!("{case}/{label}: missing source domain {name}"));
        check_domain_descriptor(domain.domain(), frozen, case, name);
    }
}

fn check_output_domains(
    domains: &[sql_semantic_protocol::ColumnDomain],
    expected: &Value,
    case: &str,
    label: &str,
) {
    let expected = expected
        .as_object()
        .unwrap_or_else(|| panic!("{case}/{label}: typed_output_domains"));
    assert_eq!(
        domains.len(),
        expected.len(),
        "{case}/{label}: every emitted output domain accounted for"
    );
    for (name, frozen) in expected {
        let domain = domains
            .iter()
            .find(|domain| domain.column().relation().is_none() && domain.column().name() == name)
            .unwrap_or_else(|| panic!("{case}/{label}: missing output domain {name}"));
        check_domain_descriptor(domain.domain(), frozen, case, name);
    }
}

fn check_frozen_freeze(document: &Value) {
    assert_eq!(document["version"], 1);
    assert_eq!(document["owner"], "TASK-169");
    assert_eq!(document["parent"], "TASK-86");
    assert_eq!(document["frozen_before_semantic_changes"], true);
    assert_eq!(document["frozen_basis_commit"], "a8c8eb0");
    let amendments = document["amendments"].as_array().expect("amendments");
    let count_amendment = amendments
        .iter()
        .find(|amendment| amendment["field"] == "requested_rows")
        .expect("T_and requested_rows count amendment");
    assert_eq!(count_amendment["case"], "86-C169-P-vectors");
    assert_eq!(count_amendment["terminal"], "and");
    assert_eq!(count_amendment["from"], 1);
    assert_eq!(count_amendment["to"], 0);
    assert!(count_amendment["date"]
        .as_str()
        .is_some_and(|date| !date.is_empty()));
    assert!(count_amendment["rationale"]
        .as_str()
        .is_some_and(|rationale| !rationale.is_empty()));
    let fixtures = document["fixture_ids"].as_array().unwrap();
    assert_eq!(fixtures.len(), 2);
    assert_eq!(fixtures, &[json!("86-C169-P"), json!("86-C169-N")]);
    let expected_dialects = dialects::canonical_dialects().collect::<Vec<_>>();
    let dialects = document["dialects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|dialect| dialect.as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(dialects, expected_dialects);
    assert_eq!(document["original_parent_ac"], json!([2, 4, 9, 5, 6]));
    for key in ["1", "2", "3", "4", "5"] {
        assert!(
            document["original_child_ac_map"][key].as_str().is_some(),
            "missing child AC map {key}"
        );
    }

    let case_ids = document["matrix"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| case["id"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        case_ids,
        vec![
            "86-C169-P-vectors",
            "86-C169-P-columns",
            "86-C169-N-impossible",
            "86-C169-N-absence",
            "86-C169-N-residual",
        ]
    );
    for case in document["matrix"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        assert_eq!(case["requirement"], "mandatory");
        assert_eq!(case["signed_off"], true);
        assert_eq!(case["source_identity"]["relation"], "t");
        let source_ids = case["source_snapshot"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["row_id"].as_str().unwrap())
            .collect::<Vec<_>>();
        let frozen_ids = case["source_identity"]["row_ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row.as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(source_ids, frozen_ids, "{id}: source identities");
        let cells = case["dialect_cells"].as_array().unwrap();
        assert_eq!(cells.len(), 13, "{id}: 13 dialect cells");
        for (cell, dialect) in cells.iter().zip(expected_dialects.iter()) {
            assert_eq!(cell["dialect"], *dialect, "{id}: dialect order");
            assert_eq!(cell["expected_verdict"], case["expected"], "{id}");
            assert_eq!(cell["verified"], true, "{id}");
        }
        assert!(
            ["Exact", "Impossible", "Residual"].contains(&case["expected"].as_str().unwrap()),
            "{id}: bounded classification"
        );
        assert_eq!(case["expected"], case["expected_classification"], "{id}");
        assert_eq!(
            case["adapters"]["sql"], "verified_executable_public_api",
            "{id}: direct SQL adapter"
        );
        assert_eq!(
            case["adapters"]["dbt"], "verified_compiled_manifest_plus_catalog",
            "{id}: dbt adapter"
        );
        assert_eq!(
            case["adapters"]["odcs"], "verified_equivalent_physical_schema_when_feature_enabled",
            "{id}: ODCS adapter"
        );
        assert!(
            case["verification_suite"]
                .as_array()
                .unwrap()
                .contains(&json!("tests/task_169_adapter_parity.rs")),
            "{id}: adapter parity is an executing suite"
        );
        if case["expected"] == "Exact" {
            assert!(
                case["typed_source_domains"].is_object(),
                "{id}: exact case needs per-terminal source domains"
            );
            assert!(
                case["typed_output_domains"].is_object(),
                "{id}: exact case needs output domains"
            );
        }
    }

    // AC #7: the A=FALSE, B=TRUE row is present and never negative.
    let positive = document["matrix"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["id"] == "86-C169-P-vectors")
        .unwrap();
    assert_eq!(positive["source_snapshot"][1]["a"], -1);
    assert_eq!(positive["source_snapshot"][1]["b"], 1);
    assert_eq!(positive["terminals"][0]["expected_vectors"][1], "true");
    assert_eq!(positive["terminals"][0]["present_rows"], 4);
    assert_eq!(positive["terminals"][0]["expected_vectors"][3], "unknown");
    assert_ne!(
        positive["terminals"][0]["expected_vectors"][3],
        positive["terminals"][0]["expected_vectors"][2]
    );
}

fn check_verification(document: &Value, freeze: &Value) {
    assert_eq!(document["freeze"], "docs/task-169-acceptance-freeze.json");
    assert_eq!(document["owner"], "TASK-169");
    assert_eq!(document["parent"], "TASK-86");
    assert_eq!(document["total_parser_dialect_cells"], 65);
    assert_eq!(document["conditional_parser_dialect_cells"], 0);
    let case_ids = freeze["matrix"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| case["id"].as_str().unwrap())
        .collect::<Vec<_>>();
    let declared = document["declared_case_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(declared, case_ids);
    let cases = document["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 5);
    for case in cases {
        let id = case["case_id"].as_str().unwrap();
        assert!(case_ids.contains(&id), "unexpected verification case {id}");
        assert_eq!(case["passed"], true, "{id}: unverified mandatory case");
        assert!(
            case["executed_command"]
                .as_str()
                .is_some_and(|value| !value.is_empty()),
            "{id}: executed command"
        );
        assert_eq!(case["passing_assertions"], 13);
    }
    let cells = document["cells"].as_array().unwrap();
    assert_eq!(cells.len(), 65);
    let canonical = dialects::canonical_dialects().collect::<Vec<_>>();
    for case in freeze["matrix"].as_array().unwrap() {
        for dialect in &canonical {
            let matching = cells
                .iter()
                .filter(|cell| {
                    cell["case_id"] == case["id"]
                        && cell["dialect"] == *dialect
                        && cell["expected_verdict"] == case["expected"]
                        && cell["passed"] == true
                })
                .count();
            assert_eq!(
                matching, 1,
                "{}/{}: signed verification cell",
                case["id"], dialect
            );
        }
    }
}

fn check_schema() {
    let schema: Value = serde_json::from_str(include_str!(
        "../schema/terminal-outcome-vectors.schema.json"
    ))
    .expect("valid vector schema");
    assert_eq!(schema["type"], "object");
    assert_eq!(schema["additionalProperties"], false);
    let required = schema["required"].as_array().unwrap();
    for key in [
        "protocol_version",
        "kind",
        "status",
        "sources",
        "terminals",
        "rows",
    ] {
        assert!(
            required.contains(&json!(key)),
            "schema missing required {key}"
        );
    }
    assert_eq!(
        schema["properties"]["kind"]["const"],
        "physical_terminal_outcome_vectors"
    );
    assert_eq!(
        schema["properties"]["status"]["enum"],
        json!(["exact", "impossible", "residual"])
    );
    assert_eq!(schema["$defs"]["row"]["additionalProperties"], false);
    assert_eq!(schema["$defs"]["terminal"]["additionalProperties"], false);
    assert_eq!(
        schema["$defs"]["truth"]["properties"]["truth"]["enum"],
        json!(["true", "false", "unknown"])
    );
    assert_eq!(
        schema["$defs"]["terminal"]["properties"]["source_domains"]["items"]["$ref"],
        "#/$defs/columnDomain"
    );
    assert_eq!(
        schema["$defs"]["columnDomain"]["properties"]["domain"]["$ref"],
        "https://raw.githubusercontent.com/phdah/sql-semantic-protocol/main/schema/protocol-v0.schema.json#/$defs/valueDomain"
    );
    let column_required = schema["$defs"]["columnRef"]["required"].as_array().unwrap();
    assert!(!column_required.contains(&json!("relation")));
    assert_eq!(
        schema["$defs"]["columnRef"]["properties"]["relation"]["type"],
        json!(["string", "null"])
    );
    let terminal_required = schema["$defs"]["terminal"]["required"].as_array().unwrap();
    assert!(terminal_required.contains(&json!("source_domains")));
    assert!(terminal_required.contains(&json!("output_domains")));
    let active_protocol = include_str!("../schema/protocol.schema.json");
    assert!(!active_protocol.contains("physical_terminal_outcome_vectors"));
    assert_eq!(PROTOCOL_VERSION, env!("CARGO_PKG_VERSION"));
}

fn check_manifest() {
    let manifest: Value =
        serde_json::from_str(include_str!("../docs/coverage-manifest.json")).unwrap();
    let section = &manifest["task_169_terminal_outcome_vectors"];
    assert_eq!(section["owner"], "TASK-169");
    assert_eq!(section["parent"], "TASK-86");
    assert_eq!(section["freeze"], "docs/task-169-acceptance-freeze.json");
    assert_eq!(
        section["verification"],
        "docs/task-169-acceptance-verification.json"
    );
    assert_eq!(section["fixture_ids"], json!(["86-C169-P", "86-C169-N"]));
    assert_eq!(section["original_parent_ac"], json!([2, 4, 9, 5, 6]));
    assert_eq!(section["canonical_dialects"], 13);
    assert_eq!(section["parser_cells"], 65);
    assert_eq!(section["native_engine_attested"], "DuckDB only");
    assert_eq!(section["parent_task86_signoff"], false);

    let feature = manifest["features"]
        .as_array()
        .unwrap()
        .iter()
        .find(|feature| feature["id"] == "outcomes.classification")
        .expect("outcomes.classification feature");
    assert!(feature["protocol_tasks"]
        .as_array()
        .unwrap()
        .contains(&json!("TASK-169")));
    assert_eq!(feature["physical_source_positive"], "not_end_to_end_proven");
    assert_eq!(feature["physical_source_negative"], "not_end_to_end_proven");
    let canonical = dialects::canonical_dialects().collect::<Vec<_>>();
    for dialect in canonical {
        let cell = &feature["dialects"][dialect];
        assert_eq!(cell["parse"], "fixture_tested", "{dialect}");
        assert_eq!(cell["canonical"], "fixture_tested", "{dialect}");
        assert_eq!(cell["positive"], "not_end_to_end_proven", "{dialect}");
        assert_eq!(cell["negative"], "not_end_to_end_proven", "{dialect}");
        assert_eq!(cell["cardinality"], "unverified", "{dialect}");
        assert_eq!(
            cell["oracle"],
            if dialect == "duckdb" {
                "fixture_duckdb_only"
            } else {
                "unverified"
            },
            "{dialect}"
        );
        assert_eq!(cell["fixture_ids"], json!(["86-C169-P", "86-C169-N"]));
    }

    let coverage = include_str!("../docs/coverage.md");
    let row = "| `outcomes.classification` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-86, TASK-68, TASK-169 | TASK-35 |";
    assert!(
        coverage.lines().any(|line| line == row),
        "stale coverage row"
    );
    let protocol = include_str!("../docs/protocol.md");
    assert!(protocol.contains("Per-terminal source outcome vector sidecar (TASK-169)"));
    let code_map = include_str!("../docs/code-map.md");
    assert!(code_map.contains("TASK-169 per-source per-terminal outcome vectors"));
    assert!(repo_path("schema/terminal-outcome-vectors.schema.json").is_file());
}

fn execute_public_api(case: &Value, dialect: &str) {
    let id = case["id"].as_str().unwrap();
    let bundle = analyze(case, dialect);
    let goals = goals(case, &bundle);
    let source = snapshot(case);
    let proof =
        physical_terminal_outcome_vectors_plan(&bundle, &goals, std::slice::from_ref(&source));
    let sidecar: Value =
        serde_json::from_str(&to_physical_terminal_outcome_vectors_json(&bundle, &proof)).unwrap();
    assert_eq!(sidecar["kind"], "physical_terminal_outcome_vectors");
    assert_eq!(sidecar["protocol_version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(
        sidecar["status"],
        case["expected_classification"]
            .as_str()
            .unwrap()
            .to_ascii_lowercase()
    );
    let mut emitted_bundle = bundle.clone();
    emitted_bundle.set_outcome_goals(&goals).unwrap();
    let root = to_bundle_json(&emitted_bundle);
    assert!(!root.contains("physical_terminal_outcome_vectors"));

    match case["expected_classification"].as_str().unwrap() {
        "Exact" => {
            let PhysicalTerminalOutcomeVectorProof::Exact(vectors) = &proof else {
                panic!("{id}/{dialect}: expected exact vectors, got {proof:?}");
            };
            assert_eq!(vectors.sources(), std::slice::from_ref(&source));
            assert_eq!(
                vectors.rows().len(),
                case["source_snapshot"].as_array().unwrap().len()
            );
            let terminals = case["terminals"].as_array().unwrap();
            assert_eq!(vectors.terminals().len(), terminals.len());
            for (index, frozen) in terminals.iter().enumerate() {
                let summary = &vectors.terminals()[index];
                let input_id = format!("task-169-inventory-{index}");
                assert_eq!(summary.terminal_id(), layer_id(&bundle, &input_id));
                assert_eq!(
                    summary.requested_rows(),
                    frozen["requested_rows"].as_u64().unwrap()
                );
                assert_eq!(
                    summary.present_rows(),
                    frozen["present_rows"].as_u64().unwrap()
                );
                assert_eq!(summary.source_relation(), "t");
                assert_eq!(
                    summary.output_columns(),
                    &["a_out".to_string(), "b_out".to_string()]
                );
                let expected_columns = frozen["label"]
                    .as_str()
                    .and_then(|label| case["column_identities"].get(label))
                    .and_then(Value::as_array)
                    .unwrap()
                    .iter()
                    .map(|value| split_column(value.as_str().unwrap()))
                    .collect::<Vec<_>>();
                assert_eq!(
                    column_names(summary.referenced_source_columns()),
                    expected_columns
                );
                if frozen["availability"] == "present" {
                    assert_eq!(summary.availability(), &TerminalAvailability::Present);
                } else {
                    let expected_reason = match frozen["absence_reason"].as_str().unwrap() {
                        "closed_world_empty_source" => {
                            TerminalAbsenceReason::ClosedWorldEmptySource
                        }
                        "no_source_row_satisfies_predicate" => {
                            TerminalAbsenceReason::NoSourceRowSatisfiesPredicate
                        }
                        other => panic!("{id}: unknown frozen absence reason {other}"),
                    };
                    assert_eq!(
                        summary.availability(),
                        &TerminalAvailability::ProvenAbsent {
                            reason: expected_reason
                        }
                    );
                }
                let label = frozen["label"].as_str().unwrap();
                check_source_domains(
                    summary.source_domains(),
                    &case["typed_source_domains"][label],
                    id,
                    label,
                );
                check_output_domains(
                    summary.output_domains(),
                    &case["typed_output_domains"][label],
                    id,
                    label,
                );
                let emitted_domains = &sidecar["terminals"][index];
                assert_eq!(
                    emitted_domains["source_domains"].as_array().unwrap().len(),
                    summary.source_domains().len()
                );
                for (domain_index, domain) in summary.source_domains().iter().enumerate() {
                    let emitted = &emitted_domains["source_domains"][domain_index]["column"];
                    assert_eq!(emitted["name"], domain.column().name());
                    assert_eq!(emitted["relation"], json!(domain.column().relation()));
                }
                assert_eq!(
                    emitted_domains["output_domains"].as_array().unwrap().len(),
                    summary.output_domains().len()
                );
                for (domain_index, domain) in summary.output_domains().iter().enumerate() {
                    let emitted = &emitted_domains["output_domains"][domain_index]["column"];
                    assert_eq!(emitted["name"], domain.column().name());
                    assert!(emitted["relation"].is_null());
                }
                assert_eq!(
                    emitted_domains["referenced_source_columns"],
                    json!(summary
                        .referenced_source_columns()
                        .iter()
                        .map(|column| json!({
                            "relation": column.relation(),
                            "name": column.name(),
                        }))
                        .collect::<Vec<_>>())
                );
            }
            let expected_truths = terminals
                .iter()
                .map(|terminal| {
                    terminal["expected_vectors"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|value| truth(value.as_str().unwrap()))
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();
            assert_eq!(vectors.rows().len(), expected_truths[0].len());
            for (ordinal, row) in vectors.rows().iter().enumerate() {
                assert_eq!(row.row_id(), format!("t#{ordinal}"));
                assert_eq!(
                    emitted_rows(&json!([{"values": sidecar["rows"][ordinal]["values"]}]))[0],
                    qualified_values(row.values())
                );
                for (index, expected) in expected_truths.iter().enumerate() {
                    assert_eq!(row.truths().len(), expected_truths.len());
                    assert_eq!(
                        row.truths()[index].truth(),
                        expected[ordinal],
                        "{id}/{dialect}"
                    );
                    assert_eq!(
                        sidecar["rows"][ordinal]["truths"][index]["truth"],
                        expected[ordinal].as_str()
                    );
                }
            }
            if !terminals.is_empty() {
                // Every exact public proof is emitted twice identically.
                assert_eq!(
                    sidecar,
                    serde_json::from_str::<Value>(&to_physical_terminal_outcome_vectors_json(
                        &bundle, &proof
                    ))
                    .unwrap()
                );
            }
        }
        "Impossible" => {
            let PhysicalTerminalOutcomeVectorProof::Impossible { reason } = &proof else {
                panic!("{id}/{dialect}: expected impossible, got {proof:?}");
            };
            assert_eq!(reason.as_str(), case["expected_reason"].as_str().unwrap());
            assert_eq!(sidecar["reason"], case["expected_reason"]);
            assert_eq!(sidecar["terminals"], json!([]));
            assert_eq!(sidecar["rows"], json!([]));
        }
        "Residual" => {
            let PhysicalTerminalOutcomeVectorProof::Residual { reason } = &proof else {
                panic!("{id}/{dialect}: expected residual, got {proof:?}");
            };
            assert!(!reason.is_empty());
            if let Some(expected) = case["expected_reason"].as_str() {
                assert_eq!(reason, expected, "{id}/{dialect}: stable residual reason");
                assert_eq!(sidecar["reason"], expected);
            } else {
                assert!(sidecar["reason"]
                    .as_str()
                    .is_some_and(|value| !value.is_empty()));
            }
            assert_eq!(sidecar["terminals"], json!([]));
            assert_eq!(sidecar["rows"], json!([]));
        }
        other => panic!("{id}: unknown classification {other}"),
    }
}

fn native_duckdb(case: &Value) {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE t(a INTEGER, b INTEGER);")
        .unwrap();
    let mut expected_source = Vec::new();
    for row in case["source_snapshot"].as_array().unwrap() {
        let scalar = |name: &str| {
            row[name]
                .as_i64()
                .map_or("NULL".to_string(), |value| value.to_string())
        };
        db.execute_batch(&format!(
            "INSERT INTO t VALUES ({}, {});",
            scalar("a"),
            scalar("b")
        ))
        .unwrap();
        expected_source.push((row["a"].as_i64(), row["b"].as_i64()));
    }
    let actual_source = db
        .prepare("SELECT a, b FROM t ORDER BY rowid")
        .unwrap()
        .query_map([], |row| {
            Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, Option<i64>>(1)?))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        actual_source, expected_source,
        "{}: complete source bag",
        case["id"]
    );

    for terminal in case["terminals"].as_array().unwrap() {
        let Some(expected) = terminal["observed_duckdb_bag"].as_array() else {
            assert_eq!(
                case["native_duckdb"]["status"],
                "unavailable_opaque_sql_function"
            );
            continue;
        };
        let mut statement = db.prepare(terminal["sql"].as_str().unwrap()).unwrap();
        let actual = statement
            .query_map([], |row| {
                Ok(BTreeMap::from([
                    (
                        "a_out".to_string(),
                        row.get::<_, Option<i64>>(0)?
                            .map_or(LiteralValue::Null, |value| {
                                LiteralValue::Number(value.to_string())
                            }),
                    ),
                    (
                        "b_out".to_string(),
                        row.get::<_, Option<i64>>(1)?
                            .map_or(LiteralValue::Null, |value| {
                                LiteralValue::Number(value.to_string())
                            }),
                    ),
                ]))
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(
            bag(&actual),
            bag(&expected_rows(&Value::Array(expected.clone()))),
            "{}: complete native terminal bag",
            case["id"]
        );
    }
}

#[test]
fn every_frozen_mandatory_case_executes_and_matches_its_authored_vectors() {
    let freeze = freeze();
    let verification = verification();
    check_frozen_freeze(&freeze);
    check_verification(&verification, &freeze);
    check_schema();
    check_manifest();

    let canonical = dialects::canonical_dialects().collect::<Vec<_>>();
    assert_eq!(canonical.len(), 13);
    for case in freeze["matrix"].as_array().unwrap() {
        native_duckdb(case);
        for dialect in &canonical {
            execute_public_api(case, dialect);
        }
    }
}
