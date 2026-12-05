//! Shared frozen typed-domain assertions for the TASK-169/TASK-171/TASK-172 suites.
//!
//! All suites compare `ColumnDomain` values against a frozen JSON domain map;
//! only the column keying differs (qualified source identity versus unqualified
//! output name), so the key and frozen scalar reader are caller-supplied while
//! the domain-shape logic has one owner here. The older TASK-169 freeze encodes
//! one range flat while TASK-172 nests it in a `ranges` array; both encodings are
//! accepted so no suite duplicates the descriptor reader.

use std::collections::BTreeMap;

use serde_json::Value;
use sql_semantic_protocol::{ColumnDomain, LiteralValue, SetMode, ValueDomain};

fn frozen_bound(
    value: &Value,
    inclusive: &Value,
    literal: fn(&Value) -> LiteralValue,
) -> Option<(LiteralValue, bool)> {
    if value.is_null() {
        None
    } else {
        Some((
            literal(value),
            inclusive.as_bool().expect("bound inclusivity"),
        ))
    }
}

/// Assert one typed column domain against its frozen JSON description.
pub fn assert_domain(
    domain: &ColumnDomain,
    expected: &Value,
    label: &str,
    literal: fn(&Value) -> LiteralValue,
) {
    let kind = expected["kind"].as_str().expect("domain kind");
    match (domain.domain(), kind) {
        (ValueDomain::Set(set), "set") => {
            let mode = match expected["mode"].as_str() {
                Some("exclude") => SetMode::Exclude,
                Some("include") | None => SetMode::Include,
                Some(other) => panic!("{label}: unsupported set mode {other}"),
            };
            assert_eq!(set.mode(), mode, "{label}: set mode");
            let mut actual = set
                .values()
                .iter()
                .map(|literal| literal.value().clone())
                .collect::<Vec<_>>();
            actual.sort_by_key(|value| format!("{value:?}"));
            let mut expected_values = expected["values"]
                .as_array()
                .expect("frozen set values")
                .iter()
                .map(literal)
                .collect::<Vec<_>>();
            expected_values.sort_by_key(|value| format!("{value:?}"));
            assert_eq!(actual, expected_values, "{label}: set values");
        }
        (ValueDomain::Ranges(ranges), "ranges") => {
            // TASK-172 freezes encode one range in a `ranges` array; the
            // earlier TASK-169 freeze encodes the same bound fields flat. Both
            // are immutable frozen inputs, so accept either encoding rather
            // than duplicating a descriptor reader per suite.
            let frozen = match expected["ranges"].as_array() {
                Some(frozen_ranges) => frozen_ranges.first().expect("one frozen range"),
                None => expected,
            };
            assert_eq!(ranges.ranges().len(), 1, "{label}: one frozen range");
            let range = &ranges.ranges()[0];
            assert_eq!(
                range
                    .lower()
                    .map(|bound| (bound.value().value().clone(), bound.inclusive())),
                frozen_bound(&frozen["lower"], &frozen["lower_inclusive"], literal),
                "{label}: lower bound"
            );
            assert_eq!(
                range
                    .upper()
                    .map(|bound| (bound.value().value().clone(), bound.inclusive())),
                frozen_bound(&frozen["upper"], &frozen["upper_inclusive"], literal),
                "{label}: upper bound"
            );
        }
        (ValueDomain::Empty, "empty") => {
            assert_eq!(
                expected["values"].as_array().expect("values").len(),
                0,
                "{label}: empty values"
            );
            assert!(expected["lower"].is_null(), "{label}: empty lower");
            assert!(expected["upper"].is_null(), "{label}: empty upper");
        }
        (ValueDomain::Unbounded, "unbounded") => {}
        (other, expected_kind) => {
            panic!("{label}: domain {other:?} does not match frozen kind {expected_kind}")
        }
    }
    assert_eq!(
        domain.domain().admits_null(),
        Some(expected["contains_null"].as_bool().expect("contains_null")),
        "{label}: NULL admission"
    );
}

/// Assert an aligned domain slice against a frozen column-to-domain map.
pub fn assert_domains(
    actual: &[ColumnDomain],
    frozen: &Value,
    label: &str,
    key: fn(&ColumnDomain) -> String,
    literal: fn(&Value) -> LiteralValue,
) {
    let actual = actual
        .iter()
        .map(|domain| (key(domain), domain))
        .collect::<BTreeMap<_, _>>();
    let frozen = frozen.as_object().expect("frozen domains");
    assert_eq!(
        actual.keys().collect::<Vec<_>>(),
        frozen.keys().collect::<Vec<_>>(),
        "{label}: domain column set"
    );
    for (column, expected) in frozen {
        let domain = actual
            .get(column)
            .unwrap_or_else(|| panic!("{label}: missing domain for {column}"));
        assert_domain(domain, expected, &format!("{label}/{column}"), literal);
    }
}
