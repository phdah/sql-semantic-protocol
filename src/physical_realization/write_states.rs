//! Exact ordered mutations over complete caller-controlled physical snapshots.
//!
//! The snapshots are proof inputs, not rows sampled from an open-world table.
//! The interpreter only executes parser-independent, row-local semantics; an
//! unknown expression, unsupported statement or schema obligation stops the
//! entire program before it can be advertised as a feasible physical state.

use std::collections::{BTreeMap, BTreeSet};

use crate::bundle::AnalysisBundle;
use crate::constraints::{ConstraintEnforcement, ConstraintValue, RelationConstraint};
use crate::data_type::DataType;
use crate::protocol::{
    BinaryOperator, ComparisonOperator, Expression, LiteralValue, MergeAction, MergeMatchKind,
    Predicate, ProtocolStatement, QueryStatement, UnaryOperator, WriteDefinitionMode, WriteKind,
    WriteLifecycleAction, WriteRowCounts,
};
use crate::relation::RelationSchema;

/// Stable physical source-row identity `"{relation}#{ordinal}"`.
///
/// Deliberately partial: pre-existing rank, page and aggregate-join producers
/// still format this identity directly. They stay outside this ticket's scope;
/// new producers should use this helper.
pub(crate) fn physical_row_id(relation: &str, ordinal: usize) -> String {
    format!("{relation}#{ordinal}")
}

/// All columns of one concrete physical row, including explicit SQL NULLs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalWriteRow {
    values: BTreeMap<String, LiteralValue>,
}

impl PhysicalWriteRow {
    /// Construct a row with named, nonempty column identities.
    pub fn new(values: BTreeMap<String, LiteralValue>) -> Option<Self> {
        if values.keys().any(|name| name.trim().is_empty()) {
            None
        } else {
            Some(Self { values })
        }
    }

    /// Stable column-to-value map, without implicit defaults.
    pub fn values(&self) -> &BTreeMap<String, LiteralValue> {
        &self.values
    }
}

/// An exact closed-world column value domain, including SQL NULL and bag multiplicity.
///
/// Values are in first-occurrence row order. A domain with no values is
/// exactly empty, not an unbounded open-world approximation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalWriteColumnDomain {
    column: String,
    values: Vec<(LiteralValue, u64)>,
}

impl PhysicalWriteColumnDomain {
    /// Column name from the attested physical schema.
    pub fn column(&self) -> &str {
        &self.column
    }

    /// Exact frequency of each scalar value in the complete physical bag.
    pub fn values(&self) -> &[(LiteralValue, u64)] {
        &self.values
    }
}

/// An entire closed-world relation population, not an open-world row sample.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalWriteState {
    relation: String,
    rows: Vec<PhysicalWriteRow>,
}

impl PhysicalWriteState {
    /// Construct a physical population with a named relation.
    pub fn new(relation: impl Into<String>, rows: Vec<PhysicalWriteRow>) -> Option<Self> {
        let relation = relation.into();
        if relation.trim().is_empty() {
            None
        } else {
            Some(Self { relation, rows })
        }
    }

    /// Canonical physical relation identity.
    pub fn relation(&self) -> &str {
        &self.relation
    }

    /// Complete rows in deterministic caller-supplied order; duplicates remain distinct.
    pub fn rows(&self) -> &[PhysicalWriteRow] {
        &self.rows
    }

    /// Derive exact per-column domains from a complete schema-backed population.
    ///
    /// Returns None if the schema does not identify this relation or if any
    /// physical row is missing/exceeding the declared set of columns. This
    /// method does not replace datatype or constraint validation.
    pub fn exact_domains(&self, schema: &RelationSchema) -> Option<Vec<PhysicalWriteColumnDomain>> {
        if schema.relation() != self.relation {
            return None;
        }
        let mut domains = schema
            .columns()
            .iter()
            .map(|column| PhysicalWriteColumnDomain {
                column: column.name().to_string(),
                values: Vec::new(),
            })
            .collect::<Vec<_>>();
        for row in &self.rows {
            if row.values.len() != domains.len() {
                return None;
            }
            for domain in &mut domains {
                let value = row.values.get(&domain.column)?;
                if let Some((_, count)) = domain.values.iter_mut().find(|(v, _)| v == value) {
                    *count = count.checked_add(1)?;
                } else {
                    domain.values.push((value.clone(), 1));
                }
            }
        }
        Some(domains)
    }
}

/// Check complete physical row representations against the canonical datatype
/// validator. Transaction control never reimplements integer, decimal, text,
/// floating-point or temporal datatype bounds in a second proof engine.
pub(super) fn certified_source_row_types(
    state: &PhysicalWriteState,
    schema: &RelationSchema,
) -> bool {
    state.relation() == schema.relation()
        && state.exact_domains(schema).is_some()
        && state.rows().iter().all(|row| {
            schema.columns().iter().all(|column| {
                row.values()
                    .get(column.name())
                    .is_some_and(|value| validate_column_value(value, column).is_ok())
            })
        })
}

/// Caller-attested exact next allocation state for one database identity column.
///
/// Identity allocation is not inferred from maximum existing row values.
/// An application must supply the authoritative next value and step for the
/// complete execution window. Sequence caching, cycling, triggers and
/// transaction rollback are intentionally outside this exact contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalIdentitySequence {
    relation: String,
    column: String,
    next_value: i128,
    increment: i128,
}

impl PhysicalIdentitySequence {
    /// A nonempty relation/column identity and nonzero exact step.
    pub fn new(
        relation: impl Into<String>,
        column: impl Into<String>,
        next_value: i128,
        increment: i128,
    ) -> Option<Self> {
        let relation = relation.into();
        let column = column.into();
        if relation.trim().is_empty() || column.trim().is_empty() || increment == 0 {
            return None;
        }
        Some(Self {
            relation,
            column,
            next_value,
            increment,
        })
    }

    /// Canonical relation owning this database-managed column.
    pub fn relation(&self) -> &str {
        &self.relation
    }

    /// Canonical column identity.
    pub fn column(&self) -> &str {
        &self.column
    }

    /// Next database-produced integer in the attested sequence.
    pub fn next_value(&self) -> i128 {
        self.next_value
    }

    /// Attested nonzero allocation step.
    pub fn increment(&self) -> i128 {
        self.increment
    }

    fn allocate(&mut self) -> StateResult<LiteralValue> {
        let emitted = self.next_value;
        self.next_value = self
            .next_value
            .checked_add(self.increment)
            .ok_or_else(|| residual("identity sequence next-value overflow"))?;
        Ok(LiteralValue::Number(emitted.to_string()))
    }
}

/// Exact target state on either side of one committed SQL write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalWriteTransition {
    layer_id: String,
    kind: WriteKind,
    before: PhysicalWriteState,
    after: PhysicalWriteState,
    before_exists: bool,
    after_exists: bool,
    affected: WriteRowCounts,
    affected_target_ordinals: Vec<usize>,
    definition_source_row_ids: Vec<Vec<String>>,
    intermediate_states: Vec<PhysicalWriteState>,
    returning: Option<PhysicalWriteState>,
    returning_columns: Vec<String>,
    before_schema: Option<RelationSchema>,
    after_schema: Option<RelationSchema>,
}

impl PhysicalWriteTransition {
    /// Canonical layer responsible for this transition.
    pub fn layer_id(&self) -> &str {
        &self.layer_id
    }
    /// Parser-independent write kind.
    pub fn kind(&self) -> WriteKind {
        self.kind
    }
    /// Complete target population before executing this statement.
    pub fn before(&self) -> &PhysicalWriteState {
        &self.before
    }
    /// Complete target population after executing this statement.
    pub fn after(&self) -> &PhysicalWriteState {
        &self.after
    }
    /// Whether the relation existed before this transition (distinct from an empty bag).
    pub fn before_exists(&self) -> bool {
        self.before_exists
    }

    /// Whether the relation exists after this transition (false for DROP).
    pub fn after_exists(&self) -> bool {
        self.after_exists
    }

    /// Typed pre-transition schema for an ALTER TABLE column operation.
    pub fn before_schema(&self) -> Option<&RelationSchema> {
        self.before_schema.as_ref()
    }

    /// Typed post-transition schema for an exactly proved ALTER TABLE operation.
    pub fn after_schema(&self) -> Option<&RelationSchema> {
        self.after_schema.as_ref()
    }

    /// Exact logical action counts, not estimated source-row counts.
    pub fn affected(&self) -> WriteRowCounts {
        self.affected
    }

    /// Zero-based physical row-occurrence ordinals in this statement's
    /// complete target prestate selected by UPDATE/DELETE, including MERGE
    /// matched and BY SOURCE actions. Empty for inserts and definitions.
    /// These are prestate identities, never output ordinals.
    pub fn affected_target_ordinals(&self) -> &[usize] {
        &self.affected_target_ordinals
    }

    /// For CTAS and MATERIALIZED VIEW, the exact source-row occurrence IDs
    /// corresponding positionally to each produced physical target row.
    /// A schema-only CREATE has no such identities; these are never invented
    /// for logical VIEW definitions or DML.
    pub fn definition_source_row_ids(&self) -> &[Vec<String>] {
        &self.definition_source_row_ids
    }

    /// Complete local CTE materializations used for this write, never caller-supplied
    /// independent physical populations. Row order preserves source multiplicity.
    pub fn intermediate_states(&self) -> &[PhysicalWriteState] {
        &self.intermediate_states
    }

    /// Complete RETURNING projection of actual inserted/updated/deleted rows.
    /// None means the SQL statement has no supported RETURNING clause.
    pub fn returning(&self) -> Option<&PhysicalWriteState> {
        self.returning.as_ref()
    }

    /// Exact typed value frequencies of each returned column, including
    /// empty results, in the SQL RETURNING projection order.
    ///
    /// Uses the caller-attested target schema; never infers missing columns
    /// or coerces values from the statement's SELECT source.
    pub fn returning_exact_domains(
        &self,
        schema: &RelationSchema,
    ) -> Option<Vec<PhysicalWriteColumnDomain>> {
        let returned = self.returning.as_ref()?;
        if schema.relation() != returned.relation() {
            return None;
        }
        let columns = self
            .returning_columns
            .iter()
            .map(|name| {
                schema
                    .columns()
                    .iter()
                    .find(|column| column.name() == name)
                    .cloned()
            })
            .collect::<Option<Vec<_>>>()?;
        let projection = RelationSchema::new(returned.relation().to_string(), columns).ok()?;
        returned.exact_domains(&projection)
    }
}

/// Why an ordered source-state construction cannot yet be certified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalWriteStateGap {
    /// Physical input/target population was not supplied as a complete snapshot.
    MissingPopulation,
    /// Required typed schema evidence was not available.
    MissingSchema,
    /// Operator-local scalar, predicate, DML, or lifecycle proof is incomplete.
    UnprovedOperation,
    /// Authoritative physical uniqueness, nullability, default, or FK law is missing.
    UnprovedConstraint,
    /// Unsupported SQL, DDL, or transaction/session semantics.
    UnsupportedStatement,
    /// Source/target alias, multiplicity or shared relation identity is unresolved.
    UnresolvedSourceIdentity,
}

/// Result of interpreting a sequence against closed-world physical inputs.
///
/// Feasible carries every materialized intermediate target state. Impossible
/// requires an actual contradiction; insufficient evidence is always Residual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhysicalWriteStatePlan {
    /// Fully realized ordered writes and final source/target snapshots.
    Feasible {
        /// Committed transitions in SQL statement order.
        transitions: Vec<PhysicalWriteTransition>,
        /// Complete final physical populations in stable relation order.
        final_states: Vec<PhysicalWriteState>,
    },
    /// Concrete snapshots violate a necessary write invariant.
    Impossible {
        /// Layer at which a contradiction was proved, if applicable.
        layer_id: Option<String>,
        /// Explanation of the contradiction.
        reason: String,
    },
    /// The program contains an unproved expression, law or data prerequisite.
    Residual {
        /// Layer requiring further evidence, if applicable.
        layer_id: Option<String>,
        /// Canonical category of missing evidence.
        gap: PhysicalWriteStateGap,
        /// Explicit missing proof.
        reason: String,
    },
}

#[derive(Debug)]
pub(super) enum StateFailure {
    Impossible(String),
    Residual(PhysicalWriteStateGap, String),
}

type StateResult<T> = Result<T, StateFailure>;

fn residual(reason: impl Into<String>) -> StateFailure {
    residual_gap(PhysicalWriteStateGap::UnprovedOperation, reason)
}

fn residual_gap(gap: PhysicalWriteStateGap, reason: impl Into<String>) -> StateFailure {
    StateFailure::Residual(gap, reason.into())
}

fn impossible(reason: impl Into<String>) -> StateFailure {
    StateFailure::Impossible(reason.into())
}

/// Certify one entire physical source/target population without executing SQL.
///
/// This proof accepts closed-world snapshots from multiple physical relations
/// simultaneously, allowing cyclic foreign keys to be verified against the
/// same fixed population. It never infers rows that were not provided.
/// Unknown type, collation, constraint-enforcement or default laws are residual.
pub fn physical_closed_world_schema_plan(
    bundle: &AnalysisBundle,
    snapshots: &[PhysicalWriteState],
) -> PhysicalWriteStatePlan {
    physical_closed_world_schema_plan_with_nested(bundle, snapshots, &BTreeSet::new())
}

fn physical_closed_world_schema_plan_with_nested(
    bundle: &AnalysisBundle,
    snapshots: &[PhysicalWriteState],
    non_null_nested: &BTreeSet<(String, String)>,
) -> PhysicalWriteStatePlan {
    let mut states = BTreeMap::<String, PhysicalWriteState>::new();
    for state in snapshots {
        if states
            .insert(state.relation.clone(), state.clone())
            .is_some()
        {
            return PhysicalWriteStatePlan::Impossible {
                layer_id: None,
                reason: "duplicate complete physical source identity".to_string(),
            };
        }
        if let Err(error) = validate_state(bundle, state) {
            return failure(None, error);
        }
    }
    if let Err(error) =
        constraints::validate_all_constraints_with_nested(bundle, &states, non_null_nested)
    {
        return failure(None, error);
    }
    PhysicalWriteStatePlan::Feasible {
        transitions: Vec::new(),
        final_states: states.into_values().collect(),
    }
}

/// Execute supported, independently materialized writes against complete
/// physical source and target snapshots. The returned rows are *constructed*
/// from normalized protocol expressions without reparsing SQL.
///
/// All initial physical relations must have authoritative typed schema
/// evidence. Reads use the state after preceding writes, never independent
/// assignments to intermediate producers. Unsupported DDL, functions,
/// transactions, unknown comparisons and unverified constraints stay residual.
pub fn physical_ordered_write_state_plan(
    bundle: &AnalysisBundle,
    initial_states: &[PhysicalWriteState],
) -> PhysicalWriteStatePlan {
    physical_ordered_write_state_plan_with_identities(bundle, initial_states, &[])
}

/// Execute ordered SQL writes with exact, caller-attested identity sequence
/// states. The supplied next value and increment are assumptions of this
/// conditional proof, never inferred from existing rows or a SQL dialect name.
///
/// The ordinary write-state API remains residual for identity allocations.
pub fn physical_ordered_write_state_plan_with_identities(
    bundle: &AnalysisBundle,
    initial_states: &[PhysicalWriteState],
    sequences: &[PhysicalIdentitySequence],
) -> PhysicalWriteStatePlan {
    physical_ordered_write_state_plan_with_creation_evidence(
        bundle,
        initial_states,
        sequences,
        &BTreeSet::new(),
    )
}

/// Reuse canonical CREATE provenance from an earlier, individually proved
/// statement of the same transaction script. Never accept arbitrary external
/// schemas or physical bags as proof of an in-program CREATE.
pub(crate) fn physical_ordered_write_state_plan_with_creation_evidence(
    bundle: &AnalysisBundle,
    initial_states: &[PhysicalWriteState],
    sequences: &[PhysicalIdentitySequence],
    created_in_script: &BTreeSet<String>,
) -> PhysicalWriteStatePlan {
    if created_in_script
        .iter()
        .any(|name| !initial_states.iter().any(|state| state.relation() == name))
    {
        return failure(
            None,
            residual("CREATE provenance refers to a relation absent from the initial catalog"),
        );
    }
    let mut identity_sequences = BTreeMap::<(String, String), PhysicalIdentitySequence>::new();
    let mut identity_columns = BTreeSet::<(String, String)>::new();
    for sequence in sequences {
        let pair = (sequence.relation.clone(), sequence.column.clone());
        if identity_sequences
            .insert(pair.clone(), sequence.clone())
            .is_some()
        {
            return failure(None, impossible("duplicate controlled identity sequence"));
        }
        let attested = bundle.relation_constraints().iter().any(|set| {
            set.relation() == sequence.relation()
                && set.column_value_sources().iter().any(|source| {
                    source.column() == sequence.column()
                        && source.kind() == crate::column_sources::ColumnValueKind::Identity
                        && generated::authoritative(source)
                })
        });
        if !attested {
            return failure(
                None,
                residual_gap(
                    PhysicalWriteStateGap::UnprovedConstraint,
                    "identity sequence has no authoritative canonical column declaration",
                ),
            );
        }
        identity_columns.insert(pair);
    }
    let mut states = BTreeMap::<String, PhysicalWriteState>::new();
    for state in initial_states {
        if states
            .insert(state.relation.clone(), state.clone())
            .is_some()
        {
            return PhysicalWriteStatePlan::Impossible {
                layer_id: None,
                reason: "a physical relation has more than one initial population".to_string(),
            };
        }
        if let Err(error) = validate_state(bundle, state) {
            return failure(None, error);
        }
    }
    // An unsupported statement cannot disappear from a multi-statement
    // program simply because the bundle has no TransformationLayer for it.
    if bundle.inputs().iter().any(|input| {
        input
            .statements()
            .iter()
            .any(|statement| matches!(statement, ProtocolStatement::Unsupported(_)))
    }) {
        return PhysicalWriteStatePlan::Residual {
            layer_id: None,
            gap: PhysicalWriteStateGap::UnsupportedStatement,
            reason: "the program contains an unsupported SQL statement or DDL/transaction law"
                .to_string(),
        };
    }
    if let Err(error) = validate_ordered_constraints(bundle, &states, &identity_columns) {
        return failure(None, error);
    }
    let mut execution_bundle = bundle.clone();
    let mut executed_create = created_in_script.clone();
    let mut proven_absent = BTreeSet::<String>::new();
    let mut transitions = Vec::new();
    for layer in bundle.layers() {
        let query = bundle
            .inputs()
            .iter()
            .find(|input| input.id() == layer.input_id())
            .and_then(|input| input.statements().get(layer.statement_index()))
            .and_then(|statement| match statement {
                ProtocolStatement::Query(query) => Some(query),
                ProtocolStatement::Unsupported(_) => None,
            });
        let Some(kind) = layer.write_kind() else {
            // A standalone read does not mutate the bag, but a known DROP
            // invalidates its physical source. Ignoring that read would
            // falsely certify a script that the database cannot execute.
            if let Some(query) = query {
                if let Some(source) = query
                    .dependencies()
                    .iter()
                    .find(|source| proven_absent.contains(source.as_str()))
                {
                    return failure(
                        Some(layer.id()),
                        impossible(format!("SELECT references dropped relation {source}")),
                    );
                }
            }
            continue;
        };
        let Some(query) = query else {
            return failure(
                Some(layer.id()),
                residual("missing canonical write statement"),
            );
        };
        let Some(write) = query.write() else {
            return failure(
                Some(layer.id()),
                residual("missing normalized write operation"),
            );
        };
        let target = write.target();
        let before = states.get(target).cloned();
        let mut intermediate_states = Vec::new();
        let mut mutation_returning_rows = Vec::new();
        let mut affected_target_ordinals = Vec::new();
        let mut definition_source_row_ids = Vec::new();
        let mut before_schema = None;
        let mut after_schema = None;
        let mut after_exists = true;
        // A DROP invalidates the old table definition. Reusing the static
        // pre-analysis schema for a subsequent CREATE would silently mix
        // different generations; full generation-aware DDL is TASK-160.
        if kind == WriteKind::Definition && proven_absent.contains(target) {
            return failure(
                Some(layer.id()),
                residual_gap(
                    PhysicalWriteStateGap::UnprovedOperation,
                    "CREATE after DROP needs an independently ordered fresh schema and default declaration",
                ),
            );
        }
        let result = match kind {
            WriteKind::Lifecycle => {
                let action = write
                    .lifecycle_action()
                    .ok_or_else(|| residual("missing canonical lifecycle action"));
                match action {
                    Err(error) => Err(error),
                    Ok(action) => {
                        let schema = execution_bundle
                            .source_schemas()
                            .iter()
                            .find(|schema| schema.relation() == target);
                        let constrained =
                            has_unproved_physical_relation_constraints(&execution_bundle, target);
                        match lifecycle::lifecycle_transition(
                            action,
                            target,
                            lifecycle::LifecycleEvidence {
                                before: before.as_ref(),
                                schema,
                                states: &states,
                                created_here: executed_create.contains(target),
                                proven_absent: proven_absent.contains(target),
                                destination_absent: match action {
                                    WriteLifecycleAction::Rename { to } => {
                                        proven_absent.contains(to)
                                    }
                                    _ => false,
                                },
                                constrained,
                            },
                        ) {
                            Ok(outcome) => {
                                // DROP/TRUNCATE affect every physical occurrence, not
                                // just distinct row values. RENAME preserves identity
                                // order and has no row-level affected ordinals.
                                if matches!(
                                    action,
                                    WriteLifecycleAction::Truncate
                                        | WriteLifecycleAction::Drop { .. }
                                ) {
                                    affected_target_ordinals =
                                        before.as_ref().map_or_else(Vec::new, |state| {
                                            (0..state.rows().len()).collect()
                                        });
                                }
                                before_schema = schema.cloned();
                                after_schema = outcome.after_schema;
                                after_exists = outcome.exists_after;
                                Ok((outcome.after, outcome.counts))
                            }
                            Err(error) => Err(error),
                        }
                    }
                }
            }
            WriteKind::SchemaAlter => {
                let prior = before.as_ref().ok_or_else(|| {
                    residual_gap(
                        PhysicalWriteStateGap::MissingPopulation,
                        "ALTER TABLE requires a prior complete physical table population",
                    )
                });
                let schema = execution_bundle
                    .source_schemas()
                    .iter()
                    .find(|entry| entry.relation() == target);
                match (prior, schema) {
                    (Err(error), _) => Err(error),
                    (_, None) => Err(residual_gap(
                        PhysicalWriteStateGap::MissingSchema,
                        "ALTER TABLE requires a prior complete typed schema",
                    )),
                    (Ok(prior), Some(schema)) => {
                        // Only a complete schema-only CREATE in this input can
                        // attest the absence of declared table constraints.
                        // Catalog/adapter schemas alone do not certify this.
                        let declared_create = executed_create.contains(target);
                        let constrained =
                            has_unproved_physical_relation_constraints(&execution_bundle, target);
                        let inventory = if declared_create && !constrained {
                            Some(&[][..])
                        } else {
                            None
                        };
                        match alter_columns::physical_alter_column_snapshot(
                            schema,
                            prior,
                            write.column_alter_steps(),
                            inventory,
                        ) {
                            PhysicalColumnAlterProof::Exact { schema, state } => {
                                before_schema = execution_bundle
                                    .source_schemas()
                                    .iter()
                                    .find(|entry| entry.relation() == target)
                                    .cloned();
                                after_schema = Some(schema);
                                Ok((state, WriteRowCounts::new(0, 0, 0)))
                            }
                            PhysicalColumnAlterProof::Impossible { reason } => {
                                Err(impossible(reason))
                            }
                            PhysicalColumnAlterProof::Residual { reason, .. } => Err(residual_gap(
                                PhysicalWriteStateGap::UnprovedOperation,
                                reason,
                            )),
                        }
                    }
                }
            }
            WriteKind::Definition => {
                define_rows(&execution_bundle, query, &states, target, before.as_ref()).map(
                    |(after, counts, source_row_ids)| {
                        definition_source_row_ids = source_row_ids;
                        (after, counts)
                    },
                )
            }
            WriteKind::Append => append_rows(
                &execution_bundle,
                query,
                &states,
                target,
                before.as_ref(),
                &mut identity_sequences,
                &mut intermediate_states,
            ),
            WriteKind::Update | WriteKind::Delete => mutate_rows(
                &execution_bundle,
                query,
                &states,
                target,
                before.as_ref(),
                operators::MutationTracking {
                    affected_rows: &mut mutation_returning_rows,
                    affected_target_ordinals: &mut affected_target_ordinals,
                    intermediate_states: &mut intermediate_states,
                },
            ),
            WriteKind::ConditionalMutation => merge_rows(
                &execution_bundle,
                query,
                &states,
                target,
                before.as_ref(),
                &mut identity_sequences,
                &mut affected_target_ordinals,
            ),
        };
        let (after, counts) = match result {
            Ok(value) => value,
            Err(error) => return failure(Some(layer.id()), error),
        };
        let effect = write.state_effect();
        let old_count = before.as_ref().map_or(0, |state| state.rows.len());
        let Ok(old_count) = u64::try_from(old_count) else {
            return failure(Some(layer.id()), residual("initial row count overflow"));
        };
        if let Some(effect) = effect {
            let Ok(expected) = effect.resulting_rows(old_count, counts) else {
                return failure(
                    Some(layer.id()),
                    impossible("write action violates cardinality law"),
                );
            };
            if usize::try_from(expected).ok() != Some(after.rows.len()) {
                return failure(
                    Some(layer.id()),
                    impossible("constructed rows contradict DML count law"),
                );
            }
        } else if !matches!(
            kind,
            WriteKind::Definition | WriteKind::SchemaAlter | WriteKind::Lifecycle
        ) {
            return failure(
                Some(layer.id()),
                residual("missing canonical write count law"),
            );
        }
        if let Some(schema) = &after_schema {
            if matches!(
                write.lifecycle_action(),
                Some(WriteLifecycleAction::Rename { .. })
            ) {
                execution_bundle.rename_physical_source_schema(target, schema.clone());
            } else if kind == WriteKind::SchemaAlter {
                execution_bundle.replace_physical_source_schema(schema.clone());
                if let Err(error) = execution_bundle
                    .advance_physical_alter_defaults(target, write.column_alter_steps())
                {
                    return failure(
                        Some(layer.id()),
                        residual_gap(
                            PhysicalWriteStateGap::UnprovedConstraint,
                            format!("cannot preserve canonical ALTER value sources: {error}"),
                        ),
                    );
                }
            }
        }
        if after_exists {
            if let Err(error) = validate_state(&execution_bundle, &after) {
                return failure(Some(layer.id()), error);
            }
        }
        let before_exists = before.is_some();
        let before = before.unwrap_or_else(|| PhysicalWriteState {
            relation: target.to_string(),
            rows: Vec::new(),
        });
        match write.lifecycle_action() {
            Some(WriteLifecycleAction::Drop { .. }) => {
                states.remove(target);
                execution_bundle.drop_physical_relation_evidence(target);
                proven_absent.insert(target.to_string());
                executed_create.remove(target);
            }
            Some(WriteLifecycleAction::Rename { to }) => {
                states.remove(target);
                states.insert(to.clone(), after.clone());
                proven_absent.insert(target.to_string());
                proven_absent.remove(to);
                executed_create.remove(target);
                executed_create.insert(to.clone());
            }
            _ => {
                states.insert(target.to_string(), after.clone());
                proven_absent.remove(target);
                if write.definition_mode() == Some(WriteDefinitionMode::CreateTable) {
                    executed_create.insert(target.to_string());
                }
            }
        }
        if let Err(error) =
            validate_ordered_constraints(&execution_bundle, &states, &identity_columns)
        {
            return failure(Some(layer.id()), error);
        }
        let returning = if !write.returning_columns().is_empty() {
            let schema = match projection::schema_for(&execution_bundle, target) {
                Ok(schema) => schema,
                Err(error) => return failure(Some(layer.id()), error),
            };
            if write.returning_columns().iter().any(|column| {
                !schema
                    .columns()
                    .iter()
                    .any(|schema_column| schema_column.name() == column)
            }) {
                return failure(
                    Some(layer.id()),
                    residual("RETURNING column is not declared in the complete target schema"),
                );
            }
            let affected_rows: Vec<&PhysicalWriteRow> = match kind {
                WriteKind::Append => after.rows.iter().skip(before.rows.len()).collect(),
                WriteKind::Update | WriteKind::Delete => mutation_returning_rows.iter().collect(),
                WriteKind::Definition
                | WriteKind::SchemaAlter
                | WriteKind::Lifecycle
                | WriteKind::ConditionalMutation => {
                    return failure(
                        Some(layer.id()),
                        residual("RETURNING is not implemented for this write kind"),
                    );
                }
            };
            let mut rows = Vec::new();
            for row in affected_rows {
                let mut values = BTreeMap::new();
                for column in write.returning_columns() {
                    let Some(value) = row.values.get(column) else {
                        return failure(
                            Some(layer.id()),
                            residual("RETURNING column missing from complete target row"),
                        );
                    };
                    values.insert(column.clone(), value.clone());
                }
                rows.push(PhysicalWriteRow { values });
            }
            Some(PhysicalWriteState {
                relation: target.to_string(),
                rows,
            })
        } else {
            None
        };
        transitions.push(PhysicalWriteTransition {
            layer_id: layer.id().to_string(),
            kind,
            before,
            after,
            before_exists,
            after_exists,
            affected: counts,
            affected_target_ordinals,
            definition_source_row_ids,
            intermediate_states,
            returning,
            returning_columns: write.returning_columns().to_vec(),
            before_schema,
            after_schema,
        });
    }
    PhysicalWriteStatePlan::Feasible {
        transitions,
        final_states: states.into_values().collect(),
    }
}

/// Evaluate one source-local SELECT against exactly the rows available at
/// the current materialization checkpoint. The canonical scalar interpreter
/// owns row membership, projection expressions and SQL NULL semantics.
pub(in crate::physical_realization) fn evaluate_ordered_read(
    bundle: &AnalysisBundle,
    query: &QueryStatement,
    states: &BTreeMap<String, PhysicalWriteState>,
) -> Result<Vec<(usize, Vec<LiteralValue>)>, String> {
    projection::evaluate_simple_select_with_source_ids(bundle, query, states)
        .map_err(|error| format!("{error:?}"))
}

/// Return true unless a relation's declared constraint/default inventory is
/// complete enough to permit the bounded, constraint-free DDL proof.
/// Also inspect other relations for incoming foreign-key dependencies.
fn has_unproved_physical_relation_constraints(bundle: &AnalysisBundle, target: &str) -> bool {
    bundle.relation_constraints().iter().any(|set| {
        (set.relation() == target
            && (!set.constraints().is_empty()
                || !set.computed_keys().is_empty()
                || !set.computed_checks().is_empty()
                || !set.computed_boolean_checks().is_empty()
                || !set.diagnostics().is_empty()
                || set.column_value_sources().iter().any(|source| {
                    source.kind() != crate::column_sources::ColumnValueKind::Default
                        || source.value().is_none()
                })))
            || set.constraints().iter().any(|constraint| {
                matches!(constraint, RelationConstraint::ForeignKey(key)
                    if key.referenced_relation() == target)
            })
    })
}

/// Apply one normalized, complete, source-local append for a logical-view
/// read. The view itself remains nonphysical, and the established DML executor
/// owns data movement, nullability, defaults, and constraint enforcement.
pub(in crate::physical_realization) fn append_source_for_view_read(
    bundle: &AnalysisBundle,
    query: &QueryStatement,
    initial: &PhysicalWriteState,
) -> Result<PhysicalWriteState, String> {
    let Some(write) = query.write() else {
        return Err("missing canonical source append".to_string());
    };
    if write.kind() != WriteKind::Append || write.target() != initial.relation() {
        return Err("view source mutation must be an append to its original leaf".to_string());
    }
    let states = BTreeMap::from([(initial.relation().to_string(), initial.clone())]);
    let mut sequences = BTreeMap::new();
    let mut intermediate = Vec::new();
    let (next, _) = append_rows(
        bundle,
        query,
        &states,
        initial.relation(),
        Some(initial),
        &mut sequences,
        &mut intermediate,
    )
    .map_err(|error| format!("unproved source append: {error:?}"))?;
    if !intermediate.is_empty() {
        return Err("view source append requires unproved intermediate state".to_string());
    }
    validate_state(bundle, &next).map_err(|error| format!("invalid source append: {error:?}"))?;
    constraints::validate_all_constraints(
        bundle,
        &BTreeMap::from([(next.relation().to_string(), next.clone())]),
    )
    .map_err(|error| format!("unproved appended source constraints: {error:?}"))?;
    Ok(next)
}

fn validate_ordered_constraints(
    bundle: &AnalysisBundle,
    states: &BTreeMap<String, PhysicalWriteState>,
    identities: &BTreeSet<(String, String)>,
) -> StateResult<()> {
    // A declared table which has not been created yet has no physical rows.
    // Supply an empty validation-only bag for that future CREATE, never as
    // an input or as a state that an earlier statement can read or mutate.
    // Other omitted constrained/FK source populations remain errors.
    let mut checked = states.clone();
    for input in bundle.inputs() {
        for statement in input.statements() {
            let ProtocolStatement::Query(query) = statement else {
                continue;
            };
            let Some(write) = query.write() else {
                continue;
            };
            if write.definition_mode() != Some(crate::protocol::WriteDefinitionMode::CreateTable)
                || checked.contains_key(write.target())
            {
                continue;
            }
            let Some(schema) = bundle
                .source_schemas()
                .iter()
                .find(|schema| schema.relation() == write.target())
            else {
                continue;
            };
            if !schema.columns().is_empty() {
                checked.insert(
                    write.target().to_string(),
                    PhysicalWriteState {
                        relation: write.target().to_string(),
                        rows: Vec::new(),
                    },
                );
            }
        }
    }
    if identities.is_empty() {
        constraints::validate_all_constraints(bundle, &checked)
    } else {
        constraints::validate_all_constraints_with_identity(
            bundle,
            &checked,
            &BTreeSet::new(),
            identities,
        )
    }
}

fn failure(layer_id: Option<&str>, error: StateFailure) -> PhysicalWriteStatePlan {
    let layer_id = layer_id.map(str::to_string);
    match error {
        StateFailure::Impossible(reason) => PhysicalWriteStatePlan::Impossible { layer_id, reason },
        StateFailure::Residual(gap, reason) => PhysicalWriteStatePlan::Residual {
            layer_id,
            gap,
            reason,
        },
    }
}

mod alter_columns;
mod boolean_checks;
mod check_comparisons;
mod constraints;
mod evaluator;
mod generated;
mod lifecycle;
mod operators;
mod projection;
mod type_validation;
mod typed_populations;
mod typed_values;

pub use alter_columns::{
    physical_alter_column_snapshot, PhysicalColumnAlterProof, PhysicalColumnAlterStep,
};
pub use typed_populations::{
    physical_typed_append_schema_plan, physical_typed_closed_world_schema_plan,
    physical_typed_ordered_insert_plan, physical_typed_ordered_write_plan,
    PhysicalTypedPopulationPlan, PhysicalTypedWriteRow, PhysicalTypedWriteState,
};
pub use typed_values::{physical_typed_value_plan, PhysicalTypeProof, PhysicalTypedValue};

use constraints::validate_state;
use operators::{append_rows, define_rows, merge_rows, mutate_rows};
pub(super) use projection::evaluate_simple_select_with_source_ids;
use type_validation::validate_column_value;
