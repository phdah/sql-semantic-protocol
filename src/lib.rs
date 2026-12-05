//! Public library entry points for SQL Semantic Protocol.
//!
//! - analyze_sql parses one SQL string with a caller-supplied dialect.
//! - analyze_inputs analyzes SQL input units, links them, and composes transitive semantics.
//! - analyze_configured_inputs_with_catalog adds optional catalog/schema-aware relation resolution and typed source schemas.
//! - parse_dbt_manifest, parse_dbt_catalog, analyze_dbt_artifacts, and analyze_dbt_manifest_with_schemas adapt dbt artifacts, including canonical key and column constraints, into the same core analysis path.
//! - ProducerEvidence preserves declared dbt materialization and explicitly unattested execution without inventing physical state.
//! - With the `odcs` feature, parse_odcs_yaml and parse_odcs_documents adapt ODCS v3.2 YAML contracts into canonical schema and constraint evidence.
//! - canonical constraint types expose primary, unique, foreign-key, not-null, and accepted-values metadata with provenance.
//! - ColumnValueSource models exact defaults and opaque generated/identity declarations without invented values.
//! - select_targets projects a completed bundle onto named outcomes and their in-bundle ancestors.
//! - parse_analysis_manifest validates the versioned declarative analysis-manifest contract.
//! - to_json and to_bundle_json serialize the one active protocol contract without exposing parser AST types.
//! - to_openlineage_json exports representable dataset and field lineage as OpenLineage DatasetEvents.
//! - dialect_from_name resolves built-in dialects for consumers without a direct sqlparser dependency.
//! - TableSampling carries parsed sampling method, quantity and seed evidence without falsely proving membership.
//! - protocol contains the parser-independent public protocol model, including normalized
//!   expressions, predicates, row-condition exactness, and explicit unknown/unsupported values.
//! - JoinWitness and JoinWitnessDirection describe matched, unmatched and null-extended input obligations.
//! - SubqueryMembershipWitness describes EXISTS and IN source-row membership and NULL behavior.
//! - BooleanWitness describes coupled single-row boolean obligations and their proof boundaries.
//! - WindowWitness, WindowOrderKey, WindowRankCase, and WindowWitnessDirection describe
//!   source-partition and strict-order obligations for ranked-row membership.
//! - OutputDistributionStatistics and NullFraction derive exact requested NULL, distinct and duplicate counts from complete histograms without treating requests as execution proofs.
//! - OutcomeGoal, OutputDistribution, and EvaluatedOutcomeGoal describe optional caller
//!   requests and their independently proven output-row feasibility.
//! - OutcomeWitness describes source-complete integer-key, group, join, window and set
//!   cardinality constructions derived from existing operator witness contracts.
//! - WriteStateEffect describes conservative INSERT, UPDATE, DELETE and MERGE before/after obligations.
//! - ConstructiveWitness and local_constructive_witnesses normalize proven operator-local
//!   source obligations without pretending to solve full physical-source DAGs.
//! - BagLaw transfers closed-world count bounds through proven bag operators without
//!   claiming source construction or guessing unsupported NULL/key semantics.
//! - physical_source_plan builds a canonical reference-based physical dependency DAG and proves supported row witnesses.
//! - physical_row_count_plan and physical_joint_row_count_plan construct complete source-backed counts for verified DAG subsets.
//! - physical_joint_distribution_plan reconciles complete physical source histograms across terminal goals.
//! - physical_joint_terminal_bag_plan certifies joined and window/set terminals against shared complete source bags.
//! - physical_joint_tuple_histogram_plan verifies exact multi-column correlations over those same complete output bags.
//! - physical_single_tuple_histogram_plan certifies correlated typed tuples through complete LIMIT and QUALIFY physical bags.
//! - physical_terminal_outcome_vectors_plan emits per-source, per-terminal TRUE/FALSE/UNKNOWN cells evaluated over the complete predicate tree.
//! - physical_rejection_alternatives_plan enumerates every constructive FALSE/UNKNOWN rejection alternative with a complete joint sample and stable provenance.
//! - physical_seeded_reachability_plan selects canonical rejection alternatives with a deterministic seed mapping and classifies joint global compatibility.
//! - physical_project_terminal_snapshot_plan composes set, window, grouped and row-filter terminals over caller-attested complete project sources.
//! - to_physical_single_tuple_json emits deterministic source-complete tuple witness sidecars without altering the protocol root.
//! - to_physical_terminal_outcome_vectors_json emits the opt-in per-terminal TRUE/FALSE/UNKNOWN vector sidecar without altering the protocol root.
//! - to_physical_rejection_alternatives_json emits the opt-in constructive rejection-alternative sidecar without altering the protocol root.
//! - to_physical_seeded_reachability_json emits the opt-in seeded reachability and global compatibility sidecar without altering the protocol root.
//! - to_physical_project_terminal_snapshots_json emits the opt-in project-wide terminal snapshot sidecar without altering the protocol root.
//! - to_physical_joint_terminal_json emits deterministic exact joint witness sidecars.
//! - physical_joint_source_plan returns one canonical topologically ordered source graph and typed joint goal proof.
//! - physical_rejected_row_count_plan constructs complete nonempty source sets whose rows all fail a proved filter.
//! - physical_unconditional_delete_plan proves a bounded before/after state for full-table DELETE.
//! - physical_ordered_write_state_plan constructs ordered complete DML snapshots from controlled physical rows and typed schemas, failing closed on unsupported laws.
//! - physical_ordered_lifecycle_plan proves intermediate SELECT bags and complete relation catalogs from the same ordered write states, including SQL NULL and duplicate occurrences.
//! - physical_sequential_state_graph_plan exposes one typed before/after catalog per SQL statement and versioned physical read/target dependencies, without replay or independent producers.
//! - physical_alter_column_snapshot proves constraint-free, complete-bag column projections; ordered ALTER statements normalize into typed canonical write steps with conservative engine-law boundaries.
//! - PhysicalWriteTransition::returning_exact_domains derives exact schema-backed returned value frequencies, including empty INSERT RETURNING bags.
//! - InsertCteSource preserves one canonical producer/consumer CTE pair for INSERT SELECT without inventing physical stage populations.
//! - JoinedMutationCteSource preserves an exact read-only CTE producer feeding UPDATE FROM or DELETE USING without independent physical insertion.
//! - physical_typed_closed_world_schema_plan checks complete multi-source nested Arrow-style populations against the same canonical scalar and cross-relation constraints.
//! - to_physical_typed_population_json exports validated nested physical populations as exact-bit witness sidecars.
//! - physical_typed_append_schema_plan checks caller-supplied nested inserts against preexisting complete target and source snapshots.
//! - physical_typed_ordered_insert_plan executes row-preserving direct-column SQL INSERT SELECT into validated nested typed states.
//! - physical_typed_ordered_write_plan additionally supports attested scalar UPDATE/DELETE while retaining nested Arrow values.
//! - physical_finite_join_aggregate_plan proves complete two-source INNER JOIN/WHERE/GROUP/HAVING bags and exact typed terminal domains.
//! - physical_finite_page_bag_plan and physical_finite_page_membership_plan prove complete direct pagination bags, rejected source identities and requested row membership.
//! - physical_finite_composed_page_plan proves sequential CTE producer/consumer page bags without offset rewriting.
//! - physical_finite_rank_bag_plan proves complete peer-aware ROW_NUMBER/RANK/DENSE_RANK physical bags and exact finite terminal value domains.
//! - physical_finite_window_bag_plan proves complete navigation and common deterministic ROWS/whole-partition aggregate physical bags, with exact finite terminal NULL/value domains.
//! - physical_finite_chain_bag_plan validates source-attested, heterogeneous three-way join bags against normalized SQL and exact terminal groups.
//! - physical_finite_exists_bag_plan proves full correlated and uncorrelated EXISTS/NOT EXISTS source bags and rejected outer identities.
//! - physical_finite_joined_exists_bag_plan proves complete three-source nested INNER JOIN EXISTS/NOT EXISTS bags and rejected outer identities.
//! - physical_finite_producer_exists_plan composes exact finite leaf bags through canonical filter, projection, join, and correlated EXISTS producer layers.
//! - physical_finite_cte_bag_plan evaluates complete ordinary and bounded monotone recursive CTE producer bags with explicit self-edges, closed-world absence and typed outcome domains.
//! - physical_ordered_cte_read_plan composes ordered materialized write states with a final source-complete CTE read, without independent insertion of a produced relation.
//! - physical_duckdb_transaction_plan certifies explicit BEGIN, COMMIT and ROLLBACK boundaries using complete canonical statement-state snapshots, with unverified SAVEPOINT laws reported as Residual.
//! - physical_duckdb_sql_transaction_plan lowers real DuckDB SQL transaction commands at the sqlparser boundary and reuses canonical physical statement proofs.
//! - physical_duckdb_sql_transaction_plan_with_laws and physical_duckdb_transaction_plan_with_laws require explicit native DDL rollback or return a typed Residual for unverified vendor/session laws.
//! - physical_finite_view_read_plan proves bounded logical view reads without inventing an independent physical view population.
//! - physical_finite_in_bag_plan proves scalar IN/NOT IN three-valued membership over complete finite physical bags.
//! - physical_finite_table_plan proves exact source-free VALUES and typed array fanout, finite two-input equality joins, COUNT(*) grouping, fixed star/PIVOT/UNPIVOT complete bags, SQL NOT TRUE identities and typed domains.
//! - physical_finite_set_bag_plan proves independent two-column UNION/INTERSECT/EXCEPT physical tuple bags, including NULL and duplicates.
//! - AnalysisBundle::attest_source_text_comparison attaches independently enforced source text laws without silently replacing adapter datatypes.
//! - BagKeyHistogram and equijoin_key_histogram prove fully controlled per-key
//!   multiplicities with NULL, duplicates and shared physical aliases.

mod analysis;
mod bag_histogram;
mod bag_semantics;
mod boolean_witness;
mod bundle;
mod column_sources;
mod composition;
mod computed_boolean_checks;
mod computed_checks;
mod computed_keys;
mod constraints;
mod constructive;
mod data_type;
mod dbt;
mod domain;
mod emission;
mod group_witness;
mod join_witness;
mod manifest;
mod materialization;
#[cfg(feature = "odcs")]
mod odcs;
mod openlineage;
mod outcome_goals;
mod outcome_proofs;
mod parser;
mod physical_realization;
pub mod protocol;
mod relation;
mod subquery_witness;
mod temporal;
mod window_witness;

use std::fmt;

use sqlparser::dialect::{dialect_from_str, Dialect};

pub use analysis::{
    physical_duckdb_sql_transaction_plan, physical_duckdb_sql_transaction_plan_with_laws,
    AnalysisError,
};
pub use bag_histogram::{
    equijoin_key_histogram, BagHistogramProof, BagKeyExpressionIdentity, BagKeyHistogram,
};
pub use bag_semantics::{
    BagCountProof, BagCountTarget, BagEvidence, BagJoinKeys, BagLaw, BagPopulationIdentity,
    BagScope, BagSourceIdentity, BagTupleIdentity,
};
pub use boolean_witness::{
    BooleanOperands, BooleanRowConstraint, BooleanTruthCase, BooleanWitness,
    BooleanWitnessDirection, SqlTruth,
};
pub use bundle::{
    analyze_configured_inputs, analyze_configured_inputs_with_catalog,
    analyze_configured_inputs_with_resolver, analyze_inputs, select_targets, AnalysisBundle,
    AnalysisGraph, AnalyzedInput, ComposedBooleanWitness, ComposedGroupWitness, ComposedJoinColumn,
    ComposedJoinEquality, ComposedSemantics, ComposedSetOperation, ComposedSubqueryWitness,
    ComposedWindowWitness, CompositionDiagnostic, CompositionFailureReason,
    ConfiguredInputAnalysisError, ConfiguredSqlInput, DatasetRef, GraphComponent, GraphEdge,
    GroupBoundaryKind, InputAnalysisError, LayerWriteStateEffect, RelationResolution,
    ResolvedComposedSemantics, SqlInput, SqlInputSource, TargetSelectionError, TransformationLayer,
    UnresolvedComposedSemantics,
};
pub use column_sources::{ColumnValueKind, ColumnValueSource, GeneratedValueExpression};
pub use computed_boolean_checks::{ComputedBooleanCheckConstraint, ComputedBooleanCheckPredicate};
pub use computed_checks::ComputedCheckConstraint;
pub use computed_keys::ComputedKeyConstraint;
pub use constraints::{
    merge_relation_constraint_sets, AcceptedValuesConstraint, CheckCompareOperator,
    CheckComparisonConstraint, ConstraintDiagnostic, ConstraintEnforcement, ConstraintEvidence,
    ConstraintMetadataError, ConstraintProvenance, ConstraintSourceKind, ConstraintValue,
    ForeignKeyConstraint, KeyConstraint, NotNullConstraint, RelationConstraint,
    RelationConstraintSet,
};
pub use constructive::{
    local_constructive_witnesses, local_pending_producers, ClosedWorldCoverage,
    ConstructiveWitness, CountBounds, FiniteJoinLaw, JoinKeyEquality, JoinPopulationPattern,
    ProofStrength, RowQuantifier, RowVariable, TemporalJoinLaw, UniformJoinLaw, WitnessBoundary,
    WitnessCase, WitnessDirection, WitnessFormula, WitnessObligation, WitnessOperator, WitnessTerm,
};
pub use data_type::{parse_data_type, DataType, DataTypeField, DataTypeParseError, EnumValue};
pub use dbt::{
    analyze_dbt_artifacts, analyze_dbt_manifest, analyze_dbt_manifest_with_schemas,
    parse_dbt_catalog, parse_dbt_manifest, DbtArtifactsError, DbtCatalog, DbtCatalogError,
    DbtManifest, DbtManifestError, SUPPORTED_DBT_CATALOG_VERSIONS, SUPPORTED_DBT_MANIFEST_VERSIONS,
};
pub use emission::{
    to_bundle_json, to_json, to_physical_joint_terminal_json,
    to_physical_project_terminal_snapshots_json, to_physical_rejection_alternatives_json,
    to_physical_seeded_reachability_json, to_physical_single_tuple_json,
    to_physical_terminal_outcome_vectors_json, to_physical_typed_population_json,
};
pub use group_witness::{
    GroupAggregate, GroupValueTest, GroupWitness, GroupWitnessCase, GroupWitnessDirection,
};
pub use join_witness::{
    JoinSide, JoinWitness, JoinWitnessCase, JoinWitnessDirection, JoinWitnessShape,
};
pub use manifest::{
    parse_analysis_manifest, AnalysisManifest, ManifestError, ManifestInput, ManifestInputSource,
    ManifestOutputScope, ManifestRelationContext, ANALYSIS_MANIFEST_VERSION,
};
pub use materialization::{
    InlineDependencyEvidence, ProducerEvidence, ProducerExecution, ProducerMaterialization,
};
#[cfg(feature = "odcs")]
pub use odcs::{
    parse_odcs_documents, parse_odcs_yaml, OdcsDiagnostic, OdcsDocument, OdcsError, OdcsMetadata,
    SUPPORTED_ODCS_API_VERSION,
};
pub use openlineage::{to_openlineage_json, OpenLineageExportError};
pub use outcome_goals::{
    EvaluatedOutcomeGoal, NullFraction, OutcomeGoal, OutcomeGoalError, OutcomeGoalStatus,
    OutputDistribution, OutputDistributionStatistics, OutputValueCount,
};
pub use outcome_proofs::{OutcomeWitness, SourceColumnValues};
pub use parser::ParseError;
pub use physical_realization::{
    physical_alter_column_snapshot, physical_closed_world_schema_plan,
    physical_duckdb_transaction_plan, physical_duckdb_transaction_plan_with_laws,
    physical_finite_aggregate_bag_plan, physical_finite_chain_bag_plan,
    physical_finite_composed_page_membership_plan, physical_finite_composed_page_plan,
    physical_finite_cte_bag_plan, physical_finite_exists_bag_plan, physical_finite_in_bag_plan,
    physical_finite_join_aggregate_plan, physical_finite_joined_exists_bag_plan,
    physical_finite_page_bag_plan, physical_finite_page_membership_plan,
    physical_finite_producer_exists_plan, physical_finite_quantified_comparison,
    physical_finite_quantified_subquery_plan, physical_finite_quantified_where_plan,
    physical_finite_rank_bag_plan, physical_finite_scalar_subquery_plan,
    physical_finite_set_bag_plan, physical_finite_set_tree_membership_plan,
    physical_finite_set_tree_plan, physical_finite_signed_computed_bag_plan,
    physical_finite_table_plan, physical_finite_view_read_plan, physical_finite_window_bag_plan,
    physical_joint_distribution_plan, physical_joint_row_count_plan, physical_joint_source_plan,
    physical_joint_terminal_bag_plan, physical_joint_tuple_histogram_plan,
    physical_ordered_cte_read_plan, physical_ordered_lifecycle_plan,
    physical_ordered_write_state_plan, physical_ordered_write_state_plan_with_identities,
    physical_project_terminal_snapshot_plan, physical_rejected_row_count_plan,
    physical_rejection_alternatives_plan, physical_row_count_plan,
    physical_seeded_reachability_plan, physical_sequential_state_graph_plan,
    physical_single_tuple_histogram_plan, physical_source_plan,
    physical_terminal_outcome_vectors_plan, physical_typed_append_schema_plan,
    physical_typed_closed_world_schema_plan, physical_typed_ordered_insert_plan,
    physical_typed_ordered_write_plan, physical_typed_value_plan,
    physical_unconditional_delete_plan, stable_seed_index, GlobalCompatibility,
    ImpossibleLeafOutcome, PhysicalAggregateGroup, PhysicalAggregateTruth,
    PhysicalColumnAlterProof, PhysicalColumnAlterStep, PhysicalComposedPageExact,
    PhysicalComposedPageProof, PhysicalCteExact, PhysicalCteInput, PhysicalCteNode,
    PhysicalCteProof, PhysicalCteRef, PhysicalExistsColumnDomain, PhysicalFiniteAggregateExact,
    PhysicalFiniteAggregateProof, PhysicalFiniteChainColumnDomain, PhysicalFiniteChainExact,
    PhysicalFiniteChainProof, PhysicalFiniteExistsExact, PhysicalFiniteExistsProof,
    PhysicalFiniteInExact, PhysicalFiniteInProof, PhysicalFinitePageExact, PhysicalFinitePageProof,
    PhysicalFiniteQuantifiedExact, PhysicalFiniteQuantifiedProof, PhysicalFiniteRankExact,
    PhysicalFiniteRankProof, PhysicalFiniteSetExact, PhysicalFiniteSetProof,
    PhysicalFiniteSetTreeExact, PhysicalFiniteSetTreeProof, PhysicalFiniteTableExact,
    PhysicalFiniteTableProof, PhysicalFiniteWindowExact, PhysicalFiniteWindowProof,
    PhysicalIdentitySequence, PhysicalInColumnDomain, PhysicalInTruth,
    PhysicalJoinedAggregateExact, PhysicalJoinedAggregateProof, PhysicalJoinedExistsExact,
    PhysicalJoinedExistsProof, PhysicalJointOtherExact, PhysicalJointSourcePlan,
    PhysicalJointTerminalExact, PhysicalJointTerminalProof, PhysicalLifecycleCheckpoint,
    PhysicalLifecycleRead, PhysicalOrderedCteExact, PhysicalOrderedCteProof,
    PhysicalOrderedLifecycleExact, PhysicalOrderedLifecycleProof, PhysicalPageRow,
    PhysicalPlanNode, PhysicalPlanRef, PhysicalProducerDomain, PhysicalProducerExistsExact,
    PhysicalProducerExistsProof, PhysicalProducerRow, PhysicalProjectTerminalMembership,
    PhysicalProjectTerminalShape, PhysicalProjectTerminalSnapshot,
    PhysicalProjectTerminalSnapshotProof, PhysicalProjectTerminalSnapshots, PhysicalProofGap,
    PhysicalQuantifiedColumnDomain, PhysicalQuantifiedOperands, PhysicalQuantifiedScalarExact,
    PhysicalQuantifiedScalarProof, PhysicalQuantifiedTruth, PhysicalQuantifier, PhysicalRankRow,
    PhysicalRejectionAlternatives, PhysicalRejectionAlternativesProof, PhysicalRowTarget,
    PhysicalScalarSubqueryExact, PhysicalScalarSubqueryProof, PhysicalScriptCatalog,
    PhysicalScriptProducer, PhysicalScriptSourceRole, PhysicalScriptStateEdge,
    PhysicalScriptStateNode, PhysicalSeededReachability, PhysicalSeededReachabilityProof,
    PhysicalSequentialStateGraphExact, PhysicalSequentialStateGraphProof, PhysicalSetColumnDomain,
    PhysicalSetTreeBranch, PhysicalSetTreeTuple, PhysicalSetTuple, PhysicalSignedComputedExact,
    PhysicalSignedComputedProof, PhysicalSingleTupleExact, PhysicalSingleTupleProof,
    PhysicalSourcePlan, PhysicalSourceRowVector, PhysicalTerminalOutcomeVectorProof,
    PhysicalTerminalOutcomeVectors, PhysicalTerminalSummary, PhysicalTransactionAction,
    PhysicalTransactionCheckpoint, PhysicalTransactionScriptExact, PhysicalTransactionScriptProof,
    PhysicalTransactionSessionLaw, PhysicalTransactionStep, PhysicalTupleBucket,
    PhysicalTupleGoalError, PhysicalTupleHistogramGoal, PhysicalTypeProof,
    PhysicalTypedPopulationPlan, PhysicalTypedValue, PhysicalTypedWriteRow,
    PhysicalTypedWriteState, PhysicalViewExact, PhysicalViewProof, PhysicalWriteColumnDomain,
    PhysicalWriteRow, PhysicalWriteState, PhysicalWriteStateGap, PhysicalWriteStatePlan,
    PhysicalWriteTransition, ProjectGroupMembership, ProjectRowMembership,
    ProjectSetBranchMembership, ProjectSetTupleMembership, RejectingAlternative, RejectionGoal,
    RejectionLeafOutcome, RejectionRequirement, RejectionRequirementCondition, SeedAssignment,
    SeedSelection, TerminalAbsenceReason, TerminalAvailability, TerminalRejectionAlternatives,
    TerminalRowTruth, TerminalSeededReachability,
};
pub use protocol::{
    AggregateArgument, AggregateFunctionExpression, Aggregation, BetweenPredicate,
    BinaryExpression, BinaryOperator, Bound, CaseBranch, CaseExpression,
    CaseSourceDomainAlternative, CaseSourceDomains, ColumnDomain, ColumnExpression, ColumnRef,
    ComparisonAssumption, ComparisonOperator, ComparisonPredicate, ConditionClause,
    ConditionExactness, ConditionExactnessStatus, ConditionalCondition, CteColumnRef,
    CteComparisonOperator, CteFilter, CteInput, CteProgram, CteProjection, CteRecursion,
    CteRecursionSetMode, CteStage, Diagnostic, DiagnosticArea, DiagnosticSeverity, ExistsPredicate,
    Expression, FiniteColumnType, FiniteTable, FiniteTableKind, FunctionExpression, GroupBy,
    GroupingExpression, InPredicate, InSubqueryOperand, InSubqueryPredicate, InSubqueryTuple,
    InsertCteSource, IsNullPredicate, Join, JoinExecution, JoinKind, JoinedMutationCteSource,
    LikePrefixPredicate, LineageSource, LiteralExpression, LiteralType, LiteralValue,
    LogicalPredicate, MergeAction, MergeAssignment, MergeClause, MergeMatchKind, NotPredicate,
    Output, OutputColumn, Predicate, Predicates, Protocol, ProtocolSource, ProtocolStatement,
    QuantifiedSubqueryPredicate, QueryStatement, RangesDomain, RelationRef, ResidualCondition,
    ResidualConditionReason, SamplingMethod, SamplingQuantity, SamplingSeed, SamplingSeedSyntax,
    SamplingSyntax, SamplingUnit, ScalarSubqueryExpression, SetBranch, SetDomain, SetMode,
    SetMultiplicityRule, SetOperand, SetOperation, SetOperator, SetQuantifier, SetWitnessBoundary,
    SetWitnessCase, SetWitnessDirection, SetWitnessObligation, SignedIntegerCastExpression,
    SignedIntegerCastKind, SourceRelation, SubqueryQuantifier, SubquerySemantics, TableSampling,
    UnaryExpression, UnaryOperator, UnknownDomain, UnknownSemantic, UnsupportedSemantic,
    UnsupportedStatement, ValueDomain, ValueRange, WindowFrame, WindowFrameBound, WindowFrameUnits,
    WindowFunctionExpression, WindowOrderExpression, WindowSpecification, WriteAffectedRows,
    WriteCardinalityRule, WriteCountError, WriteDefinitionMode, WriteEffectAction,
    WriteEffectBranch, WriteIdempotence, WriteInitialState, WriteKind, WriteLifecycleAction,
    WriteOperation, WritePostState, WriteRowCounts, WriteStateEffect, WriteUncertainty, WriteValue,
    PROTOCOL_VERSION,
};
pub use relation::{
    RelationCatalog, RelationContext, RelationMetadataError, RelationResolutionError,
    RelationResolver, RelationSchema, SchemaColumn, SchemaSourceKind, TextComparisonLaw,
    TimestampZone,
};
pub use subquery_witness::{
    SubqueryCorrelation, SubqueryMembershipCase, SubqueryMembershipDirection,
    SubqueryMembershipKind, SubqueryMembershipWitness,
};
pub use window_witness::{WindowOrderKey, WindowRankCase, WindowWitness, WindowWitnessDirection};

/// Error returned when SQL cannot be converted into protocol domain values.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// SQL parsing failed before semantic analysis could begin.
    Parse(ParseError),
    /// Parsing succeeded but semantic analysis could not produce a protocol value.
    Analysis(AnalysisError),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(error) => write!(formatter, "{error}"),
            Self::Analysis(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Parse(error) => Some(error),
            Self::Analysis(error) => Some(error),
        }
    }
}

/// Parse and analyze SQL using the dialect selected by the caller.
///
/// The dialect name is copied into the protocol source metadata. The dialect implementation is
/// used only at the parsing boundary; sqlparser AST values never appear in the returned protocol.
pub fn analyze_sql(
    sql: &str,
    dialect_name: &str,
    dialect: &dyn Dialect,
) -> Result<Protocol, Error> {
    let parsed = parser::parse_sql(sql, dialect).map_err(Error::Parse)?;
    analysis::analyze(parsed, dialect_name).map_err(Error::Analysis)
}

pub(crate) fn analyze_sql_with_catalog(
    sql: &str,
    dialect_name: &str,
    dialect: &dyn Dialect,
    catalog: &RelationCatalog,
    relation_context: Option<&RelationContext>,
) -> Result<Protocol, Error> {
    let parsed = parser::parse_sql(sql, dialect).map_err(Error::Parse)?;
    analysis::analyze_with_catalog(parsed, dialect_name, catalog, relation_context)
        .map_err(Error::Analysis)
}

/// Resolve a built-in sqlparser dialect by name for library consumers.
///
/// This keeps consumers from depending directly on sqlparser only to select a dialect before
/// calling the protocol analyzer.
pub fn dialect_from_name(name: &str) -> Option<Box<dyn Dialect>> {
    dialect_from_str(name.to_ascii_lowercase())
}
