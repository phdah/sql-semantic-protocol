//! Constructive rejection alternatives with provenance (TASK-170).
//!
//! One exact closed-world physical terminal is decomposed into its structural
//! predicate leaves. Each leaf is assigned a SQL truth outcome, and a complete
//! joint row sample must make the canonical predicate tree evaluate to the
//! declared `FALSE` or `UNKNOWN` goal. Alternatives are never taken from a
//! single falsified arm of a disjunction, and no candidate is fabricated when
//! the type region or the predicate is unproved.
//!
//! This is an opt-in evidence sidecar over the TASK-169 terminal vectors; the
//! protocol root, its schema and `PROTOCOL_VERSION` are unchanged.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::boolean_witness::{
    negated_comparison_operator, BooleanRowConstraint, SignedIntegerEvidence, SqlTruth,
};
use crate::constraints::{ConstraintEnforcement, RelationConstraint};
use crate::domain::comparison_domain;
use crate::outcome_goals::OutcomeGoal;
use crate::protocol::{
    ColumnDomain, ColumnRef, ComparisonOperator, LiteralExpression, LiteralType, LiteralValue,
    SetMode, ValueDomain, ValueRange,
};

/// Stable machine-readable reasons emitted by the rejection-alternatives plan.
mod reason {
    pub(super) const SCHEMA_MISSING: &str = "terminal_source_schema_missing";
    pub(super) const PREDICATE_TOO_WIDE: &str = "alternative_predicate_too_wide";
    pub(super) const REPEATED_COLUMN: &str = "alternative_repeated_predicate_column";
    pub(super) const LEAF_NOT_COLUMN_LITERAL_COMPARISON: &str =
        "alternative_leaf_not_column_literal_comparison";
    pub(super) const COLUMN_CONSTRAINT_UNPROVEN: &str = "alternative_column_constraint_unproven";
    pub(super) const COLUMN_DOES_NOT_ADMIT_NULL: &str = "column_does_not_admit_null";
    pub(super) const TWO_VALUED_NO_UNKNOWN: &str = "two_valued_predicate_has_no_unknown";
    pub(super) const INTEGER_REGION_EMPTY: &str = "integer_region_empty_under_type_bounds";
    pub(super) const INTEGER_BOUNDS_MISSING: &str = "alternative_integer_bounds_missing";
    pub(super) const SAMPLE_INCOMPLETE: &str = "alternative_sample_incomplete";
    pub(super) const SAMPLE_CONTRADICTS_TREE: &str =
        "alternative_sample_contradicts_canonical_tree";
}

/// One terminal's typed rejection alternatives or a traceable boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhysicalRejectionAlternativesProof {
    /// Every exact terminal carries its enumerated alternatives.
    Exact(PhysicalRejectionAlternatives),
    /// A complete source proves the requested rows cannot be realized.
    Impossible {
        /// Stable machine-readable reason.
        reason: String,
        /// Terminal identity for a per-terminal boundary, or `None` when the
        /// underlying TASK-169 vector plan itself is impossible.
        terminal_id: Option<String>,
    },
    /// Missing or unproved semantics prevent a fabricated alternative.
    Residual {
        /// Stable machine-readable reason.
        reason: String,
        /// Terminal identity for a per-terminal boundary, or `None` when the
        /// underlying TASK-169 vector plan itself is residual.
        terminal_id: Option<String>,
    },
}

/// One closed-world snapshot and every terminal's constructive rejections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalRejectionAlternatives {
    snapshot: PhysicalWriteState,
    terminals: Vec<TerminalRejectionAlternatives>,
}

impl PhysicalRejectionAlternatives {
    /// The single complete physical source snapshot used for every terminal.
    pub fn snapshot(&self) -> &PhysicalWriteState {
        &self.snapshot
    }

    /// Terminal alternatives, sorted by `terminal_id`.
    pub fn terminals(&self) -> &[TerminalRejectionAlternatives] {
        &self.terminals
    }
}

/// One terminal's complete rejection-alternative enumeration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalRejectionAlternatives {
    terminal_id: String,
    predicate_id: String,
    source_relation: String,
    requested_rows: u64,
    present_rows: u64,
    availability: TerminalAvailability,
    referenced_source_columns: Vec<ColumnRef>,
    source_domains: Vec<ColumnDomain>,
    output_columns: Vec<String>,
    output_domains: Vec<ColumnDomain>,
    alternatives: Vec<RejectingAlternative>,
    impossible_outcomes: Vec<ImpossibleLeafOutcome>,
}

impl TerminalRejectionAlternatives {
    /// Canonical terminal layer identity.
    pub fn terminal_id(&self) -> &str {
        &self.terminal_id
    }

    /// Stable local identity of the terminal's WHERE predicate tree.
    pub fn predicate_id(&self) -> &str {
        &self.predicate_id
    }

    /// The one physical source relation shared by every terminal.
    pub fn source_relation(&self) -> &str {
        &self.source_relation
    }

    /// Exact requested terminal output rows, copied from TASK-169.
    pub fn requested_rows(&self) -> u64 {
        self.requested_rows
    }

    /// Source occurrences whose predicate tree evaluates to TRUE, copied from TASK-169.
    pub fn present_rows(&self) -> u64 {
        self.present_rows
    }

    /// Present or proven-absent classification, copied from TASK-169.
    pub fn availability(&self) -> &TerminalAvailability {
        &self.availability
    }

    /// Qualified source columns referenced by the complete predicate tree.
    pub fn referenced_source_columns(&self) -> &[ColumnRef] {
        &self.referenced_source_columns
    }

    /// Domains derived for the referenced source columns by the analysis layer.
    pub fn source_domains(&self) -> &[ColumnDomain] {
        &self.source_domains
    }

    /// Output column names in SELECT-list order.
    pub fn output_columns(&self) -> &[String] {
        &self.output_columns
    }

    /// Exact domains of the complete realized terminal output rows.
    pub fn output_domains(&self) -> &[ColumnDomain] {
        &self.output_domains
    }

    /// Feasible rejecting alternatives, sorted by goal then `alternative_id`.
    pub fn alternatives(&self) -> &[RejectingAlternative] {
        &self.alternatives
    }

    /// Structurally possible but impossible leaf outcomes with a stable reason.
    pub fn impossible_outcomes(&self) -> &[ImpossibleLeafOutcome] {
        &self.impossible_outcomes
    }
}

/// The SQL rejection goal a complete row must produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RejectionGoal {
    /// The complete predicate tree evaluates to SQL FALSE.
    False,
    /// The complete predicate tree evaluates to SQL UNKNOWN.
    Unknown,
}

impl RejectionGoal {
    /// Stable protocol spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::False => "false",
            Self::Unknown => "unknown",
        }
    }
}

/// The SQL truth assigned to one structural predicate leaf.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RejectionLeafOutcome {
    /// The leaf evaluates to SQL TRUE.
    True,
    /// The leaf evaluates to SQL FALSE.
    False,
    /// The leaf evaluates to SQL UNKNOWN.
    Unknown,
}

impl RejectionLeafOutcome {
    /// Stable protocol spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::True => "true",
            Self::False => "false",
            Self::Unknown => "unknown",
        }
    }

    fn as_sql_truth(self) -> SqlTruth {
        match self {
            Self::True => SqlTruth::True,
            Self::False => SqlTruth::False,
            Self::Unknown => SqlTruth::Unknown,
        }
    }
}

/// One leaf's concrete comparison or NULL-test requirement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RejectionRequirementCondition {
    /// Compare the leaf column against a signed integer literal.
    Comparison {
        /// SQL comparison operator for this outcome region.
        operator: ComparisonOperator,
        /// Signed integer literal.
        literal: i64,
    },
    /// Test the leaf column for SQL NULL or NOT NULL.
    NullTest {
        /// Whether the test is IS NOT NULL.
        negated: bool,
    },
}

/// One leaf assignment that the complete sample must satisfy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectionRequirement {
    leaf_path: String,
    column: ColumnRef,
    outcome: RejectionLeafOutcome,
    condition: RejectionRequirementCondition,
}

impl RejectionRequirement {
    /// Deterministic pre-order path of the structural leaf.
    pub fn leaf_path(&self) -> &str {
        &self.leaf_path
    }

    /// Qualified source column constrained by this leaf.
    pub fn column(&self) -> &ColumnRef {
        &self.column
    }

    /// The leaf's declared SQL truth outcome.
    pub fn outcome(&self) -> RejectionLeafOutcome {
        self.outcome
    }

    /// The concrete condition implementing this outcome.
    pub fn condition(&self) -> &RejectionRequirementCondition {
        &self.condition
    }
}

/// One feasible complete row that the canonical predicate tree rejects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectingAlternative {
    alternative_id: String,
    goal: RejectionGoal,
    requirements: Vec<RejectionRequirement>,
    sample_values: BTreeMap<ColumnRef, LiteralValue>,
    sample_truth: RejectionGoal,
}

impl RejectingAlternative {
    /// Stable identity `{goal}/{column}={outcome};...` in canonical pre-order.
    pub fn alternative_id(&self) -> &str {
        &self.alternative_id
    }

    /// The complete-tree rejection goal.
    pub fn goal(&self) -> RejectionGoal {
        self.goal
    }

    /// One requirement per structural leaf, in pre-order.
    pub fn requirements(&self) -> &[RejectionRequirement] {
        &self.requirements
    }

    /// Complete joint sample row over every referenced source column.
    pub fn sample_values(&self) -> &BTreeMap<ColumnRef, LiteralValue> {
        &self.sample_values
    }

    /// Truth the canonical tree evaluates to for `sample_values`.
    pub fn sample_truth(&self) -> RejectionGoal {
        self.sample_truth
    }
}

/// One structural leaf outcome that cannot be realized on the attested type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImpossibleLeafOutcome {
    leaf_path: String,
    column: ColumnRef,
    outcome: RejectionLeafOutcome,
    reason: String,
}

impl ImpossibleLeafOutcome {
    /// Deterministic pre-order path of the structural leaf.
    pub fn leaf_path(&self) -> &str {
        &self.leaf_path
    }

    /// Qualified source column.
    pub fn column(&self) -> &ColumnRef {
        &self.column
    }

    /// The impossible leaf outcome.
    pub fn outcome(&self) -> RejectionLeafOutcome {
        self.outcome
    }

    /// Stable machine-readable reason.
    pub fn reason(&self) -> &str {
        &self.reason
    }
}

/// A structural predicate leaf with its deterministic position.
struct Leaf {
    path: String,
    column: ColumnRef,
    condition: LeafCondition,
}

enum LeafCondition {
    Comparison {
        operator: ComparisonOperator,
        literal: i64,
    },
    NullTest {
        negated: bool,
    },
}

impl Leaf {
    fn as_constraint(&self) -> BooleanRowConstraint {
        match self.condition {
            LeafCondition::Comparison { operator, literal } => {
                BooleanRowConstraint::IntegerComparison {
                    column: self.column.clone(),
                    operator,
                    literal,
                }
            }
            LeafCondition::NullTest { negated } => BooleanRowConstraint::NullTest {
                column: self.column.clone(),
                negated,
            },
        }
    }
}

/// One feasible outcome of a leaf with its sample value.
struct LeafOutcome {
    outcome: RejectionLeafOutcome,
    condition: RejectionRequirementCondition,
    sample: LiteralValue,
}

/// One enumerated tuple awaiting the minimal non-TRUE set filter.
struct Candidate {
    goal: RejectionGoal,
    alternative: RejectingAlternative,
    non_true_leaves: BTreeSet<usize>,
}

fn residual(
    terminal_id: Option<String>,
    reason: impl Into<String>,
) -> PhysicalRejectionAlternativesProof {
    PhysicalRejectionAlternativesProof::Residual {
        reason: reason.into(),
        terminal_id,
    }
}

fn collect_leaves(
    condition: &BooleanRowConstraint,
    path: &str,
    output: &mut Vec<Leaf>,
) -> Result<(), &'static str> {
    match condition {
        BooleanRowConstraint::All(operands) | BooleanRowConstraint::Any(operands) => {
            let kind = if matches!(condition, BooleanRowConstraint::All(_)) {
                "all"
            } else {
                "any"
            };
            for (index, operand) in operands.iter().enumerate() {
                collect_leaves(operand, &format!("{path}.{kind}[{index}]"), output)?;
            }
            Ok(())
        }
        BooleanRowConstraint::IntegerComparison {
            column,
            operator,
            literal,
        } => {
            output.push(Leaf {
                path: path.to_string(),
                column: column.clone(),
                condition: LeafCondition::Comparison {
                    operator: *operator,
                    literal: *literal,
                },
            });
            Ok(())
        }
        BooleanRowConstraint::NullTest { column, negated } => {
            output.push(Leaf {
                path: path.to_string(),
                column: column.clone(),
                condition: LeafCondition::NullTest { negated: *negated },
            });
            Ok(())
        }
        _ => Err(reason::LEAF_NOT_COLUMN_LITERAL_COMPARISON),
    }
}

fn two_valued(operator: ComparisonOperator) -> bool {
    matches!(
        operator,
        ComparisonOperator::IsDistinctFrom | ComparisonOperator::IsNotDistinctFrom
    )
}

fn integer_literal(value: i64) -> LiteralExpression {
    LiteralExpression::new(
        LiteralType::Integer,
        LiteralValue::Number(value.to_string()),
    )
}

fn literal_integer(value: &LiteralValue) -> Option<i128> {
    match value {
        LiteralValue::Number(text) => text.parse::<i64>().ok().map(i128::from),
        _ => None,
    }
}

fn clamp(value: i128, bounds: SignedIntegerEvidence) -> i128 {
    value.clamp(bounds.minimum, bounds.maximum)
}

fn within(value: i128, bounds: SignedIntegerEvidence) -> bool {
    (bounds.minimum..=bounds.maximum).contains(&value)
}

fn bound_allows(value: i128, bound: &crate::protocol::Bound) -> bool {
    let Some(limit) = literal_integer(bound.value().value()) else {
        return false;
    };
    if bound.inclusive() {
        value >= limit
    } else {
        value > limit
    }
}

fn range_allows(range: &ValueRange, value: i128) -> bool {
    let lower_ok = match range.lower() {
        Some(bound) => bound_allows(value, bound),
        None => true,
    };
    let upper_ok = match range.upper() {
        Some(bound) => {
            let Some(limit) = literal_integer(bound.value().value()) else {
                return false;
            };
            if bound.inclusive() {
                value <= limit
            } else {
                value < limit
            }
        }
        None => true,
    };
    lower_ok && upper_ok
}

/// Deterministic integer representative of one comparison region.
enum SampleChoice {
    Value(i128),
    Empty,
    Missing,
}

fn sample_range(range: &ValueRange, bounds: SignedIntegerEvidence) -> Option<i128> {
    let candidate = if let Some(lower) = range.lower() {
        let limit = literal_integer(lower.value().value())?;
        if lower.inclusive() {
            limit
        } else {
            limit.checked_add(1)?
        }
    } else if let Some(upper) = range.upper() {
        let limit = literal_integer(upper.value().value())?;
        if upper.inclusive() {
            limit
        } else {
            limit.checked_sub(1)?
        }
    } else {
        clamp(0, bounds)
    };
    (within(candidate, bounds) && range_allows(range, candidate)).then_some(candidate)
}

fn sample_integer(domain: &ValueDomain, bounds: SignedIntegerEvidence) -> SampleChoice {
    match domain {
        ValueDomain::Empty => SampleChoice::Empty,
        ValueDomain::Unbounded => SampleChoice::Value(clamp(0, bounds)),
        ValueDomain::Ranges(ranges) => {
            for range in ranges.ranges() {
                if let Some(value) = sample_range(range, bounds) {
                    return SampleChoice::Value(value);
                }
            }
            SampleChoice::Empty
        }
        ValueDomain::Set(set) => match set.mode() {
            SetMode::Include => {
                for literal in set.values() {
                    let Some(value) = literal_integer(literal.value()) else {
                        continue;
                    };
                    if within(value, bounds) {
                        return SampleChoice::Value(value);
                    }
                }
                SampleChoice::Empty
            }
            SetMode::Exclude => {
                let excluded = set
                    .values()
                    .iter()
                    .filter_map(|literal| literal_integer(literal.value()))
                    .collect::<BTreeSet<_>>();
                let start = clamp(0, bounds);
                let reach = i128::try_from(excluded.len())
                    .unwrap_or(i128::MAX)
                    .saturating_add(1);
                for offset in 0..=reach {
                    for candidate in [start.saturating_add(offset), start.saturating_sub(offset)] {
                        if within(candidate, bounds) && !excluded.contains(&candidate) {
                            return SampleChoice::Value(candidate);
                        }
                    }
                }
                SampleChoice::Empty
            }
        },
        ValueDomain::Unknown(_) => SampleChoice::Missing,
    }
}

fn number_literal(value: i128) -> Option<LiteralValue> {
    i64::try_from(value)
        .ok()
        .map(|value| LiteralValue::Number(value.to_string()))
}

fn leaf_outcomes(
    leaf: &Leaf,
    admits_null: bool,
    bounds: Option<SignedIntegerEvidence>,
    impossible: &mut Vec<ImpossibleLeafOutcome>,
) -> Result<Vec<LeafOutcome>, &'static str> {
    let mut outcomes = Vec::new();
    match leaf.condition {
        LeafCondition::Comparison { operator, literal } => {
            let Some(bounds) = bounds else {
                return Err(reason::INTEGER_BOUNDS_MISSING);
            };
            push_comparison_outcome(
                &mut outcomes,
                leaf,
                RejectionLeafOutcome::True,
                RejectionRequirementCondition::Comparison { operator, literal },
                comparison_domain(operator, &integer_literal(literal)),
                bounds,
                impossible,
            )?;
            let negated = negated_comparison_operator(operator);
            push_comparison_outcome(
                &mut outcomes,
                leaf,
                RejectionLeafOutcome::False,
                RejectionRequirementCondition::Comparison {
                    operator: negated,
                    literal,
                },
                comparison_domain(negated, &integer_literal(literal)),
                bounds,
                impossible,
            )?;
            if two_valued(operator) {
                impossible.push(ImpossibleLeafOutcome {
                    leaf_path: leaf.path.clone(),
                    column: leaf.column.clone(),
                    outcome: RejectionLeafOutcome::Unknown,
                    reason: reason::TWO_VALUED_NO_UNKNOWN.to_string(),
                });
            } else if admits_null {
                outcomes.push(LeafOutcome {
                    outcome: RejectionLeafOutcome::Unknown,
                    condition: RejectionRequirementCondition::NullTest { negated: false },
                    sample: LiteralValue::Null,
                });
            } else {
                impossible.push(ImpossibleLeafOutcome {
                    leaf_path: leaf.path.clone(),
                    column: leaf.column.clone(),
                    outcome: RejectionLeafOutcome::Unknown,
                    reason: reason::COLUMN_DOES_NOT_ADMIT_NULL.to_string(),
                });
            }
        }
        LeafCondition::NullTest { negated } => {
            // The TRUE region of a NULL test is the test itself; the FALSE
            // region is its complement. Neither region admits UNKNOWN.
            let evidence = LeafEvidence {
                admits_null,
                bounds,
            };
            push_null_test_outcome(
                &mut outcomes,
                leaf,
                RejectionLeafOutcome::True,
                RejectionRequirementCondition::NullTest { negated },
                !negated,
                evidence,
                impossible,
            )?;
            push_null_test_outcome(
                &mut outcomes,
                leaf,
                RejectionLeafOutcome::False,
                RejectionRequirementCondition::NullTest { negated: !negated },
                negated,
                evidence,
                impossible,
            )?;
            impossible.push(ImpossibleLeafOutcome {
                leaf_path: leaf.path.clone(),
                column: leaf.column.clone(),
                outcome: RejectionLeafOutcome::Unknown,
                reason: reason::TWO_VALUED_NO_UNKNOWN.to_string(),
            });
        }
    }
    Ok(outcomes)
}

fn push_comparison_outcome(
    outcomes: &mut Vec<LeafOutcome>,
    leaf: &Leaf,
    outcome: RejectionLeafOutcome,
    condition: RejectionRequirementCondition,
    domain: ValueDomain,
    bounds: SignedIntegerEvidence,
    impossible: &mut Vec<ImpossibleLeafOutcome>,
) -> Result<(), &'static str> {
    match sample_integer(&domain, bounds) {
        SampleChoice::Value(value) => {
            let Some(sample) = number_literal(value) else {
                return Err(reason::INTEGER_BOUNDS_MISSING);
            };
            outcomes.push(LeafOutcome {
                outcome,
                condition,
                sample,
            });
            Ok(())
        }
        SampleChoice::Empty => {
            impossible.push(ImpossibleLeafOutcome {
                leaf_path: leaf.path.clone(),
                column: leaf.column.clone(),
                outcome,
                reason: reason::INTEGER_REGION_EMPTY.to_string(),
            });
            Ok(())
        }
        SampleChoice::Missing => Err(reason::INTEGER_BOUNDS_MISSING),
    }
}

/// Type evidence shared by a leaf's outcome regions.
#[derive(Clone, Copy)]
struct LeafEvidence {
    admits_null: bool,
    bounds: Option<SignedIntegerEvidence>,
}

fn push_null_test_outcome(
    outcomes: &mut Vec<LeafOutcome>,
    leaf: &Leaf,
    outcome: RejectionLeafOutcome,
    condition: RejectionRequirementCondition,
    needs_null: bool,
    evidence: LeafEvidence,
    impossible: &mut Vec<ImpossibleLeafOutcome>,
) -> Result<(), &'static str> {
    let sample = if needs_null {
        if !evidence.admits_null {
            impossible.push(ImpossibleLeafOutcome {
                leaf_path: leaf.path.clone(),
                column: leaf.column.clone(),
                outcome,
                reason: reason::COLUMN_DOES_NOT_ADMIT_NULL.to_string(),
            });
            return Ok(());
        }
        LiteralValue::Null
    } else {
        let Some(bounds) = evidence.bounds else {
            return Err(reason::INTEGER_BOUNDS_MISSING);
        };
        let Some(sample) = number_literal(clamp(0, bounds)) else {
            return Err(reason::INTEGER_BOUNDS_MISSING);
        };
        sample
    };
    outcomes.push(LeafOutcome {
        outcome,
        condition,
        sample,
    });
    Ok(())
}

/// Enforced NOT NULL/PRIMARY KEY columns of one relation.
///
/// SQL columns admit NULL unless an enforced non-null constraint forbids it;
/// an explicit datatype alone is not a nullability claim. Every physical plan
/// shares this one interpretation of enforced non-nullness.
pub(super) fn enforced_not_null_columns(
    bundle: &AnalysisBundle,
    relation: &str,
) -> BTreeSet<ColumnRef> {
    bundle
        .relation_constraints()
        .iter()
        .filter(|set| set.relation() == relation)
        .flat_map(|set| set.constraints())
        .filter(|constraint| {
            matches!(
                constraint,
                RelationConstraint::PrimaryKey(_) | RelationConstraint::NotNull(_)
            )
        })
        .filter(|constraint| {
            constraint
                .evidence()
                .iter()
                .any(|evidence| evidence.enforcement() == ConstraintEnforcement::Enforced)
        })
        .flat_map(|constraint| {
            constraint
                .columns()
                .iter()
                .map(|name| ColumnRef::new(Some(relation.to_string()), name.clone()))
        })
        .collect()
}

fn column_admits_null(bundle: &AnalysisBundle, relation: &str, column: &ColumnRef) -> bool {
    !enforced_not_null_columns(bundle, relation)
        .iter()
        .any(|forced| forced.name() == column.name())
}

fn has_unproven_column_constraint(
    bundle: &AnalysisBundle,
    relation: &str,
    columns: &[ColumnRef],
) -> bool {
    bundle
        .relation_constraints()
        .iter()
        .filter(|set| set.relation() == relation)
        .flat_map(|set| set.constraints())
        .filter(|constraint| {
            matches!(
                constraint,
                RelationConstraint::AcceptedValues(_) | RelationConstraint::CheckComparison(_)
            )
        })
        .any(|constraint| {
            constraint
                .columns()
                .iter()
                .any(|name| columns.iter().any(|column| column.name() == name))
        })
}

fn alternative_id(
    goal: RejectionGoal,
    leaves: &[Leaf],
    requirements: &[RejectionRequirement],
) -> String {
    let parts = leaves
        .iter()
        .zip(requirements)
        .map(|(leaf, requirement)| {
            format!(
                "{}={}",
                leaf.column.qualified_name(),
                requirement.outcome.as_str()
            )
        })
        .collect::<Vec<_>>()
        .join(";");
    format!("{}/{parts}", goal.as_str())
}

/// Decompose one terminal into the bounded structural leaves that this plan can
/// enumerate, failing closed on every unsupported predicate shape.
fn terminal_leaves(
    bundle: &AnalysisBundle,
    summary: &PhysicalTerminalSummary,
) -> Result<Vec<Leaf>, &'static str> {
    let mut leaves = Vec::new();
    collect_leaves(summary.condition(), "root", &mut leaves)?;
    if leaves.len() > 4 {
        return Err(reason::PREDICATE_TOO_WIDE);
    }
    let mut distinct = BTreeSet::new();
    for leaf in &leaves {
        if !distinct.insert(leaf.column.clone()) {
            return Err(reason::REPEATED_COLUMN);
        }
    }
    let referenced = leaves
        .iter()
        .map(|leaf| leaf.column.clone())
        .collect::<Vec<_>>();
    if has_unproven_column_constraint(bundle, summary.source_relation(), &referenced) {
        return Err(reason::COLUMN_CONSTRAINT_UNPROVEN);
    }
    Ok(leaves)
}

/// Derive every feasible outcome region for the terminal's leaves.
fn terminal_leaf_outcomes(
    bundle: &AnalysisBundle,
    summary: &PhysicalTerminalSummary,
    leaves: &[Leaf],
) -> Result<(Vec<Vec<LeafOutcome>>, Vec<ImpossibleLeafOutcome>), &'static str> {
    let Some(schema) = bundle
        .source_schemas()
        .iter()
        .find(|schema| schema.relation() == summary.source_relation())
    else {
        return Err(reason::SCHEMA_MISSING);
    };
    let mut impossible_outcomes = Vec::new();
    let mut outcomes = Vec::with_capacity(leaves.len());
    for leaf in leaves {
        let admits_null = column_admits_null(bundle, summary.source_relation(), &leaf.column);
        let bounds = physical_integer_evidence(schema, &leaf.column);
        outcomes.push(leaf_outcomes(
            leaf,
            admits_null,
            bounds,
            &mut impossible_outcomes,
        )?);
    }
    Ok((outcomes, impossible_outcomes))
}

/// Enumerate complete joint assignments and keep those whose canonical tree
/// evaluates to FALSE or UNKNOWN.
fn enumerate_candidates(
    leaves: &[Leaf],
    outcomes: &[Vec<LeafOutcome>],
    condition: &BooleanRowConstraint,
) -> Result<Vec<Candidate>, &'static str> {
    let mut candidates = Vec::new();
    if outcomes.iter().any(|items| items.is_empty()) {
        return Ok(candidates);
    }
    let mut indices = vec![0usize; leaves.len()];
    'product: loop {
        let mut sample_values = BTreeMap::new();
        let mut requirements = Vec::with_capacity(leaves.len());
        for (index, choice) in indices.iter().enumerate() {
            let Some(outcome) = outcomes[index].get(*choice) else {
                return Err(reason::SAMPLE_INCOMPLETE);
            };
            sample_values.insert(leaves[index].column.clone(), outcome.sample.clone());
            requirements.push(RejectionRequirement {
                leaf_path: leaves[index].path.clone(),
                column: leaves[index].column.clone(),
                outcome: outcome.outcome,
                condition: outcome.condition.clone(),
            });
        }

        // Every leaf requirement must itself hold on the complete sample, and
        // the whole canonical tree must produce exactly one declared goal. A
        // mismatch is never silently kept.
        for (leaf, requirement) in leaves.iter().zip(&requirements) {
            let Some(truth) = leaf.as_constraint().evaluate_row(&sample_values) else {
                return Err(reason::SAMPLE_INCOMPLETE);
            };
            if truth != requirement.outcome.as_sql_truth() {
                return Err(reason::SAMPLE_CONTRADICTS_TREE);
            }
        }
        let Some(tree_truth) = condition.evaluate_row(&sample_values) else {
            return Err(reason::SAMPLE_INCOMPLETE);
        };
        let goal = match tree_truth {
            SqlTruth::False => Some(RejectionGoal::False),
            SqlTruth::Unknown => Some(RejectionGoal::Unknown),
            SqlTruth::True => None,
        };
        if let Some(goal) = goal {
            let non_true_leaves = requirements
                .iter()
                .enumerate()
                .filter(|(_, requirement)| requirement.outcome != RejectionLeafOutcome::True)
                .map(|(index, _)| index)
                .collect();
            candidates.push(Candidate {
                goal,
                alternative: RejectingAlternative {
                    alternative_id: alternative_id(goal, leaves, &requirements),
                    goal,
                    requirements,
                    sample_values,
                    sample_truth: goal,
                },
                non_true_leaves,
            });
        }

        // Odometer over the per-leaf outcome choices.
        let mut position = indices.len();
        loop {
            if position == 0 {
                break 'product;
            }
            position -= 1;
            indices[position] += 1;
            if indices[position] < outcomes[position].len() {
                break;
            }
            indices[position] = 0;
        }
    }
    Ok(candidates)
}

/// Keep only the minimal non-TRUE leaf sets per goal, then sort and dedupe.
fn minimal_alternatives(candidates: &[Candidate]) -> Vec<RejectingAlternative> {
    let mut kept = Vec::new();
    for goal in [RejectionGoal::False, RejectionGoal::Unknown] {
        let group = candidates
            .iter()
            .filter(|candidate| candidate.goal == goal)
            .collect::<Vec<_>>();
        let sets = group
            .iter()
            .map(|candidate| &candidate.non_true_leaves)
            .collect::<Vec<_>>();
        for candidate in group {
            let minimal = !sets.iter().any(|other| {
                other.len() < candidate.non_true_leaves.len()
                    && other.is_subset(&candidate.non_true_leaves)
            });
            if minimal {
                kept.push(candidate.alternative.clone());
            }
        }
    }
    kept.sort_by(|left, right| {
        left.goal
            .cmp(&right.goal)
            .then_with(|| left.alternative_id.cmp(&right.alternative_id))
    });
    kept.dedup_by(|left, right| {
        left.goal == right.goal && left.alternative_id == right.alternative_id
    });
    kept
}

fn terminal_alternatives(
    bundle: &AnalysisBundle,
    summary: &PhysicalTerminalSummary,
) -> Result<TerminalRejectionAlternatives, PhysicalRejectionAlternativesProof> {
    let terminal_id = summary.terminal_id().to_string();
    let fail = |reason: &'static str| PhysicalRejectionAlternativesProof::Residual {
        reason: reason.to_string(),
        terminal_id: Some(terminal_id.clone()),
    };

    let leaves = terminal_leaves(bundle, summary).map_err(fail)?;
    let (outcomes, impossible_outcomes) =
        terminal_leaf_outcomes(bundle, summary, &leaves).map_err(fail)?;
    let candidates = enumerate_candidates(&leaves, &outcomes, summary.condition()).map_err(fail)?;
    let alternatives = minimal_alternatives(&candidates);

    Ok(TerminalRejectionAlternatives {
        terminal_id: summary.terminal_id().to_string(),
        predicate_id: format!("{}/where", summary.terminal_id()),
        source_relation: summary.source_relation().to_string(),
        requested_rows: summary.requested_rows(),
        present_rows: summary.present_rows(),
        availability: summary.availability().clone(),
        referenced_source_columns: summary.referenced_source_columns().to_vec(),
        source_domains: summary.source_domains().to_vec(),
        output_columns: summary.output_columns().to_vec(),
        output_domains: summary.output_domains().to_vec(),
        alternatives,
        impossible_outcomes,
    })
}

/// Build every constructive rejection alternative for one closed-world source.
///
/// The TASK-169 per-terminal vector plan is evaluated first. Its `Impossible`
/// and `Residual` outcomes propagate with no terminal identity because they are
/// plan-level boundaries. Every exact terminal is then decomposed into at most
/// four distinct-column integer-comparison or NULL-test leaves; every feasible
/// complete sample must make the canonical predicate tree evaluate to FALSE or
/// UNKNOWN. Widened, repeated, column-to-column or constrained predicates fail
/// closed with a stable reason.
pub fn physical_rejection_alternatives_plan(
    bundle: &AnalysisBundle,
    goals: &[OutcomeGoal],
    snapshots: &[PhysicalWriteState],
) -> PhysicalRejectionAlternativesProof {
    let vectors = match physical_terminal_outcome_vectors_plan(bundle, goals, snapshots) {
        PhysicalTerminalOutcomeVectorProof::Exact(vectors) => vectors,
        PhysicalTerminalOutcomeVectorProof::Impossible { reason } => {
            return PhysicalRejectionAlternativesProof::Impossible {
                reason,
                terminal_id: None,
            }
        }
        PhysicalTerminalOutcomeVectorProof::Residual { reason } => return residual(None, reason),
    };
    let snapshot = vectors
        .sources()
        .first()
        .expect("the terminal vector plan returns exactly one closed-world snapshot");
    let mut terminals = Vec::with_capacity(vectors.terminals().len());
    for summary in vectors.terminals() {
        match terminal_alternatives(bundle, summary) {
            Ok(terminal) => terminals.push(terminal),
            Err(proof) => return proof,
        }
    }
    terminals.sort_by(|left, right| left.terminal_id.cmp(&right.terminal_id));
    PhysicalRejectionAlternativesProof::Exact(PhysicalRejectionAlternatives {
        snapshot: snapshot.clone(),
        terminals,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evidence() -> SignedIntegerEvidence {
        SignedIntegerEvidence {
            minimum: i128::from(i32::MIN),
            maximum: i128::from(i32::MAX),
        }
    }

    fn leaf(path: &str, column: &str, operator: ComparisonOperator, literal: i64) -> Leaf {
        Leaf {
            path: path.to_string(),
            column: ColumnRef::new(Some("t".to_string()), column.to_string()),
            condition: LeafCondition::Comparison { operator, literal },
        }
    }

    #[test]
    fn positive_region_picks_the_exclusive_lower_neighbour() {
        let domain = comparison_domain(ComparisonOperator::Gt, &integer_literal(0));
        assert!(matches!(
            sample_integer(&domain, evidence()),
            SampleChoice::Value(1)
        ));
    }

    #[test]
    fn negated_region_picks_the_inclusive_upper_bound() {
        let domain = comparison_domain(ComparisonOperator::Lte, &integer_literal(0));
        assert!(matches!(
            sample_integer(&domain, evidence()),
            SampleChoice::Value(0)
        ));
    }

    #[test]
    fn a_region_beyond_the_type_bounds_is_empty() {
        let domain = comparison_domain(
            ComparisonOperator::Gt,
            &integer_literal(i64::from(i32::MAX)),
        );
        assert!(matches!(
            sample_integer(&domain, evidence()),
            SampleChoice::Empty
        ));
    }

    #[test]
    fn an_unknown_domain_is_missing_not_empty() {
        let domain = ValueDomain::unknown("no bounds");
        assert!(matches!(
            sample_integer(&domain, evidence()),
            SampleChoice::Missing
        ));
    }

    #[test]
    fn an_empty_region_records_the_stable_impossible_reason() {
        let leaf = leaf("root.all[0]", "a", ComparisonOperator::Gt, 0);
        let mut outcomes = Vec::new();
        let mut impossible = Vec::new();
        push_comparison_outcome(
            &mut outcomes,
            &leaf,
            RejectionLeafOutcome::True,
            RejectionRequirementCondition::Comparison {
                operator: ComparisonOperator::Gt,
                literal: 0,
            },
            ValueDomain::Empty,
            evidence(),
            &mut impossible,
        )
        .unwrap();
        assert!(outcomes.is_empty());
        assert_eq!(impossible.len(), 1);
        assert_eq!(impossible[0].reason, reason::INTEGER_REGION_EMPTY);
    }

    #[test]
    fn null_test_has_no_unknown_region() {
        let leaf = Leaf {
            path: "root.all[0]".to_string(),
            column: ColumnRef::new(Some("t".to_string()), "a".to_string()),
            condition: LeafCondition::NullTest { negated: true },
        };
        let mut impossible = Vec::new();
        let outcomes = leaf_outcomes(&leaf, true, Some(evidence()), &mut impossible).unwrap();
        assert_eq!(outcomes.len(), 2);
        assert!(impossible.iter().any(|item| {
            item.outcome == RejectionLeafOutcome::Unknown
                && item.reason == reason::TWO_VALUED_NO_UNKNOWN
        }));
        assert!(outcomes.iter().any(|outcome| {
            outcome.outcome == RejectionLeafOutcome::True && outcome.sample != LiteralValue::Null
        }));
        assert!(outcomes.iter().any(|outcome| {
            outcome.outcome == RejectionLeafOutcome::False && outcome.sample == LiteralValue::Null
        }));
    }

    #[test]
    fn a_non_nullable_comparison_has_no_unknown_region() {
        let leaf = leaf("root.all[0]", "a", ComparisonOperator::Gt, 0);
        let mut impossible = Vec::new();
        let outcomes = leaf_outcomes(&leaf, false, Some(evidence()), &mut impossible).unwrap();
        assert_eq!(outcomes.len(), 2);
        assert!(impossible.iter().any(|item| {
            item.outcome == RejectionLeafOutcome::Unknown
                && item.reason == reason::COLUMN_DOES_NOT_ADMIT_NULL
        }));
    }

    #[test]
    fn non_column_literal_leaves_fail_closed() {
        let constraint = BooleanRowConstraint::IntegerColumnComparison {
            left: ColumnRef::new(Some("t".to_string()), "a".to_string()),
            operator: ComparisonOperator::Lt,
            right: ColumnRef::new(Some("t".to_string()), "b".to_string()),
        };
        let mut leaves = Vec::new();
        assert_eq!(
            collect_leaves(&constraint, "root", &mut leaves),
            Err(reason::LEAF_NOT_COLUMN_LITERAL_COMPARISON)
        );
    }

    #[test]
    fn minimal_non_true_sets_keep_only_the_smallest_explanations() {
        // AND: (F,T) and (T,F) are minimal; (F,F) and (F,U) are supersets.
        let sets = [
            BTreeSet::from([0usize]),
            BTreeSet::from([1usize]),
            BTreeSet::from([0usize, 1usize]),
        ];
        let minimal = |set: &BTreeSet<usize>| {
            !sets
                .iter()
                .any(|other| other.len() < set.len() && other.is_subset(set))
        };
        assert!(minimal(&sets[0]));
        assert!(minimal(&sets[1]));
        assert!(!minimal(&sets[2]));
    }
}
