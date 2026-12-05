//! Conservative scalar-domain derivation from normalized protocol predicates.
//!
//! This module operates only on parser-independent protocol values. Predicate normalization stays
//! in analysis.rs; domain algebra stays here so consumers see one deterministic representation.

use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};

use crate::protocol::{
    BetweenPredicate, Bound, CaseSourceDomainAlternative, CaseSourceDomains, ColumnDomain,
    ColumnExpression, ColumnRef, ComparisonOperator, ComparisonPredicate, Expression, InPredicate,
    IsNullPredicate, LiteralExpression, LiteralType, LiteralValue, Predicate, Predicates, SetMode,
    SourceRelation, ValueDomain, ValueRange,
};

type DomainMap = BTreeMap<ColumnRef, ValueDomain>;

/// Check one requested scalar against a canonical outcome domain.
///
/// Only sound memberships are reported. Unrecognized scalar encodings or
/// incomparable bounds return None so physical inversion remains residual
/// rather than silently treating unknown comparisons as exclusions.
pub(crate) fn domain_admits_constraint_value(
    domain: &ValueDomain,
    value: &crate::constraints::ConstraintValue,
) -> Option<bool> {
    use crate::constraints::ConstraintValue;
    let literal = match value {
        ConstraintValue::Null => LiteralExpression::new(LiteralType::Null, LiteralValue::Null),
        ConstraintValue::Boolean(value) => {
            LiteralExpression::new(LiteralType::Boolean, LiteralValue::Boolean(*value))
        }
        ConstraintValue::Integer(value) => LiteralExpression::new(
            LiteralType::Integer,
            LiteralValue::Number(value.to_string()),
        ),
        ConstraintValue::UnsignedInteger(value) => LiteralExpression::new(
            LiteralType::Integer,
            LiteralValue::Number(value.to_string()),
        ),
        ConstraintValue::Number(value) => {
            LiteralExpression::new(LiteralType::Decimal, LiteralValue::Number(value.clone()))
        }
        ConstraintValue::String(value) => {
            LiteralExpression::new(LiteralType::String, LiteralValue::Text(value.clone()))
        }
    };
    match domain {
        ValueDomain::Unbounded => Some(true),
        ValueDomain::Unknown(_) => None,
        ValueDomain::Empty => Some(false),
        ValueDomain::Ranges(ranges) => {
            let mut unknown = false;
            for range in ranges.ranges() {
                match literal_in_range(&literal, range) {
                    Some(true) => return Some(true),
                    None => unknown = true,
                    Some(false) => {}
                }
            }
            if unknown {
                None
            } else {
                Some(false)
            }
        }
        ValueDomain::Set(set) => {
            let mut unknown = false;
            let present = set.values().iter().any(|accepted| {
                if accepted == &literal
                    || compare_literals(&literal, accepted) == Some(Ordering::Equal)
                {
                    true
                } else {
                    if !matches!(
                        (literal.value(), accepted.value()),
                        (LiteralValue::Boolean(_), LiteralValue::Boolean(_))
                            | (LiteralValue::Text(_), LiteralValue::Text(_))
                            | (LiteralValue::Null, _)
                            | (_, LiteralValue::Null)
                    ) && compare_literals(&literal, accepted).is_none()
                    {
                        unknown = true;
                    }
                    false
                }
            });
            if present {
                Some(set.mode() == SetMode::Include)
            } else if unknown {
                None
            } else {
                Some(set.mode() == SetMode::Exclude)
            }
        }
    }
}

pub(crate) fn derive_column_domains(
    predicates: &Predicates,
    sources: &[SourceRelation],
) -> Vec<ColumnDomain> {
    let mut domains = DomainMap::new();

    for predicate in [
        predicates.where_predicate(),
        predicates.having_predicate(),
        predicates.qualify_predicate(),
    ]
    .into_iter()
    .flatten()
    {
        domains = intersect_maps(domains, derive_predicate_domains(predicate, sources));
    }

    domains
        .into_iter()
        .map(|(column, domain)| ColumnDomain::new(column, domain))
        .collect()
}

#[derive(Debug, Clone)]
enum CaseDomainDerivation {
    Known(Vec<DomainMap>),
    Unknown(String),
}

#[derive(Debug, Clone, Copy)]
enum CaseConditionMode {
    True,
    NotTrue,
}

pub(crate) fn derive_case_source_domains(
    conditions: &[Predicate],
    sources: &[SourceRelation],
) -> (Vec<CaseSourceDomains>, CaseSourceDomains) {
    let mut remaining = CaseDomainDerivation::Known(vec![DomainMap::new()]);
    let mut branches = Vec::with_capacity(conditions.len());

    for condition in conditions {
        let selected = intersect_case_derivations(
            remaining.clone(),
            derive_case_condition_domains(condition, CaseConditionMode::True, sources),
        );
        branches.push(case_source_domains_from_derivation(selected));

        remaining = intersect_case_derivations(
            remaining,
            derive_case_condition_domains(condition, CaseConditionMode::NotTrue, sources),
        );
    }

    (branches, case_source_domains_from_derivation(remaining))
}

fn derive_case_condition_domains(
    predicate: &Predicate,
    mode: CaseConditionMode,
    sources: &[SourceRelation],
) -> CaseDomainDerivation {
    match predicate {
        Predicate::And(predicate) => match mode {
            CaseConditionMode::True => predicate.operands().iter().fold(
                CaseDomainDerivation::Known(vec![DomainMap::new()]),
                |domains, operand| {
                    intersect_case_derivations(
                        domains,
                        derive_case_condition_domains(operand, mode, sources),
                    )
                },
            ),
            CaseConditionMode::NotTrue => predicate.operands().iter().fold(
                CaseDomainDerivation::Known(Vec::new()),
                |domains, operand| {
                    union_case_derivations(
                        domains,
                        derive_case_condition_domains(operand, mode, sources),
                    )
                },
            ),
        },
        Predicate::Or(predicate) => match mode {
            CaseConditionMode::True => predicate.operands().iter().fold(
                CaseDomainDerivation::Known(Vec::new()),
                |domains, operand| {
                    union_case_derivations(
                        domains,
                        derive_case_condition_domains(operand, mode, sources),
                    )
                },
            ),
            CaseConditionMode::NotTrue => predicate.operands().iter().fold(
                CaseDomainDerivation::Known(vec![DomainMap::new()]),
                |domains, operand| {
                    intersect_case_derivations(
                        domains,
                        derive_case_condition_domains(operand, mode, sources),
                    )
                },
            ),
        },
        Predicate::Not(_) => CaseDomainDerivation::Unknown(
            "CASE branch domains for logical NOT require distinguishing SQL FALSE from UNKNOWN"
                .to_string(),
        ),
        _ => {
            let truth = derive_case_leaf_true_domains(predicate, sources);
            match mode {
                CaseConditionMode::True => truth,
                CaseConditionMode::NotTrue => complement_case_derivation(truth),
            }
        }
    }
}

fn derive_case_leaf_true_domains(
    predicate: &Predicate,
    sources: &[SourceRelation],
) -> CaseDomainDerivation {
    let domains = match predicate {
        Predicate::Comparison(predicate)
            if matches!(
                (predicate.left(), predicate.right()),
                (Expression::Column(_), Expression::Literal(_))
                    | (Expression::Literal(_), Expression::Column(_))
            ) =>
        {
            derive_comparison(predicate, sources)
        }
        Predicate::LikePrefix(_) => {
            return CaseDomainDerivation::Unknown(
                "CASE LIKE prefix comparison requires binary collation evidence".to_string(),
            );
        }
        Predicate::Comparison(_) => {
            return CaseDomainDerivation::Unknown(
                "CASE comparison branch requires one source column and one scalar literal"
                    .to_string(),
            );
        }
        Predicate::IsNull(predicate) if matches!(predicate.expression(), Expression::Column(_)) => {
            derive_is_null(predicate, sources)
        }
        Predicate::IsNull(_) => {
            return CaseDomainDerivation::Unknown(
                "CASE null-test branch targets a non-column expression".to_string(),
            );
        }
        Predicate::In(predicate)
            if matches!(predicate.expression(), Expression::Column(_))
                && predicate
                    .values()
                    .iter()
                    .all(|value| matches!(value, Expression::Literal(_))) =>
        {
            derive_in(predicate, sources)
        }
        Predicate::In(_) => {
            return CaseDomainDerivation::Unknown(
                "CASE IN branch requires a source column and scalar literal values".to_string(),
            );
        }
        Predicate::Between(predicate)
            if matches!(predicate.expression(), Expression::Column(_))
                && matches!(predicate.lower(), Expression::Literal(_))
                && matches!(predicate.upper(), Expression::Literal(_)) =>
        {
            derive_between(predicate, sources)
        }
        Predicate::Between(_) => {
            return CaseDomainDerivation::Unknown(
                "CASE BETWEEN branch requires a source column and scalar literal bounds"
                    .to_string(),
            );
        }
        Predicate::BooleanExpression(Expression::Literal(literal)) => {
            return match literal.value() {
                LiteralValue::Boolean(true) => CaseDomainDerivation::Known(vec![DomainMap::new()]),
                LiteralValue::Boolean(false) | LiteralValue::Null => {
                    CaseDomainDerivation::Known(Vec::new())
                }
                LiteralValue::Number(_) | LiteralValue::Text(_) => CaseDomainDerivation::Unknown(
                    "CASE boolean branch uses a non-boolean scalar literal".to_string(),
                ),
            };
        }
        Predicate::BooleanExpression(_) => {
            return CaseDomainDerivation::Unknown(
                "CASE boolean branch cannot be reduced safely to source-column domains".to_string(),
            );
        }
        Predicate::Exists(_) | Predicate::InSubquery(_) | Predicate::QuantifiedSubquery(_) => {
            return CaseDomainDerivation::Unknown(
                "CASE subquery branch cannot be reduced safely to source-column domains"
                    .to_string(),
            );
        }
        Predicate::Unknown(semantic) => {
            return CaseDomainDerivation::Unknown(semantic.reason().to_string());
        }
        Predicate::Unsupported(_) => {
            return CaseDomainDerivation::Unknown(
                "CASE branch uses unsupported predicate semantics".to_string(),
            );
        }
        Predicate::And(_) | Predicate::Or(_) | Predicate::Not(_) => unreachable!(),
    };

    case_derivation_from_map(domains)
}

fn case_derivation_from_map(mut domains: DomainMap) -> CaseDomainDerivation {
    if let Some(reason) = domains.values().find_map(|domain| match domain {
        ValueDomain::Unknown(unknown) => Some(unknown.reason().to_string()),
        _ => None,
    }) {
        return CaseDomainDerivation::Unknown(reason);
    }
    if domains
        .values()
        .any(|domain| matches!(domain, ValueDomain::Empty))
    {
        return CaseDomainDerivation::Known(Vec::new());
    }

    domains.retain(|_, domain| !matches!(domain, ValueDomain::Unbounded));
    CaseDomainDerivation::Known(vec![domains])
}

fn complement_case_derivation(derivation: CaseDomainDerivation) -> CaseDomainDerivation {
    match derivation {
        CaseDomainDerivation::Unknown(reason) => CaseDomainDerivation::Unknown(reason),
        CaseDomainDerivation::Known(alternatives) if alternatives.is_empty() => {
            CaseDomainDerivation::Known(vec![DomainMap::new()])
        }
        CaseDomainDerivation::Known(alternatives) => alternatives.into_iter().fold(
            CaseDomainDerivation::Known(vec![DomainMap::new()]),
            |domains, alternative| {
                intersect_case_derivations(domains, complement_case_map(&alternative))
            },
        ),
    }
}

fn complement_case_map(domains: &DomainMap) -> CaseDomainDerivation {
    if domains.is_empty() {
        return CaseDomainDerivation::Known(Vec::new());
    }

    let mut alternatives = Vec::new();
    for (column, domain) in domains {
        let complements = match complement_case_domain(domain) {
            Ok(complements) => complements,
            Err(reason) => return CaseDomainDerivation::Unknown(reason),
        };
        for complement in complements {
            if matches!(complement, ValueDomain::Empty) {
                continue;
            }
            let mut alternative = DomainMap::new();
            if !matches!(complement, ValueDomain::Unbounded) {
                alternative.insert(column.clone(), complement);
            }
            push_unique_case_map(&mut alternatives, alternative);
        }
    }

    CaseDomainDerivation::Known(alternatives)
}

fn complement_case_domain(domain: &ValueDomain) -> Result<Vec<ValueDomain>, String> {
    Ok(match domain {
        ValueDomain::Unbounded => Vec::new(),
        ValueDomain::Empty => vec![ValueDomain::Unbounded],
        ValueDomain::Set(set) => vec![ValueDomain::set(
            match set.mode() {
                SetMode::Include => SetMode::Exclude,
                SetMode::Exclude => SetMode::Include,
            },
            set.values().to_vec(),
        )],
        ValueDomain::Ranges(ranges) => complement_case_ranges(ranges.ranges()),
        ValueDomain::Unknown(unknown) => return Err(unknown.reason().to_string()),
    })
}

fn complement_case_ranges(ranges: &[ValueRange]) -> Vec<ValueDomain> {
    let mut ordered = vec![ValueDomain::Unbounded];

    for range in ranges {
        let mut complement = Vec::new();
        if let Some(lower) = range.lower() {
            complement.push(ValueDomain::ranges(vec![ValueRange::new(
                None,
                Some(Bound::new(lower.value().clone(), !lower.inclusive())),
            )]));
        }
        if let Some(upper) = range.upper() {
            complement.push(ValueDomain::ranges(vec![ValueRange::new(
                Some(Bound::new(upper.value().clone(), !upper.inclusive())),
                None,
            )]));
        }

        if complement.is_empty() {
            ordered.clear();
            break;
        }

        let mut next = Vec::new();
        for current in &ordered {
            for candidate in &complement {
                let intersection = intersect_domains(current, candidate);
                if !matches!(intersection, ValueDomain::Empty) && !next.contains(&intersection) {
                    next.push(intersection);
                }
            }
        }
        ordered = next;
    }

    let null_domain = ValueDomain::set(SetMode::Include, vec![null_literal()]);
    if !ordered.contains(&null_domain) {
        ordered.push(null_domain);
    }
    ordered
}

fn intersect_case_derivations(
    left: CaseDomainDerivation,
    right: CaseDomainDerivation,
) -> CaseDomainDerivation {
    match (left, right) {
        (CaseDomainDerivation::Known(left), CaseDomainDerivation::Known(right)) => {
            if left.is_empty() || right.is_empty() {
                return CaseDomainDerivation::Known(Vec::new());
            }

            let mut alternatives = Vec::new();
            for left in &left {
                for right in &right {
                    if let Some(intersection) = intersect_case_maps(left, right) {
                        push_unique_case_map(&mut alternatives, intersection);
                    }
                }
            }
            CaseDomainDerivation::Known(alternatives)
        }
        (CaseDomainDerivation::Unknown(_), CaseDomainDerivation::Known(known))
        | (CaseDomainDerivation::Known(known), CaseDomainDerivation::Unknown(_))
            if known.is_empty() =>
        {
            CaseDomainDerivation::Known(Vec::new())
        }
        (CaseDomainDerivation::Unknown(reason), _) | (_, CaseDomainDerivation::Unknown(reason)) => {
            CaseDomainDerivation::Unknown(reason)
        }
    }
}

fn union_case_derivations(
    left: CaseDomainDerivation,
    right: CaseDomainDerivation,
) -> CaseDomainDerivation {
    match (left, right) {
        (CaseDomainDerivation::Known(mut left), CaseDomainDerivation::Known(right)) => {
            for alternative in right {
                push_unique_case_map(&mut left, alternative);
            }
            CaseDomainDerivation::Known(left)
        }
        (CaseDomainDerivation::Unknown(_), CaseDomainDerivation::Known(known))
        | (CaseDomainDerivation::Known(known), CaseDomainDerivation::Unknown(_))
            if known.iter().any(BTreeMap::is_empty) =>
        {
            CaseDomainDerivation::Known(vec![DomainMap::new()])
        }
        (CaseDomainDerivation::Unknown(reason), _) | (_, CaseDomainDerivation::Unknown(reason)) => {
            CaseDomainDerivation::Unknown(reason)
        }
    }
}

fn intersect_case_maps(left: &DomainMap, right: &DomainMap) -> Option<DomainMap> {
    let mut result = left.clone();
    for (column, right_domain) in right {
        let domain = result.remove(column).map_or_else(
            || right_domain.clone(),
            |left_domain| intersect_case_domain_values(&left_domain, right_domain),
        );
        if matches!(domain, ValueDomain::Empty) {
            return None;
        }
        if !matches!(domain, ValueDomain::Unbounded) {
            result.insert(column.clone(), domain);
        }
    }
    Some(result)
}

pub(crate) fn intersect_case_domain_values(left: &ValueDomain, right: &ValueDomain) -> ValueDomain {
    let intersection = intersect_domains(left, right);
    let has_range =
        matches!(left, ValueDomain::Ranges(_)) || matches!(right, ValueDomain::Ranges(_));

    if !has_range {
        return intersection;
    }

    match intersection {
        ValueDomain::Set(set) if set.mode() == SetMode::Include => ValueDomain::set(
            SetMode::Include,
            set.values()
                .iter()
                .filter(|literal| !matches!(literal.value(), LiteralValue::Null))
                .cloned()
                .collect(),
        ),
        domain => domain,
    }
}

fn push_unique_case_map(alternatives: &mut Vec<DomainMap>, candidate: DomainMap) {
    if !alternatives.contains(&candidate) {
        alternatives.push(candidate);
    }
}

fn case_source_domains_from_derivation(derivation: CaseDomainDerivation) -> CaseSourceDomains {
    match derivation {
        CaseDomainDerivation::Known(alternatives) => CaseSourceDomains::reachable(
            alternatives
                .into_iter()
                .map(|domains| {
                    CaseSourceDomainAlternative::new(
                        domains
                            .into_iter()
                            .map(|(column, domain)| ColumnDomain::new(column, domain))
                            .collect(),
                    )
                })
                .collect(),
        ),
        CaseDomainDerivation::Unknown(reason) => CaseSourceDomains::unknown(reason),
    }
}

fn derive_predicate_domains(predicate: &Predicate, sources: &[SourceRelation]) -> DomainMap {
    match predicate {
        Predicate::Comparison(predicate) => derive_comparison(predicate, sources),
        Predicate::LikePrefix(predicate) => unknown_for_expressions(
            [predicate.expression()],
            sources,
            "LIKE prefix requires binary collation and fixed-width behavior attestations",
        ),
        Predicate::And(predicate) => predicate
            .operands()
            .iter()
            .fold(DomainMap::new(), |domains, operand| {
                intersect_maps(domains, derive_predicate_domains(operand, sources))
            }),
        Predicate::Or(predicate) => {
            let mut operands = predicate.operands().iter();
            match operands.next() {
                Some(first) => operands.fold(
                    derive_predicate_domains(first, sources),
                    |domains, operand| {
                        union_maps(domains, derive_predicate_domains(operand, sources))
                    },
                ),
                None => DomainMap::new(),
            }
        }
        Predicate::Not(predicate) => {
            // SQL NOT (col = literal) is col <> literal, and the inverse
            // holds for <>. Both exclude SQL NULL under ordinary 3VL.
            // Do not generalize to ordered comparisons, IN with NULL,
            // floating-point ordering, computed expressions, or nested NOT:
            // their independent scalar complements need additional laws.
            if let Predicate::Comparison(comparison) = predicate.operand() {
                let inverse = match comparison.operator() {
                    ComparisonOperator::Eq => Some(ComparisonOperator::Neq),
                    ComparisonOperator::Neq => Some(ComparisonOperator::Eq),
                    _ => None,
                };
                if let Some(inverse) = inverse {
                    let direct_numeric = matches!(
                        (comparison.left(), comparison.right()),
                        (Expression::Column(_), Expression::Literal(literal))
                            | (Expression::Literal(literal), Expression::Column(_))
                            if literal.literal_type() == LiteralType::Integer
                    );
                    if direct_numeric {
                        let inverted = ComparisonPredicate::new(
                            comparison.left().clone(),
                            inverse,
                            comparison.right().clone(),
                        );
                        return derive_comparison(&inverted, sources);
                    }
                }
            }
            unknown_for_predicate(
                predicate.operand(),
                sources,
                "logical NOT cannot always be reduced safely to independent scalar domains",
            )
        }
        Predicate::IsNull(predicate) => derive_is_null(predicate, sources),
        Predicate::In(predicate) => derive_in(predicate, sources),
        Predicate::Exists(_) => DomainMap::new(),
        Predicate::InSubquery(predicate) => unknown_for_expressions(
            predicate.operand().expressions().iter(),
            sources,
            "IN subquery cannot be reduced safely to a scalar domain",
        ),
        Predicate::QuantifiedSubquery(predicate) => unknown_for_expressions(
            [predicate.operand()],
            sources,
            "quantified nested source cannot be reduced to a scalar domain",
        ),
        Predicate::Between(predicate) => derive_between(predicate, sources),
        Predicate::BooleanExpression(expression) => unknown_for_expressions(
            [expression],
            sources,
            "boolean expression cannot be reduced safely to a scalar domain",
        ),
        Predicate::Unknown(_) | Predicate::Unsupported(_) => DomainMap::new(),
    }
}

fn derive_comparison(predicate: &ComparisonPredicate, sources: &[SourceRelation]) -> DomainMap {
    match (predicate.left(), predicate.right()) {
        (Expression::Column(column), Expression::Literal(literal)) => BTreeMap::from([(
            resolve_column(column, sources),
            comparison_domain(predicate.operator(), literal),
        )]),
        (Expression::Literal(literal), Expression::Column(column)) => BTreeMap::from([(
            resolve_column(column, sources),
            comparison_domain(predicate.operator().reversed(), literal),
        )]),
        (Expression::Column(left), Expression::Column(right))
            if predicate.operator() == ComparisonOperator::Eq
                && columns_reference_distinct_sources(left, right, sources) =>
        {
            DomainMap::new()
        }
        (left, right) => unknown_for_expressions(
            [left, right],
            sources,
            "comparison bound is not a scalar literal",
        ),
    }
}

fn columns_reference_distinct_sources(
    left: &ColumnExpression,
    right: &ColumnExpression,
    sources: &[SourceRelation],
) -> bool {
    let Some(left_index) = source_index_for_column(left, sources) else {
        return false;
    };
    let Some(right_index) = source_index_for_column(right, sources) else {
        return false;
    };
    left_index != right_index
}

fn source_index_for_column(column: &ColumnExpression, sources: &[SourceRelation]) -> Option<usize> {
    match column.relation() {
        Some(qualifier) => {
            let matches = sources
                .iter()
                .enumerate()
                .filter(|(_, source)| relation_matches(source, qualifier))
                .map(|(index, _)| index)
                .collect::<Vec<_>>();
            let [index] = matches.as_slice() else {
                return None;
            };
            Some(*index)
        }
        None => (sources.len() == 1).then_some(0),
    }
}

pub(crate) fn comparison_domain(
    operator: ComparisonOperator,
    literal: &LiteralExpression,
) -> ValueDomain {
    let literal = literal.clone();

    if matches!(literal.value(), LiteralValue::Null) {
        return match operator {
            ComparisonOperator::IsDistinctFrom => {
                ValueDomain::set(SetMode::Exclude, vec![null_literal()])
            }
            ComparisonOperator::IsNotDistinctFrom => {
                ValueDomain::set(SetMode::Include, vec![null_literal()])
            }
            ComparisonOperator::Eq
            | ComparisonOperator::Neq
            | ComparisonOperator::Lt
            | ComparisonOperator::Lte
            | ComparisonOperator::Gt
            | ComparisonOperator::Gte => ValueDomain::Empty,
        };
    }

    match operator {
        ComparisonOperator::Eq | ComparisonOperator::IsNotDistinctFrom => {
            ValueDomain::set(SetMode::Include, vec![literal])
        }
        ComparisonOperator::Neq => {
            ValueDomain::set(SetMode::Exclude, vec![literal, null_literal()])
        }
        ComparisonOperator::IsDistinctFrom => ValueDomain::set(SetMode::Exclude, vec![literal]),
        ComparisonOperator::Lt => ValueDomain::ranges(vec![ValueRange::new(
            None,
            Some(Bound::new(literal, false)),
        )]),
        ComparisonOperator::Lte => {
            ValueDomain::ranges(vec![ValueRange::new(None, Some(Bound::new(literal, true)))])
        }
        ComparisonOperator::Gt => ValueDomain::ranges(vec![ValueRange::new(
            Some(Bound::new(literal, false)),
            None,
        )]),
        ComparisonOperator::Gte => {
            ValueDomain::ranges(vec![ValueRange::new(Some(Bound::new(literal, true)), None)])
        }
    }
}

fn derive_is_null(predicate: &IsNullPredicate, sources: &[SourceRelation]) -> DomainMap {
    match predicate.expression() {
        Expression::Column(column) => {
            let mode = if predicate.negated() {
                SetMode::Exclude
            } else {
                SetMode::Include
            };
            BTreeMap::from([(
                resolve_column(column, sources),
                ValueDomain::set(mode, vec![null_literal()]),
            )])
        }
        expression => unknown_for_expressions(
            [expression],
            sources,
            "null predicate targets a non-column expression",
        ),
    }
}

fn derive_in(predicate: &InPredicate, sources: &[SourceRelation]) -> DomainMap {
    let column = match predicate.expression() {
        Expression::Column(column) => column,
        expression => {
            return unknown_for_expressions(
                std::iter::once(expression).chain(predicate.values().iter()),
                sources,
                "IN predicate targets a non-column expression",
            );
        }
    };

    let mut literals = Vec::with_capacity(predicate.values().len());
    for value in predicate.values() {
        match value {
            Expression::Literal(literal) => literals.push(literal.clone()),
            _ => {
                return unknown_for_expressions(
                    std::iter::once(predicate.expression()).chain(predicate.values().iter()),
                    sources,
                    "IN list contains a non-literal expression",
                );
            }
        }
    }

    let domain = if predicate.negated() {
        if literals
            .iter()
            .any(|literal| matches!(literal.value(), LiteralValue::Null))
        {
            ValueDomain::Empty
        } else {
            literals.push(null_literal());
            ValueDomain::set(SetMode::Exclude, literals)
        }
    } else {
        literals.retain(|literal| !matches!(literal.value(), LiteralValue::Null));
        ValueDomain::set(SetMode::Include, literals)
    };

    BTreeMap::from([(resolve_column(column, sources), domain)])
}

fn derive_between(predicate: &BetweenPredicate, sources: &[SourceRelation]) -> DomainMap {
    let column = match predicate.expression() {
        Expression::Column(column) => column,
        expression => {
            return unknown_for_expressions(
                [expression, predicate.lower(), predicate.upper()],
                sources,
                "BETWEEN predicate targets a non-column expression",
            );
        }
    };

    let (lower, upper) = match (predicate.lower(), predicate.upper()) {
        (Expression::Literal(lower), Expression::Literal(upper)) => (lower.clone(), upper.clone()),
        _ => {
            return unknown_for_expressions(
                [predicate.expression(), predicate.lower(), predicate.upper()],
                sources,
                "BETWEEN bound is not a scalar literal",
            );
        }
    };

    let lower_is_null = matches!(lower.value(), LiteralValue::Null);
    let upper_is_null = matches!(upper.value(), LiteralValue::Null);
    let domain = if lower_is_null || upper_is_null {
        // NOT BETWEEN is (value < lower OR value > upper). When just
        // one bound is NULL, the other comparison can still be TRUE.
        // Positive BETWEEN cannot be TRUE with either NULL bound.
        if !predicate.negated() || (lower_is_null && upper_is_null) {
            ValueDomain::Empty
        } else if lower_is_null {
            comparison_domain(ComparisonOperator::Gt, &upper)
        } else {
            comparison_domain(ComparisonOperator::Lt, &lower)
        }
    } else if predicate.negated() {
        match compare_literals(&lower, &upper) {
            Some(Ordering::Greater) => ValueDomain::set(SetMode::Exclude, vec![null_literal()]),
            Some(Ordering::Equal) => {
                ValueDomain::set(SetMode::Exclude, vec![lower, null_literal()])
            }
            Some(Ordering::Less) | None => ValueDomain::ranges(vec![
                ValueRange::new(None, Some(Bound::new(lower, false))),
                ValueRange::new(Some(Bound::new(upper, false)), None),
            ]),
        }
    } else {
        match compare_literals(&lower, &upper) {
            Some(Ordering::Greater) => ValueDomain::Empty,
            Some(Ordering::Equal) => ValueDomain::set(SetMode::Include, vec![lower]),
            Some(Ordering::Less) | None => ValueDomain::ranges(vec![ValueRange::new(
                Some(Bound::new(lower, true)),
                Some(Bound::new(upper, true)),
            )]),
        }
    };

    BTreeMap::from([(resolve_column(column, sources), domain)])
}

fn unknown_for_predicate(
    predicate: &Predicate,
    sources: &[SourceRelation],
    reason: &str,
) -> DomainMap {
    let mut columns = BTreeSet::new();
    collect_predicate_columns(predicate, sources, &mut columns);
    columns
        .into_iter()
        .map(|column| (column, ValueDomain::unknown(reason)))
        .collect()
}

fn unknown_for_expressions<'a>(
    expressions: impl IntoIterator<Item = &'a Expression>,
    sources: &[SourceRelation],
    reason: &str,
) -> DomainMap {
    let mut columns = BTreeSet::new();
    for expression in expressions {
        collect_expression_columns(expression, sources, &mut columns);
    }
    columns
        .into_iter()
        .map(|column| (column, ValueDomain::unknown(reason)))
        .collect()
}

fn collect_predicate_columns(
    predicate: &Predicate,
    sources: &[SourceRelation],
    columns: &mut BTreeSet<ColumnRef>,
) {
    match predicate {
        Predicate::LikePrefix(predicate) => {
            collect_expression_columns(predicate.expression(), sources, columns);
        }
        Predicate::Comparison(predicate) => {
            collect_expression_columns(predicate.left(), sources, columns);
            collect_expression_columns(predicate.right(), sources, columns);
        }
        Predicate::And(predicate) | Predicate::Or(predicate) => {
            for operand in predicate.operands() {
                collect_predicate_columns(operand, sources, columns);
            }
        }
        Predicate::Not(predicate) => {
            collect_predicate_columns(predicate.operand(), sources, columns)
        }
        Predicate::IsNull(predicate) => {
            collect_expression_columns(predicate.expression(), sources, columns);
        }
        Predicate::In(predicate) => {
            collect_expression_columns(predicate.expression(), sources, columns);
            for value in predicate.values() {
                collect_expression_columns(value, sources, columns);
            }
        }
        Predicate::Exists(_) => {}
        Predicate::InSubquery(predicate) => {
            for expression in predicate.operand().expressions() {
                collect_expression_columns(expression, sources, columns);
            }
        }
        Predicate::QuantifiedSubquery(predicate) => {
            collect_expression_columns(predicate.operand(), sources, columns);
        }
        Predicate::Between(predicate) => {
            collect_expression_columns(predicate.expression(), sources, columns);
            collect_expression_columns(predicate.lower(), sources, columns);
            collect_expression_columns(predicate.upper(), sources, columns);
        }
        Predicate::BooleanExpression(expression) => {
            collect_expression_columns(expression, sources, columns);
        }
        Predicate::Unknown(_) | Predicate::Unsupported(_) => {}
    }
}

fn collect_expression_columns(
    expression: &Expression,
    sources: &[SourceRelation],
    columns: &mut BTreeSet<ColumnRef>,
) {
    match expression {
        Expression::Column(column) => {
            columns.insert(resolve_column(column, sources));
        }
        Expression::Function(function) => {
            for argument in function.arguments() {
                collect_expression_columns(argument, sources, columns);
            }
        }
        Expression::AggregateFunction(_) | Expression::WindowFunction(_) => {}
        Expression::Case(expression) => {
            if let Some(operand) = expression.operand() {
                collect_expression_columns(operand, sources, columns);
            }
            for branch in expression.branches() {
                collect_expression_columns(branch.condition(), sources, columns);
                collect_expression_columns(branch.result(), sources, columns);
            }
            if let Some(else_result) = expression.else_result() {
                collect_expression_columns(else_result, sources, columns);
            }
        }
        Expression::BooleanPredicate(predicate) => {
            collect_predicate_columns(predicate, sources, columns);
        }
        Expression::SignedIntegerCast(expression) => {
            collect_expression_columns(expression.expression(), sources, columns);
        }
        Expression::Unary(expression) => {
            collect_expression_columns(expression.operand(), sources, columns);
        }
        Expression::Binary(expression) => {
            collect_expression_columns(expression.left(), sources, columns);
            collect_expression_columns(expression.right(), sources, columns);
        }
        Expression::Literal(_)
        | Expression::ScalarSubquery(_)
        | Expression::Unknown(_)
        | Expression::Unsupported(_) => {}
    }
}

pub(crate) fn resolve_column(column: &ColumnExpression, sources: &[SourceRelation]) -> ColumnRef {
    let relation = match column.relation() {
        Some(qualifier) => {
            let candidates = sources
                .iter()
                .filter(|source| relation_matches(source, qualifier))
                .collect::<Vec<_>>();
            match candidates.as_slice() {
                [source] => Some(source.name().to_string()),
                _ => Some(qualifier.to_string()),
            }
        }
        None => match sources {
            [source] => Some(source.name().to_string()),
            _ => None,
        },
    };

    ColumnRef::new(relation, column.name().to_string())
}

fn relation_matches(source: &SourceRelation, qualifier: &str) -> bool {
    source.alias() == Some(qualifier)
        || source.name() == qualifier
        || (source.alias().is_none() && source.name().rsplit('.').next() == Some(qualifier))
}

pub(crate) fn refine_column_domains_from_equalities(
    domains: Vec<ColumnDomain>,
    predicate: &Predicate,
    sources: &[SourceRelation],
) -> Vec<ColumnDomain> {
    let mut domains = domains
        .into_iter()
        .map(|column| (column.column().clone(), column.domain().clone()))
        .collect::<DomainMap>();
    refine_equalities(predicate, sources, &mut domains);

    domains
        .into_iter()
        .map(|(column, domain)| ColumnDomain::new(column, domain))
        .collect()
}

fn refine_equalities(predicate: &Predicate, sources: &[SourceRelation], domains: &mut DomainMap) {
    match predicate {
        Predicate::Comparison(comparison) if comparison.operator() == ComparisonOperator::Eq => {
            let (Expression::Column(left), Expression::Column(right)) =
                (comparison.left(), comparison.right())
            else {
                return;
            };
            let left = resolve_column(left, sources);
            let right = resolve_column(right, sources);
            if !domains.contains_key(&left) && !domains.contains_key(&right) {
                return;
            }

            let left_domain = domains
                .get(&left)
                .cloned()
                .unwrap_or(ValueDomain::Unbounded);
            let right_domain = domains
                .get(&right)
                .cloned()
                .unwrap_or(ValueDomain::Unbounded);
            let intersection = intersect_domains(&left_domain, &right_domain);
            domains.insert(left, intersection.clone());
            domains.insert(right, intersection);
        }
        Predicate::And(logical) => {
            for operand in logical.operands() {
                refine_equalities(operand, sources, domains);
            }
        }
        _ => {}
    }
}

fn intersect_maps(mut left: DomainMap, right: DomainMap) -> DomainMap {
    for (column, right_domain) in right {
        match left.remove(&column) {
            Some(left_domain) => {
                left.insert(column, intersect_domains(&left_domain, &right_domain));
            }
            None => {
                left.insert(column, right_domain);
            }
        }
    }
    left
}

fn union_maps(left: DomainMap, right: DomainMap) -> DomainMap {
    let keys = left
        .keys()
        .chain(right.keys())
        .cloned()
        .collect::<BTreeSet<_>>();

    keys.into_iter()
        .map(|column| {
            let domain = match (left.get(&column), right.get(&column)) {
                (Some(left), Some(right)) => union_domains(left, right),
                (Some(_), None) | (None, Some(_)) => ValueDomain::Unbounded,
                (None, None) => ValueDomain::Unbounded,
            };
            (column, domain)
        })
        .collect()
}

/// Intersect candidate set-operation outputs without treating unproven SQL coercions
/// or collation rules as evidence that two literals cannot represent the same value.
pub(crate) fn intersect_set_operation_domains(
    left: &ValueDomain,
    right: &ValueDomain,
) -> ValueDomain {
    if let (ValueDomain::Set(left_set), ValueDomain::Set(right_set)) = (left, right) {
        if left_set.mode() == SetMode::Include
            && right_set.mode() == SetMode::Include
            && left_set.values().iter().any(|left_value| {
                right_set.values().iter().any(|right_value| {
                    left_value != right_value
                        && !set_literals_provably_distinct(left_value, right_value)
                })
            })
        {
            return ValueDomain::unknown(
                "set-operation literal equality requires unproven type coercion or collation",
            );
        }
    }
    intersect_domains(left, right)
}

pub(crate) fn set_literals_provably_distinct(
    left: &LiteralExpression,
    right: &LiteralExpression,
) -> bool {
    match (left.value(), right.value()) {
        (LiteralValue::Null, _) | (_, LiteralValue::Null) => true,
        (LiteralValue::Number(_), LiteralValue::Number(_)) => {
            matches!(
                compare_literals(left, right),
                Some(Ordering::Less | Ordering::Greater)
            )
        }
        (LiteralValue::Boolean(left), LiteralValue::Boolean(right)) => left != right,
        // String collation and mixed-type coercion are dialect-dependent. They cannot
        // be used to prove that an INTERSECT is empty.
        _ => false,
    }
}

pub(crate) fn intersect_domains(left: &ValueDomain, right: &ValueDomain) -> ValueDomain {
    match (left, right) {
        (ValueDomain::Unknown(_), _) => left.clone(),
        (_, ValueDomain::Unknown(_)) => right.clone(),
        (ValueDomain::Empty, _) | (_, ValueDomain::Empty) => ValueDomain::Empty,
        (ValueDomain::Unbounded, domain) | (domain, ValueDomain::Unbounded) => domain.clone(),
        (ValueDomain::Ranges(left), ValueDomain::Ranges(right)) => {
            intersect_range_domains(left.ranges(), right.ranges())
        }
        (ValueDomain::Set(left), ValueDomain::Set(right)) => {
            intersect_set_domains(left.mode(), left.values(), right.mode(), right.values())
        }
        (ValueDomain::Ranges(ranges), ValueDomain::Set(set))
        | (ValueDomain::Set(set), ValueDomain::Ranges(ranges)) => {
            intersect_ranges_and_set(ranges.ranges(), set.mode(), set.values())
        }
    }
}

pub(crate) fn union_domains(left: &ValueDomain, right: &ValueDomain) -> ValueDomain {
    match (left, right) {
        (ValueDomain::Unbounded, _) | (_, ValueDomain::Unbounded) => ValueDomain::Unbounded,
        (ValueDomain::Empty, domain) | (domain, ValueDomain::Empty) => domain.clone(),
        (ValueDomain::Unknown(_), _) => left.clone(),
        (_, ValueDomain::Unknown(_)) => right.clone(),
        (ValueDomain::Ranges(left), ValueDomain::Ranges(right)) => {
            let mut ranges = left.ranges().to_vec();
            // Appending keeps the union sound, but an identical interval from
            // both operands must not be serialized twice. Preserve the first
            // occurrence and drop only exact duplicates.
            for range in right.ranges() {
                if !ranges.contains(range) {
                    ranges.push(range.clone());
                }
            }
            ValueDomain::ranges(ranges)
        }
        (ValueDomain::Set(left), ValueDomain::Set(right)) => {
            union_set_domains(left.mode(), left.values(), right.mode(), right.values())
        }
        (ValueDomain::Ranges(ranges), ValueDomain::Set(set))
        | (ValueDomain::Set(set), ValueDomain::Ranges(ranges))
            if set.mode() == SetMode::Include =>
        {
            let mut combined = ranges.ranges().to_vec();
            for value in set.values() {
                if matches!(value.value(), LiteralValue::Null) {
                    return ValueDomain::unknown(
                        "range union with NULL cannot be represented precisely by protocol v0",
                    );
                }
                combined.push(ValueRange::new(
                    Some(Bound::new(value.clone(), true)),
                    Some(Bound::new(value.clone(), true)),
                ));
            }
            ValueDomain::ranges(combined)
        }
        (ValueDomain::Ranges(ranges), ValueDomain::Set(set))
        | (ValueDomain::Set(set), ValueDomain::Ranges(ranges)) => {
            union_ranges_and_exclusion_set(ranges.ranges(), set.values())
        }
    }
}

fn union_ranges_and_exclusion_set(
    ranges: &[ValueRange],
    excluded_values: &[LiteralExpression],
) -> ValueDomain {
    let mut excluded = Vec::new();

    for value in excluded_values {
        if matches!(value.value(), LiteralValue::Null) {
            excluded.push(value.clone());
            continue;
        }

        let mut comparison_unknown = false;
        let included_by_range = ranges
            .iter()
            .any(|range| match literal_in_range(value, range) {
                Some(included) => included,
                None => {
                    comparison_unknown = true;
                    false
                }
            });

        if included_by_range {
            continue;
        }
        if comparison_unknown {
            return ValueDomain::unknown(
                "range union with an exclusion set contains incomparable scalar values",
            );
        }
        excluded.push(value.clone());
    }

    ValueDomain::set(SetMode::Exclude, excluded)
}

pub(crate) fn predicate_domains_contain_unknown(
    predicate: &Predicate,
    sources: &[SourceRelation],
) -> bool {
    derive_predicate_domains(predicate, sources)
        .values()
        .any(|domain| matches!(domain, ValueDomain::Unknown(_)))
}

fn intersect_set_domains(
    left_mode: SetMode,
    left: &[LiteralExpression],
    right_mode: SetMode,
    right: &[LiteralExpression],
) -> ValueDomain {
    match (left_mode, right_mode) {
        (SetMode::Include, SetMode::Include) => ValueDomain::set(
            SetMode::Include,
            left.iter()
                .filter(|value| right.contains(value))
                .cloned()
                .collect(),
        ),
        (SetMode::Exclude, SetMode::Exclude) => {
            let mut values = left.to_vec();
            values.extend_from_slice(right);
            ValueDomain::set(SetMode::Exclude, values)
        }
        (SetMode::Include, SetMode::Exclude) => ValueDomain::set(
            SetMode::Include,
            left.iter()
                .filter(|value| !right.contains(value))
                .cloned()
                .collect(),
        ),
        (SetMode::Exclude, SetMode::Include) => ValueDomain::set(
            SetMode::Include,
            right
                .iter()
                .filter(|value| !left.contains(value))
                .cloned()
                .collect(),
        ),
    }
}

fn union_set_domains(
    left_mode: SetMode,
    left: &[LiteralExpression],
    right_mode: SetMode,
    right: &[LiteralExpression],
) -> ValueDomain {
    match (left_mode, right_mode) {
        (SetMode::Include, SetMode::Include) => {
            let mut values = left.to_vec();
            values.extend_from_slice(right);
            ValueDomain::set(SetMode::Include, values)
        }
        (SetMode::Exclude, SetMode::Exclude) => ValueDomain::set(
            SetMode::Exclude,
            left.iter()
                .filter(|value| right.contains(value))
                .cloned()
                .collect(),
        ),
        (SetMode::Include, SetMode::Exclude) => ValueDomain::set(
            SetMode::Exclude,
            right
                .iter()
                .filter(|value| !left.contains(value))
                .cloned()
                .collect(),
        ),
        (SetMode::Exclude, SetMode::Include) => ValueDomain::set(
            SetMode::Exclude,
            left.iter()
                .filter(|value| !right.contains(value))
                .cloned()
                .collect(),
        ),
    }
}

fn intersect_ranges_and_set(
    ranges: &[ValueRange],
    mode: SetMode,
    values: &[LiteralExpression],
) -> ValueDomain {
    match mode {
        SetMode::Include => ValueDomain::set(
            SetMode::Include,
            values
                .iter()
                .filter(|value| {
                    ranges
                        .iter()
                        .any(|range| !matches!(literal_in_range(value, range), Some(false)))
                })
                .cloned()
                .collect(),
        ),
        SetMode::Exclude => subtract_excluded_values(ranges, values),
    }
}

fn subtract_excluded_values(ranges: &[ValueRange], values: &[LiteralExpression]) -> ValueDomain {
    let mut result = ranges.to_vec();

    for value in values {
        let mut next = Vec::new();
        for range in result {
            match literal_in_range(value, &range) {
                Some(true) => {
                    let left = ValueRange::new(
                        range.lower().cloned(),
                        Some(Bound::new(value.clone(), false)),
                    );
                    let right = ValueRange::new(
                        Some(Bound::new(value.clone(), false)),
                        range.upper().cloned(),
                    );
                    if !range_is_empty(&left) {
                        next.push(left);
                    }
                    if !range_is_empty(&right) {
                        next.push(right);
                    }
                }
                Some(false) | None => next.push(range),
            }
        }
        result = next;
    }

    ValueDomain::ranges(result)
}

fn intersect_range_domains(left: &[ValueRange], right: &[ValueRange]) -> ValueDomain {
    let mut ranges = Vec::new();

    for left_range in left {
        for right_range in right {
            if let Some(range) = intersect_range(left_range, right_range) {
                ranges.push(range);
            }
        }
    }

    ValueDomain::ranges(ranges)
}

fn intersect_range(left: &ValueRange, right: &ValueRange) -> Option<ValueRange> {
    let lower = tighter_lower(left.lower(), right.lower());
    let upper = tighter_upper(left.upper(), right.upper());
    let range = ValueRange::new(lower, upper);
    (!range_is_empty(&range)).then_some(range)
}

fn tighter_lower(left: Option<&Bound>, right: Option<&Bound>) -> Option<Bound> {
    match (left, right) {
        (None, None) => None,
        (Some(bound), None) | (None, Some(bound)) => Some(bound.clone()),
        (Some(left), Some(right)) => match compare_literals(left.value(), right.value()) {
            Some(Ordering::Less) => Some(right.clone()),
            Some(Ordering::Greater) => Some(left.clone()),
            Some(Ordering::Equal) => Some(Bound::new(
                left.value().clone(),
                left.inclusive() && right.inclusive(),
            )),
            None => Some(left.clone()),
        },
    }
}

fn tighter_upper(left: Option<&Bound>, right: Option<&Bound>) -> Option<Bound> {
    match (left, right) {
        (None, None) => None,
        (Some(bound), None) | (None, Some(bound)) => Some(bound.clone()),
        (Some(left), Some(right)) => match compare_literals(left.value(), right.value()) {
            Some(Ordering::Less) => Some(left.clone()),
            Some(Ordering::Greater) => Some(right.clone()),
            Some(Ordering::Equal) => Some(Bound::new(
                left.value().clone(),
                left.inclusive() && right.inclusive(),
            )),
            None => Some(left.clone()),
        },
    }
}

fn range_is_empty(range: &ValueRange) -> bool {
    match (range.lower(), range.upper()) {
        (Some(lower), Some(upper)) => match compare_literals(lower.value(), upper.value()) {
            Some(Ordering::Greater) => true,
            Some(Ordering::Equal) => !lower.inclusive() || !upper.inclusive(),
            Some(Ordering::Less) | None => false,
        },
        _ => false,
    }
}

fn literal_in_range(literal: &LiteralExpression, range: &ValueRange) -> Option<bool> {
    if matches!(literal.value(), LiteralValue::Null) {
        return Some(false);
    }

    if let Some(lower) = range.lower() {
        match compare_literals(literal, lower.value()) {
            Some(Ordering::Less) => return Some(false),
            Some(Ordering::Equal) if !lower.inclusive() => return Some(false),
            None => return None,
            Some(Ordering::Equal | Ordering::Greater) => {}
        }
    }

    if let Some(upper) = range.upper() {
        match compare_literals(literal, upper.value()) {
            Some(Ordering::Greater) => return Some(false),
            Some(Ordering::Equal) if !upper.inclusive() => return Some(false),
            None => return None,
            Some(Ordering::Less | Ordering::Equal) => {}
        }
    }

    Some(true)
}

pub(crate) fn numeric_literals_equal(
    left: &LiteralExpression,
    right: &LiteralExpression,
) -> Option<bool> {
    numeric_text(left)?;
    numeric_text(right)?;
    compare_literals(left, right).map(|ordering| ordering == Ordering::Equal)
}

fn compare_literals(left: &LiteralExpression, right: &LiteralExpression) -> Option<Ordering> {
    if left == right {
        return Some(Ordering::Equal);
    }

    if left.literal_type() == LiteralType::Date && right.literal_type() == LiteralType::Date {
        if let (LiteralValue::Text(left), LiteralValue::Text(right)) = (left.value(), right.value())
        {
            return Some(
                crate::temporal::canonical_date_text(left)
                    .ok()?
                    .cmp(crate::temporal::canonical_date_text(right).ok()?),
            );
        }
    }

    match (numeric_text(left), numeric_text(right)) {
        (Some(left), Some(right)) => compare_numeric_text(left, right),
        _ => None,
    }
}

fn numeric_text(literal: &LiteralExpression) -> Option<&str> {
    match (literal.literal_type(), literal.value()) {
        (LiteralType::Integer | LiteralType::Decimal, LiteralValue::Number(value)) => Some(value),
        _ => None,
    }
}

#[derive(Debug)]
struct DecimalNumber {
    negative: bool,
    digits: String,
    scale: i64,
}

fn compare_numeric_text(left: &str, right: &str) -> Option<Ordering> {
    let left = parse_decimal_number(left)?;
    let right = parse_decimal_number(right)?;

    if left.digits == "0" && right.digits == "0" {
        return Some(Ordering::Equal);
    }

    if left.negative != right.negative {
        return Some(if left.negative {
            Ordering::Less
        } else {
            Ordering::Greater
        });
    }

    let ordering = compare_positive_decimal(&left, &right)?;
    Some(if left.negative {
        ordering.reverse()
    } else {
        ordering
    })
}

fn compare_positive_decimal(left: &DecimalNumber, right: &DecimalNumber) -> Option<Ordering> {
    let left_len = i64::try_from(left.digits.len()).ok()?;
    let right_len = i64::try_from(right.digits.len()).ok()?;
    let left_magnitude = left_len.checked_add(left.scale)?;
    let right_magnitude = right_len.checked_add(right.scale)?;

    match left_magnitude.cmp(&right_magnitude) {
        Ordering::Equal => {}
        ordering => return Some(ordering),
    }

    let length = left.digits.len().max(right.digits.len());
    let left_bytes = left.digits.as_bytes();
    let right_bytes = right.digits.as_bytes();

    for index in 0..length {
        let left_digit = left_bytes.get(index).copied().unwrap_or(b'0');
        let right_digit = right_bytes.get(index).copied().unwrap_or(b'0');
        match left_digit.cmp(&right_digit) {
            Ordering::Equal => {}
            ordering => return Some(ordering),
        }
    }

    Some(Ordering::Equal)
}

fn parse_decimal_number(value: &str) -> Option<DecimalNumber> {
    let (negative, unsigned) = if let Some(value) = value.strip_prefix('-') {
        (true, value)
    } else if let Some(value) = value.strip_prefix('+') {
        (false, value)
    } else {
        (false, value)
    };

    let exponent_index = unsigned.find(['e', 'E']);
    let (mantissa, exponent) = match exponent_index {
        Some(index) => {
            let (mantissa, exponent_with_marker) = unsigned.split_at(index);
            let exponent = exponent_with_marker.get(1..)?.parse::<i64>().ok()?;
            (mantissa, exponent)
        }
        None => (unsigned, 0),
    };

    let (integer, fraction) = match mantissa.split_once('.') {
        Some((integer, fraction)) if !fraction.contains('.') => (integer, fraction),
        Some(_) => return None,
        None => (mantissa, ""),
    };

    if integer.is_empty() || !integer.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    if !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    let mut digits = format!("{integer}{fraction}")
        .trim_start_matches('0')
        .to_string();

    if digits.is_empty() {
        return Some(DecimalNumber {
            negative: false,
            digits: "0".to_string(),
            scale: 0,
        });
    }

    let fraction_len = i64::try_from(fraction.len()).ok()?;
    let mut scale = exponent.checked_sub(fraction_len)?;

    while digits.len() > 1 && digits.ends_with('0') {
        let _ = digits.pop();
        scale = scale.checked_add(1)?;
    }

    Some(DecimalNumber {
        negative,
        digits,
        scale,
    })
}

fn null_literal() -> LiteralExpression {
    LiteralExpression::new(LiteralType::Null, LiteralValue::Null)
}

#[cfg(test)]
mod constraint_frequency_membership_tests {
    use super::*;
    use crate::constraints::ConstraintValue;

    #[test]
    fn integer_range_membership_observes_exact_bound_inclusivity() {
        let lower = Bound::new(
            LiteralExpression::new(LiteralType::Integer, LiteralValue::Number("10".to_string())),
            false,
        );
        let upper = Bound::new(
            LiteralExpression::new(LiteralType::Integer, LiteralValue::Number("20".to_string())),
            true,
        );
        let domain = ValueDomain::ranges(vec![ValueRange::new(Some(lower), Some(upper))]);
        for (value, expected) in [(9, false), (10, false), (11, true), (20, true), (21, false)] {
            assert_eq!(
                domain_admits_constraint_value(&domain, &ConstraintValue::Integer(value)),
                Some(expected),
            );
        }
        assert_eq!(
            domain_admits_constraint_value(&domain, &ConstraintValue::Null),
            Some(false),
        );
    }

    #[test]
    fn set_membership_is_exact_for_null_numeric_bool_and_string_values() {
        let numeric = ValueDomain::set(
            SetMode::Include,
            vec![LiteralExpression::new(
                LiteralType::Integer,
                LiteralValue::Number("4".to_string()),
            )],
        );
        assert_eq!(
            domain_admits_constraint_value(&numeric, &ConstraintValue::Integer(4)),
            Some(true),
        );
        assert_eq!(
            domain_admits_constraint_value(&numeric, &ConstraintValue::Integer(5)),
            Some(false),
        );
        let excluding = ValueDomain::set(
            SetMode::Exclude,
            vec![LiteralExpression::new(
                LiteralType::String,
                LiteralValue::Text("blocked".to_string()),
            )],
        );
        assert_eq!(
            domain_admits_constraint_value(
                &excluding,
                &ConstraintValue::String("blocked".to_string()),
            ),
            Some(false),
        );
        assert_eq!(
            domain_admits_constraint_value(
                &excluding,
                &ConstraintValue::String("allowed".to_string()),
            ),
            Some(true),
        );
        assert_eq!(
            domain_admits_constraint_value(&ValueDomain::Unbounded, &ConstraintValue::Null),
            Some(true),
        );
        assert_eq!(
            domain_admits_constraint_value(
                &ValueDomain::unknown("comparison unavailable"),
                &ConstraintValue::Integer(4),
            ),
            None,
        );
    }
}
