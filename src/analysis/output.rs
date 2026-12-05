//! SELECT output projections and value domains.

use super::*;
use crate::domain::{numeric_literals_equal, set_literals_provably_distinct};

pub(super) type LocalOutputMap = BTreeMap<String, Output>;

pub(super) fn apply_output_column_aliases(
    output: Output,
    alias: &sqlparser::ast::TableAlias,
) -> Output {
    if alias.columns.is_empty() {
        return output;
    }
    let arity_matches = alias.columns.len() <= output.columns().len();
    Output::new(
        output
            .columns()
            .iter()
            .enumerate()
            .map(|(index, column)| {
                let domain = if arity_matches {
                    column.domain().clone()
                } else {
                    ValueDomain::unknown(
                        "positional column alias list exceeds the known local output arity",
                    )
                };
                OutputColumn::new(
                    alias
                        .columns
                        .get(index)
                        .map_or_else(|| column.name().to_string(), |name| name.name.value.clone()),
                    column.expression().clone(),
                    domain,
                    column.lineage().to_vec(),
                )
            })
            .collect(),
    )
}

#[derive(Clone)]
pub(super) struct OutputRelation {
    pub(super) qualifiers: Vec<String>,
    pub(super) source: OutputRelationSource,
}

#[derive(Clone)]
pub(super) enum OutputRelationSource {
    Physical {
        relation: String,
        columns: Option<Vec<String>>,
    },
    Local(Output),
}

pub(super) fn analyze_query_output(
    query: &SqlQuery,
    inherited_local_outputs: &LocalOutputMap,
    diagnostics: &mut Vec<Diagnostic>,
    metadata: Option<&AnalysisMetadata<'_>>,
) -> Output {
    analyze_query_output_collecting(query, inherited_local_outputs, diagnostics, metadata).0
}

/// Analyze a query's output while reporting which final projection positions
/// were produced by a coalesced `USING`/`NATURAL` key. Only those positions may
/// union multiple physical provenance domains; every other plain copy keeps the
/// single-source rule.
pub(super) fn analyze_query_output_collecting(
    query: &SqlQuery,
    inherited_local_outputs: &LocalOutputMap,
    diagnostics: &mut Vec<Diagnostic>,
    metadata: Option<&AnalysisMetadata<'_>>,
) -> (Output, BTreeSet<usize>) {
    analyze_query_output_with_outer_scope_collecting(
        query,
        inherited_local_outputs,
        &[],
        diagnostics,
        metadata,
    )
}

pub(super) fn analyze_query_output_with_outer_scope(
    query: &SqlQuery,
    inherited_local_outputs: &LocalOutputMap,
    outer_scope: &[OutputRelation],
    diagnostics: &mut Vec<Diagnostic>,
    metadata: Option<&AnalysisMetadata<'_>>,
) -> Output {
    analyze_query_output_with_outer_scope_collecting(
        query,
        inherited_local_outputs,
        outer_scope,
        diagnostics,
        metadata,
    )
    .0
}

fn analyze_query_output_with_outer_scope_collecting(
    query: &SqlQuery,
    inherited_local_outputs: &LocalOutputMap,
    outer_scope: &[OutputRelation],
    diagnostics: &mut Vec<Diagnostic>,
    metadata: Option<&AnalysisMetadata<'_>>,
) -> (Output, BTreeSet<usize>) {
    let mut local_outputs = inherited_local_outputs.clone();

    if let Some(with) = &query.with {
        // Recursive CTE names bind in this scope, including inside their own
        // definitions. An inherited same-named producer must not provide
        // column or value-domain evidence for an unresolved recursive term.
        if with.recursive {
            for cte in &with.cte_tables {
                local_outputs.insert(cte.alias.name.to_string(), Output::new(Vec::new()));
            }
        }
        for cte in &with.cte_tables {
            let mut cte_diagnostics = Vec::new();
            let output = analyze_query_output_with_outer_scope(
                &cte.query,
                &local_outputs,
                &[],
                &mut cte_diagnostics,
                metadata,
            );
            local_outputs.insert(
                cte.alias.name.to_string(),
                apply_output_column_aliases(output, &cte.alias),
            );
        }
    }

    analyze_set_expr_output_with_outer_scope_collecting(
        query.body.as_ref(),
        &local_outputs,
        outer_scope,
        diagnostics,
        metadata,
    )
}

// Match name-aligned set outputs only when both branches have a complete,
// case-sensitive, one-to-one column bijection. No NULL padding or implicit
// identifier folding is assumed.
fn name_aligned_set_columns(
    left: &[OutputColumn],
    right: &[OutputColumn],
) -> Option<Vec<OutputColumn>> {
    let left_unique = left
        .iter()
        .map(|column| column.name())
        .collect::<BTreeSet<_>>()
        .len()
        == left.len();
    let right_unique = right
        .iter()
        .map(|column| column.name())
        .collect::<BTreeSet<_>>()
        .len()
        == right.len();
    if left.is_empty() || left.len() != right.len() || !left_unique || !right_unique {
        return None;
    }
    left.iter()
        .map(|column| {
            right
                .iter()
                .find(|candidate| candidate.name() == column.name())
                .cloned()
        })
        .collect()
}

fn analyze_set_expr_output_with_outer_scope_collecting(
    expression: &SetExpr,
    local_outputs: &LocalOutputMap,
    outer_scope: &[OutputRelation],
    diagnostics: &mut Vec<Diagnostic>,
    metadata: Option<&AnalysisMetadata<'_>>,
) -> (Output, BTreeSet<usize>) {
    match expression {
        SetExpr::Select(select) => analyze_select_output_with_outer_scope(
            select,
            local_outputs,
            outer_scope,
            diagnostics,
            metadata,
        ),
        SetExpr::Query(query) => analyze_query_output_with_outer_scope_collecting(
            query,
            local_outputs,
            outer_scope,
            diagnostics,
            metadata,
        ),
        SetExpr::SetOperation {
            left,
            op,
            set_quantifier,
            right,
        } => {
            let quantifier = analyze_set_quantifier(*set_quantifier);
            let left_output = analyze_set_expr_output_with_outer_scope_collecting(
                left,
                local_outputs,
                outer_scope,
                diagnostics,
                metadata,
            )
            .0;
            let right_output = analyze_set_expr_output_with_outer_scope_collecting(
                right,
                local_outputs,
                outer_scope,
                diagnostics,
                metadata,
            )
            .0;
            if quantifier.uses_name_alignment() {
                let Some(reordered) =
                    name_aligned_set_columns(left_output.columns(), right_output.columns())
                else {
                    diagnostics.push(warning(
                        "unsupported_set_operation_alignment",
                        DiagnosticArea::Output,
                        "BY NAME output requires one-to-one, unique, exactly matching column names; unmatched, repeated or dialect-folded names remain unsupported",
                    ));
                    return (Output::new(Vec::new()), BTreeSet::new());
                };
                return (
                    merge_set_operation_output(
                        left_output,
                        Output::new(reordered),
                        analyze_set_operator(*op),
                        diagnostics,
                    ),
                    BTreeSet::new(),
                );
            }
            (
                merge_set_operation_output(
                    left_output,
                    right_output,
                    analyze_set_operator(*op),
                    diagnostics,
                ),
                BTreeSet::new(),
            )
        }
        SetExpr::Values(_)
        | SetExpr::Insert(_)
        | SetExpr::Update(_)
        | SetExpr::Delete(_)
        | SetExpr::Table(_) => (Output::new(Vec::new()), BTreeSet::new()),
    }
}

// Branch-local output domains include WHERE-derived restrictions. Combining raw
// SELECT AST output domains loses those restrictions, so recompute the final
// domains from the already analyzed leaves in the recursive operation tree.
pub(super) fn refine_set_operation_output_domains(
    output: Output,
    operation: &SetOperation,
) -> Output {
    let mut next_branch = 0;
    let Some(domains) = operation_output_domains(operation, operation.branches(), &mut next_branch)
    else {
        return output;
    };
    if next_branch != operation.branches().len()
        || domains.columns().len() != output.columns().len()
    {
        return output;
    }
    Output::new(
        output
            .columns()
            .iter()
            .cloned()
            .zip(domains.columns())
            .map(|(column, refined)| column.with_domain(refined.domain().clone()))
            .collect(),
    )
}

// Keep branch names alongside their predicate-refined domains while walking
// nested set trees. Physical tuple multiplicity may still be unproved for
// BY NAME, but a complete name bijection is enough to combine value domains.
pub(super) fn operation_output_domains(
    operation: &SetOperation,
    branches: &[SetBranch],
    next_branch: &mut usize,
) -> Option<Output> {
    let mut operand_outputs = |operand: &SetOperand| match operand {
        SetOperand::Query => {
            let branch = branches.get(*next_branch)?;
            *next_branch += 1;
            Some(branch.output().clone())
        }
        SetOperand::Operation(nested) => operation_output_domains(nested, branches, next_branch),
    };
    let left = operand_outputs(operation.left())?;
    let right = operand_outputs(operation.right())?;
    if left.columns().is_empty() || left.columns().len() != right.columns().len() {
        return None;
    }
    let aligned_right = if operation.quantifier().uses_name_alignment() {
        Output::new(name_aligned_set_columns(left.columns(), right.columns())?)
    } else {
        operation.multiplicity_rule()?;
        right
    };
    Some(Output::new(
        left.columns()
            .iter()
            .zip(aligned_right.columns())
            .map(|(l, r)| {
                l.clone().with_domain(match operation.operator() {
                    SetOperator::Union => union_domains(l.domain(), r.domain()),
                    SetOperator::Intersect => {
                        crate::domain::intersect_set_operation_domains(l.domain(), r.domain())
                    }
                    SetOperator::Except => l.domain().clone(),
                })
            })
            .collect(),
    ))
}

pub(super) fn merge_set_operation_output(
    left: Output,
    right: Output,
    operator: SetOperator,
    diagnostics: &mut Vec<Diagnostic>,
) -> Output {
    if left.columns().is_empty() || right.columns().is_empty() {
        diagnostics.push(warning(
            "unresolved_set_operation_output",
            DiagnosticArea::Output,
            "set-operation output cannot be resolved because at least one branch has no resolved output columns",
        ));
        return Output::new(Vec::new());
    }

    if left.columns().len() != right.columns().len() {
        diagnostics.push(warning(
            "set_operation_arity_mismatch",
            DiagnosticArea::Output,
            &format!(
                "set-operation branches expose different column counts: left has {}, right has {}",
                left.columns().len(),
                right.columns().len()
            ),
        ));
        return Output::new(Vec::new());
    }

    let columns = left
        .columns()
        .iter()
        .zip(right.columns())
        .map(|(left_column, right_column)| {
            let mut lineage = left_column.lineage().to_vec();
            lineage.extend_from_slice(right_column.lineage());

            OutputColumn::new(
                left_column.name().to_string(),
                Expression::Unknown(UnknownSemantic::new(
                    "set-operation output value is determined positionally by multiple query branches"
                        .to_string(),
                )),
                match operator {
                    SetOperator::Union => union_domains(left_column.domain(), right_column.domain()),
                    SetOperator::Intersect => crate::domain::intersect_set_operation_domains(left_column.domain(), right_column.domain()),
                    SetOperator::Except => left_column.domain().clone(),
                },
                lineage,
            )
        })
        .collect();

    Output::new(columns)
}

fn analyze_select_output_with_outer_scope(
    select: &Select,
    local_outputs: &LocalOutputMap,
    outer_scope: &[OutputRelation],
    diagnostics: &mut Vec<Diagnostic>,
    metadata: Option<&AnalysisMetadata<'_>>,
) -> (Output, BTreeSet<usize>) {
    let scope = build_output_scope(select, local_outputs, outer_scope, diagnostics, metadata);
    let mut columns = Vec::new();
    let mut coalesced_columns = BTreeSet::new();
    for item in &select.projection {
        let coalesced_lineage = match item {
            SelectItem::UnnamedExpr(Expr::Identifier(name))
            | SelectItem::ExprWithAlias {
                expr: Expr::Identifier(name),
                ..
            } => coalesced_join_column_lineage(select, &name.value, &scope),
            _ => None,
        };
        let mut projected = analyze_output_item(item, &scope, &select.named_window, diagnostics);
        if let (Some(lineage), [column]) = (coalesced_lineage, projected.as_mut_slice()) {
            // USING/NATURAL exposes one coalesced column, even though each input
            // independently owns the name. Retain both physical provenances.
            coalesced_columns.insert(columns.len());
            *column = OutputColumn::new(
                column.name().to_string(),
                column.expression().clone(),
                column.domain().clone(),
                lineage,
            );
        }
        columns.extend(projected);
    }

    // A plain copy from one local row source cannot introduce new values.
    // In particular, constant-folded calendar results must survive this hop.
    // Joins are excluded because an outer join can NULL-extend even a non-NULL
    // constant; correlated/ambiguous scopes are not identity evidence either.
    inherit_single_local_output_domains(select, &scope, &mut columns);

    if let Some(qualify) = &select.qualify {
        refine_output_domains_from_predicate(&mut columns, qualify);
    }

    (Output::new(columns), coalesced_columns)
}

/// Recover the two physical inputs of a single coalesced USING/NATURAL
/// projection. NATURAL needs complete source schemas; no column is inferred
/// from the syntax alone. Complex join trees retain conservative lineage.
fn coalesced_join_column_lineage(
    select: &Select,
    column: &str,
    scope: &[OutputRelation],
) -> Option<Vec<LineageSource>> {
    let [from] = select.from.as_slice() else {
        return None;
    };
    let [join] = from.joins.as_slice() else {
        return None;
    };
    let qualifier = |factor: &TableFactor| match factor {
        TableFactor::Table {
            name,
            alias,
            args: None,
            ..
        } => Some(
            alias
                .as_ref()
                .map_or_else(|| name.to_string(), |a| a.name.to_string()),
        ),
        _ => None,
    };
    let left = qualifier(&from.relation)?;
    let right = qualifier(&join.relation)?;
    if left == right {
        return None;
    }
    let (_, constraint, _) = analyze_join_operator(&join.join_operator);
    match constraint? {
        JoinConstraint::Using(names) if names.iter().any(|name| name.to_string() == column) => {}
        JoinConstraint::Natural => {
            // Without complete source metadata, NATURAL's shared names are
            // unknown. An untyped reference must not fabricate provenance.
            for name in [&left, &right] {
                let mut matching = scope.iter().filter(|relation| {
                    relation
                        .qualifiers
                        .iter()
                        .any(|qualifier| qualifier == name)
                });
                let relation = matching.next()?;
                if matching.next().is_some() {
                    return None;
                }
                let present = match &relation.source {
                    OutputRelationSource::Physical {
                        columns: Some(columns),
                        ..
                    } => columns.iter().any(|name| name == column),
                    OutputRelationSource::Local(output) => {
                        output.columns().iter().any(|item| item.name() == column)
                    }
                    OutputRelationSource::Physical { columns: None, .. } => false,
                };
                if !present {
                    return None;
                }
            }
        }
        _ => return None,
    }
    let left_candidates = output_column_candidates(Some(&left), column, scope);
    let right_candidates = output_column_candidates(Some(&right), column, scope);
    let [left_source] = left_candidates.as_slice() else {
        return None;
    };
    let [right_source] = right_candidates.as_slice() else {
        return None;
    };
    if left_source.is_empty() || right_source.is_empty() {
        return None;
    }
    let lineage = left_source
        .iter()
        .chain(right_source)
        .cloned()
        .collect::<BTreeSet<_>>();
    Some(lineage.into_iter().collect())
}

fn inherit_single_local_output_domains(
    select: &Select,
    scope: &[OutputRelation],
    columns: &mut [OutputColumn],
) {
    let [source] = select.from.as_slice() else {
        return;
    };
    if !source.joins.is_empty()
        || !matches!(&select.group_by, GroupByExpr::Expressions(items, modifiers) if items.is_empty() && modifiers.is_empty())
    {
        return;
    }
    let [relation] = scope else { return };
    let OutputRelationSource::Local(output) = &relation.source else {
        return;
    };
    for column in columns {
        let Expression::Column(reference) = column.expression() else {
            continue;
        };
        if reference
            .relation()
            .is_some_and(|qualifier| !relation.qualifiers.iter().any(|name| name == qualifier))
        {
            continue;
        }
        let mut matches = output
            .columns()
            .iter()
            .filter(|source| source.name() == reference.name());
        if let Some(source) = matches.next() {
            if matches.next().is_none() {
                *column = column.clone().with_domain(source.domain().clone());
            }
        }
    }
}

pub(super) fn analyze_output_item(
    item: &SelectItem,
    scope: &[OutputRelation],
    named_windows: &[NamedWindowDefinition],
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<OutputColumn> {
    match item {
        SelectItem::UnnamedExpr(expression) => {
            let normalized = inherit_local_case_expression(
                analyze_expression_with_scope(expression, scope, named_windows, diagnostics),
                scope,
            );
            let domain = derive_output_domain(&normalized);
            vec![OutputColumn::new(
                output_name_for_expression(expression),
                normalized,
                domain,
                lineage_for_expression(expression, scope, named_windows, diagnostics),
            )]
        }
        SelectItem::ExprWithAlias { expr, alias } => {
            let normalized = inherit_local_case_expression(
                analyze_expression_with_scope(expr, scope, named_windows, diagnostics),
                scope,
            );
            let domain = derive_output_domain(&normalized);
            vec![OutputColumn::new(
                alias.value.clone(),
                normalized,
                domain,
                lineage_for_expression(expr, scope, named_windows, diagnostics),
            )]
        }
        SelectItem::Wildcard(options) => {
            expand_wildcard_with_options(None, options, scope, named_windows, diagnostics)
        }
        SelectItem::QualifiedWildcard(prefix, options) => {
            let qualifier = prefix.to_string();
            expand_wildcard_with_options(
                Some(&qualifier),
                options,
                scope,
                named_windows,
                diagnostics,
            )
        }
    }
}

fn unresolved_wildcard_transform(
    qualifier: Option<&str>,
    reason: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<OutputColumn> {
    diagnostics.push(warning(
        "unresolved_wildcard_transform",
        DiagnosticArea::Output,
        reason,
    ));
    vec![OutputColumn::new(
        qualifier.map_or_else(|| "*".to_string(), |name| format!("{name}.*")),
        Expression::Unknown(UnknownSemantic::new(reason.to_string())),
        ValueDomain::unknown(reason),
        Vec::new(),
    )]
}

/// Normalize a wildcard modifier only when its column targets and source schema
/// are unambiguous. Any unproved option invalidates the entire expansion:
/// silently returning the original star would fabricate a SQL output shape.
fn expand_wildcard_with_options(
    qualifier: Option<&str>,
    options: &sqlparser::ast::WildcardAdditionalOptions,
    scope: &[OutputRelation],
    named_windows: &[NamedWindowDefinition],
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<OutputColumn> {
    use super::star_projection::{plan_star_modification, StarModification};

    if options.opt_except.is_none()
        && options.opt_exclude.is_none()
        && options.opt_rename.is_none()
        && options.opt_replace.is_none()
        && options.opt_ilike.is_none()
    {
        return expand_wildcard(qualifier, scope, diagnostics);
    }
    let mut columns = expand_wildcard(qualifier, scope, diagnostics);
    // Do not project through an unknown schema, even if an edit has a
    // superficially valid target: output arity would be fabricated.
    if columns.is_empty()
        || columns
            .iter()
            .any(|column| matches!(column.expression(), Expression::Unknown(_)))
    {
        return unresolved_wildcard_transform(
            qualifier,
            "wildcard transformation requires fully resolved source columns",
            diagnostics,
        );
    }
    let names = columns
        .iter()
        .map(|column| column.name().to_string())
        .collect::<Vec<_>>();
    let plan = match plan_star_modification(options, &names) {
        Ok(plan) => plan,
        Err(reason) => return unresolved_wildcard_transform(qualifier, reason, diagnostics),
    };
    match plan {
        StarModification::Identity => {}
        StarModification::Exclude(positions) => {
            for index in positions.into_iter().rev() {
                columns.remove(index);
            }
        }
        StarModification::Rename(pairs) => {
            for (index, name) in pairs {
                let Some(prior) = columns.get(index) else {
                    return unresolved_wildcard_transform(
                        qualifier,
                        "wildcard rename lost validated column identity",
                        diagnostics,
                    );
                };
                let replacement = OutputColumn::new(
                    name,
                    prior.expression().clone(),
                    prior.domain().clone(),
                    prior.lineage().to_vec(),
                );
                columns[index] = replacement;
            }
        }
        StarModification::Replace(pairs) => {
            for (index, expression) in pairs {
                let Some(prior) = columns.get(index) else {
                    return unresolved_wildcard_transform(
                        qualifier,
                        "wildcard replacement lost validated column identity",
                        diagnostics,
                    );
                };
                let name = prior.name().to_string();
                let normalized =
                    analyze_expression_with_scope(&expression, scope, named_windows, diagnostics);
                let domain = derive_output_domain(&normalized);
                let lineage =
                    lineage_for_expression(&expression, scope, named_windows, diagnostics);
                columns[index] = OutputColumn::new(name, normalized, domain, lineage);
            }
        }
    }
    columns
}

pub(super) fn inherit_local_case_expression(
    expression: Expression,
    scope: &[OutputRelation],
) -> Expression {
    let Expression::Column(column) = &expression else {
        return expression;
    };

    let candidates = scope
        .iter()
        .filter(|relation| {
            column.relation().is_none_or(|qualifier| {
                relation
                    .qualifiers
                    .iter()
                    .any(|candidate| candidate == qualifier)
            })
        })
        .filter_map(|relation| match &relation.source {
            OutputRelationSource::Physical {
                columns: Some(columns),
                ..
            } if !columns.iter().any(|candidate| candidate == column.name()) => None,
            OutputRelationSource::Physical { .. } => Some(None),
            OutputRelationSource::Local(output) => {
                let mut matches = output
                    .columns()
                    .iter()
                    .filter(|candidate| candidate.name() == column.name());
                let candidate = matches.next()?;
                if matches.next().is_some() {
                    return Some(None);
                }

                Some(
                    matches!(candidate.expression(), Expression::Case(_))
                        .then(|| candidate.expression().clone()),
                )
            }
        })
        .collect::<Vec<_>>();

    match candidates.as_slice() {
        [Some(case_expression)] => case_expression.clone(),
        _ => expression,
    }
}

pub(super) fn expand_wildcard(
    qualifier: Option<&str>,
    scope: &[OutputRelation],
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<OutputColumn> {
    let relations = scope
        .iter()
        .filter(|relation| {
            qualifier.is_none_or(|qualifier| {
                relation
                    .qualifiers
                    .iter()
                    .any(|candidate| candidate == qualifier)
            })
        })
        .collect::<Vec<_>>();

    if relations.is_empty() || (qualifier.is_some() && relations.len() != 1) {
        return vec![unresolved_wildcard_column(
            qualifier.map_or_else(|| "*".to_string(), |value| format!("{value}.*")),
            diagnostics,
        )];
    }

    let mut columns = Vec::new();
    for relation in relations {
        let expression_qualifier = relation.qualifiers.first().cloned();
        match &relation.source {
            OutputRelationSource::Physical {
                relation,
                columns: Some(schema_columns),
            } => {
                columns.extend(schema_columns.iter().map(|column| {
                    OutputColumn::new(
                        column.clone(),
                        Expression::Column(ColumnExpression::new(
                            expression_qualifier.clone(),
                            column.clone(),
                        )),
                        ValueDomain::Unbounded,
                        vec![LineageSource::new(relation.clone(), column.clone())],
                    )
                }));
            }
            OutputRelationSource::Physical { columns: None, .. } => {
                return vec![unresolved_wildcard_column(
                    qualifier.map_or_else(|| "*".to_string(), |value| format!("{value}.*")),
                    diagnostics,
                )];
            }
            OutputRelationSource::Local(output) => {
                columns.extend(output.columns().iter().map(|column| {
                    let expression = match column.expression() {
                        Expression::Case(_) => column.expression().clone(),
                        _ => Expression::Column(ColumnExpression::new(
                            expression_qualifier.clone(),
                            column.name().to_string(),
                        )),
                    };
                    OutputColumn::new(
                        column.name().to_string(),
                        expression,
                        column.domain().clone(),
                        column.lineage().to_vec(),
                    )
                }));
            }
        }
    }

    if columns.is_empty() {
        vec![unresolved_wildcard_column(
            qualifier.map_or_else(|| "*".to_string(), |value| format!("{value}.*")),
            diagnostics,
        )]
    } else {
        columns
    }
}

pub(super) fn unresolved_wildcard_column(
    name: String,
    diagnostics: &mut Vec<Diagnostic>,
) -> OutputColumn {
    let reason = "wildcard output cannot be resolved without source schema information";
    diagnostics.push(warning(
        "unresolved_wildcard",
        DiagnosticArea::Output,
        reason,
    ));
    OutputColumn::new(
        name,
        Expression::Unknown(UnknownSemantic::new(reason.to_string())),
        ValueDomain::unknown(reason),
        Vec::new(),
    )
}

pub(super) fn refine_output_domains_from_column_domains(
    output: Output,
    column_domains: &[ColumnDomain],
    sources: &[SourceRelation],
    coalesced_columns: &BTreeSet<usize>,
) -> Output {
    Output::new(
        output
            .columns()
            .iter()
            .cloned()
            .enumerate()
            .map(|(index, column)| {
                let derived = derive_expression_domain_with_column_domains(
                    column.expression(),
                    column_domains,
                    sources,
                );
                let lineage_domain =
                    coalesced_output_domain(index, &column, column_domains, coalesced_columns);
                let domain = intersect_domains(column.domain(), &derived);
                let domain = intersect_domains(&domain, &lineage_domain);
                column.with_domain(domain)
            })
            .collect(),
    )
}

/// Least upper bound of every physical provenance domain for a plain output
/// column. An ordinary plain copy keeps the exact single-source lookup. Only a
/// projection identified as a coalesced `USING`/`NATURAL` key has one lineage
/// entry per input, and its value is the coalesce of those inputs, so the union
/// of their domains is the strongest universally sound scalar domain. Under an
/// ordinary inner equality both inputs share a NOT NULL law, so their union
/// still excludes NULL; an outer null extension widens the union instead of
/// over-claiming. Computed expressions that merely inherit multiple lineage
/// sources, such as a wrapped `NULLIF`, are not coalesced keys and stay
/// Unbounded: their own value is not the union of those sources.
fn coalesced_output_domain(
    index: usize,
    column: &OutputColumn,
    column_domains: &[ColumnDomain],
    coalesced_columns: &BTreeSet<usize>,
) -> ValueDomain {
    let lookup = |source: &LineageSource| {
        column_domains
            .iter()
            .find(|candidate| {
                candidate.column().relation() == Some(source.relation())
                    && candidate.column().name() == source.column()
            })
            .map_or(ValueDomain::Unbounded, |candidate| {
                candidate.domain().clone()
            })
    };
    if !coalesced_columns.contains(&index) {
        return column
            .plain_copy_source()
            .map_or(ValueDomain::Unbounded, lookup);
    }
    if !matches!(column.expression(), Expression::Column(_)) || column.lineage().is_empty() {
        return ValueDomain::Unbounded;
    }
    column
        .lineage()
        .iter()
        .fold(ValueDomain::Empty, |domain, source| {
            union_domains(&domain, &lookup(source))
        })
}

pub(super) fn derive_expression_domain_with_column_domains(
    expression: &Expression,
    column_domains: &[ColumnDomain],
    sources: &[SourceRelation],
) -> ValueDomain {
    derive_domain(
        expression,
        Some(DomainSources {
            column_domains,
            sources,
        }),
    )
}

/// Source evidence for one output-value derivation: WHERE-derived column
/// domains plus the query's source relations for reference resolution.
#[derive(Clone, Copy)]
struct DomainSources<'a> {
    column_domains: &'a [ColumnDomain],
    sources: &'a [SourceRelation],
}

type DomainContext<'a> = Option<DomainSources<'a>>;

pub(super) fn derive_output_domain(expression: &Expression) -> ValueDomain {
    derive_domain(expression, None)
}

fn derive_domain(expression: &Expression, ctx: DomainContext<'_>) -> ValueDomain {
    match expression {
        Expression::Column(column) => {
            if let Some(DomainSources {
                column_domains,
                sources,
            }) = ctx
            {
                let resolved = resolve_column(column, sources);
                if let Some(domain) = column_domains
                    .iter()
                    .find(|candidate| candidate.column() == &resolved)
                {
                    return domain.domain().clone();
                }
            }
            ValueDomain::Unbounded
        }
        Expression::Case(case_expression) => derive_case_domain(case_expression, ctx),
        Expression::Function(function)
            if function.name().eq_ignore_ascii_case("COALESCE")
                && function.arguments().len() >= 2 =>
        {
            derive_coalesce_domain(function.arguments(), ctx)
        }
        Expression::Function(function)
            if function.name().eq_ignore_ascii_case("NULLIF")
                && function.arguments().len() == 2 =>
        {
            match function.arguments() {
                [left, right] => derive_nullif_domain(left, right, ctx),
                _ => ValueDomain::unknown("NULLIF requires exactly two arguments"),
            }
        }
        Expression::Literal(literal) => ValueDomain::set(SetMode::Include, vec![literal.clone()]),
        Expression::BooleanPredicate(_) => boolean_domain(),
        Expression::WindowFunction(window) => derive_window_output_domain(window),
        Expression::Function(function)
            if function.name().eq_ignore_ascii_case("GROUPING")
                && !function.distinct()
                && matches!(function.arguments(), [Expression::Column(_)]) =>
        {
            // One GROUPING key is a provenance bit: 0 for a present key,
            // 1 for a generated subtotal. Physical NULL is never a subtotal.
            ValueDomain::set(
                SetMode::Include,
                vec![integer_literal(0), integer_literal(1)],
            )
        }
        Expression::AggregateFunction(function)
            if function.name().eq_ignore_ascii_case("count") =>
        {
            integer_lower_bound_domain(0)
        }
        Expression::AggregateFunction(_) => {
            ValueDomain::unknown("aggregate output domain is not known safely")
        }
        Expression::SignedIntegerCast(cast) => derive_signed_integer_cast_output_domain(cast),
        Expression::Unary(unary) => derive_unary_output_domain(unary),
        Expression::Binary(binary) => derive_binary_output_domain(binary),
        Expression::ScalarSubquery(subquery) => {
            let columns = subquery.subquery().output().columns();
            match columns {
                [column] => column.domain().clone(),
                _ => ValueDomain::unknown(
                    "scalar-subquery output domain requires exactly one resolved column",
                ),
            }
        }
        Expression::Function(function) => {
            ValueDomain::unknown(format!(
                "scalar-function {} output requires certified datatype, NULL, volatility and execution laws",
                function.name()
            ))
        }
        Expression::Unknown(semantic) => ValueDomain::unknown(semantic.reason()),
        Expression::Unsupported(semantic) => {
            ValueDomain::unknown(semantic.reason().unwrap_or(
                "unsupported expression has no safely known output domain",
            ))
        }
    }
}

/// Strongest statement-local numeric value law for supported analytic functions.
///
/// These intervals depend on SQL operator semantics, not a test source's row
/// counts. Invalid bucket arguments and opaque functions must remain unknown.
fn derive_window_output_domain(window: &WindowFunctionExpression) -> ValueDomain {
    let function = window.function();
    let name = function.name().to_ascii_lowercase();
    let arguments = function.arguments();
    if function.distinct() && name != "count" {
        return ValueDomain::unknown("analytic DISTINCT semantics require explicit evidence");
    }
    match name.as_str() {
        "row_number" | "rank" | "dense_rank" if arguments.is_empty() => {
            integer_lower_bound_domain(1)
        }
        "ntile" => {
            let [Expression::Literal(buckets)] = arguments else {
                return ValueDomain::unknown("NTILE requires a constant positive bucket count");
            };
            if buckets.literal_type() != LiteralType::Integer {
                return ValueDomain::unknown("NTILE bucket count must be a positive integer");
            }
            let LiteralValue::Number(raw) = buckets.value() else {
                return ValueDomain::unknown("NTILE bucket count must be a numeric literal");
            };
            let Ok(count) = raw.parse::<i128>() else {
                return ValueDomain::unknown("NTILE bucket count is outside supported integers");
            };
            if count <= 0 {
                return ValueDomain::unknown("NTILE requires a positive bucket count");
            }
            ValueDomain::ranges(vec![ValueRange::new(
                Some(Bound::new(integer_literal(1), true)),
                Some(Bound::new(integer_literal(count), true)),
            )])
        }
        "percent_rank" | "cume_dist" if arguments.is_empty() => {
            let lower_inclusive = name == "percent_rank";
            let bound = |value: &str| {
                LiteralExpression::new(
                    LiteralType::Decimal,
                    LiteralValue::Number(value.to_string()),
                )
            };
            ValueDomain::ranges(vec![ValueRange::new(
                Some(Bound::new(bound("0"), lower_inclusive)),
                Some(Bound::new(bound("1"), true)),
            )])
        }
        "count" => {
            if matches!(
                arguments,
                [Expression::Literal(literal)]
                    if matches!(literal.value(), LiteralValue::Null)
            ) {
                // Even a nonempty window frame contributes no COUNT(NULL) rows.
                return ValueDomain::set(SetMode::Include, vec![integer_literal(0)]);
            }
            // The implicit SQL frame (whole partition without ORDER BY, or
            // UNBOUNDED PRECEDING through CURRENT ROW with ORDER BY) always
            // includes the current output row as well.
            let includes_current_row = window.window().frame().is_none_or(|frame| {
                let starts_at_or_before_current = match frame.start_bound() {
                    WindowFrameBound::UnboundedPreceding
                    | WindowFrameBound::Preceding(_)
                    | WindowFrameBound::CurrentRow => true,
                    WindowFrameBound::Following(offset) => is_zero_frame_offset(offset),
                    WindowFrameBound::UnboundedFollowing => false,
                };
                let ends_at_or_after_current = match frame.end_bound() {
                    WindowFrameBound::CurrentRow
                    | WindowFrameBound::Following(_)
                    | WindowFrameBound::UnboundedFollowing => true,
                    WindowFrameBound::Preceding(offset) => is_zero_frame_offset(offset),
                    WindowFrameBound::UnboundedPreceding => false,
                };
                starts_at_or_before_current && ends_at_or_after_current
            });
            let always_non_null_argument = matches!(
                arguments,
                [Expression::Literal(literal)]
                    if !matches!(literal.value(), LiteralValue::Null)
            );
            if always_non_null_argument && includes_current_row {
                // The analyzer normalizes COUNT(*) to COUNT(1). Each output row
                // belongs to this frame, so its non-NULL literal contributes.
                integer_lower_bound_domain(1)
            } else {
                integer_lower_bound_domain(0)
            }
        }
        _ => ValueDomain::unknown("window-function output domain is not known safely"),
    }
}

/// A literal zero ROWS/RANGE/GROUPS offset denotes CURRENT ROW on either side.
fn is_zero_frame_offset(expression: &Expression) -> bool {
    let Expression::Literal(literal) = expression else {
        return false;
    };
    literal.literal_type() == LiteralType::Integer
        && matches!(
            literal.value(),
            LiteralValue::Number(raw) if raw.parse::<i128>().ok() == Some(0)
        )
}

/// Union of every CASE arm result domain, with each reachable arm refined by
/// its guard-restricted source domain when the arm result is a source column.
fn derive_case_domain(case_expression: &CaseExpression, ctx: DomainContext<'_>) -> ValueDomain {
    let mut domain = ValueDomain::Empty;
    for branch in case_expression.branches() {
        let arm = guard_refined_arm_domain(branch.result(), branch.source_domains(), ctx);
        domain = union_domains(&domain, &arm);
    }
    let else_domain = match case_expression.else_result() {
        Some(result) => {
            guard_refined_arm_domain(result, case_expression.else_source_domains(), ctx)
        }
        None => {
            if let Some(DomainSources { column_domains, .. }) = ctx {
                if case_guarded_domain_alternatives(
                    case_expression.else_source_domains(),
                    column_domains,
                )
                .is_some_and(|alternatives| alternatives.is_empty())
                {
                    ValueDomain::Empty
                } else {
                    null_only_domain()
                }
            } else if matches!(
                case_expression.else_source_domains(),
                CaseSourceDomains::Unreachable
            ) {
                ValueDomain::Empty
            } else {
                null_only_domain()
            }
        }
    };
    union_domains(&domain, &else_domain)
}

fn guard_refined_arm_domain(
    result: &Expression,
    source_domains: &CaseSourceDomains,
    ctx: DomainContext<'_>,
) -> ValueDomain {
    if let Some(DomainSources { column_domains, .. }) = ctx {
        if case_guarded_domain_alternatives(source_domains, column_domains)
            .is_some_and(|alternatives| alternatives.is_empty())
        {
            return ValueDomain::Empty;
        }
    } else if matches!(source_domains, CaseSourceDomains::Unreachable) {
        return ValueDomain::Empty;
    }
    let base = derive_domain(result, ctx);
    match guarded_result_column_domain(source_domains, result, ctx) {
        Some(guard) => intersect_domains(&base, &guard),
        None => base,
    }
}

/// Apply CASE branch restrictions to query-level column evidence. Unknown
/// guards cannot safely narrow any source. An empty result means the arm is
/// unreachable under the query filters.
pub(super) fn case_guarded_domain_alternatives(
    guard: &CaseSourceDomains,
    domains: &[ColumnDomain],
) -> Option<Vec<Vec<ColumnDomain>>> {
    match guard {
        CaseSourceDomains::Unreachable => Some(Vec::new()),
        CaseSourceDomains::Unknown(_) => None,
        CaseSourceDomains::Reachable { alternatives } => Some(
            alternatives
                .iter()
                .filter_map(|alternative| {
                    let mut refined = domains.to_vec();
                    for candidate in alternative.column_domains() {
                        if let Some(index) = refined
                            .iter()
                            .position(|known| known.column() == candidate.column())
                        {
                            let joint =
                                intersect_domains(refined[index].domain(), candidate.domain());
                            if matches!(joint, ValueDomain::Empty) {
                                return None;
                            }
                            refined[index] = ColumnDomain::new(candidate.column().clone(), joint);
                        } else {
                            refined.push(candidate.clone());
                        }
                    }
                    Some(refined)
                })
                .collect(),
        ),
    }
}

/// Guard-restricted domain for a CASE arm result column.
///
/// Returns `None` when no sound refinement exists: unknown guards, guards
/// whose source references do not resolve to the arm result, and guards that
/// would union to an unrepresentable residual all fall back to the unrefined
/// arm domain. Unreachable arms refine to the empty domain so that they
/// contribute nothing to the CASE union.
fn guarded_result_column_domain(
    source_domains: &CaseSourceDomains,
    result: &Expression,
    ctx: DomainContext<'_>,
) -> Option<ValueDomain> {
    match source_domains {
        CaseSourceDomains::Unreachable => Some(ValueDomain::Empty),
        CaseSourceDomains::Unknown(_) => None,
        CaseSourceDomains::Reachable { alternatives } => {
            let Expression::Column(column) = result else {
                return None;
            };
            let DomainSources { sources, .. } = ctx?;
            let resolved = resolve_column(column, sources);
            let mut union: Option<ValueDomain> = None;
            for alternative in alternatives {
                let candidate = alternative
                    .column_domains()
                    .iter()
                    .find(|candidate| candidate.column() == &resolved)?;
                let domain = candidate.domain().clone();
                union = Some(match union {
                    None => domain,
                    Some(accumulated) => union_domains(&accumulated, &domain),
                });
            }
            match union {
                // A union that collapses to Unknown must not regress the arm
                // to a residual; the unrefined arm domain stays sound.
                Some(ValueDomain::Unknown(_)) => None,
                union => union,
            }
        }
    }
}

/// COALESCE output is the union of its argument domains. SQL NULL is
/// possible only when every argument can evaluate to NULL; proven-null-free
/// coalesces exclude NULL from their domain.
fn derive_coalesce_domain(arguments: &[Expression], ctx: DomainContext<'_>) -> ValueDomain {
    let mut domain = ValueDomain::Empty;
    for argument in arguments {
        // SQL only evaluates this argument when every predecessor was NULL.
        // Its non-NULL values can reach the output, but its NULL value cannot.
        domain = union_domains(&domain, &exclude_null(derive_domain(argument, ctx)));
        if !possibly_null_expression(argument, ctx) {
            return domain;
        }
    }
    union_domains(&domain, &null_only_domain())
}

/// NULLIF(left, right) returns NULL when both arguments are NULL-unequal
/// comparable values that compare equal, otherwise left. The exact equal
/// value of a constant right argument is removed from the left domain; NULL
/// joins the domain whenever left can be NULL or both domains can share a
/// non-NULL value.
fn derive_nullif_domain(
    left: &Expression,
    right: &Expression,
    ctx: DomainContext<'_>,
) -> ValueDomain {
    let left_domain = derive_domain(left, ctx);
    let right_domain = derive_domain(right, ctx);
    let base = match singleton_non_null_value(&right_domain) {
        Some(value) => match &left_domain {
            ValueDomain::Set(set) if set.mode() == SetMode::Include => ValueDomain::set(
                SetMode::Include,
                set.values()
                    .iter()
                    .filter(|candidate| {
                        *candidate != &value
                            && !numeric_literals_equal(candidate, &value).unwrap_or(false)
                    })
                    .cloned()
                    .collect(),
            ),
            _ => intersect_domains(
                &left_domain,
                &ValueDomain::set(SetMode::Exclude, vec![value]),
            ),
        },
        None => left_domain.clone(),
    };
    let null_output = possibly_null_expression(left, ctx)
        || domains_may_compare_equal(&left_domain, &right_domain);
    if null_output {
        union_domains(&base, &null_only_domain())
    } else {
        base
    }
}

/// Structural set intersection cannot rule out SQL numeric equality across
/// literal types, nor collation-dependent equality for unproven scalar types.
fn domains_may_compare_equal(left: &ValueDomain, right: &ValueDomain) -> bool {
    if matches!(left, ValueDomain::Empty) || matches!(right, ValueDomain::Empty) {
        return false;
    }
    if let (ValueDomain::Set(left), ValueDomain::Set(right)) = (left, right) {
        if left.mode() == SetMode::Include && right.mode() == SetMode::Include {
            return left.values().iter().any(|a| {
                !matches!(a.value(), LiteralValue::Null)
                    && right.values().iter().any(|b| {
                        !matches!(b.value(), LiteralValue::Null)
                            && !set_literals_provably_distinct(a, b)
                    })
            });
        }
    }
    if matches!(left, ValueDomain::Unknown(_)) || matches!(right, ValueDomain::Unknown(_)) {
        return true;
    }
    non_null_possible(&intersect_domains(left, right))
}

/// Whether an expression can evaluate to SQL NULL under the given sources.
///
/// Source columns consult their proven domain: a domain that excludes NULL
/// proves the column is non-NULL on every surviving row. Every other
/// expression form is conservatively treated as NULL-capable.
fn possibly_null_expression(expression: &Expression, ctx: DomainContext<'_>) -> bool {
    match expression {
        Expression::Literal(literal) => matches!(literal.value(), LiteralValue::Null),
        Expression::Column(_) => domain_possibly_null(&derive_domain(expression, ctx)),
        _ => true,
    }
}

fn domain_possibly_null(domain: &ValueDomain) -> bool {
    match domain {
        ValueDomain::Empty | ValueDomain::Ranges(_) => false,
        ValueDomain::Set(set) => match set.mode() {
            SetMode::Include => set
                .values()
                .iter()
                .any(|value| matches!(value.value(), LiteralValue::Null)),
            SetMode::Exclude => !set
                .values()
                .iter()
                .any(|value| matches!(value.value(), LiteralValue::Null)),
        },
        ValueDomain::Unbounded | ValueDomain::Unknown(_) => true,
    }
}

/// Whether at least one non-NULL value can satisfy a domain. Used to prove
/// that two domains can share an equal non-NULL value.
fn non_null_possible(domain: &ValueDomain) -> bool {
    match domain {
        ValueDomain::Empty => false,
        ValueDomain::Set(set) if set.mode() == SetMode::Include => set
            .values()
            .iter()
            .any(|value| !matches!(value.value(), LiteralValue::Null)),
        // Ranges are numeric and NULL-free. Exclusion sets, unbounded and
        // unknown domains cannot prove the absence of a non-NULL value.
        ValueDomain::Ranges(_)
        | ValueDomain::Set(_)
        | ValueDomain::Unbounded
        | ValueDomain::Unknown(_) => true,
    }
}

/// The single non-NULL value of a finite include-set domain, if any.
fn singleton_non_null_value(domain: &ValueDomain) -> Option<LiteralExpression> {
    let ValueDomain::Set(set) = domain else {
        return None;
    };
    if set.mode() != SetMode::Include {
        return None;
    }
    let [value] = set.values() else {
        return None;
    };
    (!matches!(value.value(), LiteralValue::Null)).then(|| value.clone())
}

/// Remove SQL NULL from a domain without inventing or losing other values.
fn exclude_null(domain: ValueDomain) -> ValueDomain {
    let null = null_literal();
    match domain {
        ValueDomain::Set(set) if set.mode() == SetMode::Include => {
            let values = set
                .values()
                .iter()
                .filter(|value| !matches!(value.value(), LiteralValue::Null))
                .cloned()
                .collect::<Vec<_>>();
            if values.is_empty() {
                ValueDomain::Empty
            } else {
                ValueDomain::set(SetMode::Include, values)
            }
        }
        ValueDomain::Set(set) => {
            if set
                .values()
                .iter()
                .any(|value| matches!(value.value(), LiteralValue::Null))
            {
                ValueDomain::Set(set)
            } else {
                let mut values = set.values().to_vec();
                values.push(null);
                ValueDomain::set(SetMode::Exclude, values)
            }
        }
        ValueDomain::Unbounded => ValueDomain::set(SetMode::Exclude, vec![null]),
        // Ranges, empty and unknown domains already exclude or cannot
        // represent a NULL removal.
        other => other,
    }
}

/// The exact domain containing only SQL NULL.
fn null_only_domain() -> ValueDomain {
    ValueDomain::set(SetMode::Include, vec![null_literal()])
}

fn null_literal() -> LiteralExpression {
    LiteralExpression::new(LiteralType::Null, LiteralValue::Null)
}

pub(super) fn boolean_domain() -> ValueDomain {
    ValueDomain::set(
        SetMode::Include,
        vec![
            LiteralExpression::new(LiteralType::Boolean, LiteralValue::Boolean(false)),
            LiteralExpression::new(LiteralType::Boolean, LiteralValue::Boolean(true)),
        ],
    )
}

pub(super) fn integer_lower_bound_domain(value: i128) -> ValueDomain {
    ValueDomain::ranges(vec![ValueRange::new(
        Some(Bound::new(integer_literal(value), true)),
        None,
    )])
}

pub(super) fn integer_literal(value: i128) -> LiteralExpression {
    LiteralExpression::new(
        LiteralType::Integer,
        LiteralValue::Number(value.to_string()),
    )
}

pub(super) fn singleton_integer(domain: &ValueDomain) -> Option<i128> {
    let ValueDomain::Set(set) = domain else {
        return None;
    };
    if set.mode() != SetMode::Include {
        return None;
    }
    let [literal] = set.values() else {
        return None;
    };
    if literal.literal_type() != LiteralType::Integer {
        return None;
    }
    let LiteralValue::Number(value) = literal.value() else {
        return None;
    };
    value.parse().ok()
}

fn explicit_signed_integer_width(expression: &Expression) -> Option<SignedIntegerWidth> {
    match expression {
        Expression::SignedIntegerCast(cast) => Some(cast.target_width()),
        Expression::Unary(unary) => explicit_signed_integer_width(unary.operand()),
        _ => None,
    }
}

pub(super) fn derive_unary_output_domain(unary: &UnaryExpression) -> ValueDomain {
    let operand = derive_output_domain(unary.operand());
    match unary.operator() {
        UnaryOperator::Plus => operand,
        UnaryOperator::Minus => exact_decimal_unary_domain(unary).unwrap_or_else(|| {
            let width = explicit_signed_integer_width(unary.operand())
                .unwrap_or(SignedIntegerWidth::Bits32);
            singleton_integer(&operand)
                .filter(|value| width.fits(*value))
                .and_then(i128::checked_neg)
                .filter(|value| width.fits(*value))
                .map_or_else(
                    || ValueDomain::unknown("unary minus cannot be bounded safely"),
                    |value| ValueDomain::set(SetMode::Include, vec![integer_literal(value)]),
                )
        }),
        UnaryOperator::BitwiseNot => {
            ValueDomain::unknown("bitwise output domain is not bounded safely")
        }
    }
}

pub(super) fn derive_binary_output_domain(binary: &BinaryExpression) -> ValueDomain {
    if let Some(exact_decimal) = exact_decimal_binary_domain(binary) {
        return exact_decimal;
    }
    // Only certified integer operands can propagate a known SQL NULL result.
    // In particular do not turn NULL / 0 or untyped NULL coercions into an
    // exact value-domain proof.
    let null_literal = |expression: &Expression| {
        matches!(
            expression,
            Expression::Literal(literal) if literal.literal_type() == LiteralType::Null
        )
    };
    if matches!(
        binary.operator(),
        BinaryOperator::Add | BinaryOperator::Subtract | BinaryOperator::Multiply
    ) && ((null_literal(binary.left())
        && singleton_integer(&derive_output_domain(binary.right())).is_some())
        || (null_literal(binary.right())
            && singleton_integer(&derive_output_domain(binary.left())).is_some()))
    {
        return ValueDomain::set(
            SetMode::Include,
            vec![LiteralExpression::new(
                LiteralType::Null,
                LiteralValue::Null,
            )],
        );
    }
    let left = singleton_integer(&derive_output_domain(binary.left()));
    let right = singleton_integer(&derive_output_domain(binary.right()));
    let (Some(left), Some(right)) = (left, right) else {
        return ValueDomain::unknown(format!(
            "arithmetic {} on {} and {} requires safely bounded, typed operands",
            binary.operator().as_str(),
            crate::protocol::expression_residual_label(binary.left()),
            crate::protocol::expression_residual_label(binary.right())
        ));
    };
    let left_width = explicit_signed_integer_width(binary.left());
    let right_width = explicit_signed_integer_width(binary.right());
    let result_width = match (left_width, right_width) {
        (Some(left), Some(right)) => left.min(right),
        (Some(width), None) | (None, Some(width)) => width,
        // Portable implicit integer literal arithmetic is limited to the
        // narrowest conventional SQL integer width. Wider results require an
        // explicit cast instead of assuming dialect-specific promotion.
        (None, None) => SignedIntegerWidth::Bits32,
    };

    let value = match binary.operator() {
        BinaryOperator::Add => left.checked_add(right),
        BinaryOperator::Subtract => left.checked_sub(right),
        BinaryOperator::Multiply => left.checked_mul(right),
        // SQL integer division may return a decimal/floating result in
        // some dialects and a truncated integer in others. Do not silently
        // encode Rust integer division as a portable SQL result domain.
        BinaryOperator::Divide => None,
        // Modulo by +1 has an exact zero result for every signed integer,
        // with no divide-by-zero or MIN / -1 edge. Other remainder signs,
        // argument coercions and zero divisors are not universally attested.
        BinaryOperator::Modulo if right == 1 => Some(0),
        BinaryOperator::Modulo => None,
        BinaryOperator::StringConcat
        | BinaryOperator::BitwiseAnd
        | BinaryOperator::BitwiseOr
        | BinaryOperator::BitwiseXor => None,
    };

    // Literal calculations with implicit arithmetic widening, or
    // dialect-dependent division and remainder laws, are not portable exact
    // integer domains.
    value
        .filter(|value| {
            result_width.fits(left)
                && result_width.fits(right)
                && result_width.fits(*value)
        })
        .map_or_else(
            || {
                ValueDomain::unknown(format!(
                    "arithmetic {} on {} and {} requires attested result width, zero-divisor and rounding laws",
                    binary.operator().as_str(),
                    crate::protocol::expression_residual_label(binary.left()),
                    crate::protocol::expression_residual_label(binary.right())
                ))
            },
            |value| ValueDomain::set(SetMode::Include, vec![integer_literal(value)]),
        )
}

pub(super) fn refine_output_domains_from_predicate(columns: &mut [OutputColumn], predicate: &Expr) {
    for column in columns {
        if let Some(refinement) = output_alias_domain(predicate, column.name()) {
            let domain = intersect_domains(column.domain(), &refinement);
            *column = column.clone().with_domain(domain);
        }
    }
}

pub(super) fn output_alias_domain(expression: &Expr, alias: &str) -> Option<ValueDomain> {
    match expression {
        Expr::Nested(inner) => output_alias_domain(inner, alias),
        Expr::BinaryOp {
            left,
            op: SqlBinaryOperator::And,
            right,
        } => match (
            output_alias_domain(left, alias),
            output_alias_domain(right, alias),
        ) {
            (Some(left), Some(right)) => Some(intersect_domains(&left, &right)),
            (Some(domain), None) | (None, Some(domain)) => Some(domain),
            (None, None) => None,
        },
        Expr::BinaryOp {
            left,
            op: SqlBinaryOperator::Or,
            right,
        } => match (
            output_alias_domain(left, alias),
            output_alias_domain(right, alias),
        ) {
            (Some(left), Some(right)) => Some(union_domains(&left, &right)),
            _ => None,
        },
        Expr::BinaryOp { left, op, right } => {
            let operator = comparison_operator(op)?;
            if expression_is_alias(left, alias) {
                literal_domain_for_comparison(right, operator)
            } else if expression_is_alias(right, alias) {
                literal_domain_for_comparison(left, operator.reversed())
            } else {
                None
            }
        }
        Expr::Between {
            expr,
            negated: false,
            low,
            high,
        } if expression_is_alias(expr, alias) => {
            let low = literal_expression(low)?;
            let high = literal_expression(high)?;
            Some(ValueDomain::ranges(vec![ValueRange::new(
                Some(Bound::new(low, true)),
                Some(Bound::new(high, true)),
            )]))
        }
        Expr::InList {
            expr,
            list,
            negated,
        } if expression_is_alias(expr, alias) => {
            let values = list
                .iter()
                .map(literal_expression)
                .collect::<Option<Vec<_>>>()?;
            Some(ValueDomain::set(
                if *negated {
                    SetMode::Exclude
                } else {
                    SetMode::Include
                },
                values,
            ))
        }
        _ => None,
    }
}

pub(super) fn expression_is_alias(expression: &Expr, alias: &str) -> bool {
    matches!(expression, Expr::Identifier(identifier) if identifier.value == alias)
}

pub(super) fn literal_expression(expression: &Expr) -> Option<LiteralExpression> {
    let mut diagnostics = Vec::new();
    match analyze_expression_with_windows(expression, &[], &mut diagnostics) {
        Expression::Literal(literal) => Some(literal),
        _ => None,
    }
}

pub(super) fn literal_domain_for_comparison(
    expression: &Expr,
    operator: ComparisonOperator,
) -> Option<ValueDomain> {
    let literal = literal_expression(expression)?;
    match operator {
        ComparisonOperator::Eq => Some(ValueDomain::set(SetMode::Include, vec![literal])),
        ComparisonOperator::Neq => Some(ValueDomain::set(SetMode::Exclude, vec![literal])),
        ComparisonOperator::Gt => Some(ValueDomain::ranges(vec![ValueRange::new(
            Some(Bound::new(literal, false)),
            None,
        )])),
        ComparisonOperator::Gte => Some(ValueDomain::ranges(vec![ValueRange::new(
            Some(Bound::new(literal, true)),
            None,
        )])),
        ComparisonOperator::Lt => Some(ValueDomain::ranges(vec![ValueRange::new(
            None,
            Some(Bound::new(literal, false)),
        )])),
        ComparisonOperator::Lte => Some(ValueDomain::ranges(vec![ValueRange::new(
            None,
            Some(Bound::new(literal, true)),
        )])),
        ComparisonOperator::IsDistinctFrom | ComparisonOperator::IsNotDistinctFrom => None,
    }
}
