## TASK-192 complete physical signed arithmetic and EXISTS boundaries

`physical_finite_signed_computed_bag_plan` evaluates a one-source
canonical WHERE comparison over **addition** or **ABS** only after validating
a complete caller-supplied source bag and an authoritative 16/32/64-bit
signed source type. It computes the complete SQL TRUE, NOT TRUE, UNKNOWN
row-occurrence partitions and duplicate-preserving projected terminal bag,
with exact NULL-aware typed terminal set/bounds. It returns **Residual** if
any signed operation would exceed the declared input width, regardless of
whether DuckDB or another engine would widen the result, throw, or return
some other representation. It returns **Impossible** for contradictory
physical source schemas. Untyped original predicates retain whole-query
Residual exactness: no arbitrary open-world source or vendor law is inferred.

For original S013, `physical_finite_exists_bag_plan` already proves the
entire correlated EXISTS source/terminal bag with independently attested
orders/customers populations, duplicate and SQL NULL keys, and exact
selected and rejected physical identities. Missing customers population
is **Residual**, while an explicitly complete empty customers bag is
**Exact** with all outer rows rejected. The distinction between an absent
world and an attested empty world is mandatory.

The bounded dispositions and exact negative tests are registered in
[`docs/task-192-bounded-semantic-closures.json`](task-192-bounded-semantic-closures.json).
This is executable **conditional physical-source evidence**, not a
universal vendor-width law or independent 559-cell approval.

# SQL Semantic Protocol contract

## TASK-192 nullable numeric comparison truth tests

For a plain, well-typed SQL comparison between a physical column and a
non-NULL numeric literal, `(column > 0) IS UNKNOWN` is equivalent to
`column IS NULL` under three-valued logic. This holds for the full
TRUE/FALSE/UNKNOWN partition of the *outer* truth test, not just the
WHERE-selected rows:

| Column | Ordinary comparison | `IS UNKNOWN` | `column IS NULL` |
| --- | --- | --- | --- |
| NULL | UNKNOWN | TRUE | TRUE |
| Non-NULL, comparison TRUE | TRUE | FALSE | FALSE |
| Non-NULL, comparison FALSE | FALSE | FALSE | FALSE |

The public analyzer normalizes only an ordinary comparison using one unwrapped
identifier/qualified column and a numeric literal, in either operand order,
to the canonical `is_null` predicate. No `IS UNKNOWN` shortcut is inferred
for arithmetic or function operands, casts, NULL-safe operators, unknown
vendor comparison functions or implicit conversion rules. A schema that makes
the original numeric comparison invalid still requires source type validation;
the normalization does not attest runtime vendor execution.

The original TASK-192 S018 predicate retains an exact NULL-membership
claim without deriving an artificial finite domain for projected `id`.

Three further original 3VL cases have explicit Boolean-tree proofs:

- **S012** retains `amount > 1 OR amount IS NULL` as a same-column
  disjunction. Its TRUE rows are values above 1 plus SQL NULL, FALSE rows are
  non-NULL values at most 1, and its UNKNOWN partition is empty. This does
  not fit a single scalar `Range`/`Set` domain, so a *matching exact
  Boolean witness* carries row-membership instead; the separately proven
  projected `id > 0` interval is unchanged. Other unrepresentable scalar
  unions remain residual.
- **S016** models `(amount > 0) IS TRUE` with
  `(amount > 0) AND amount IS NOT NULL`. The explicit guard preserves
  FALSE on NULL rows rather than converting the outer truth test to UNKNOWN.
  The TRUE/FALSE/UNKNOWN/NOT TRUE source partition is preserved without
  assuming an inverted comparison or a vendor-specific NaN rule.
- **S017** models `(amount > 0) IS FALSE` with
  `NOT (amount > 0) AND amount IS NOT NULL`. Both expressions are FALSE
  when `amount` is NULL, unlike naked `NOT (amount > 0)`. The original
  FALSE/UNKNOWN/NOT TRUE source bags are therefore retained. It does not
  replace `NOT (amount > 0)` with `amount <= 0`, which could assert
  unproved NaN/comparison-complement behavior.

These statements retain the portable Boolean expression for a matching
column NULL test, but **constructive exactness under configured source types
requires independently established signed integer semantics**. The typed
analyzer retains a residual for a floating-point source without certified
NaN/signed-zero comparison laws; a text-to-numeric coercion is not silently
upgraded either. Public Boolean witnesses and independent native DuckDB
source/terminal goldens check both complete directions for the verified
integer source. Missing vendor/session laws remain uncertified.

The separate
[`TASK-192` semantic cell contract](task-192-semantic-cell-ledger.json)
and [acceptance audit](task-192-acceptance-audit.md) retain the full
559-cell obligations and distinguish parser equivalence from physical proof.


## TASK-174 dbt materialization declarations and execution evidence

A dbt manifest owns a model's `config.materialized` and `unique_id`. Its compiled
SQL owns transformation semantics, but no manifest-only input proves that a
model was executed or that an incremental target was changed. When the dbt
adapter is used, an optional root `producer_evidence` array records one entry
per analyzed model with stable `input_id`, optional `relation`, declared
`materialization` (`inline`, `logical_view`, `physical_table`,
`incremental`, or `unspecified`), `execution: unattested`,
`inline_dependencies` (`not_applicable` or `unattested`) and
`source_kind: dbt_manifest`.

The adapter analyzes ephemeral models as anonymous SQL SELECTs, view models as
logical definitions and table models as CTAS-shaped definitions of **intended**
output. Incremental models use a named query-outcome surrogate, not an executed
MERGE/INSERT claim. Synthetic CREATE definitions describe potential source-backed
results and cannot be interpreted as observed table creation or warehouse target
population. Do not replay a dbt model's synthetic CREATE statement as an
executed state transition solely because it appears under `inputs`.
Independent native-engine execution and complete source/target snapshots are
required for such a claim. An inlined ephemeral dependency in compiled SQL
remains `inline_dependencies: unattested`: the compiled graph is analyzed on
its own, but manifest dependency IDs do not prove the expansion equivalence.

Non-dbt inputs omit `producer_evidence`; their absence does not certify
execution. This additive root evidence is part of the planned 3.0.0 protocol
contract, not retroactively part of published protocol version 2.0.3.


## TASK-161 ordered typed statement-state graph

`physical_sequential_state_graph_plan(bundle, initial_states)` constructs a Rust-library
proof view over the **same canonical** ordered lifecycle interpretation. Its `Exact`
graph contains an ordered node for every SQL statement, complete before/after live
relation bags with matching typed schemas, per-statement mutation counts or
SELECT TRUE/NOT TRUE occurrence witnesses, and explicit physical dependency
edges. An edge refers either to a complete caller-attested initial population
or the last earlier statement that produced the physical relation version.
Read statements do not invent producers; DROP removes the version and RENAME
moves the physical identity. Nodes expose full SQL NULL/duplicate frequencies
and schema-backed exact value domains, not merely row counts.

Any unsupported SQL, missing prestate/schema/source producer, implicit transaction
or dialect/session law remains `Residual`; proven contradictions are
`Impossible`. This is an additive Rust API, **not** a new JSON root or a
claim of native transaction semantics. TASK-162 owns transaction semantics,
TASK-164 the full independent TASK-84 script certification.


## Ordered lifecycle SELECT checkpoints (TASK-160)

`physical_ordered_lifecycle_plan(bundle, initial_states)` adds a Rust-library physical proof surface without changing the serialized JSON protocol. It consumes canonical analyzed statements and the complete caller-attested source bags. An `Exact` result includes all write transitions, one live catalog and typed schema snapshot after each SQL layer, and intermediate single-source `SELECT` bags with preserved row occurrence ordinals, SQL NULL, typed output column frequencies and the complement of rejected (NOT TRUE) source occurrences. Typed schema evidence comes from the live relation catalog and preceding ALTER mutations; the read evaluator is shared with row-local INSERT SELECT.

A known-dropped source is `Impossible`; an unattested missing source, unsupported projection/producer, vendor session/transaction law or missing schema remains `Residual`. No implicit catalog rows, independent intermediate producer bags or engine-specific DDL behavior are fabricated. Parent TASK-83 release verification remains separate.

## TASK-144 bounded logical-view execution and multistep CTE proofs

Ordinary logical CREATE VIEW remains a definition layer, not a physical
insertion. The additive Rust `physical_finite_view_read_plan` reads one
complete caller-attested source bag, re-evaluates its bounded row-local view
definition and consumer, and returns exact producer/terminal values, original
source-occurrence identities, nullable integer bounds and closed-world
absence. It cannot accept an independently supplied view population.
Unproved expressions and multiple sources remain typed `Residual`.
`physical_ordered_cte_read_plan` instead executes canonical ordered writes
and feeds the resulting post-write table as the only physical source of the
final bounded CTE read, retaining every transition and terminal bag.

Known CREATE VIEW variants needing session or engine execution laws retain
their producer layer but optionally emit `write.view_execution_unknown: true`.
This marker is only present for unproved materialized, temporary, conditional
creation/alteration, column-renaming, engine-specific view options, execution
security contexts or explicit routing to a target relation. It prevents the bounded
physical view proof from claiming `Exact`. Absence of the marker is not a
general native-engine execution certificate; only the documented finite
source-local logical view subset is proven. The remaining native vendor laws
are independently classified as unverified, never certified by parser success.


## Joined UPDATE FROM / DELETE USING physical effects (TASK-150)

A normalized UPDATE or DELETE may carry optional `write.joined_source` with the independent
relation name and alias. Its presence requires a complete, caller-attested physical
source population as well as a complete target population. `query.sources` and
`query.dependencies` identify that same source; it is **not** a freely
constructed intermediate table. The executor evaluates the target/source
WHERE predicate with SQL three-valued logic on the unchanged target preimage.

An UPDATE changes each selected target occurrence once only if **exactly one**
source occurrence matches. Multiple source matches are `Residual`, even
when a particular native engine chooses one nondeterministically. DELETE
USING has existential semantics: one or more TRUE source matches remove a
target row exactly once, with false/unknown matches preserving that row.
One read-only, nonrecursive CTE can serve as the joined source when its
producer is a row-local projection/filter over one complete, independently
attested physical source. The optional `joined_cte_source` carries its canonical
producer; the resulting local bag is recorded in
`PhysicalWriteTransition::intermediate_states()` and cannot be inserted as a
free caller-supplied state. Recursion, opaque projection, shadowing and more
complex scopes remain typed unsupported boundaries. Missing source snapshots,
unproved comparisons, target self-sources and multiple physical joined inputs
likewise remain non-exact. Source and target bags are never conflated.

`affected_target_ordinals`, complete before/after populations and
RETURNING preimages/postimages obey the same standalone write contract.
Exact value frequencies and bounds are computed from the resulting complete
bag. This is a bounded TASK-150 child, **not** TASK-81 parent signoff or
native vendor law certification.


## Single-target UPDATE/DELETE physical effects (TASK-149)

Canonical UPDATE and DELETE operations retain the target's complete physical
before/after bags, including duplicate rows and SQL TRUE/FALSE/UNKNOWN selection.
`PhysicalWriteTransition::affected_target_ordinals()` exposes the zero-based
prestate row occurrences selected by each UPDATE/DELETE, so distinct duplicate
rows remain independently identifiable; ordinals are relative to that
transition's complete `before()` snapshot, never an inferred output position.
The physical executor uses the original row for all SET expressions; UPDATE
RETURNING projects the updated row, while DELETE RETURNING projects the removed
preimage. Only direct, distinct, unqualified target columns are represented by
`returning_columns`; opaque vendor projections remain unsupported.

An UPDATE assignment with `"default": true` means an explicit SQL `SET
column = DEFAULT`, not `NULL`. Its `value` field is a non-executable placeholder
and must not be interpreted as a computed literal. Exact execution requires an
authoritatively attested target-column scalar default and complete schema
evidence, otherwise the physical state is Residual. All other assignments
omit the optional marker. Full poststate and RETURNING domains are derived from
the actual physical population; they are not parser-only or source insertion
claims. This is bounded TASK-149 evidence, not TASK-81 parent signoff.


## Targeted INSERT conflict and RETURNING evidence (TASK-147)

A normalized INSERT can optionally carry `insert_conflict` with `action:
"do_nothing"` and explicitly ordered `target_columns`. The physical
interpreter certifies row suppression only with a complete target population,
an independently enforced matching PRIMARY/UNIQUE key and proven tuple equality.
It checks collisions against earlier inserted rows from the same statement as
well as the prestate. An unsupported or absent key declaration never licenses
an inferred conflict.

An INSERT with direct named RETURNING columns may include
`returning_columns`; the independent `PhysicalWriteTransition::returning()`
returns exactly those columns for actually inserted target rows, excluding
skipped conflict rows. `PhysicalWriteTransition::returning_exact_domains(schema)` derives exact, schema-backed returned-column value frequencies, including empty return bags. Missing schema and projection evidence are Residual.
Native IGNORE/REPLACE behavior, unscoped OVERWRITE, inferred conflict targets,
DO UPDATE and vendor error/sequence behavior remain explicit unsupported or
Residual, not plain append.

This is bounded TASK-147 child evidence, not TASK-80 parent signoff.



### Canonical table sampling evidence (TASK-136)

When a SELECT samples a physical table using `SAMPLE` or `TABLESAMPLE`, its query protocol can include a `sampling` array. Each entry identifies the physical table, zero-based FROM/JOIN occurrence, keyword, optional method (`row`, `bernoulli`, `system`, `block`), typed literal quantity and unit, optional `SEED`/`REPEATABLE` value and whether bucket/offset options require further evidence. Unknown quantity/seed expressions are represented by `null` rather than inferred.

Each entry reports `membership: "residual"`, **including seeded sampling**. A parsed algorithm or seed never proves an engine-independent selected row set; exact survivor counts, interval bounds, and rejected physical row identities need a native deterministic sampling oracle. Sampling never permits a direct or set-branch physical page to treat the unsampled source as the complete terminal bag. An unsampled query omits `sampling` entirely.

This document describes the single active SQL Semantic Protocol contract. Its version is always the Cargo package version emitted through `PROTOCOL_VERSION`, and `schema/protocol.schema.json` carries the same version as its `protocol_version` constant.

Versioned contract files are immutable historical snapshots. Runtime code, release automation, and active-contract tests use the unversioned paths so a version bump updates content rather than requiring path renames.

## Deterministic direct pagination (TASK-133)

A plain SELECT with named output-column ORDER BY and a literal nonnegative LIMIT/OFFSET,
FETCH ONLY or TOP may carry canonical `row_shaping` containing positional sort keys,
direction, optional explicit NULL position, offset and limit. The same representation
is shared with ordered set operators; source-specific syntax is not carried into the
domain model. Direct FETCH/TOP WITH TIES may carry optional `with_ties: true`;
when absent the historical row-shaping JSON is unchanged. Set-operator WITH TIES,
OFFSET-only, percent pagination, sampling and unsupported expressions remain unproven.

The public `physical_finite_page_bag_plan` and
`physical_finite_page_membership_plan` require a caller-attested complete
physical source and source schema. It proves exact per-row identities, survivors,
rejections, terminal bag and finite output domains only when the ordering is unique
over the entire source for ordinary LIMIT/FETCH/TOP, integer comparison semantics
are certified, and NULL ordering is explicit wherever NULL occurs. Direct WITH TIES
selects the entire boundary peer group without inventing a tie breaker; a tied
row's reported order position is its peer group's lower rank. Unresolved ties
under ordinary pages are **Residual**. Contradictory enforced source schema is **Impossible**.
For a direct one-source `SELECT DISTINCT`, the complete physical bag is
deduplicated by SQL not-distinct tuple equality, including NULL, before the
final page bound. A source row may contribute to the selected tuple even when
its identical peers do not create additional terminal multiplicity.
`terminal_contributors` preserves each terminal row's attested physical
provenance. `DISTINCT ON` keys are read from the canonical aggregation;
non-key projected differences require a deterministic, attested leading-key
ORDER BY or return Residual. Exactness here certifies the *output bag*, not
unspecified order or the identity of an arbitrary SQL peer winner.

This operator-local proof does not certify nested pagination, pagination after
JOIN/GROUP/QUALIFY, vendor execution or TASK-76 parent acceptance.

## Bounded producer and consumer pagination (TASK-135)

A directly projected, independently ordered single-source CTE page followed
by an ordered outer page carries `nested_page`: authoritative physical source,
positional output/source column mappings and distinct `inner`/`outer`
`row_shaping` contracts. Applying a final offset to the original physical
source rather than to the inner page is unsound. The public
`physical_finite_composed_page_plan` proves both boundaries sequentially
against one complete physical input bag and emits exact selected/rejected
source identities, the full terminal bag and finite typed terminal domains.
A requested absent tuple is Impossible; incomplete schema, unclear ties,
implicit NULL order and non-copy producers remain Residual. A parenthesized
single-source set branch with certified local ORDER BY/LIMIT is evaluated
before enclosing UNION/INTERSECT/EXCEPT multiplicity and any set-level page.
Its `membership.branches[].row_shaping` retains the local page, while
`physical_finite_set_tree_plan` reports selected and `page_rejected_row_ids`
separately from SQL FALSE/UNKNOWN predicate rejections.
`physical_finite_set_tree_membership_plan` proves absent terminal tuples
Impossible only after constructing the complete original and terminal bags.
Uncertified branch peer identity, branch WHERE+LIMIT without a proven
WHERE-before-page execution law, unsupported coercions, or stochastic
source ordering stay Residual. DuckDB oracle evidence does not certify
native vendor runtimes.
TASK-76 parent acceptance remains independent.

## Finite literal tables and bounded transformations (TASK-137, TASK-138)

Simple source-free `VALUES`, typed literal-array `UNNEST`/`EXPLODE`, deterministic schema-attested `SELECT * EXCEPT/EXCLUDE/RENAME/REPLACE` over finite VALUES, and fixed-key integer SUM PIVOT or named-column UNPIVOT may carry `finite_table` on the canonical query. The
`kind`, `columns`, positionally aligned `column_types` (`integer`, `text` or `unknown`),
and complete positional typed literal `rows` are the
operator law; consumers must never reconstruct array membership from SQL
text or per-column value domains. Duplicate rows retain distinct producer
identity, and SQL output order is *not* certified unless an independent
ordering operator proves it. UNNEST ordinality starts at one, while
BigQuery-style WITH OFFSET starts at zero. Empty array proof requires a
declared integer element type. The declared type remains in `column_types`
even when its output domain is Empty. All-NULL `VALUES` rows retain `unknown`
type evidence rather than inventing an integer type. Untyped empty arrays, opaque collections,
source-column fanout, unproved casts, correlated LATERAL, sampled tables,
and vendor-specific generator semantics remain residual.

For `star`, `pivot`, `unpivot` and `grouped` operators, the nested `source` object is the complete original typed input bag. `grouped` proves `GROUP BY` over a single finite VALUES/UNNEST/EXPLODE integer column with explicit `COUNT(*) AS name`. It can consume the result of an exactly attested two-source `INNER JOIN` over single-column integer equality, represented as a `joined` finite table. The `joined` node has exactly two independent complete `joined_sources` bags and an exhaustive `join_pairs` vector of left/right positional indices; unequal and SQL NULL-key pairs are NOT TRUE and never selected. The grouped node owns the complete intermediate joined bag and its row contributors, so duplicate matches contribute to COUNT independently. SQL NULL forms one group in an unjoined source. HAVING, non-equality joins, lateral/opaque arrays, unproved coercions and arbitrary producer DAGs are not exact. `contributors` is a positional list of nonempty arrays of indices into `source.rows` for each output row. These references preserve duplicates, original row identities and fanout; the consumer never needs SQL to recover provenance. Unsupported and dynamic-schema variants remain explicit Residual rather than guessed relations.

A single noncorrelated derived `SELECT *` over an explicitly typed, named source-free `UNNEST` is a narrow exact `star` projection with an unchanged typed output bag. Its canonical `source` retains the complete original array rows and each output row's contributor index, including duplicate and SQL NULL positions. Positional alias rewrites, filters, deeper producer chains, joins inside the derived producer and correlated `LATERAL` are not promoted without independently proven source identities. A parent consumer needs no SQL reparsing to recover these facts.

For attested finite integer equality joins the physical proof distinguishes all candidate source pairs into exact SQL TRUE, FALSE and UNKNOWN classes; `joined_not_true` is exactly the union of FALSE and UNKNOWN. The terminal COUNT(*) bag is computed from the same shared, complete joined source multiset. No native vendor runtime equivalence is inferred solely from parser acceptance.

Anti joins and `NOT EXISTS` preserve SQL NULL on unmatched left rows, and `EXISTS` rejects the NULL key through UNKNOWN without narrowing the projected domain. The whole-scope `condition_exactness` stays residual for most of these cases (S064 is the lone exact one), but that does not make every local join-witness direction residual: S055 (LEFT ANTI), the non-equi S058/S059 and the repeated-source S062/S065 keep exact qualifying and rejected join witnesses even though their condition exactness is residual. The join-witness directions themselves are residual for S060 (`computed_join_comparison`), for S061 and the derived-`LATERAL` S152 (`join_condition_not_single_column_comparison`; MSSQL's differing LATERAL AST yields a non-column comparison and reports `computed_join_comparison`), and for the composite join trees S063/S064 (`composite_join_tree`). S062-S065 exclude SQL NULL from the projected domain only because an ordinary equality key is proven; S058/S059/S060/S061/S152 stay Unbounded. The TASK-203 frozen cell matrix and independent DuckDB evidence are owned by `docs/task-203-acceptance-freeze.json` and `tests/task_203_join_lateral_certification.rs`.

The independent physical API `physical_finite_table_plan` computes all
source and terminal rows, their identities and exact domains from these canonical facts and can prove
a requested row absent from the complete bag. This does not certify arbitrary
table-function execution or TASK-77 parent acceptance; those gates are
maintained by `docs/task-137-acceptance-freeze.json` and `docs/task-138-acceptance-freeze.json`.

## Inputs and deterministic identity

`inputs` contains every analyzed input unit. An input has a unique `id`, source metadata, dialect, and its statements in source order.

Implementations should preserve caller order and generate deterministic IDs when the caller does not provide one. The canonical generated form is `input-0001`, `input-0002`, and so on, with width expanding rather than imposing an input-count limit. IDs are opaque references to consumers; only uniqueness and determinism within equivalent analysis matter.

Inline source labels are optional. File sources retain their path. Raw SQL text is intentionally not part of the semantic protocol.


## Optional output cardinality and distribution goals

Result goals are **caller requests**, not SQL-derived facts and not part of
`condition_exactness`. The Rust API `AnalysisBundle::set_outcome_goals(&[OutcomeGoal])`
evaluates typed requests against each target layer's composed output; unrequested
analyses retain byte-identical JSON and omit `outcome_goals` entirely.
Requests target `layer_id` rather than a relation name so parallel and
multi-outcome bundles cannot silently redirect them. `select_targets` drops
goals for outputs outside the selected graph while retaining the original
identities for selected layers. The SQL, dbt, and ODCS adapters share the same
evaluation path once an `AnalysisBundle` is constructed. If source schemas,
constraints or comparison evidence are enriched after goals are set, their
assessments are reevaluated so stale constructive witnesses cannot remain feasible.

Each goal has optional `rows`, optional `groups`, and complete `distributions`
per named **output** column. Histogram values are canonical typed scalars,
including a distinct NULL value; their counts must sum to `rows`. Zero-count
histograms can represent empty results. A group count means the number of
*surviving result groups* after HAVING, not source rows, and is only comparable
directly to output rows for an ordinary non-grouping-sets GROUP BY.
A goal cannot alter column domains, source row membership, or downstream
witness obligations. A consumer must not infer a source-row count from a
requested output count.

The `assessment` includes `status` (`feasible`, `unsatisfiable` or
`residual`), a reason and proven `min_rows`/`max_rows` bounds.
`null` as a maximum means no finite maximum has been proved.
`feasible` is reserved for a constructive witness: a source-free literal
singleton, an ungrouped global aggregate's single output row, or an
empty external source through a plain row-preserving projection.
Impossible singleton row counts, inconsistent full histograms,
duplicated values in a single-column DISTINCT output (including repeated
NULL), and mismatched simple GROUP BY output/group counts are
`unsatisfiable`. These proofs do not depend on independent sampling
of predicate intervals.

Joins may expand or contract row multiplicity, DISTINCT can collapse
tuples, grouped aggregates transform input rows into result groups,
QUALIFY/window predicates affect surviving ranks, and NULL comparison
behavior changes which tuples are duplicates. Without a proven witness
for all interactions, a request remains `residual`; exact row-condition
predicates alone never upgrade output cardinality to exact. Grouping sets,
nontrivial distributions, nested row-shaping, and unproven cross-layer
multiplicity remain residual rather than guessing feasible output goals.
An unknown output column, duplicate target or histogram entry is a
caller-input error rather than a semantic feasibility result.

### Constructive result witnesses

A feasible assessment includes a typed `witness` field; residual and unsatisfiable
assessments have no witness. These are **whole-input** obligations, not evidence
that a source predicate happens to match an existing dataset:

- `singleton` proves an ungrouped aggregate or source-free constant query has one row.
- `empty_sources` requires the complete named physical source relations to be empty.
- `source_rows` fixes the count of a direct unmodified relation projection
  and optionally maps complete typed column histograms to physical source columns.
- `join_pairs` requires independent integer-key physical inputs, each with
  one matching row for every key in `0..pairs-1`. It supports exact equality
  INNER, LEFT, RIGHT and FULL joins, with no other rows, predicates or row-shaping.
- `groups` constructs `groups` distinct physical integer keys with
  `rows_per_group` source rows each, using exact COUNT(*) HAVING obligations
  where present. No other source rows or grouping sets are admitted.
- `ranked` constructs one selected row per integer-key partition (or
  `rows` strictly ordered rows in the single global partition), using the
  existing exact ROW_NUMBER predicate and explicit NULL ordering. Global
  unpartitioned `ROW_NUMBER <= k` also proves the bound `max_rows = k`.
- `set_tuples` carries the exact branch obligations for one resulting
  tuple, repeated for `tuples` independent integer-key values. If a
  one-column histogram is included, values are used instead of generated
  keys. For UNION/INTERSECT/EXCEPT ALL, `scale_by_value_rows` means each
  branch's matching tuple count is multiplied by that histogram value's
  requested frequency. DISTINCT operators require unit multiplicities;
  every emitted tuple remains distinct, including NULL equality.

Positive proofs for integer-key classes require compatible, complete
`source_schemas`, no active constraints on the controlled sources,
and independent external source boundaries. The admitted construction
deliberately excludes unsupported functions, additional filters,
unmodeled producer-layer cardinalities, shared sources, and complex
cross-column distributions; those requests remain `residual`. A parenthesized
set branch with its own LIMIT or FETCH cannot be treated as an unmodified
physical-source boundary, even when its projected columns are direct copies.
The existing typed row-membership witnesses remain authoritative for
the join, set, grouped and rank operators: a positive goal never turns
unknown comparison semantics into an exact source witness.

The optional root property is additive and absent by default. The
application and active protocol version remain aligned through Release
Please. Consumers accepting opt-in goals must handle all three statuses,
including `residual`; `sql-tdg` TASK-30 can use these typed requests
without reparsing SQL.


## Typed constructive witness algebra (TASK-67)

The optional `layers[].composed_semantics.constructive_witnesses` collection
normalizes existing operator-local typed semantics into one parser-independent
proof format. Each record identifies its operator and originating layer,
with independent `qualifying` and `rejected` directions.

- `feasible`: one or more **sufficient** conjunctive cases at the named operator
  boundary. A case consists of typed `obligations` with explicit proof
  `strength` (`sufficient`, `necessary`, or `equivalent`).
- `impossible`: a supported operator proves no case of that classification.
- `residual`: proof or physical-source realization is missing. This must not
  be interpreted as either a possible or impossible output row.

The canonical obligations cover coupled Boolean SQL truth on a shared row,
row cardinality and forall/exists bounds, NULL-sensitive tuple comparisons,
absence of join partners with preserved NULL-extension sides, grouped counts with contributor tests, strictly
ordered window predecessor rows, correlated EXISTS/IN membership cases,
independent branch tuple multiplicities with SQL NULL-safe set equality,
output cardinality, state counts, and producer realization requirements.
The set witness count describes **one candidate tuple**, not total output rows.
Where the legacy local case exposes typed column domains, they are retained
rather than reconstructed from SQL.

`ConstructiveWitness::logical_and` and `logical_or` combine the independent
matching/rejection case directions. `logical_not` only swaps TRUE and NOT TRUE
when the caller has genuinely proven a two-valued (non-UNKNOWN) expression;
otherwise the qualifying direction stays residual. Case combinations do not infer joint satisfiability from independently
sufficient examples: AND returns a residual when the two directions lack an
identical proven construction, and only certifies impossible when mutually
contradictory exhaustive equivalence evidence is present. Direct conflicting
output/state cardinalities and identical-row contradictory SQL truth are
rejected, but no complete SMT or cross-layer solver is claimed.

`local_pending_producers` and optional
`composed_semantics.constructive_pending_producers` list intermediate
relations that must be realized through their producers. The `physical_sources`
array is specific to the named producer, not the enclosing terminal layer; an
empty array means its leaf sources could not be established. These names are
**not writable physical source tables**. Operator-local `feasible` does not prove
that all terminal outputs can be jointly achieved, that every raw input row
is classified, or that a CTE can be inverted. TASK-68 owns independent
physical-source realization and transitive DAG proof. TASK-69 onward extends
bag, operator, and whole-workload laws. No unverified coverage-manifest cell is
upgraded from this local proof normalization.

The Rust APIs are `local_constructive_witnesses` and
`local_pending_producers` over `ResolvedComposedSemantics`.
`schema/protocol.schema.json` owns the optional, versioned, closed wire
contract. Existing operator witnesses remain available for migration, but
the canonical typed obligations are the new consumer-facing proof format.

## Closed-world bag-count transfer foundation (TASK-69)

The Rust API exposes `BagEvidence`, `BagScope`, `BagLaw`,
`BagCountProof` and `BagCountTarget` as conservative cardinality
**laws**, not as whole-source constructive witnesses. Evidence must
identify either a complete relation or the complete multiplicity of one
SQL-equal candidate tuple. Incomplete candidate sampling is never a
proof of zero occurrences or anti-membership.

Candidate tuples must carry the same typed `BagTupleIdentity` across
operands; unmatched or unknown identities remain residual. A physical
source identity records provenance, **not** logical population equality:
separately filtered branches can have different tuple counts despite
originating from the same table. `BagPopulationIdentity` is an explicit
upstream attestation that two operands have the same counted logical
bag, including the same tuple-producing expressions and predicates for
candidate-tuple counts. Only when both the physical source and the population
identity agree do aliases and self-joins intersect compatible count
constraints. For tuple counts the tuple identity must also agree.
Conflicting evidence for a proven identical population is impossible;
otherwise its distinct counts must not be conflated.

Given complete evidence, `BagLaw::SetTuple` reuses the *existing*
`SetMultiplicityRule`, including SQL NULL-equal DISTINCT/ALL tuple
counts, checked SUM, MIN, and subtract-clamped-at-zero semantics.
Other explicitly authorized transfer laws cover row-preserving
projection, DISTINCT, one grouping key versus global aggregation,
rank-prefix counts with proved strict ordering, known-key equijoins,
and append/delete/update counts with complete affected subsets.
DELETE and UPDATE require a right operand scoped as
`BagScope::AffectedRows`, distinct from the entire input relation;
sharing its physical source does not equate the two populations.
Join pair multiplication is only valid when **all** candidate keys are
proved equal and non-NULL; unknown key relationships fail closed.
NULL join keys never compare equal under ordinary SQL equality.

For mixed-key joins, `BagKeyHistogram` represents a complete
physical key-frequency distribution keyed by canonical typed
`ConstraintValue`. Its required `BagKeyExpressionIdentity` names the
underlying physical expression, independent of the SQL alias. Histograms
from the same physical source must agree **only when this key-expression
identity also agrees**; two different join columns of one self-joined
table can have different histograms, but their total physical row counts
must still agree. `equijoin_key_histogram` computes exact output
frequency under INNER, LEFT, RIGHT, FULL, SEMI and ANTI equality joins.
It distinguishes SQL NULL comparisons from set NULL-equality,
computes duplicate-pair products per key, preserves unmatched source
keys and counts repeated aliases using one physical histogram. It
rejects inconsistent shared-source distributions as impossible and
returns residual for unproved coercion/collation, unknown join kinds
or cardinality overflow. The caller must attest that the histograms
are complete and the keys are exactly comparable expressions; this
is not a replacement for upstream value-domain or type evidence.

Results distinguish bounded, impossible and residual. Bounds, even exact
bounds, are **not** certificates that a physical-source fixture exists;
`BagCountProof::assess` only establishes entailed, impossible or
unproved count targets. A residual never means an impossible row.
Arithmetic overflow never silently produces a false finite upper bound.

The existing emitted contract owns set multiplicity
(`set_operations[].operation.multiplicity_rule`) and typed
`set_tuple` / `set_result_tuple` obligations. The extended optional
`constructive_witnesses[].{qualifying,rejected}.cases[].obligations`
now also admits a `closed_world` obligation with a physical
`boundary` and one of two scoped `coverage` variants:

- `entire_relation`: enumerate every row of the named physical
  relation, including all potential join partners or subquery candidates.
- `candidate_tuple`: enumerate every row equal to one candidate
  output tuple under set NULL-equality; `branch_identity` and
  positional `columns` identify its complete equivalence class.
  This does **not** assert the underlying relation is empty.

For unmatched joins and subquery membership the canonical local
witnesses additionally require an entire-relation closure, and
zero-count EXCEPT/INTERSECT/UNION cases require candidate-class
closure. An intermediate/unresolved boundary cannot be passed off as a
physical table. The schema closes both forms against unknown fields,
and the same emission path is used for direct SQL, dbt and ODCS.

The Rust evaluator still requires a caller to supply **proven**
closed-world source scope and operator applicability. A typed closure
obligation is a demand on the generator, not an assertion that the
physical data has already been constructed. Whole-DAG physical-source
realization, arbitrary predicates and complete generator sign-off
remain upstream/downstream release work under TASK-68 and TASK-91.
No unverified coverage-manifest cell is promoted solely from this
operator-local work.

## Source schemas
For dbt inputs, `catalog.json` is the authoritative source of warehouse-introspected columns and
types when a relation is present there. When a physical dependency or a physical relation referenced only by a canonical constraint
is absent from the catalog, `manifest.json` column `data_type` declarations are accepted as
lower-authority schema evidence when the declared schema is complete. Both the local and
referenced physical sides of a foreign key require typed schemas even without any consuming SQL
layer. Constraint-required columns missing from a selected schema are reported explicitly;
model-produced relations are not synthesized as new physical sources. The adapter never lets a manifest declaration override
catalog evidence. Missing declared datatypes fail explicitly with the affected relation and column
names rather than being guessed. `analyze_dbt_manifest_with_schemas` supports the same
typed schema validation and `dbt_manifest` provenance without a catalog; it is equivalent
to `analyze_dbt_artifacts` with an empty catalog. With no catalog, every physical
dependency must have declared columns and types; absent declarations fail with the relation
name. The CLI uses this path only when the default adjacent `catalog.json` does not exist.
An explicitly provided catalog path is mandatory even if it is missing.

Optional `source_schemas` metadata carries typed schema evidence for physical source relations.
Each entry has a canonical relation identity, its columns, and may include `source_kind`.
`dbt_catalog` means warehouse-introspected evidence; `dbt_manifest` means declared fallback
evidence. Caller-supplied generic schemas omit `source_kind` unless an adapter attached provenance.

Datatypes use one parser-independent recursive model rather than dialect-specific names. The model
covers booleans; signed and unsigned integer widths; exact decimals; floating point; character,
binary, and bit strings; dates, times, timestamps, and intervals; UUID; JSON/semi-structured
documents; arrays; maps; structs/tuples/nested records; unions; enums; sets; nullable wrappers;
table-valued types; geometry/geography; PostgreSQL regclass and text-search values; and explicit
custom, any, unspecified, and trigger types. Nested fields carry their own canonical datatype.

Dialect syntax is normalized at the protocol boundary. Equivalent storage aliases intentionally
collapse to one logical type. Timestamp variants retain a common `timestamp` datatype for 1.x
compatibility, with optional `timestamp_zone` on each schema column (`with_time_zone` or
`without_time_zone`). When SQL metadata does not explicitly prove a timezone, the field is
omitted. Catalog, manifest, ODCS physical-type, and caller-supplied schema evidence use this
same representation. JSON, JSONB, Snowflake VARIANT/OBJECT, and Redshift SUPER normalize
to `json`; representation-only wrappers such as ClickHouse LowCardinality normalize to the
underlying logical type. Semantically relevant nullability remains explicit.
Unrecognized vendor or user-defined types are preserved as `custom` with their name and
modifiers.

`SchemaColumn::from_sql_type` accepts dialect-specific datatype syntax and performs this
normalization through sqlparser. Consumers can alternatively construct the canonical `DataType`
directly. Raw sqlparser AST types never appear in the protocol contract.

Text comparison evidence is explicit: an optional `text_comparison_law: "binary"`
comes with nonempty `comparison_evidence[]` carrying source identity and enforcement.
A `collation` name without that evidence does not grant comparison semantics.
These facts apply equally to constraints on text keys, foreign-key joins and accepted
values. Distinct bytes under unproved comparison laws remain residual.

This metadata exists so consumers such as test-data generators can interpret unbounded or
literal-constrained source columns without maintaining a second SQL parser or private schema
contract. When no typed schema metadata is supplied, `source_schemas` is omitted rather than
inferred.

Source schemas are evidence supplied by the caller; they do not weaken or replace analyzed value
domains. Consumers combine the declared type with `composed_semantics.column_domains` and must
still treat unknown, empty, or unresolved semantics explicitly.


### ODCS v3.2 schema evidence

ODCS v3.2 YAML is an external metadata evidence source for the same protocol-owned schema and
constraint types. Adapter-created source schemas use `source_kind: "external_metadata"`. Schema
objects resolve `physicalName` when present and otherwise `name` through the same canonical
relation resolver used by SQL and dbt.

For datatypes, ODCS `physicalType` is preferred and normalized through the selected SQL dialect.
`logicalType` is lower-authority fallback evidence. Existing dbt catalog and dbt manifest schema
evidence retains higher authority during bundle enrichment, but contradictory ODCS evidence is
surfaced explicitly instead of being hidden by precedence.

ODCS `required`, primary-key positions, property uniqueness, relationships, and enums map into
the canonical `relation_constraints` representation. ODCS declarations use
`external_metadata` constraint provenance and `unknown` enforcement. External contract
references are resolved only from contracts explicitly supplied to the adapter; the adapter does
not perform network or filesystem fetching.

## Typed predicate-domain literals

When typed source-schema evidence is available, predicate-domain literals are checked against the
canonical datatype before a domain can participate in the exact row-condition contract. Exact
boolean, integer, validated date and time literals retain their canonical literal type; integer
literals used with decimal columns normalize to decimal literals. Integer bounds are range-checked
against declared signedness and bit width. Lossy numeric coercions are never treated as exact.

Comparison domains remain available for typed string, floating point and timestamp predicates,
but row-condition exactness is `conditional` while warehouse settings have not been declared.
The `comparison_assumptions` array identifies each assumption and its dependent condition:
`binary_collation` for case-sensitive binary string comparison, `no_char_padding` for CHAR,
`no_nan` and `signed_zero_equivalent` for numeric comparison, and `session_time_zone`
for timestamps whose literal needs session interpretation. A caller may attest settings using
the library `AnalysisBundle::declare_comparison_assumptions` API, repeatable CLI
`--assume <name>`, or `comparison_assumptions` in analysis-manifest JSON. The dbt CLI path
accepts the same CLI option. Each requirement is retained with its condition identity and a
`declared` boolean; declared assumptions are also listed at the root. `exact` means all
requirements were attested, `conditional` means requirements remain open and no residuals
exist, and `residual` means at least one predicate still cannot be represented.

An untyped comparison with the text literal `'NaN'` additionally retains a
`comparison_semantics` residual `where:nan_implicit_cast`: no combination of
collation, padding, no-NaN or signed-zero assumptions proves the missing
string-to-number coercion law. With no source type, S040 is therefore Residual,
not merely Conditional. TASK-179 owns warehouse-specific adjudication.

A cross-column `OR` such as the original S010 `amount > 1 OR id > 0`
retains a single row-coupled Boolean condition. With authoritative signed
integer source types for **both** columns of one physical source, the
`condition_exactness` status can be `exact`: the public Boolean tree and
TRUE/NOT TRUE source-row witness preserve SQL NULL and cross-column correlation.
It does **not** derive separate scalar intervals from each disjunct and does
not constrain the projected `id` domain. Without those source type facts, on
floating-point sources or across multiple relations, it remains Residual.
This scoped promotion is source-independent and does not attest native vendor
execution or downstream producer semantics.

For **untyped string comparisons**, neither the source's binary collation nor
the absence of fixed-CHAR padding is inferred from a parsed SQL literal.
Both `binary_collation` and `no_char_padding` must be attested until the
source datatype is known. With a catalog-backed VARCHAR column only binary
collation remains necessary for ordinary equality; fixed CHAR retains its
explicit padding boundary. This prevents S039's `name = 'abc '` from being
declared exact by attesting collation alone.

A timestamp without time zone compared to an offset-free typed literal is unconditional exact
when schema evidence explicitly identifies the column as timezone-free. A timezone-aware
timestamp comparison with an explicitly timezone-aware literal and numeric UTC offset is also unconditional exact.
Unqualified timestamp types remain conditional. Contradictory timezone-free schema evidence
and an offset-bearing literal produce Unknown with a `literal_type_mismatch` residual,
never an invented domain; declaring `session_time_zone` cannot override that conflict.

SQL typed literals recognized by sqlparser include `TIMESTAMP '...'`,
`TIMESTAMP WITH TIME ZONE '...'`, and the `TIMESTAMPTZ '...'` alias.
The AST's literal precision and timezone qualification are preserved when deciding
whether a scalar value is certified. `TIMESTAMPTZ` and `TIMESTAMP WITH TIME ZONE`
require a literal offset; without one, the literal itself remains unsupported,
even before source comparison. An offset on plain `TIMESTAMP` or explicit
`TIMESTAMP WITHOUT TIME ZONE` also remains unsupported: engines can discard it,
so column schema evidence cannot silently reinterpret that literal as an instant.
An offset-free, timezone-free literal compared with a timezone-aware column
still requires `session_time_zone`. Declaring this comparison assumption does
not evaluate unsupported literal coercions. Accepted offset spellings for
explicitly timezone-aware literals are `Z`/`z`,
`+HH`/`-HH`, `+HHMM`/`-HHMM`, and `+HH:MM`/`-HH:MM`; these all
normalize to signed `HH:MM` form.

Timestamp bounds use a single parser-independent textual value contract:
`YYYY-MM-DD HH:MM:SS[.fraction][offset]`. A literal `T` separator is normalized
to a space; seconds are required; trailing fractional zeros are dropped, including
the decimal point if the fraction becomes empty. The wall-clock portion is not shifted
by the analyzer. An explicit offset is normalized to `+HH:MM` or `-HH:MM`;
`Z` and `z` normalize to `+00:00`, and `+HH` / `+HHMM` normalize to
`+HH:00` / `+HH:MM`. Offsets beyond 14 hours are not accepted.
Fractional literals require an explicit precision modifier in 0..6 and must fit it;
unattested engine defaults and precision-reducing rounding/truncation remain unsupported.

- `timestamp_zone: without_time_zone` only emits offset-free bounds; an offset-bearing
  literal instead gives Unknown and a residual.
- `timestamp_zone: with_time_zone` emits the normalized offset when explicit. An
  offset-free bound represents local wall time and requires `session_time_zone`
  evidence before the condition can be exact.
- An unqualified timestamp column preserves a normalized literal, but remains
  conditional on `session_time_zone` because its storage timezone semantics are unknown.

Malformed, noncanonicalizable or unsupported precision/zone-qualified literals
produce an unsupported expression and Unknown output, with a `computed_expression`
row residual when used in a predicate. A later source-typing failure may instead
produce a `comparison_semantics` or `literal_type_mismatch` residual.
String comparisons lacking a typed schema use the same binary-collation requirement as
typed strings, so no schema path is silently declared exact. NULL-only conditions
do not depend on any comparison setting. NaN is excluded by the declared `no_nan`
assumption; signed zeros compare equal under `signed_zero_equivalent`.
Binary, document, collection, geometry, search, vendor-defined, and otherwise opaque
types remain residual until exact scalar comparisons are specified.

Lexical strings are never implicitly converted to typed DATE, TIME, TIMESTAMP, or numeric domains.
Without schema evidence, lexical-literal domain derivation is preserved without claiming
datatype-aware coercion semantics.

### Schema-reference validation

When typed schema evidence exists for a physical relation (caller-supplied, dbt
catalog, manifest-declared, or ODCS), a query reference to a column absent
from that schema produces `unknown_schema_column` and a row-condition
`analysis_diagnostic` residual. Such a query must not be treated as an
exact composed outcome. Without schema evidence, lack of a declaration alone
does not prove the reference invalid.

Constraint enrichment validates local key and column references and referenced
foreign-key columns against every available relation schema. Constraints with
missing columns are not emitted as valid facts; they instead produce
`invalid_constraint_column` on the relation's constraint metadata. Accepted
values incompatible with a declared scalar datatype similarly produce
`incompatible_accepted_value` without emitting that constraint. Opaque
types are not rejected based on unsupported conversion guesses. For dbt
relationships tests, when the resolvable `to` target contradicts the
`depends_on` target, `inconsistent_relationship_target` is emitted and
the foreign key is withheld. Validation applies to canonical constraints
regardless of their original adapter or SQL DDL source.

## Relation constraints

Optional `relation_constraints` metadata records parser-independent relation and column
constraints for named relations. It is separate from transformation semantics and from
`source_schemas`; a relation can therefore carry metadata independently of transformation semantics.
Plain schema-only `CREATE TABLE` also creates an explicit empty relation definition layer;
conditional, vendor and unsupported queryless forms remain explicit residuals.

Each relation entry contains a deterministic `constraints` array. Relation-scoped unsupported
metadata remains in that entry's optional `diagnostics` array. Diagnostics that cannot be
assigned to a canonical relation are emitted once in the optional top-level
`constraint_diagnostics` array.

Constraint `kind` is one of:

- `primary_key`: ordered `columns` forming the declared primary key.
- `unique_key`: ordered `columns` forming one declared unique key.
- `foreign_key`: ordered local `columns`, `referenced_relation`, and ordered
  `referenced_columns`. Local and referenced arity must match.
- `not_null`: one non-null `column`.
- `accepted_values`: one `column`, a finite typed `values` array, and the source `quote`
  setting.

Accepted values are emitted as typed scalar objects so strings, booleans, integers, unsigned
integers, non-integral numbers, and null remain distinguishable. Non-integral numbers retain a
deterministic textual representation instead of being round-tripped through floating point.
Canonical values contain literal semantics, never opaque SQL expressions. For dbt
`accepted_values`, `quote: true` preserves JSON scalar typing and string values as strings.
With `quote: false`, string metadata is SQL syntax and is normalized only when it is a portable
scalar literal: NULL, TRUE/FALSE, signed or unsigned integers, JSON-compatible non-integral
numbers, or standard single-quoted SQL strings with doubled-quote escaping. Any other raw
expression emits `unsupported_dbt_accepted_value` and the adapter does not emit that
accepted-values constraint. Consumers can therefore compare `ConstraintValue` directly with the
canonical column `DataType` without parsing SQL.

NULL admission is part of the canonical constraint semantics. Primary-key and `not_null`
constraints reject NULL. Unique-key, foreign-key, and accepted-values constraints apply to
non-NULL values and admit NULL unless a separate `not_null` constraint applies to the same
column. For accepted values, a `ConstraintValue::Null` entry records literal metadata but is not
required for NULL to be admissible. The public `RelationConstraint::admits_null` method exposes
this rule directly to library consumers.

Composite keys are not flattened into independent single-column facts. Multiple different unique
keys and foreign keys can coexist. Distinct primary-key definitions for the same relation are not
silently resolved: both facts remain present and the relation emits a
`conflicting_primary_key` diagnostic. Invalid or unresolved foreign-key metadata fails or emits
an explicit diagnostic at the adapter boundary rather than guessing a target. The dbt adapter
normalizes foreign-key and `relationships` targets from manifest resource unique IDs, exact
canonical relation names, and dbt `ref(...)` or `source(...)` references. Self-referencing
relationships resolve to the attached canonical relation. A target that cannot be mapped to a
relation present in the manifest emits a relation-scoped `unresolved_foreign_key_target` or
`unresolved_relationship_target` diagnostic and no foreign key. A `relationships` test with
multiple candidate target dependencies emits `ambiguous_relationship_target`; a resolvable `to`
that disagrees with its dependency emits `inconsistent_relationship_target`. Neither dependency
edges nor unexecuted tests attest FK target identity or physical enforcement.

Independent accepted-value constraints for the same column and quoting semantics are conjunctive,
so their canonical value set is the deterministic intersection. An empty intersection remains
present and emits `unsatisfiable_accepted_values`. Conflicting dbt quoting semantics are retained
with `conflicting_accepted_values_quoting` instead of choosing one declaration.

Every constraint carries one or more `evidence` items. Evidence separates:

- `source_kind`: `sql_ddl`, `dbt_constraint`, `dbt_test`, or `external_metadata`.
- `source_id`: deterministic identity of the declaration/test that supplied the fact.
- `enforcement`: `enforced`, `not_enforced`, or `unknown`.

Identical semantic constraints from multiple sources coalesce while retaining all distinct
evidence. Enforcement is evidence-specific. SQL only records `enforced` or `not_enforced` when
the parsed DDL explicitly states it; otherwise it is `unknown`. dbt model/column constraints and
generic tests are declarations/assertions, so their enforcement is `unknown` rather than inferred
from an adapter or warehouse.

Canonical relation constraints are source-independent. Every supported adapter that can provide
equivalent evidence must translate it into these same constraint types rather than defining a
source-specific representation.

Direct SQL analysis normalizes parser-supported column- and table-level `PRIMARY KEY`, `UNIQUE`,
and `FOREIGN KEY` clauses, column-level `NOT NULL`, and finite accepted-value sets expressed as
non-negated `CHECK (column IN (...))` constraints. CHECK expressions that cannot be represented
safely as a finite accepted-value set emit an `unsupported_check_constraint` diagnostic instead
of being guessed or silently dropped. The dbt adapter normalizes explicit `primary_key`, `unique`,
`foreign_key`, and `not_null` declarations plus built-in `unique`, `relationships`,
`not_null`, and `accepted_values` tests from `manifest.json`. Unsupported attached dbt generic test kinds are reported with an `unsupported_dbt_test`
diagnostic rather than silently disappearing. Singular tests, which do not carry
`test_metadata`, are reported as `unsupported_dbt_singular_test`. A built-in test whose tested
resource cannot be identified is reported as `unattributed_dbt_test` and emits no constraint. If
a test cannot be scoped
to a canonical relation, its diagnostic is emitted in the bundle-level
`constraint_diagnostics` array instead of being dropped.

Built-in dbt tests are carried only when their execution config preserves the canonical constraint
meaning. The default `severity: error`, `warn_if: "!= 0"`, `error_if: "!= 0"`, and
`fail_calc: "count(*)"` are compatible. A non-empty `where`, non-default severity or threshold,
non-null `limit`, or non-default `fail_calc` produces `unsupported_dbt_test_config` and the
adapter does not emit a stronger unconditional constraint. dbt `check` constraints use the same
`unsupported_check_constraint` diagnostic as unsupported SQL CHECK semantics; other unsupported
dbt constraint types, including `custom`, use `unsupported_dbt_constraint`. The catalog artifact
does not contribute constraint facts.

Constraint metadata is preserved through target selection. Key facts are not propagated through
projection, join, aggregation, set operations, INSERT, or MERGE simply because a source key exists.
Consumers must treat absent derived-key metadata as unknown. The public
`AnalysisBundle::enrich_relation_constraints` plus the canonical constraint types provide the
adapter-neutral enrichment boundary for external metadata producers.

## Transformation layers

A `layer` points to exactly one statement through `input_id` plus zero-based `statement_index`. The layer records:

- `produces`: named relations or an anonymous query result
- `consumes`: relation names referenced by the local statement
- optional `write_kind`: `definition`, `append`, or `conditional_mutation` for named relation writes
- `composed_semantics`: the transitive, outcome-focused result after following producers

Named datasets use `{"kind":"relation","name":"..."}`. Anonymous query results use `{"kind":"anonymous","layer_id":"..."}`, which makes them addressable without inventing a physical relation name.

The statement stored under the referenced input is the local semantics for that layer. `composed_semantics` is deliberately separate. A resolved composed result contains physical leaf dependencies, composed column domains, and the final output with transitive lineage. Composition does not rewrite or flatten local joins and predicates into a synthetic SQL statement.

If composition cannot be trusted, it is emitted as `status: "unresolved"` with one of `missing_producer`, `ambiguous_producer`, `cycle`, `partial_producer`, or `unsupported` plus diagnostics. Producers must not guess through these states.

A query-backed CREATE is a `definition` write and fully defines its named relation. `INSERT INTO ... SELECT` is an `append` write: the source query is analyzed normally, so the inserted rows retain dependencies, output value domains, and lineage, but the write does not describe rows already present in the target. `MERGE` is a `conditional_mutation` write and records the source dependencies, match condition, and normalized update/insert/delete clauses. Every normalized UPDATE assignment and INSERT value stores both its expression and its conservative `domain`. For MATCHED branches, the match condition and additional clause predicate constrain those write domains; safe equality propagation can transfer a known interval across equal columns. Non-matching branches do not incorrectly assume the positive match condition. Unsupported DML forms remain explicit diagnostics rather than being treated as complete transformations.

These per-write domains describe values the MERGE can introduce or assign. They do not claim to describe the complete post-MERGE table because untouched target rows can remain. The relation therefore continues to compose as a partial producer even when individual written values have precise intervals.

## Dependency graph

Each consumed relation has a graph edge from its consumer layer. `resolution` is one of:

- `resolved`: exactly one producer layer was selected
- `external`: no producer exists in this bundle and the relation is intentionally treated as an external leaf
- `missing`: a producer is required but unavailable
- `ambiguous`: more than one producer could satisfy the relation
- `cycle`: following the producer participates in a dependency cycle
- `partial`: an in-bundle append or conditional mutation writes the relation but does not fully define its contents
- `unsupported`: the relation could not be composed safely for another explicit reason

This distinction matters because an external warehouse table is valid input, while a missing intermediate model is an incomplete bundle. A partial edge still links the downstream reader to the DML writer, but composition stops with `partial_producer` instead of inventing complete target lineage.

Unrelated SQL inputs remain separate connected components in the same protocol document. Components contain their layer IDs and determine final outcomes independently.

## Final outcomes

`graph.components[].final_outcomes` contains the terminal datasets for that component. A component may have multiple final outcomes. A cyclic or otherwise unresolved component may have no final outcome and must carry a diagnostic explaining why.

The protocol does not define a single global "final query". This allows one invocation to describe multiple independent transformation chains and multiple terminal datasets.

All transformation outcomes are always present in `layers`; terminal outcomes are not emitted as a separate reduced protocol. `final_outcomes` classifies which of those already-present outcomes terminate each component. A consumer can therefore operate on every layer, resolve only the referenced terminal layers, or select an individual outcome without asking the producer to regenerate or filter the protocol.

Each terminal layer uses the same `composed_semantics` representation as any other layer, including transitive physical dependencies, value domains, and output lineage. Outcome selection changes only what a consumer chooses to use, never what the protocol producer analyzes or emits.

## Set operations

The membership contract keeps branch-local source predicates, source-column domains, positional output mapping and exactness separate; it never intersects mutually exclusive UNION branches into an invented source witness. Each operation has `membership.tuple_equality: not_distinct` for NULL-safe whole-tuple equality, a `multiplicity_rule`, stable nested branch identities, and both `qualifying_witness` and `non_qualifying_witness` directions.

An `exact` direction contains one or more independently sufficient `cases`. Each case gives `output_tuple_count` and **all** `obligations` that must hold together for a single candidate output tuple. An obligation has `branch_identity`, `boundary: {kind, relation, tuple_columns}`, and `matching_tuple_count`. The tuple columns are in output order. Count zero is a **closed-world** assertion that no additional rows at that boundary both satisfy the branch filter and match the candidate tuple. Merely omitting an inserted row does **not** satisfy a zero-count obligation if pre-existing rows can match. A nonzero count is similarly an exact number, not a lower bound. Consumers must satisfy each branch's emitted predicates and value domains and honor source keys and other constraints; the existence of a logically sufficient plan does not assert that a particular candidate tuple is feasible under all external constraints.

For numeric literals with different representations (such as integer `1` and decimal `1.0`), an INTERSECT output domain stays explicitly unknown unless SQL equality and output coercion can be proven. This prevents a false empty-domain claim. Nested set nodes carry their own subtree witness evidence; a LIMIT/FETCH on an inner set applies to that inner proof, not unrelated sibling operations.

The analyzer proves plans for small (at most four-leaf) set trees made of independent, single-input, row-preserving SELECT branches with plain positional column references, provably exact branch conditions, known positional alignment and no set-level LIMIT/FETCH. It enumerates 0, 1 and 2 matching occurrences at each boundary, evaluates the complete recursive operator tree, and discards provably disjoint simultaneous positive-branch output domains. `UNION ALL` adds counts, `UNION DISTINCT` yields one when either side is present, `INTERSECT ALL` takes the minimum, `INTERSECT DISTINCT` needs both, `EXCEPT ALL` subtracts with a zero floor, and `EXCEPT DISTINCT` needs the left without the right. A duplicate count of 2 exposes cases that cannot be represented by boolean presence alone. Tuple equality treats NULLs as matching across positional columns.

A `boundary.kind: physical` names a directly loaded physical source; `intermediate` names a local or producer relation boundary whose upstream realization must be proven separately. Composed semantics retain every set operation with its `origin_layer_id`, including dbt compiled SQL models, so a consumer must not treat a CTE count as a direct physical-row insertion recipe. Branches reusing any underlying physical dependency are residual because their row-count obligations cannot be chosen independently. Unsupported predicates, casts, expressions, aggregates, joins, distinct leaf projections, name alignment, limits, ambiguous lineage, unsupported branch counts, or unavailable upstream evidence likewise yield `residual` with a stable `reason` and `origin`. Both witness directions are independent: a lack of positive proof never silently implies a negative proof.

The pre-existing query-level `condition_exactness` still describes the expressibility of the entire SQL query using independent source-column domains and joins alone. Thus it remains residual for set operators even when their **separate** `membership` witness contract is exact. Consumers must use the typed witness direction status, not upgrade the top-level condition exactness or derive their own set witnesses. The additions to `set_operation.membership` are a public contract change; consumers including sql-tdg TASK-24 must version-gate or feature-detect exact witness cases, and must continue to treat older or residual protocol outputs as unsupported for set-operation row generation. The crate and emitted protocol share one version, advanced only through the normal Release Please process.

A query that contains UNION, INTERSECT, or EXCEPT carries an optional `set_operation` tree alongside the existing query semantics. The tree is parser-independent and records `operator`, normalized `quantifier`, and recursive left/right operands. A leaf operand is `{"kind":"query"}`; nested operations use `{"kind":"set_operation", ...}`.

UNION ALL keeps `all`; an omitted quantifier normalizes to `distinct`. Dialect-specific MINUS syntax normalizes to `except`. BY NAME quantifiers retain their name-alignment semantics. Canonical output columns are composed by name only when both branches expose exactly the same unique column names (in any order), with the left branch fixing order. Non-bijective or ambiguous names emit an explicit unsupported-alignment diagnostic rather than invented NULL padding.

Set-operation outputs align positionally. Column names follow the left branch. Lineage combines the corresponding branch columns deterministically. Output value domains use the union for UNION, the intersection for INTERSECT, and the left domain for EXCEPT, retaining the strongest supported outcome constraint instead of applying UNION rules to every operator. An arity mismatch or an unresolved branch prevents the producer from inventing output columns and is reported with a diagnostic.

Column domains remain source-column constraints. Equal constraints from multiple branches can be retained. Different constraints on the same source column degrade to an explicit unknown domain because flattening branch-local alternatives into one scalar restriction would over-claim.

Portable set-level `ORDER BY` on named positional output columns combined with a
nonnegative integral literal `LIMIT`/`OFFSET` or `FETCH FIRST ... ROWS ONLY`
is emitted as the optional canonical `set_operation.row_shaping` object.
Its `keys` contain zero-based output `position`, `descending`, and explicit
`nulls_first` (or `null` if the dialect default is not attested); `offset`
and `limit` are nonnegative integers. This representation is syntax-independent
and does not itself assert physical feasibility. The closed-world finite set
tree evaluator certifies exact row counts and terminal domains only when
the source snapshots are complete, all sort values are integral, NULL ordering
is resolved, and ties between distinct projected tuples cannot affect the
truncation. Otherwise it returns a typed residual. Branch-local ORDER/LIMIT,
coercion/collation and CORRESPONDING remain explicitly unsupported
for complete population proofs. TASK-194's complete-source, two-column,
uniquely bijective UNION BY NAME case is separately certified by the
physical set-tree evaluator; its source-free witness stays Residual. The public JSON schema documents the optional
field; this is a protocol contract extension and consumers should version-gate it.

## Aggregation and grouping

Non-window aggregate calls use expression kind `aggregate_function`, distinct from ordinary scalar `function` and `window_function` expressions. Aggregate arguments preserve scalar expressions, `*`, and qualified wildcards. The `distinct` flag belongs to the aggregate argument list, while `filter` contains a normalized predicate or null.

A SELECT carries an optional `aggregation` object when DISTINCT or GROUP BY changes row semantics. `distinct` records duplicate elimination, `distinct_on` preserves PostgreSQL-style DISTINCT ON expressions, and `group_by` is null, `all`, or an ordered list of grouping elements. Grouping elements distinguish ordinary expressions from GROUPING SETS, ROLLUP, and CUBE without exposing sqlparser AST types.

Grouping expressions and aggregate arguments participate in physical dependencies and output lineage. HAVING is analyzed in the grouped SELECT scope, including projected aliases. Aggregate result predicates do not constrain their physical input columns: for example, `HAVING SUM(amount) > 10` is not emitted as a source-column domain for `amount`.

Parser-supported GROUP BY modifiers that do not have a safe protocol representation remain explicit diagnostics rather than being dropped.

## Window functions

Window calls use the expression kind `window_function`. The value contains the normalized underlying function plus a resolved parser-independent window specification:

- `name`: the local named window referenced by the call, or null for an inline specification
- `partition_by`: normalized expressions in SQL order
- `order_by`: normalized expressions plus explicit ascending/descending and NULL ordering when supplied
- `frame`: null when no frame was written, otherwise one `rows`, `range`, or `groups` frame with normalized start and end bounds

Frame shorthand such as `ROWS 2 PRECEDING` normalizes its semantic end bound to `CURRENT ROW`. Bounded offsets remain ordinary protocol expressions. Named windows are resolved only inside the SELECT that defines them. A named specification may safely extend inherited parts that are absent; attempts to replace an already inherited PARTITION BY, ORDER BY, or frame are left unsupported rather than guessed.

Window function arguments, PARTITION BY expressions, ORDER BY expressions, and frame offsets participate in dependency and output-lineage traversal. Ranking functions therefore derive lineage from their partitioning and ordering inputs even when they have no ordinary function arguments.

A QUALIFY predicate may resolve a direct projected alias back to its window expression. Window results do not create scalar source-column domains: comparisons such as `QUALIFY row_number_alias = 1` constrain the computed window result, not the underlying partition or ordering columns.

Unsupported function modifiers and window-ordering options remain explicit diagnostics instead of being silently dropped.

For a direct supported `QUALIFY ROW_NUMBER() = 1` or `QUALIFY ROW_NUMBER() <= N` (including an alias), the optional `window_witness` has a single `boundary`, physical or intermediate `partition_by` column identities, and ordered `order_by` keys. Each order key records explicit `nulls_first` and direction and requires `strict_unique: true`: generator inputs must give candidate and predecessor rows distinct ordering tuples. No implicit NULL ordering or tie breaking is assumed. `predicate` records `eq` or `lte` plus the nonnegative integer threshold. `qualifying` and `rejected` independently describe an exact inclusive range of rows preceding a candidate in its partition (`min_preceding`, optional `max_preceding`), `impossible`, or `residual` with a reason. A candidate with `p` predecessors has `ROW_NUMBER = p + 1`; `ROW_NUMBER <= 0` is impossible. Exact bounds also refine a projected matching ROW_NUMBER output domain; they do **not** create source-column scalar domains.

Exact local rank witnesses currently require one direct input, plain partition/order columns, an explicit NULLS FIRST/LAST, no explicit frame, no other row filters, joins or unsupported diagnostics. Consumers must satisfy the emitted strict ordering, partition identity and any upstream conditions. Arbitrary ties, implicit NULL placement, computed order keys, `RANK` and `DENSE_RANK` remain residual. When every ordering key is fixed by the partition keys, a rejected-row witness requiring predecessors remains residual because strictly distinct ordering tuples cannot be constructed. Projected-filter witnesses also reject outer grouping, TOP, and other row-shaping operations. This is a constructive proof for controlled witness rows, not a claim that existing source data has unique order keys. `layers[].composed_semantics.window_witnesses` retains local and upstream evidence with origin layer and input boundary classification. Such evidence does not automatically prove downstream row membership.

## Subqueries and table sources

Expression and predicate subqueries retain nested semantics rather than becoming parser-shaped or disappearing behind a generic unsupported value.

A scalar subquery is an expression with `kind: "scalar_subquery"`. EXISTS and IN/NOT IN use predicate kinds `exists` and `in_subquery`. SQL ANY/SOME/ALL produces a parser-independent `quantified_subquery` predicate with `operand` (typed expression), `operator` (canonical comparison), `quantifier` (`any` or `all`; SOME maps to ANY), and `subquery` (nested query semantics). The physical SQL-bound helper may certify finite uncorrelated scalar quantifiers from a complete physical source bag, including three-valued NULL truth and exact one-row Boolean/NULL projection. The predicate alone does not certify physical Exactness, particularly for nested correlations or vendor session laws. All three contain a `subquery` object with:

- `dependencies`: deterministic physical relations read by the nested query
- `correlations`: physical outer-scope columns resolved from qualified correlated references
- `output`: the nested projected output and physical lineage
- `predicates`: nested WHERE, HAVING, and QUALIFY semantics
- `diagnostics`: unsupported or unresolved semantics scoped to the nested query

Correlation resolution is lexical and conservative. A relation alias declared inside the nested SELECT shadows an outer alias with the same name. Ambiguous or unqualified references are not promoted to correlations without enough information to prove the binding.

A derived table is a local relation whose visible columns are exactly its projected output. Parent references cannot reach hidden columns from the derived query. For LATERAL derived tables, preceding visible FROM/JOIN sources are available while computing the derived output lineage, allowing qualified outer references to resolve without treating them as independent physical inputs.

Joins carried through referenced CTEs and derived tables keep their logical `left` and `right` relation participants, because one local relation can depend on more than one physical relation. Equality-column operands inside the join `condition` are different: when each local projection hop is a plain column copy, those operands are rewritten to the physical source relation and column. Computed, ambiguous, or otherwise unprovable mappings become explicit unknown expressions with an `unresolved_join_column_lineage` diagnostic rather than exposing a local alias as though it were physical. CTEs that are not referenced by the query contribute no dependencies or joins to that query's relation semantics.

Predicates inside a referenced CTE or derived table follow the same no-silent-loss rule. WHERE, HAVING, and QUALIFY predicates that reduce safely to independent source-column domains are carried onto physical columns through plain-copy lineage. An outer predicate on a plain-copy derived-table column is likewise resolved to its physical source before domain derivation. Predicates whose full row semantics cannot be represented by those domains are residual in the local scope's exactness contract. Predicates that cannot be mapped through local lineage, including comparisons over aggregate, window, CASE, or other computed local columns, also emit an `unresolved_local_predicate` diagnostic. The analyzer may still retain conservative domains where possible, but an unknown domain remains unknown through later intersections. Diagnostics from unreferenced CTEs do not leak into the enclosing query.

Table-producing factors that do not yet have a trustworthy output-schema representation, including unresolved table functions and UNNEST-like sources, emit explicit `unsupported_table_factor` diagnostics. The analyzer does not invent columns or silently drop those factors.

## Row-condition exactness

Source-column `column_domains` are useful only when a consumer knows whether they preserve the correlations needed to decide which source-row combinations qualify. Every query scope therefore emits `condition_exactness` with `status: "exact" | "conditional" | "residual"` and a deterministic `residual_conditions` list. A residual identifies a stable `reason`, its clause (`select`, `where`, `on`, `having`, `qualify`, `set_operation`, or `row_set_operator`), and a deterministic identity inside the scope.

Residual reason codes are stable consumer-facing identifiers. An individual residual is
emitted once for each distinct predicate-tree location, so two unsupported conditions
with the same code are not collapsed. The `identity` denotes the condition's path
within its owning SQL clause, while `origin` identifies the local scope or layer.

When a direct ordered SELECT has a **certified typed `row_shaping` operator**,
the meaning-preserving spellings `TOP n`, `FETCH FIRST n ROWS ONLY`, and
`LIMIT n` share the same `limit` residual identity and reason. This is
canonical row-selection metadata, not evidence of a complete physical source
bag or execution on another database engine. Non-certified TOP/PERCENT,
FETCH/session extensions and nested shapes continue to emit their explicit
unresolved syntax-specific residual. `WITH TIES` retains its distinct typed
`row_shaping.with_ties` flag and cannot be normalized into `LIMIT`.

| Reason | Cause |
| --- | --- |
| `cross_column_disjunction` | OR spans multiple source columns and therefore carries correlation not representable by independent domains. |
| `logical_not` | Logical NOT is not on the exactness allow-list. |
| `column_comparison` | A comparison relates source columns outside an equi-join. |
| `computed_expression` | A condition depends on a computed expression rather than a plain source column. |
| `comparison_semantics` | Comparison semantics are not established for the source datatype. |
| `literal_type_mismatch` | A scalar literal has an incompatible canonical type. |
| `lossy_coercion` | Numeric coercion would lose precision. |
| `out_of_range_literal` | A literal exceeds the source datatype's allowed range or precision. |
| `unknown_schema_column` | A referenced physical column is absent from available schema evidence. |
| `subquery_predicate` | A condition uses a subquery predicate. |
| `unsupported_predicate` | A normalized predicate is unknown or unsupported. |
| `constant_false_or_null` | A constant FALSE or NULL condition cannot be represented as independent column domains. |
| `having` | HAVING drops groups based on aggregate or grouped results. |
| `qualify` | QUALIFY drops rows based on window results. |
| `outer_join` | An outer-join condition cannot constrain both inputs as an inner-row equality contract. |
| `unsupported_join_kind` | A non-inner join kind decides membership through semantics not represented by domains/equalities. |
| `repeated_source_instance` | The same physical relation is read through multiple instances whose identities collapse in column domains. |
| `limit` | LIMIT affects which otherwise qualifying rows survive. |
| `offset` | OFFSET affects which otherwise qualifying rows survive. |
| `fetch` | FETCH affects which otherwise qualifying rows survive. |
| `distinct_on` | DISTINCT ON selects rows based on ordering within duplicate groups. |
| `table_sample` | TABLESAMPLE drops otherwise qualifying source rows. |
| `set_operation` | Set-operation row membership is not represented exactly. |
| `top` | TOP limits the qualifying row set. |
| `prewhere` | PREWHERE is parsed but not represented as an exact source predicate. |
| `connect_by` | CONNECT BY changes row membership through recursive traversal. |
| `analysis_diagnostic` | A condition-affecting analysis diagnostic prevents an exact guarantee. |
| `correlated_subquery` | A correlated subquery depends on an outer row outside the local domain contract. |

Typed string, floating-point, and timestamp domains normally retain their values and
use `comparison_assumptions` instead of residuals when comparison settings are
unknown. `comparison_semantics` applies only when no representable conditional
comparison semantics exists. Typed literal failures use `literal_type_mismatch`,
`lossy_coercion`, or `out_of_range_literal` as appropriate. An undeclared physical
column is classified as `unknown_schema_column` in the clause containing the
invalid reference, including `select` for projection-only references. Even
a projection-only invalid column prevents claiming exact row semantics,
rather than hiding an invalid schema reference as an exact result.

A bare boolean column, `NOT flag`, `IS TRUE`, `IS FALSE`,
`IS NOT TRUE`, and `IS NOT FALSE` are normalized to literal comparisons.
`IS NOT TRUE` and `IS NOT FALSE` use null-safe inequality and therefore
**admit SQL NULL**, unlike `NOT flag` and ordinary `= FALSE`.
When typed schema evidence is present, it must identify the column as boolean;
an incompatible datatype produces an explicit typed-literal residual.

For one query scope, `exact` means that before row-set shaping, a combination of source rows qualifies exactly when every emitted source-column domain is satisfied and every reported inner-join equality is satisfied. It does not mean that projection, ordering, grouping, or duplicate elimination preserve individual rows. Plain projection, `ORDER BY`, `GROUP BY` without `HAVING`, and ordinary `DISTINCT` therefore do not make the row-condition contract residual.

Exact predicate forms are deliberately allow-listed. Direct column-to-literal comparisons, `IS NULL`/`IS NOT NULL`, literal `IN`/`NOT IN`, literal `BETWEEN`/`NOT BETWEEN`, conjunctions of exact predicates, and disjunctions whose constraints refer to one source column can be exact. Inner joins can additionally use column equality plus safely reducible scalar filters such as `t.x = u.y AND t.a > 5`; the scalar join filter is also emitted in `column_domains`. Cross joins have no row condition and can be exact.

The CI differential conformance suite treats this allow-list as a completeness contract, not merely
a soundness bound: every allow-listed scalar shape must claim exact status and retain its expected
physical source-column domains when moved through plain-copy CTEs, derived tables, or producer
layers. Two- and three-relation equality joins must preserve physical equality endpoints across
explicit and implicit join syntax. Seeded predicate and join fixtures compare those claims with
DuckDB, and verify that unsupported shapes continue to report residual conditions rather than
claiming unsafe precision. Typed comparison checks cover portable scalar types, while string,
floating-point, and timestamp comparisons remain conditional until their comparison
assumptions are declared.

Resolved `composed_semantics.join_equalities` is the canonical consumer-facing representation of those correlations. Each entry names both physical leaf relation/column endpoints, a relation-instance identity, the join kind, and the originating transformation layer. Equalities from referenced CTEs, derived tables, and resolved producer layers compose transitively through plain-copy lineage. A column equality in `WHERE` between distinct relation instances, including comma/CROSS-join syntax, is represented as an implicit inner equality rather than an `unknown` scalar domain. Outer-join equalities are listed with their join kind while the scope remains residual. Repeated/self-joins remain residual when physical instance identity cannot be proven safely.



Typed `composed_semantics.join_witnesses` adds per-join **qualifying** and **rejected**
source-row obligations, retaining `origin_layer_id`, physical `relation`/`column`, and
distinct `relation_instance` identifiers. The canonical `comparison` is one of
`eq`, `neq`, `lt`, `lte`, `gt`, or `gte`; reversing the SQL operands also
reverses the comparison so the endpoints always follow JOIN left/right orientation.
`unknown_comparison_is_match: false` means a SQL `ON` comparison must evaluate
to TRUE, never NULL/UNKNOWN, for rows to match. In particular, an ordinary matched
comparison requires non-NULL keys. `column_domains` apply that TRUE-match law to
ordinary equality keys of INNER and LEFT SEMI joins, so the participating keys
exclude SQL NULL. RIGHT SEMI, ANTI, outer and null-safe forms stay unrefined. A
coalesced `USING`/`NATURAL` output key takes the union of its provenance column
domains and therefore still excludes NULL when both inner-equality inputs do.
With fixed source values, SQL's comparison settings still apply; this is not
proof that a specific pair of values matches.

Directions are `exact` (enumerated `cases`), `impossible`, or `residual`
(with a stable `reason`). A case `matched` requires at least one matching partner
(`min_matches: 1`, `max_matches: null`), allowing duplicates and multi-matches.
`left_unmatched` or `right_unmatched` require **zero** TRUE-matching partners
(`min_matches: 0`, `max_matches: 0`), including when a key is NULL.
A qualifying unmatched row for LEFT, RIGHT or FULL carries
`null_extended_side` (`right` or `left`); those NULLs are output padding and
must not be inserted as a real matching source row. Semi joins output only rows from
their preserved side with a match, anti joins only rows with no match. Rejected
directions describe source rows that do not independently produce an output row;
a FULL join has no such source-row case before downstream filtering.

The analyzer currently proves these witness directions only for one binary JOIN
whose ON/USING condition normalizes to a single physical column-to-column
comparison with unambiguous instance lineage. Self-joins preserve separate alias
identities even when both endpoints name the same physical relation. Join trees,
disjunctions, multiple ON terms, computed operands, null-safe comparisons,
unresolved projection lineage, row-changing upstream producers (including filters,
DISTINCT, aggregation, and LIMIT), and unrecognized join kinds emit **residual**
directions, never a guessed pair of witnesses. Upstream witness evidence is carried
with its originating layer through composition, not silently reinterpreted against
the downstream join. A local witness is resolved against physical input rows only when
any intermediate producer is proven to preserve source row membership, such as a chain
of plain-copy projections without filtering. A filtered stage may remove a matching
partner, so its join emits residual directions rather than an incorrect exact
physical-source non-match. The older whole-scope `condition_exactness` remains residual
for outer/semi/anti joins and repeated relations: proving a local join witness does
not automatically prove exact membership of the entire query. Consumers must inspect
both witness directions, the scope exactness, source datatypes and comparison
assumptions before treating a generated output as fully exact.

Everything else is default-denied unless analysis proves an exact representation. Residual cases include cross-column OR correlations, logical `NOT` outside the directly normalized negated forms above, non-equality column-to-column comparisons outside join equality, computed/function/CAST/pattern predicates, subquery predicates, `HAVING`, `QUALIFY`, outer/semi/anti or otherwise unsupported joins, repeated instances of the same physical relation, `LIMIT`, `OFFSET`, `FETCH`, `TOP`, `DISTINCT ON`, `TABLESAMPLE`, and set operations. UNION is currently residual as well, including branches with different constraints; INTERSECT and EXCEPT are residual.

Nested subqueries carry their own joins, column domains, and exactness contract. A correlated subquery is residual in its nested scope because its membership depends on the outer row. Resolved bundle composition carries this contract transitively. A composed layer is exact only when its owning query, every referenced CTE or derived-table scope, and every resolved ancestor layer are exact. Each composed residual includes an `origin` object containing the originating `layer_id` and scope identity, using `query` for the layer query and identities such as `cte:x` or `derived:d` for local relations. Residuals from unreferenced CTEs do not participate. Domain intersection is default-deny as well: once any contributing constraint for a column is `unknown`, intersection with known, unbounded, or empty domains remains `unknown` with its reason, so composition cannot accidentally regain false precision.

Analyzer diagnostics follow the same default-deny rule. Diagnostics that can affect membership become an `analysis_diagnostic` residual unless the AST construct was already classified directly. Diagnostics that are independently non-membership-only include ordering/layout diagnostics, output/lineage/wildcard diagnostics, and expression/function/window diagnostics when they occur outside a row condition; if the same expression occurs in a WHERE/ON predicate, the normalized predicate classifier supplies the residual. `unsupported_top`, `unsupported_prewhere`, `unsupported_connect_by`, `unsupported_limit`, `unsupported_fetch`, and set-operation diagnostics are not duplicated because their AST operators already create explicit residuals.


The diagnostic policy is deterministic. These diagnostics are non-membership metadata or output-shape concerns and therefore do not independently make a scope residual: `unsupported_order_by`, `unsupported_cluster_by`, `unsupported_distribute_by`, `unsupported_sort_by`, `unsupported_exclude`, `unsupported_select_into`, `unsupported_value_table_mode`, `ambiguous_output_lineage`, `unresolved_output_lineage`, `unresolved_wildcard`, `ambiguous_named_window`, `cyclic_named_window`, `unresolved_named_window`, `unsupported_window_order_option`, `unsupported_window_override`, `unsupported_group_by_modifier`, `unsupported_lock`, `unsupported_for_clause`, `unsupported_settings`, `unsupported_format_clause`, `unsupported_merge_output`, `unsupported_merge_insert_row`, and `unsupported_queryless_create_table`.

`unsupported_expression` and `unsupported_function` are also not converted directly from diagnostics because their membership effect is classified from the normalized predicate when they occur in a row condition. Likewise, `unsupported_top`, `unsupported_prewhere`, `unsupported_connect_by`, `unsupported_limit`, `unsupported_fetch`, `set_operation_arity_mismatch`, `unresolved_set_operation_output`, and `unsupported_set_operation_alignment` are not duplicated as `analysis_diagnostic` residuals because their owning AST construct already emits a specific residual condition. Every other statement-level or nested-query diagnostic is default-denied into an `analysis_diagnostic` residual.

NULL membership is part of the value-domain contract and is available through `ValueDomain::admits_null()`: `unbounded` admits NULL; ordered `ranges` do not; an include set admits NULL only when NULL is listed; an exclude set admits NULL unless NULL is listed; `empty` rejects NULL; and `unknown` returns an unknown NULL-membership result. Consequently, `IS NULL`, `IS NOT NULL`, `<>`, `NOT IN`, `IS DISTINCT FROM`, and range predicates preserve their SQL NULL behavior in the emitted domains.

## Certified calendar constants and opaque expressions (TASK-105)

Validated Gregorian DATE literal identity casts (`CAST`/`TRY_CAST`/`SAFE_CAST`)
emit the same `literal` expression and singleton `set` domain as their input.
YEAR/MONTH/DAY `EXTRACT` of a validated DATE literal emits an integer `literal`
and singleton domain. DATE threshold ordering and scalar negation preserve
inclusive/exclusive bounds; contradictory intervals emit `empty`. Copies from
one ungrouped local relation preserve these outcomes without expanding
transitive expression semantics. Joins and grouping do not certify constant
inheritance through this path.

Invalid or unproved temporal literals emit `unsupported`, never a guessed exact
value. Family-specific unsupported `feature` names include `temporal_literal`,
`temporal_extract`, `temporal_timezone`, `temporal_interval`, `json_literal`,
`json_path`, `nested_access`, and `nested_literal`. Existing generic `cast` and
`binary_expression` residuals retain the unsupported SQL spelling. Unknown output
domains preserve the expression's reason; opaque scalar function reasons name
the function. A `function` node records identity/arguments, not execution proof.
JSON document null is not representable as a scalar SQL NULL literal.

Pure source SQL NULL tests reuse the existing `null_test` and
`unknown_null_comparison` row constraints for temporal and nested datatypes;
these do not certify path extraction or nested equality. Timestamp comparisons
continue to require explicit zone evidence/assumptions. See the
[semantic boundary](semantics.md#temporal-json-and-opaque-expression-boundary-task-105)
and the executable variant inventory in `coverage-manifest.json`.

## Output value domains

Every projected output column carries a `domain` independently from the query's source-column `column_domains`. Source-column domains describe values required to satisfy predicates. Output domains describe values the produced expression can return.

The analyzer derives output domains only when SQL semantics make them safe. Literals produce singleton domains, boolean-valued expressions produce `{false, true}`, `COUNT` is bounded below by zero, and `ROW_NUMBER` is bounded below by one. A `QUALIFY` predicate on a projected alias can further refine that derived domain without incorrectly constraining the physical columns used by the expression.

CASE expressions use expression kind `case` and preserve an optional simple-CASE operand, ordered WHEN/THEN branches, and the optional ELSE expression. Their output domains are the conservative union of branch result domains. Each WHEN branch also emits `source_domains`, and the explicit or implicit ELSE emits `else_source_domains`. A reachable selection is represented as an OR of alternatives; the column domains inside one alternative are an AND. Selection domains account for earlier branches evaluating to anything other than TRUE, including SQL NULL behavior. Direct copies through CTEs and derived tables preserve the upstream CASE expression and its branch domains. During multi-layer composition, CASE branch domains are remapped through every proven plain-copy identity hop until they name physical source columns; if any hop is computed, ambiguous, missing, or otherwise non-invertible, that branch selection becomes explicit `unknown` instead of retaining an intermediate relation name as if it were physical. Unreachable branches are explicit, while conditions that cannot be reduced safely carry an unknown reason. CASE reachability is local to CASE control flow and does not intersect query-level `WHERE`, `HAVING`, or `QUALIFY` constraints; those remain separately available in `column_domains`. A CASE without ELSE includes SQL NULL as a possible result.

Safe constant integer unary and arithmetic expressions are evaluated with checked arithmetic. Functions, transforms, or bounds that cannot be proven safely remain explicit `unknown` output domains rather than guessed.

Output domains are preserved through multi-layer composition. A direct projection or rename of an upstream derived column retains the producer's domain in the composed final outcome. When that upstream expression is a CASE, the composed output also retains the CASE expression and its safely remapped branch source domains.

## OpenLineage interoperability

The SQL Semantic Protocol is the source of truth for semantic composition. OpenLineage is an export target, not part of the core model.

The library adapter emits resolved named layers as OpenLineage `DatasetEvent` objects using schema `2-0-2` and the `LineageDatasetFacet` schema `1-0-0`. The caller provides the dataset namespace and event timestamp because neither can be inferred reliably from SQL text. Composed physical dependencies become dataset-level lineage inputs, while transitive output-column lineage becomes field-level lineage inputs.

The adapter deliberately omits protocol semantics that OpenLineage does not represent directly, including predicate trees and value domains. Those values remain present in the original protocol document. Anonymous outputs and unresolved layers are not exported as datasets because doing so would require inventing identity or precision.

## Deterministic ordering

For equivalent inputs and configuration, producers must serialize arrays deterministically:

- `inputs`: caller input order; generated IDs follow this order
- each input's `statements`: source statement order
- `layers`: by input order, then statement index
- `produces`: named relations lexicographically, then anonymous results by layer ID
- `consumes`: lexicographic normalized relation name
- resolved `dependencies`: lexicographic normalized physical relation name
- composed `column_domains` and `output`: the local statement ordering rules
- `graph.edges`: consumer layer order, then relation, then producer layer ID
- `components`: by their earliest layer
- `component.layer_ids`: topological order where possible, using layer ID as the tie-breaker; for cyclic components use layer ID order
- `final_outcomes`: named relations lexicographically, then anonymous results by layer ID
- composition diagnostics: severity, then code, then input ID, layer ID, relation, and message

Object member order is not semantically significant.

## Example

`examples/protocol.json` contains three inputs. Two form a chain from `raw.orders` through `stage.orders` to `mart.orders`; the third independently reads `raw.customers` and produces an anonymous result. The example therefore demonstrates both related and unrelated queries, named and anonymous outputs, transitive semantics, graph components, and per-component final outcomes.


## Grouped aggregate and HAVING witness contract

A query containing HAVING now emits `group_witness`, alongside the existing `aggregation`, `predicates`, `output`, and conservative `condition_exactness`. This is a separate source-group proof, not a claim that ordinary independent row-domain constraints decide grouped membership. The object contains `boundary` (an input relation, physical or intermediate), ordered `group_keys` (column identities at that relation boundary), `aggregate` (`count_rows`, `count_values`, `sum`, `min`, `max` or null), `argument` (physical source column or null for COUNT(*)), normalized `predicate` (comparison and typed literal), and independently classified `qualifying` and `rejected` directions.

Each direction is `{ "status": "exact", "cases": [...] }` or `{ "status": "residual", "reason": "..." }`. Exact cases are alternatives. Each case requires `min_rows`, optional `max_rows`, `min_non_null`, optional `max_non_null`, and conjunctive `tests`. Row counts describe the **complete group** for the selected key at the source boundary, not a sample. A group key is identified by a `{ "relation": "...", "name": "..." }` physical column, including SQL NULL as a grouping value. Count limits are inclusive. Non-NULL counts concern the argument column, not the group keys. A test has `kind` (`every`, `some`, or `sum`), `operator`, and `bound` (the standard typed protocol literal). `every` and `some` quantify only non-NULL contributing values; `sum` constrains their arithmetic total. An exact empty case list means the direction is impossible for this group class.

For example `GROUP BY category HAVING COUNT(*) >= 3` requires at least three source rows with the **same** `category` for a qualifying group. A deliberately rejected **existing** group has one or two rows. A zero-row set does not constitute an existing grouped output; global aggregate queries without GROUP BY have a synthetic group even with zero source rows. For `COUNT(amount) = 0`, a grouped positive witness requires an existing group containing no non-NULL `amount` contributors. For SUM/MIN/MAX, non-NULL rows establish the aggregate comparison; an all-NULL group is an independently provable rejected case because the result is NULL and HAVING does not accept UNKNOWN. Aggregate DISTINCT and FILTER are currently residual rather than silently discarding their multiplicity/predicate semantics.

`layers[].composed_semantics.group_witnesses` collects evidence from the layer and resolved upstream producers, each with `origin_layer_id`, `boundary_kind` (`physical`, `intermediate`, or `unresolved`) and `witness`. **This is provenance, not a downstream exactness guarantee**. An upstream group witness cannot automatically be treated as an independently writable physical input or asserted to survive later relational operators. Unsupported or ambiguous producers remain residual or unresolved.

Exact local group plans are deliberately limited to one direct relation boundary, physical or intermediate, simple physical GROUP BY columns, one aggregate comparison against a supported numeric literal, and no WHERE, JOIN, QUALIFY, set operation, FILTER, DISTINCT aggregate or analysis diagnostics. Cases express necessary bounds and sufficient constructions for **membership under SQL semantics**, conditional on legal, representable source rows. Schema constraints and warehouse type/comparison assumptions must still be checked by the consumer before materialization. Other grouping variants (ROLLUP, CUBE, grouping sets, GROUP BY ALL), derived/non-row-preserving producers, disjunction, correlations, and computed HAVING expressions remain residual. The original `condition_exactness` may still say `residual` with reason `having`; it does not supersede the separate typed group witness contract.

This additive JSON field extends the strict query and resolved composition schemas and is version-gated as a breaking protocol change for consumers. `sql-tdg TASK-28` should consume these typed obligations, **not re-parse HAVING**. The local source group witness is emitted through direct SQL and dbt compiled model SQL using the same analysis path. A logically exact witness at an intermediate dbt model input is not an independently realizable *physical* witness without proving upstream input construction. Metadata-only ODCS sources supply canonical schema constraints but no synthetic SQL HAVING witness.

## Typed EXISTS and subquery-membership source witnesses (TASK-62)

A query may include an optional `subquery_witnesses` array, and the composed
outcome may include provenance-bearing `subquery_witnesses` entries with
`origin_layer_id`, `boundary_kind`, and `witness`. Each witness identifies
the `operator` (`exists`, `not_exists`, `in`, `not_in`), the outer and
inner source relations, correlation equalities, and the optional pair of
membership keys. Physical column names use the existing `{relation,name}`
endpoint shape. The inner column domains are source constraints on the
candidate population, not independent guarantees about the outer result.

`qualifying` and `rejected` are separate tagged directions:
`{status:"exact",cases:[...]}` or `{status:"residual",reason:"..."}`.
Exact case names describe typed construction obligations:

| Case | Source obligation | SQL truth |
| --- | --- | --- |
| `matching_row` | At least one correlated inner row satisfies the inner filters | EXISTS TRUE |
| `matching_non_null_key` | A non-NULL equal inner/outer key pair exists | IN TRUE, NOT IN FALSE |
| `no_candidates` | No inner row survives the inner filters or correlations | EXISTS FALSE, IN FALSE, NOT IN TRUE |
| `no_match_no_null` | Nonempty inner candidates, non-NULL outer key, no equal or NULL candidate key | IN FALSE, NOT IN TRUE |
| `no_match_null_candidate` | Nonempty inner candidates, no match, at least one NULL candidate key | IN/NOT IN UNKNOWN |
| `outer_null_nonempty` | NULL outer key and nonempty inner candidates, without a preceding equal match | IN/NOT IN UNKNOWN |

`NOT IN` must not be interpreted as a simple anti-join. A single NULL
candidate makes the nonmatching case UNKNOWN rather than TRUE. Duplicate
candidate values do not affect membership. For correlated conditions, the
matching/no-candidate obligations apply after correlation equalities and all
represented inner filters. The cases do **not** by themselves assert that a
whole query's other WHERE predicates or an upstream transformation are exact.

Proofs are currently limited to one distinct physical source instance on
each side, straightforward candidate-preserving subqueries, plain membership
columns, and conjunctive simple equality correlations. Unsupported shaping,
aggregate/window output, computed/multiple keys, joins, unproven comparisons,
non-equality correlations and ambiguous repeated physical relations are
explicit residual directions. Without proven nested column ownership, unqualified
inner columns are residual: SQL can resolve them to an enclosing scope when
the nested relation lacks the column. Explicitly qualify inner source columns. This is deliberately narrower than SQL syntax
support. Composed entries retain their origin even when an inner boundary is
intermediate or unresolved, and consumers must honor that boundary instead of
treating it as independently generated physical input. The pre-existing
`condition_exactness` remains the whole-query contract.

The same normalized SQL analyzer is used by direct SQL and dbt model SQL;
the ODCS adapter supplies metadata but does not invent membership evidence.
This schema addition is a protocol contract change and must be versioned
with the application.

## Coupled source-row boolean witnesses (TASK-63)

A query with coupled `AND`/`OR`/`NOT`, finite `IN`/`NOT IN` and
`BETWEEN`/`NOT BETWEEN`, supported computed comparisons or NULL tests,
or a safe LIKE prefix over one unambiguous source relation may carry a
`boolean_witness`; resolved composed outcomes retain it in
`boolean_witnesses` with `origin_layer_id` and `boundary_kind`. The
representation is **operator-local evidence**, not a promotion of
`condition_exactness` to exact or a replacement for output value domains.

`condition` is a recursive typed tree with `all` (AND) and `any` (OR)
nodes, each applying its children to the **same source row**. Supported leaf
nodes include `null_test` (`column`, `negated`),
`unknown_null_comparison` (`column`, always SQL UNKNOWN),
`integer_comparison` (`column`, `operator`, `literal`),
`integer_column_comparison` (`left`, `operator`, `right`),
`string_equality` (`column`, `operator`, `literal`),
`string_column_comparison` (`left`, `operator`, `right`), and
`string_prefix` (`column`, `prefix`, `negated`). A `residual`
leaf keeps a diagnostic reason. Column endpoints use physical relation
identity and source-column name. Integer comparisons are exact only for
catalog-confirmed bounded signed integer types and `i64` literals; without
type evidence the branch remains `residual`. Signed unary literal notation
(`-2` and `+3`) is normalized semantically rather than reparsed as SQL.
Logical operand sequences always contain at least two children. The proven
invertible expression subset includes identity arithmetic (`+a`, `a+0`,
`0+a`, `a-0`), explicit ordinary signed-integer CASTs and constant offsets
on such casts where every possible source value and computed result fits
the 16-, 32-, or 64-bit signed cast target.
The normalized `signed_integer_cast` expression stores `expression`, `target_bits`,
`cast_kind` (`cast`, `try_cast`, `safe_cast`) and `on_failure` (`exception`,
`null` or `runtime_dependent`). These fields retain the proven failure contract
even if a catalog proves that the conversion is total. Parser and target-type
syntax alone do not certify one ordinary CAST failure law, so ordinary CAST is
`runtime_dependent` until separate runtime evidence establishes an exception.
Only a total conversion may have its coupled witness inverted back to the source column. An unsafe ordinary cast may raise or follow a vendor conversion law, while an unsafe
TRY_CAST or SAFE_CAST may become NULL; neither is an exact source identity.
For finite, typed inputs, total TRY_CAST/SAFE_CAST narrowing outputs include
the exact successful signed integers and SQL NULL on overflow. Source-row
IS NULL/IS NOT NULL tests of these narrowing conversions reduce to exact
range/NULL obligations, while potentially throwing CAST stays residual.
Canonical finite decimal-to-integer and ASCII text-to-integer conversions
require demonstrated rounding-free integral values; source text further
requires an enforced binary comparison law with provenance. Integer
divisions and modulo are proved only for bounded, portable subsets and
mathematically excluded remainder outcomes; periodic predicates and
unattested runtime conversions remain residual. Uncast or overflow-prone
nonidentity arithmetic, functional and unattested collation-sensitive
predicates remain residual. A normalized `like_prefix` predicate is supported only when an
ordinary LIKE/NOT LIKE has exactly one trailing `%`, a nonempty unescaped
ASCII alphanumeric literal prefix, and a catalog-proven variable-width string
source column. The source-row `string_prefix` constraint is exact only after
both `binary_collation` and `no_char_padding` comparison declarations. A
wildcard-free LIKE/NOT LIKE with a portable literal pattern normalizes to
`string_equality` (`eq`/`neq`) under the same attestations: the pattern must
be a single-quoted literal without `%`, `_`, T-SQL class brackets, backslash
or non-ASCII bytes, with an inert single-character ESCAPE (absent from the
pattern, so it escapes nothing; `%` is inert here because a wildcard-free
pattern cannot contain the wildcard). Other
LIKE forms, ILIKE, embedded wildcards, active escape clauses, untyped or fixed-width
strings stay residual. An explicit single-character ESCAPE is supported only
when it cannot change the safe prefix or trailing wildcard. NULL is UNKNOWN for both LIKE and NOT LIKE.
Attested equality-family comparisons between two catalog-proven
variable-width string columns (`=`, `<>`, `IS DISTINCT FROM`,
`IS NOT DISTINCT FROM`) normalize to `string_column_comparison` with the same
attestation gate; MySQL `<=>` maps to `is_not_distinct_from` under the same
typed laws (exact for catalog-typed integers without attestations, attested
for text). Text ordering comparisons (`<`, `<=`, `>`, `>=`) have no proven
collation order and stay residual, as do ILIKE, SIMILAR TO, RLIKE/REGEXP,
PostgreSQL regex and `~~` operator spellings, `LIKE ANY`, COLLATE expressions
and fixed-width CHAR operands, in every parser-capable dialect. A successful
parse never implies regex-engine or vendor-collation parity. All supported predicates, including repeated-column conjunctions,
are solved jointly using bounded source-value partitions. Ambiguous relation
identity, mixed proven/unproven trees, or oversized searches remain residual.

Each `qualifying` or `rejected` direction has
`{status:"exact",truth:"true"|"not_true"}`,
`{status:"impossible"}` (only for exhaustive typed scalar truth regions),
or `{status:"residual",reason:"..."}`. `not_true` explicitly includes
both SQL FALSE and UNKNOWN. It is **not** a binary negation of each leaf;
consumers must retain the complete logical tree with SQL three-valued truth
rules, including nullable source inputs. An exact direction also requires at least one feasible truth assignment
within known signed-integer bounds. A contradiction (for example,
`int32_a > 2147483647 OR int32_b > 2147483647`) makes the qualifying
direction impossible when all typed scalar truth regions are exhaustively
covered, while the rejected direction remains exact. Independent correlated
columns and string sample representatives cannot establish impossible
directions from the absence of a sampled witness. Proven symbolic text
contradictions can: an ordinary attested text equality coupled with a NULL
requirement on either side, and a reflexive `<>`/`IS DISTINCT FROM` on one
text column, are impossible. An attestation-time impossible direction empties
every projected output domain exactly like an analysis-time one.
An SQL datatype alone does not establish a column's NOT NULL constraint.
When enforced primary-key, NOT NULL, or finite accepted-values constraints are available,
the analyzer rechecks the coupled truth directions against those restrictions, including
constraints added after initial composition by dbt or ODCS enrichment. An impossible
direction is downgraded to residual. Unknown enforcement, incompatible metadata and
foreign-key witness dependencies are conservative residuals. Rechecking can only
downgrade an existing direction; it never manufactures exactness. For identity-only *row-preserving* projections through named producer layers,
composition can map NULL-test-only witnesses onto one physical source relation
and change their `boundary_kind` to `physical`. Typed comparisons and
LIKE prefixes stay intermediate without physical source-schema and collation
parity proof. Filtered, limited, distinct or
otherwise row-changing producers retain the intermediate boundary. Computed projections, unresolved or many-to-one
lineage keep their intermediate/unresolved boundary. These proof statuses do
not establish general physical-lineage invertibility or satisfiability of
arbitrary warehouse constraints that the protocol does not represent. No Cartesian combination of independent scalar domains may substitute
for these coupled obligations.

The scoped exact subset is intentionally smaller than arbitrary SQL:
noninvertible or overflow-prone arithmetic and functional predicates,
unsafe cast forms, LIKE
under unknown collation, and nondirect physical lineage remain residual.
Independently valid scalar output domains are tightened by fully proven
conjunctive integer comparisons, including inverted cast offsets. Disjunctions
remain coupled obligations and never narrow an individual source column by
splitting its OR branches into a Cartesian product. The `boolean_witness`
owns all remaining same-row correlation evidence.

## DML state-effect contract (TASK-65)

Each recognized partial DML `write` contains a typed `state_effect` with
`initial_state: "caller_supplied"`. This is an explicit precondition: a
consumer must supply the complete actual target snapshot, including untouched
rows and duplicates. The analyzer **never** pretends the target starts empty.
`affected_rows` uses inclusive bounds and a `null` upper bound where no
safe bound exists. These counts are affected **target** rows, not source rows,
matched pairs or output rows.

`branches` preserve SQL order. Standalone INSERT SELECT uses
`{ "kind": "insert_query" }` and the owning query's output schema and
domains; UPDATE/DELETE use the existing normalized `update` assignments or
`delete` action, paired with the original WHERE predicate. MERGE carries the
ON `match_condition` in `write` and the per-branch matched/unmatched kind,
optional additional predicate, and action in `state_effect.branches`.
A branch predicate selects only rows for which it evaluates to SQL TRUE,
never FALSE or UNKNOWN. MERGE clauses have first-applicable-clause precedence,
so predicates from different branches must not be treated as independent
disjoint source domains. Multiple matching source rows can produce conflicts
or engine-specific errors; match multiplicity remains unproven.

`post_state: "apply_to_initial"` means the final relation is determined by
applying verified ordered effects to the real prestate, with unaffected rows
preserved, inserted rows appended, updated rows replaced and deleted rows
removed under bag semantics. It is **not** a proof of the complete final
relation. Only unrestricted `DELETE FROM target` emits
`post_state: "empty"` and `idempotence: "proven"`; all other forms say
`idempotence: "unproven"`. `residual_reasons` explicitly require row-count,
key/conflict, branch multiplicity and/or predicate verification. Duplicate
primary/unique keys must be checked against the target's current rows, not
inferred from SELECT lineage or a catalog alone.

The bounded UPDATE/DELETE subset has one named, unpartitioned target.
Row-local assignments, direct target-column RETURNING, one independent
UPDATE FROM / DELETE USING source, and one complete correlated EXISTS /
NOT EXISTS read source can be represented through canonical write predicates
and dependencies. These effects are exact only with the complete typed
target and source snapshots, unambiguous matching and enforced constraints.
UPDATE FROM with several matching source rows is Residual; DELETE USING has
existential matching. Qualified RETURNING resolves to the active target alias,
not an arbitrary relation. Partition-scoped mutations and unproved native
ORDER BY/LIMIT actions are rejected or retained as typed residual boundaries,
never treated as whole-table writes. Unsupported forms remain statement-level
Unsupported with an actionable diagnostic.
INSERT SELECT with write-changing modifiers is likewise unsupported. MERGE
branches that could not be normalized retain their explicit unsupported
actions. No newly recognized DML source claims complete produced-relation
semantics in the dependency graph.

This versioned field extends the existing strict `write` JSON schema and
the public Rust `WriteOperation::state_effect()` API. Since the active protocol
shape and write-kind enum change, this is a breaking contract change requiring
a major SemVer release through Release Please. Every SQL-bearing adapter that supplies actual DML uses the shared,
parser-independent representation. The current dbt manifest adapter creates
views from model SELECT SQL, not executed incremental DML statements, while
ODCS provides only metadata. Neither adapter may invent mutation effects.

### Canonical DML effects and observable row-count conservation

The bundle-level `state_effect` repeats the normalized `match_condition`
for MERGE ON and the explicit `target_columns` for INSERT SELECT; consumers
do not need to reparse SQL or reconstruct the join predicate and write mapping.
An unsupported MERGE branch adds `unsupported_action` to residual reasons
and retains its typed unsupported action with a cause.

For every partial mutation, the bundle contains a `write_effects` entry with
`layer_id`, resolved `target`, sorted resolved `sources`, the `state_effect`
and `target_constraints`. The latter is either a full canonical
`relationConstraintSet` including constraint enforcement, key columns and
provenance, or `null` when there is no evidence. `null` **does not**
mean an unconstrained target. Primary, unique, foreign-key, not-null, and
accepted-value constraints retain their normal canonical meanings. For
enforced primary and unique keys, generators must validate the candidate
poststate, including collisions with untouched pre-existing rows, before
claiming the mutation is feasible. SQL NULL in a unique key is not a primary
key value; use the canonical nullability and source-engine equality rules.

Every `state_effect.cardinality_rule` is conditional upon a successful SQL
statement and verified logical target-row action counts:

| Rule | DML | Resulting target count |
| --- | --- | --- |
| `initial_plus_inserted` | INSERT SELECT | initial + inserted |
| `initial` | UPDATE | initial |
| `initial_minus_deleted` | DELETE | initial - deleted |
| `initial_plus_inserted_minus_deleted` | MERGE | initial + inserted - deleted |

The Rust `WriteStateEffect::resulting_rows(initial, WriteRowCounts)` checks
this identity with overflow, invalid action kinds, more existing target rows
affected than available and unconditional-DELETE mismatches returning typed
`WriteCountError` values. It **never** predicts logical action counts from
input rows or proves feasibility against constraints by arithmetic alone.
`updated + deleted` denotes distinct pre-existing target rows; a conflicting
multi-source MERGE is residual until its match cardinalities are verified.

`selection_domains` on standalone UPDATE/DELETE and `domains` on each
`merge_clause` / effect branch are conservative **necessary** predicate
domains, not an unconditional witness that all rows in those intervals match.
The original predicate retains AND/OR and SQL UNKNOWN distinctions. For
MERGE NOT MATCHED branches, the anti-match obligation is separate from the
branch's local WHERE domain. SQL statement order, first-applicable MERGE
clause precedence and unsupported actions remain authoritative.


## Physical dependency graph and source-row proof (TASK-68, partial)

The active bundle graph optionally includes `graph.physical_nodes` and
`graph.physical_source_plans`. All plans reference the **same canonical nodes**
by typed `{ "kind": "source" | "layer", "id": "..." }` identities rather than
duplicating the producer definitions.

`physical_nodes[]` gives each node's `ref`, direct `inputs` references,
`produced_relations`, and `write_kind` (nullable for external physical
sources and anonymous read-only outputs). A source has no producer; a layer
has its direct dependencies. These nodes are sorted by reference identity and
shared by plans for multiple terminal layers.

`physical_source_plans[]` has one entry per layer in layer order:
`layer_id`, producer-first `node_refs`, distinct `physical_sources`,
independently assessed `qualifying`, `rejected`, and `zero_output`
constructive directions, and nullable `gap`. The directions use the same
typed `constructiveDirection` schema as operator-local proof cases.
`gap: null` means the **individual physical row** matching/rejection
classification has a sufficient proof, not that all requested output counts
or the entire DAG are jointly realizable.

`zero_output` is a separate closed-world sufficient construction for **zero
terminal output rows** when every transformation is a safe single-source
row-preserving projection or filter, a fully identified join, or an
ordinary non-empty GROUP BY key list over controlled sources (including
joins feeding GROUP BY/HAVING). Safe DISTINCT, single-source ranked QUALIFY,
and fully identified set branches (including UNION, INTERSECT and EXCEPT)
may also preserve empty input. Non-grouped expressions must be row-local:
a nested global aggregate such as `COUNT(*) + 1` cannot be certified
zero-producing on empty input. All participating physical leaves must be empty. It requires complete
control of the physical source with `0..0` rows, including explicit
`closed_world` evidence; it is never inferred for global aggregates,
opaque joined relations, sets, ROLLUP/CUBE/GROUPING SETS (which may
emit an empty grouping set), or missing producer evidence. This conservative construction
does not establish nonzero cardinality or prove that unrelated output
goals can be satisfied simultaneously.

Set-operation branch evidence additionally carries
`membership.branches[].empty_input_preserving`: an analyzer-proved,
single-source ordinary read or WHERE filter whose empty input cannot
produce output rows. This property is independent of the stronger
tuple-multiplicity `witness_boundary` proof. It lets a set terminal use the
canonical producer DAG to certify zero output even when nested views or
set-level ORDER BY/LIMIT prevent a positive tuple witness. An opaque leaf,
source-free SELECT, grouped global aggregate, or unsupported row shape
remains residual.

SQL query semantics, dependencies, source row/domain constraints, and local
witnesses retain their respective existing authoritative definitions. Physical
plans are an additional source-independent proof level, not a replacement
for complete operator-local contracts. Unsupported graph shapes remain
residual; downstream tools must not invent missing transformations or
reparse SQL to compensate.


### Independent and jointly requested whole-output row counts

The Rust APIs `physical_row_count_plan(bundle, layer_id, rows)` and
`physical_joint_row_count_plan(bundle, &[(layer_id, rows), ...])` return
`WitnessDirection` cases over typed `Rows`, `ClosedWorld` and
`OutputRows` obligations. These prove *complete physical input contents*,
not sample existence. A source-free, guaranteed singleton proves exactly
one output row and rejects incompatible counts.

For positive terminal counts, a fully row-preserving, unfiltered
single-source chain can inherit a complete schema-backed physical-source
construction. A further proven subset permits identity-preserving WHERE
filter chains: the complete physical source has exactly the requested number
of rows, **every** physical row satisfies the jointly verified SQL-TRUE
`RowTruth` predicate, and `ClosedWorld` excludes unmodeled qualifying
rows. This construction requires schema evidence and no unproved declared
source constraints or uniqueness.

Joint count plans deduplicate canonical physical sources *without discarding*
the qualifying predicate. A transparent terminal and filtered terminal can
share the same positive count. Distinct, exact integer and NULL-sensitive
positive predicates may also share a source when a schema-backed joint truth
check finds one common physical-row assignment. The emitted typed
`Rows.predicate` is a single `RowTruth` over an `all` Boolean tree,
not independently satisfiable candidate cases. When the shared conjunction
has no satisfying row, an exact transparent source count makes the complete
goal impossible; without that necessary source count, the result remains
residual because disjoint subsets could satisfy the filters. The assignment
budget, unproved source types, and detached collation assumptions also
remain residual, never impossible. Conflicting transparent source counts
are impossible. Different filtered counts are residual, since
a filtered output may contain fewer rows than its physical input. Joins,
aggregate multiplicity, sets and DML state transitions remain unsupported
for general positive cardinality.

### Complete physical join populations (TASK-94)

The canonical `JoinPopulation` obligation couples source-level join-key
columns, distinct relation instances, join kind, exact left/right source
row counts, exact output count, a typed key-assignment pattern, and
`closed_world: true`. It is sufficient only with exact source-level
`Rows` counts and `ClosedWorld(EntireRelation)` for every distinct leaf.
Named producers remain graph nodes, never independently writable sources.

`distinct_matched` assigns synchronized non-NULL integer keys `0..n-1`.
`common_matched` assigns key zero to every row, realizing SQL bag
multiplication even for two aliases of one physical relation.
`empty_left`/`empty_right` enumerate a complete absent partner population,
proving unmatched and NULL-extended rows as well as semi/anti absence laws.
`disjoint_keys` assigns key 0 to **all left physical rows** and key 1 to
**all right physical rows**, requiring two nonempty signed integer populations
with evidence for both values. Its complete-bag equality produces no TRUE
pairs. LEFT and RIGHT preserve their respective input counts, FULL preserves
the sum, and any NULLs appearing on the missing side are **synthetic output
NULL extensions**, not invented physical source rows. Both sides carry
closed-world `no_matching_partner` obligations. This pattern cannot be
combined with other join populations on shared keys without a compatible
joint histogram and does not prove physical SQL NULL key insertion.
`mixed_matched_unmatched` certifies a complete bag with exactly one
matching key-zero row per side; the remaining left rows use key one and
the remaining right rows use key two. LEFT emits `left_rows` rows, RIGHT
emits `right_rows` rows, and FULL emits `left_rows + right_rows - 1`.
A matched-pair obligation and two separate non-matching row variables
prove both TRUE and NOT TRUE directions. The pattern needs at least two
physical rows per side and attested signed integer domains containing
0, 1 and 2. It does not assert that physical SQL NULL keys can be
inserted, and without a compatible joint histogram it is not composed
with another join population.
`mixed_duplicate_right` is the finite duplicated-match extension: one left
row matches two right rows on key 0; remaining left rows use key 1 and
remaining right rows key 2. Both nonempty unmatched sides have closed-world
absence witnesses. For complete left/right bags of 3/4 rows, respectively,
the LEFT, RIGHT and FULL output bags contain exactly 4/4/6 rows, including
duplicate matches. This source-count witness is independent of the frozen
DuckDB physical SQL NULL test: generic schema-only evidence cannot claim
that inserting a NULL physical key is feasible.
One physical population is shared by repeated source references, with
conflicting cardinalities rejected from the construction.

The original exact local join-witness path certifies type-attested integer
equality columns through identity-only complete producer chains.
An additional narrowly specified filtered-producer path is described below.
Unsupported CROSS or multi-join local semantics, implicit coercion,
unknown schema evidence and partial writes stay typed residual.

For a single canonical equijoin, exact scalar `ON` conjuncts and `WHERE`
predicates may be added to the complete population when each predicate
resolves to exactly one physical input, its typed TRUE witness is exact, and
it does not reference either join key. The input's complete `Rows` obligation
then carries that predicate as `RowTruth(TRUE)`. Multiple predicates on one
input are one conjunctive `all` formula. This is a sufficient closed-world
population proof, not a claim that arbitrary filtered joins are invertible.
Join-key filters, ambiguous predicates and unattested source types remain
residual. Joint count plans may reuse the same population with independent
positive and zero-output terminals without duplicating either physical bag.

### Complete filtered join and singleton GROUP/HAVING populations

A distinct positive proof path applies to a **single INNER equijoin** over
two independently controlled physical source bags. Each named input producer
must be a complete single-source definition whose `WHERE` is one typed
`source.column = literal` equality on a **non-join-key** column. Physical
source schemas must attest signed integer or Boolean values, and no
unproved source constraints or competing writers may be present.
The producer projection may compute a total scalar `CASE` or plain column
copy, but cannot change row multiplicity. The `JoinPopulation` assignment
controls matching non-NULL integer keys and exact bag counts, while every
physical row satisfies its producer's predicate. `Rows` and `ClosedWorld`
cover the *entire* source, never isolated samples or independently writable
intermediate views. Query-local aliases are resolved from canonical typed
source references, not from consumer-side SQL reparsing.

For **one matching joined row**, a downstream GROUP BY over one total
scalar key has exactly one group. A grouped `WHERE` is admitted only
when it is an identical, plain-copy transport of a predicate already
proved SQL-TRUE for every contributing source row. A typed
`HAVING COUNT(*)` comparison must evaluate TRUE for the singleton
count (one) before a `Group` and exact `OutputRows` obligation are
issued. Full source assignments may carry `OutputRows` for both the join
and grouped terminal: the joint count planner reuses that **same
sufficient case**, not independent locally feasible examples. This path
preserves joined zero-row proofs and negative closed-world composition.

The typed `WitnessTerm` representation includes Boolean constants in
addition to integer and NULL constants. The JSON term
`{"kind":"boolean","value":true}` occurs only when the canonical Boolean
type and literal are proved. Dialects that parse `TRUE` as an identifier
rather than a Boolean literal remain `Residual`; acceptance of token
syntax alone does not establish semantic equivalence.

This is deliberately not a general constraint solver. Non-equijoins,
join-key filters requiring correlated key histograms, non-total projections,
partial/ambiguous producers, multi-join and correlated operators,
arbitrary HAVING expressions, outer-join singleton grouping, and
unreconciled or unknown source domains remain typed residual unless a
separate proof discharges them. A concrete DuckDB success alone cannot
turn any of those cases into a feasible construction.

### Canonical joint physical-source DAG count plans

The `physical_joint_source_plan(bundle, targets)` Rust API accepts exact
`(layer_id, output_rows)` goals and exposes a deterministic, topologically
ordered physical dependency graph. `targets` and `physical_sources` are
sorted; repeated external leaves and materialized producers retain one stable
typed identity in `nodes`, with their write kinds, local witnesses and
pending producer requirements preserved. The typed `outcome` is independently
classified as `feasible`, `impossible` or `residual`; a structural
`gap` explicitly distinguishes missing, ambiguous, cyclic and partial
producer resolution. A graph alone never certifies source data. When correlated operator-local
witnesses cannot be reconciled with complete shared physical-row identities,
the joint plan reports typed `unproved_cross_row_correlation` rather than
treating individually feasible join/group/window/set examples as one proof.

When a bundle contains caller-supplied **row-only** outcome goals, emission
also includes optional `graph.physical_joint_count_plan` with sorted
`targets`, `node_refs` into `graph.physical_nodes`,
`physical_sources`, the typed constructive `outcome` and `gap`.
This is not emitted for group or distribution goals because those require
additional independent joint proofs. A feasible plan enforces one complete
closed-world source assignment shared by its terminals; independent row
examples, unresolved adapter evidence and operator-local cases are not
implicitly elevated into whole-DAG proofs.

### Exact unconditional DELETE state

The Rust API `physical_unconditional_delete_plan(bundle, layer_id,
initial_rows)` produces a complete `Rows` and `ClosedWorld` assignment
for a physical initial target and a typed `StateRows` obligation with
`before = initial_rows` and `after = 0`. It uses the canonical
`WriteStateEffect` to certify an unconditional DELETE with all preexisting
rows removed. A real target schema without undeclared key constraints is
required, and no other in-bundle producer or mutation may own the same
target. This avoids mislabeling the DML action as a complete upstream
relation producer. UPDATE, conditional DELETE, MERGE, and INSERT do not
inherit this proof and remain residual until their full action and
constraint obligations are discharged.

### Deliberately rejected physical rows

`physical_rejected_row_count_plan(bundle, layer_id, source_rows)` is a
separate Rust API for a **nonempty** physical input whose entire row set is
deliberately rejected by a proven one-source Boolean filter path. Its
`Rows` obligation requires SQL `NOT TRUE` (FALSE or UNKNOWN) for *every*
source row; exact nonzero physical bounds and `ClosedWorld` entire-relation
coverage ensure no additional qualifying rows can survive. The corresponding
`OutputRows` obligation fixes the terminal result at zero. Unknown source
types, constraints, grouping, joining and noninvertible producer paths fail
closed. This is not interchangeable with a sampled rejected-row witness.

The joint count API additionally composes any number of unfiltered,
exactly row-preserving N-row terminals with any number of zero-row filtered
terminals over the same source, provided every zero terminal independently
proves an exact physical-row SQL NOT TRUE predicate. The joint composer
checks differing integer/NULL-sensitive rejection predicates against
the **same** row assignment, using a single OR tree required to be NOT TRUE
(so each branch is FALSE or UNKNOWN). An incompatible conjunction is
impossible for the exact nonempty source count, while unsupported
predicate semantics or insufficient evidence stay residual. It reuses
one N-row closed-world assignment, with one OutputRows obligation per
distinct terminal. Other mixed counts, joins, and unproven combinations
still require joint satisfiability evidence.

### Transported operator counts and column distributions

A positive one-to-one integer equijoin can additionally be constructed
when **both** operands are materialized, single-source transparent copies
of distinct physical tables. Both join keys are resolved to actual physical
columns, type and source constraints are revalidated, and the canonical
`join_pairs` witness describes a complete distinct matched-key assignment.
Subsequent single-parent identity-only projections preserve this proof.
Filtered, computed, shared-source, or additional operator branches remain
residual rather than treated as independent source tables.

An otherwise complete source-local `join_pairs`, `groups`, `ranked`
or `set_tuples` construction can be reused for a downstream output only
when every subsequent named producer is an exact, single-parent,
row-preserving, identity-only projection. The original source-backed
operator proof is retained unchanged; this does **not** certify joins,
grouping or sets over intermediate relations, nor two independently
proved operators in the same DAG.

Complete source-row value histograms can also traverse these transparent
producer chains. The canonical column lineage must resolve each requested
output frequency to exactly one typed physical source column, and the
catalog must contain the actual materialized output columns, including
renames. The existing `source_rows` wire witness then records complete
typed frequencies for the physical column, not intermediate aliases.
Duplicate aliases must agree on their complete frequencies, ignoring
zero-count bucket decorations. A final SELECT may use guarded reversible
signed-integer +, -, and unary negation over one traced column after a
certified transparent producer chain, provided each source and intermediate
value is in range and NULL is preserved. This is emitted as ordinary
physical-column frequencies, with no new wire contract. Repeated reversible
arithmetic across producers is inverted one layer at a time with
schema-attested type equality on every materialization edge. Boolean and
variable-length string frequencies are supported where catalog typing
permits exact storage without padding or truncation. The Rust
`physical_joint_distribution_plan` returns a typed `WitnessDirection`
with a single physical `source_rows` operator-population witness per
independent source, full-source closed-world row counts, and exact terminal
counts. Shared complete histograms and source counts must reconcile;
otherwise the proof is impossible or residual. Inversion across downstream set-producing DAGs delegates tuple multiplicity and NULL membership to the existing set witness; it requires identical attested physical branch and materialized-set column types to rule out hidden casts. The existing
`operator_population` / `outcomeWitness` JSON schema covers this
source-row population without adding a wire type. Lossy or
unguarded computations, unsupported row shaping, mismatched producer
datatypes and unknown catalog columns remain residual.

Each `physical_nodes[]` entry may additionally expose
`operator_witnesses` and `pending_producers`. These are the normalized,
origin-local typed obligations, not separately executable source scripts.
They preserve per-layer join, group, window, set and subquery facts even when
the complete DAG cannot yet be proved feasible.

The opt-in `outcome_goals` adapter emits existing `source_rows`
witnesses for transitive unfiltered counts and `empty_sources` for proved
zero output. For **positive filtered counts**, the typed Rust proof is
available from `physical_row_count_plan`, but the older `source_rows`
witness cannot encode required `RowTruth` obligations. The adapter
therefore remains residual rather than emitting unrestricted arbitrary
source rows. Output distributions and group counts need separate proofs.



A complete physical `join_population` with `pattern: "grouped_matched"` includes mandatory `pattern_groups` (integer >= 2). The physical left and right row populations each distribute uniformly over key values `0..pattern_groups-1`, with multiplicities `left_rows/pattern_groups` and `right_rows/pattern_groups`. Exact inner matched bag cardinality is `left_rows * right_rows / pattern_groups` (subject to checked arithmetic); every key produces that key's Cartesian contributor product. This extends `distinct_matched` and `common_matched` without changing their format. The typed `group` obligation can lift the same key and contributor counts to GROUP BY/HAVING through materialized producers. No nonuniform or incompatible source histograms are inferred.



The `rank_population` constructive obligation closes a physical input with `partitions` disjoint integer partition keys and `rows_per_partition` strictly ordered integer values per key. It specifies `partition_key`, the exact `order` column and ASC/DESC/NULL flags, and the locally proven `rank_limit`. Each physical partition contributes exactly `min(rows_per_partition, rank_limit)` survivors of `ROW_NUMBER() <= rank_limit`. The corresponding `rows` and `closed_world` obligations control the entire source, not sampled candidate ranks. The composer requires explicit datatype-compatible identity projections through every named producer and rejects ties, computed order keys, unknown predicates and incomplete physical metadata.

### TASK-95 physical operator population obligation

`operator_population` is a canonical constructive obligation containing an exact schema-validated `outcomeWitness` for a complete physical `groups`, `ranked`, `set_tuples`, or `source_rows` histogram population. The surrounding case includes per-physical-source `rows` and `closed_world(entire_relation)` obligations and an exact terminal `output_rows`. The obligation never permits inserting rows into a computed producer. Shared physical sources require a single reconciled assignment; unsupported multi-operator correlation remains residual. See [semantics](semantics.md).

Exact producer-composed `Membership(no_candidates)` certifies an empty complete inner physical relation for both correlated and uncorrelated EXISTS/IN/NOT forms. Nonempty unfiltered EXISTS/NOT EXISTS, non-NULL IN/NOT IN, and locally proved correlated equijoin membership may instead use complete physical key populations, with typed `Membership`, `Rows`, `ClosedWorld` and `OutputRows` obligations. The selected matching or nonmatching integer values must fit the attested source types and be compatible on every shared physical column. Opaque inner filters, unchecked NULL-sensitive cases and overlapping physical leaves stay explicitly residual.

For `rank_population`, the protocol carries `boundary`, `partition_key`, `order` (column, ascending and nulls_first), `partitions` (positive), `rows_per_partition` (positive), `rank_limit` (nonnegative) and `closed_world: true`. One complete homogeneous source population assigns partition keys `0..partitions-1` and distinct order keys `0..rows_per_partition-1` within every partition. Exactly `partitions * min(rows_per_partition, rank_limit)` rows survive ROW_NUMBER()/QUALIFY. Materialized JOIN inputs additionally require a compatible complete `join_population` on the same physical partition key, without treating the join output as writable.

Set `operator_population` compositions cover up to four locally proven, type-certified, lossless producer branches, including nested UNION/UNION ALL/INTERSECT/EXCEPT trees. Their typed per-branch tuple counts are reconciled only after mapping all boundaries to physical source identities, preserving SQL bag multiplicity and NULL-safe tuple equality. A shared-source EXCEPT/EXCEPT ALL zero-output proof requires two complete copies of the same physical tuple column; a filtered copy cannot substitute. Aggregate-derived COUNT(*) Boolean filters and non-NULL COUNT(group-key) groups lift exact contributor cardinalities while unsupported expressions retain typed residuals.


### Bounded INSERT SELECT CTE source evidence (TASK-146)

A recognized single, nonrecursive INSERT CTE has optional `write.cte_source`
with a local `name`, a canonical `producer` query, and a canonical
`consumer` query. Each stage must be a single-source row-local projection,
optionally with a normalized WHERE predicate. The physical write planner
materializes the first stage only from the caller-attested complete source bag,
then evaluates the consumer over the resulting local rows. The intermediate CTE
is not an independently supplied physical source or a surviving final state.
The physical transition records each complete local stage in
`PhysicalWriteTransition::intermediate_states()`, allowing complete
source/intermediate/target witnesses and exact stage value frequencies to be
inspected independently of the terminal write. These stage bags never enter
`final_states` as fabricated physical relations.

INSERT targets are assigned by SQL position, preserving explicit target-column
reordering and untouched target rows. Each poststate is validated against
authoritative schema, key, CHECK and FK evidence. Recursive/multiple CTEs,
opaque row shaping, unproved scalar functions, and missing physical source
populations remain unsupported or typed Residual rather than being promoted to
an exact source construction. The optional field is absent on ordinary writes.

### Ordered DML/DDL physical state evidence (TASK-98)

The active write-operation JSON schema adds `target_alias` (nullable
resolved SQL target qualifier) and `definition_mode` (nullable
`create_table`, `replace_table`, `create_view`,
`replace_view`, `create_materialized_view`,
`replace_materialized_view`). Materialized definitions snapshot a complete
source bag at creation; logical VIEW definitions never become independently
writable physical source states. The optional true `definition_execution_unknown`
marker blocks exact realization for temporary, transient, external or other
unverified storage/session definition variants without hiding canonical SQL. These are explicit semantic facts rather than inferred
table-writability hints. The corresponding Rust API
`physical_ordered_write_state_plan` yields typed
`PhysicalWriteStatePlan::{Feasible, Impossible, Residual}` outcomes.
Feasible results carry complete input and final physical rows and
ordered transitions; residuals carry a typed `PhysicalWriteStateGap`
and reason. See [semantics](semantics.md) for the exact allow-list and
unproved physical lifecycle/transaction laws.

## Physical schema and column value evidence (TASK-79)

`source_schemas[]` can originate from caller-provided catalogs, dbt manifests/catalogs,
ODCS contracts or complete SQL `CREATE TABLE` declarations. SQL DDL emits the
`sql_ddl` provenance kind. A column may carry `timestamp_zone` and an explicit
`collation` identity. A collation **name** alone does not establish its ordering
or equality law. Contradictory schema declarations are diagnosed, not silently
combined into an authoritative type.

`relation_constraints[].column_value_sources[].expression` optionally preserves a parser-independent, deterministic generated-column expression tree (literal, column, checked integer addition/subtraction/multiplication). It is null for defaults, identity sequences, and unsupported generated expressions. A complete physical-state proof evaluates the supported subset against the real row, or constructs an omitted INSERT-generated value after ordinary defaults. Cross-generated references, opaque sequence state, unproved arithmetic coercions and direct generated-column assignment remain residual.

`relation_constraints[].column_value_sources[]` represents omitted-column
defaults and generated/identity declarations with exact column identity,
`default | generated | identity` kind, optional typed `value`, and complete
provenance/enforcement evidence. `value: null` means the expression is opaque
rather than an implicit SQL NULL; a typed `{"type":"null","value":null}` is a
literal SQL NULL. Duplicate equal facts coalesce evidence. Inconsistent facts
produce `conflicting_column_value_sources` diagnostics.

`relation_constraints[].computed_keys[]` preserves functional/composite-key terms and exact enforcement provenance. `relation_constraints[].computed_checks[]` contains portable row-local arithmetic/column comparisons with three-valued NULL semantics. An enforced computed key is verified from complete physical rows via exact ordered tuple comparison; a nonattested key, nullable vendor-specific UNIQUE rule, unsupported coercion or unproved functional expression remains residual.

`physical_typed_closed_world_schema_plan(bundle, snapshots)` checks complete source-backed, Arrow-like scalar, binary, array, map and struct populations. Each supplied nested value is validated against its canonical declared type; an exact non-null nested value satisfies attested NOT NULL independently of the private scalar placeholder, while scalar PK/FK/CHECK obligations are verified across shared relations. Nested values in keys, CHECK or accepted-values constraints remain residual until their exact collation/equality laws are known. This API validates snapshots but does not execute DML or independently prove terminal SQL output goals. Exact base-ten scalar CHECK comparisons and boolean equality/inequality are proved without floating-point conversions; unproved casts and collation-sensitive text comparisons remain residual.

`physical_closed_world_schema_plan(bundle, snapshots)` checks an entire
caller-attested collection of physical relations simultaneously without
executing SQL. It returns `Feasible`, `Impossible` or `Residual`, reusing
the ordered write state's gap categories. Complete snapshots can prove
enforced integer and exact-decimal keys, byte-identical text key equality, nullability, accepted values, foreign keys and even
mutual foreign-key cycles. An absent referenced key, unverified enforcement,
unknown collation, generated/identity expression, missing parent population
or vendor-specific null semantics remain residual. Positive proof never
constructs imaginary rows, grants an unproved default or bypasses source-key
collisions. The ordered DML path checks both its prestate and each poststate.
Complete portable `CHECK` Boolean trees are represented by
`relation_constraints[].computed_boolean_checks[]` with canonical
`comparison`, `is_null`, `and`, `or`, and `not` nodes and explicit
enforcement provenance. These are all-or-nothing constraints, never
independent OR branches. Their physical evaluator retains SQL TRUE/FALSE/
UNKNOWN, so UNKNOWN passes an enforced CHECK, FALSE is impossible, and
an unproved comparison remains residual unless a decisive true OR or
false AND branch determines the outcome. SQL DDL and dbt normalize to
the same predicate structure; unsupported casts, UDFs and subqueries
remain diagnostics instead of omitted terms.

Deterministic row-local computed expression nodes include checked integer
arithmetic, integer `ABS`, and same-type `COALESCE`. Implicit cross-type
coercion, overflowing signed `ABS`, SQL functions with unproven semantics,
and cyclic generated columns remain residual. Generated dependencies are
evaluated in canonical topological order only with appropriate enforcement
evidence; identity dependencies still require caller-attested sequence state.
Explicit generated-column UPDATE and INSERT assignments are never treated
as innocuous writes. MERGE BY SOURCE uses the same generated-column
recomputation law as ordinary UPDATE.

Portable scalar and deterministic row-local computed `CHECK` comparisons (`eq`, `not_eq`, `gt`, `gte`, `lt`, `lte`) emit typed facts and provenance. Portable `AND` conjuncts are normalized atomically for SQL DDL and dbt CHECK metadata: if any conjunct is unsupported, the entire rule is residual. Complete same-column equality `OR` disjunctions and non-NULL `IN` lists normalize to canonical accepted values, including dbt CHECK metadata; mixed-column/function `OR` and `IN (..., NULL)` remain residual. An explicitly attested binary text law supports byte-distinct equality/inequality for CHECK predicates as well as accepted values, keys and FKs. It does not establish text ordering. The physical validator checks exact integers and base-ten decimals and admits SQL NULL as UNKNOWN. `NOT ENFORCED` rules are excluded from proof obligations, `Unknown` remains residual, and `Enforced` rules are evaluated. Opaque functions, unproved Boolean branches, collation-sensitive comparisons, casts and enforcement timing remain residual. Complete portable `AND`, `OR`, `NOT` and `IS NULL` trees retain SQL three-valued CHECK semantics as canonical Boolean evidence.

The `to_physical_typed_population_json(bundle, snapshots)` API emits a deterministic,
separate **typed physical witness sidecar** only after checking the complete
physical population. This export never modifies the canonical SQL protocol
root or guesses unsupported SQL expressions. Its recursive wire schema is
[`schema/typed-physical-population.schema.json`](../schema/typed-physical-population.schema.json).
It retains byte buffers as unsigned byte arrays, floating-point values as
exact IEEE754 bit words, scalar base-ten numbers as strings to avoid JSON
rounding, struct/array/map order, and SQL NULL separately from JSON document
null. An `Impossible` or `Residual` physical proof is returned as an error
instead of serializing invented feasible rows.

The `physical_typed_ordered_insert_plan(bundle, initial_states)` API executes
a bounded sequence of physical SQL `INSERT ... SELECT` statements using
normalized write/query nodes and complete typed rows. The general
`physical_typed_ordered_write_plan` also executes scalar-column UPDATE and
DELETE predicates and assignments, preserving untouched nested values across
ordered statements. Direct source column projections and exact scalar
literals preserve nested Arrow-like values without casts or serialization
to SQL literals; portable scalar WHERE predicates use three-valued logic.
Nested-valued comparisons, unnormalized filters and computed projections
are residual, never evaluated against placeholder SQL NULLs. Each committed
poststate is validated against complete source/target PK, FK and CHECK evidence.
Joins, aggregates, opaque defaults, generated/identity omissions,
nested-valued UPDATE assignments, unknown SQL operations and transaction/
deferral laws remain residual. Omitted INSERT columns with authoritative
exact scalar defaults are materialized using the same canonical default facts
as the scalar ordered-write interpreter; a declared nullable type alone is
not permission to invent an omitted SQL NULL. The INSERT-only API rejects UPDATE/DELETE by design.
The standalone typed append schema checker remains useful for
user-materialized target rows.

The `physical_typed_append_schema_plan(bundle, snapshots, target, inserted)` API validates
caller-materialized Arrow-like nested rows appended to a complete prior target bag.
It rechecks every supplied source and target relation before and after the append,
including existing primary/unique collisions, enforced constraints and cross-relation
foreign keys, while preserving actual nested values in the returned poststate.
It does **not** interpret SQL INSERT expressions, prove statement lifecycle/deferral
timing or serialize Arrow buffers. Missing prior target/parent populations and
unproved nested key comparisons are residual.

The independent `physical_typed_value_plan(value, data_type)` API accepts
`PhysicalTypedValue` scalar, exact finite IEEE754 binary32/binary64 bits, byte-buffer, JSON document, array, map and struct witnesses.
It checks typed field arity, fixed array lengths, binary length bounds and
recursively proven scalar elements. Map keys must have exact integer equality
with canonicalized numeric identity (for example, `05` equals `5`); other
map key comparators remain residual. Typed JSON validates exact ASCII strings, booleans, null, arrays, objects and IEEE-safe integer documents; fractional numbers, oversized integers, non-ASCII normalization and textual JSON casts remain residual. SQL NULL is distinct from JSON document null. The result is
`PhysicalTypeProof::{Feasible,Impossible,Residual}` and is not a warehouse
write or Arrow serialization itself. The existing scalar DML state interpreter
does not promote nested values to executable SQL expressions.

Physical literals are conservatively validated against signed/unsigned
integer bounds, exact decimal precision/scale, supported IEEE-safe integral
float encodings and finite typed Arrow float buffers, ASCII character lengths, Gregorian dates, ISO clock times,
declared timestamp-zone syntax and canonical lowercase UUID forms. Time-zone
offset conversion, non-binary string collation, NaN and signed-zero storage,
JSON numeric rounding and nested-valued DML assignments, unproved coercions or function
evaluation are deliberately **residual**. A parser accepting their syntax
does not make their physical construction exact.

### Composite physical INNER join keys (TASK-109)

For a two-column `INNER JOIN ... ON l.k = r.k AND l.a = r.a`, a complete
`join_population` obligation contains its primary `left_key`/`right_key`
and an `additional_keys` array of `{left, right}` physical column references.
All key components share one complete, typed non-NULL key-group assignment for
the indicated `pattern` and `left_rows`/`right_rows`. The row identities,
multiplicities and `closed_world` obligations apply to the **whole tuple**,
not to individually sampled equality pairs. Without typed integer evidence for
every component, the constructor fails closed rather than asserting an exact
count. This optional property is absent from the single-key wire shape.
Additional semantic families, including three-way joins and null-safe equality,
are separate tasks.

This adds a field to the public Rust `WitnessObligation::JoinPopulation`
variant. Rust callers using exhaustive field patterns must update them, while
JSON readers using the schema may continue consuming single-key joins without
the optional `additional_keys` property. The new wire shape is reserved for
the next planned major protocol release; no v2 release is certified by TASK-109.

### Three-instance common-key INNER chain

A `join_chain_population` constructive obligation fixes three named row instances, four canonical physical key references, an explicit `matched_value`, their complete source-row counts, and `output_rows`. Each alias references one closed physical input bag, including when two aliases share the same physical source. Every row in each bag has the attested non-NULL integer key value (one in the frozen oracle); both `=` comparisons therefore hold on the same source assignment, and the exact INNER-chain bag multiplicity is the checked product of all three counts. It is not the composition of two independently sampled pair witnesses. Other ON shapes, filters, and unconstrained/opaque keys stay residual. The sufficient construction does not assert uniqueness or a universally fixed database state.

### Uniform signed-integer inequality JOIN population (TASK-114 increment)

For a direct, unconstrained, two-source `INNER JOIN` on one resolved signed-integer
column pair, `uniform_join_population` represents one complete physical bag with
constant source-key values and exact row counts. In addition to `less_than`,
`cartesian` and the existing Boolean laws, its `law` may now be
`greater_than`, `less_than_or_equal` or `greater_than_or_equal`.
Operands are normalized to the physical left/right source instance, including
SQL predicates written in reverse order. Inclusive equality and rejected
opposing assignments are distinguished by the law's `pair_matches` semantics.

The producer only claims `Feasible` if both input types have trusted signed
integer bounds and every assigned key falls inside them; source bags are marked
closed-world. This does **not** certify timestamp comparison, collation,
correlated LATERAL evaluation, ASOF nearest-prior selection, or vendor
tie-breaking. Those require further TASK-114 evidence and stay explicit
residuals rather than borrowing this uniform integer construction.

### Complete ASOF, correlated and timestamp source-bag evidence (TASK-114)

The canonical `query.joins[]` entry carries an optional `evaluation` for ASOF nearest-predecessor, lateral inner evaluation, CROSS APPLY and OUTER APPLY. A supported correlated derived source also carries `right_physical_source` and `right_physical_instance` so consumers need not reparse SQL. The ordinary `kind` remains conservative where parser recognition alone does not certify cardinality.

An exact `finite_join_population` obligation states **the complete physical left and right source key vectors**, their distinct source-row instances, an ordered law, full selected and unselected source-row index bags and closed-world source counts. The named laws `asof_nearest_prior_inclusive`, `correlated_inner_equality`, `correlated_outer_equality`, `integer_greater_than` and `integer_greater_than_or_equal` all preserve duplicate identity. ASOF selects at most one nearest predecessor per left row; an equally maximal right-side tie has no proof without vendor ordering evidence. When a left row has no predecessor, the finite law fails closed until INNER/LEFT preservation has been certified, rather than guessing either a dropped row or synthetic NULL. A physical pair satisfying the ASOF range condition may still be *unselected* when a nearer predecessor wins. Outer correlated NULL extension uses a `null` partner index and never pretends that a synthetic NULL output is an inserted physical right row.

A separate `temporal_join_population` obligates complete `YYYY-MM-DD HH:MM:SS` physical wall-clock source values, inclusive `timestamp_greater_than_or_equal` pair comparison, selected/rejected index sets and closed-world cardinalities. This law requires explicit `WITHOUT TIME ZONE` schema evidence for **both** compared timestamp columns; generic `TIMESTAMP`, zoned instants, incompatible precision, implicit session conversion, vendor tie-breaking and per-row UDF side effects remain conditional/unsupported until corresponding source and execution evidence is attested. The temporal proof does not infer a native engine's session setting.

These are schema-backed sufficient **physical source realizations**, not unqualified claims that an arbitrary SQL program or a vendor function is fully understood. The parser-certified outer and inner row shape, normalized column references, typed physical metadata, complete unique source instances, and absence of extra operators/constraints are all prerequisites; otherwise the plan fails closed with Residual. Direct SQL, compiled dbt and ODCS supply source evidence to the same canonical graph.

### Tuple IN/NOT IN membership (TASK-130)

An `in_subquery` predicate has a scalar `expression` for scalar membership,
 or an explicit `{ "kind": "tuple", "expressions": [...] }` operand for
positional multi-column membership. The operator-local witness preserves the
ordered `membership_keys` field for tuples; scalar membership retains its
existing `membership_key` field. No tuple is represented by only its first
column. Source-backed complete-population membership uses SQL three-valued row
equality: a definite unequal field makes a pair FALSE even if another field is
NULL; in the absence of a mismatch, NULL makes the pair UNKNOWN. IN is TRUE if
any candidate compares TRUE, UNKNOWN if none is TRUE but at least one is UNKNOWN,
and FALSE otherwise. NOT IN negates this truth, preserving UNKNOWN. An empty
candidate set is FALSE for IN and TRUE for NOT IN, including NULL outer keys.
Scalar-only abstract qualifying/rejected witness cases are explicitly Residual for tuple operands; only independently attested complete candidate populations establish their exact positional truth. DISTINCT subqueries cannot certify the unmodified physical candidate identity bag. The finite population proof is not a claim of native non-DuckDB execution.

### Source-free INSERT rows

An `INSERT ... VALUES` with provable integer/NULL literals retains the complete
positional input bag in the statement's canonical `finite_table`, with
`write.kind = "append"`. The physical write-state interpreter uses those
canonical rows and the target's attested schema, preserving duplicates and
column list ordering. Expressions without a safely typed literal value are
reported unsupported, not silently approximated.

`INSERT ... DEFAULT VALUES` has no query input, uses
`write.default_values = true`, and emits the state-effect action
`insert_default_values` with exactly one affected row, conditional on
successful target constraint validation. The physical row is exact only if
every target value is established by authoritative default, generated or
identity evidence, including a caller-attested identity sequence when
needed. Missing or opaque default evidence yields a typed residual rather
than an invented SQL NULL. Other writes set `default_values = false`.


### ALTER TABLE column steps (TASK-158)

Portable `ALTER TABLE` column operations normalize to a query-backed transformation whose
`write.kind` is `schema_alter`. This is **not** a definition or an independent row
producer. The write's `alter_columns` array contains ordered parser-independent steps:
`add` carries `column: {name, data_type}`, `has_default` and `default`;
`drop` carries a column name; `rename` carries `old` and `new`; and
`set_type` carries a typed replacement column. Under an authoritative existing
target schema, a scalar `ALTER COLUMN ... SET DEFAULT` produces `set_default`
with the existing `column` and typed `value`; it preserves existing rows
(including NULL) and changes only the default used for subsequent omitted-column
inserts. Catalog-free raw SQL remains Unsupported and unproved expressions or
missing columns cannot silently change state. The `data_type` object uses the
same canonical datatype representation as `source_schemas`. A missing default
backfills SQL NULL; an explicit SQL NULL default is distinguishable via
`has_default`. Unsupported vendor options, expressions and conditional clauses
remain unsupported statements, never partially normalized transformations.

`physical_ordered_write_state_plan` executes steps against the *previous* complete
physical table state and typed schema. Exact results retain all duplicate row
occurrences and NULL values; ALTER transitions expose `before_schema` and
`after_schema`. Table constraints, referenced keys, unproved casts (other than lossless signed integer widening), identifier folding and
session-specific behavior require separately attested evidence. An absent complete
constraint-free DDL declaration or a nonidentity type rewrite remains Residual,
even if an SQL parser accepts the syntax. This proof is scoped to row/schema
projection, not independent certification of vendor DDL transaction behavior.


### Ordered table lifecycle actions (TASK-159)

Canonical SQL DROP TABLE, TRUNCATE TABLE and single-table RENAME may emit a
`write` with `kind: "relation_lifecycle"` and a typed `lifecycle_action`:
`{"kind":"truncate"}`, `{"kind":"drop","if_exists":true}`, or
`{"kind":"rename","to":"new_relation"}`. Standalone `RENAME TABLE t TO u` is a vendor form and remains explicitly
unsupported, even if its AST parses. Other vendor, clone, temporary, cascade
and transaction laws are not certified by a parser-only match.

The opt-in physical write-state interpreter requires an attested complete
physical prestate and typed schema, plus an in-program constraint-free CREATE
for portable exact lifecycle execution. `PhysicalWriteTransition::before_exists`
and `after_exists` separate an actually dropped relation from a live table with
zero rows. A repeated `DROP TABLE IF EXISTS` is a provable no-op only after
an already executed DROP establishes table absence. On RENAME, all row
occurrences, SQL NULLs and typed column domains survive under the new relation
identity. Unattested external catalog constraints, foreign-key dependencies,
storage/transaction semantics and unknown absence remain Residual.


A lifecycle layer retains its consumed relation identity. `TRUNCATE TABLE t` produces
`t` with an empty physical bag; `ALTER TABLE t RENAME TO u` consumes `t` and
produces `u` without copying rows; `DROP TABLE t` consumes `t` and produces
**no dataset**, not even an anonymous one. The canonical graph therefore cannot
advertise a dropped relation as a live source. Source identities and public
`layers[].produces` are verified in `tests/task_159_lifecycle_graph.rs`.

**Compatibility / release gate:** `relation_lifecycle` is a new variant in the
public write-kind union and requires consumer handling of `lifecycle_action`.
Treat it as a breaking protocol/API addition for the planned 3.0.0 release;
this implementation PR does not independently authorize an intermediate
2.x publication or sign off TASK-83/TASK-91.

### Shared grouped JOIN and window/set terminal sidecar (TASK-167)

`physical_joint_terminal_bag_plan(bundle, goals, snapshots)` accepts exactly two
distinct terminal goal layers and a caller-attested, complete two-relation physical
assignment. One terminal is an INNER JOIN followed by WHERE and GROUP/HAVING;
the other is an executable window query or positional set-tree query. The same
source occurrence bags drive both, with no independent witness multiplication.

The optional `to_physical_joint_terminal_json(bundle, proof)` emitter returns a
**physical evidence sidecar**, not a replacement root for the active
`schema/protocol.schema.json` document. Its top-level keys are
`protocol_version` (the active Cargo package version),
`kind: "physical_joint_terminal_evidence"`, and `evidence`. When
`evidence.status == "exact"`, the sidecar includes `sources` (every
schema-attested physical occurrence and its signed-integer lexical/null
scalars), `grouped` (canonical `layer_id`, complete TRUE and NOT TRUE pair identities,
group contributors, full terminal bag and canonical finite domains), and
`secondary` (canonical `layer_id` and a `proof` object containing the full
window or set-tree bag, membership information, and exact domains). Set-tree domains retain positional tuple identities,
integer bounds with explicit inclusivity and SQL NULL membership. The
serialization is deterministic and does **not** reconstruct SQL or reparse
consumer output. `impossible` and `residual` emit reasons only, never
fabricated complete outputs.

An `impossible` response is relative to the exact supplied physical
assignment (or enforced physical schema contradiction), **not** an assertion
that no other, unspecified assignment could meet the requested goals.
Unsupported expressions, unverified dialect execution/session laws,
absent source identities and uncertain source constraints remain
`residual`. Only DuckDB native differential tests are claimed; parsing a
dialect's SQL does not certify native vendor behavior. The original
TASK-85 parent goals and release gates remain independent.

## Optional correlated tuple witness sidecar (TASK-168)

`PhysicalTupleHistogramGoal` requests a **complete positional, typed frequency bag** for two or more projected output columns. `physical_joint_tuple_histogram_plan(bundle, goals, snapshots, tuple_goals)` verifies JOIN/GROUP and WINDOW/SET terminals against one shared source assignment. `physical_single_tuple_histogram_plan(bundle, snapshots, tuple_goal)` reuses the existing canonical ORDER/LIMIT, window/QUALIFY and ranking full-bag interpreters.

These are **snapshot-relative proofs**, not independent constructions of input populations. Exact INTEGER/SQL NULL tuples use canonical equality; unsupported comparison, ambiguous source/output identity, and nonportable session/order laws remain `Residual`. A contradictory full-bag requested tuple frequency is `Impossible` only after complete physical sources and query execution are independently attested. The strongest exact terminal value domains (finite values, NULL and inclusive numeric bounds), physical row occurrence IDs, TRUE/NOT TRUE membership and whole terminal bags must be preserved.

`to_physical_single_tuple_json(bundle, snapshots, tuple_goal)` is an **opt-in deterministic evidence sidecar**, not a replacement for the active `schema/protocol.schema.json` root. It recalculates the physical proof and emits `protocol_version`, `kind: physical_single_tuple_evidence`, the typed requested tuple buckets and a status. Only `exact` contains physical source rows, selected/rejected IDs, entire terminal bags and exact domains. `impossible` and `residual` contain a reason without fabricated physical rows. No parser AST or sql-tdg SQL reconstruction appears in the contract. Formal release approval remains under TASK-91.

### Per-terminal source outcome vector sidecar (TASK-169)

`physical_terminal_outcome_vectors_plan(bundle, goals, snapshots)` accepts exactly one complete closed-world physical source snapshot and one or more distinct row-filtering terminal goals. Every source occurrence carries one cell per terminal (`true`, `false`, or `unknown`) evaluated over that row's complete canonical predicate tree, so `A OR B` is `true` when either arm is `TRUE` even if the other is `FALSE`. `false` is reserved for a whole-tree `FALSE`, and `unknown` is reserved for a whole-tree `UNKNOWN`; `FALSE` and `UNKNOWN` are never collapsed into a single "not true" label. Requested rows are compared with the observed `TRUE` occurrences only after every occurrence is evaluated, so a single false branch can never masquerade as terminal nonmembership.

The optional `to_physical_terminal_outcome_vectors_json(bundle, proof)` emitter returns an **opt-in evidence sidecar**, not a replacement for the active `schema/protocol.schema.json` root. Its top-level keys are `protocol_version` (the shared Cargo package version), `kind: "physical_terminal_outcome_vectors"`, `status` (`exact`, `impossible`, or `residual`), `sources`, `terminals`, `rows`, and `reason`. Only `exact` contains the source relation, sorted terminal summaries (requested and present rows, presence or proven absence, referenced source columns, source domains, output columns and output domains) and the complete per-occurrence cell vectors. `impossible` and `residual` emit only their classification and reason without fabricated cells.

Each exact terminal reports two distinct domain maps. `source_domains` are the analysis layer's derived domains for the referenced **source** columns, keyed by qualified source `ColumnRef` such as `t.a`. `output_domains` are the exact domains of the **complete realized terminal output rows** of the single snapshot, keyed by unqualified output column name such as `a_out`; they carry every observed non-NULL value, an explicit NULL membership, and the empty domain for an empty terminal. This is exact only because the snapshot is complete and closed-world, not a general unbounded-query guarantee.

Absence has two typed, stable spellings: `closed_world_empty_source` for an empty complete snapshot with no requested rows, and `no_source_row_satisfies_predicate` for a non-empty complete snapshot with no `TRUE` occurrence. A requested count below the complete source's present occurrences is a `Residual` exactness failure with reason `requested_rows_below_present_occurrences`, never `Impossible`; `Impossible` with reason `requested_rows_unreachable` is reserved for a requested-row deficit. Multi-source, grouped, windowed, set, join and CTE terminals, opaque predicates, non-integer scalars and unproved source identities remain explicit `Residual` with stable reasons; the sidecar never recomputes source domains, reparses SQL or creates a second protocol root. The schema is `schema/terminal-outcome-vectors.schema.json`. TASK-86 parent acceptance is recorded in `docs/task-86-acceptance-freeze.json` and `docs/task-86-acceptance-audit.md`; TASK-91 release approval remains independent.

### Constructive rejection alternatives sidecar (TASK-170)

`physical_rejection_alternatives_plan(bundle, goals, snapshots)` evaluates the TASK-169 terminal vectors first and then decomposes each exact terminal's canonical predicate tree into at most four distinct-column `IntegerComparison` or `NullTest` leaves. Every structural leaf receives a SQL truth outcome (`true`, `false`, `unknown`), and every feasible alternative is a complete joint row sample whose whole canonical tree evaluates to the declared `false` or `unknown` goal. A `false` leaf region uses the negated comparison operator, an `unknown` comparison region uses `IS NULL`, and a `NullTest` has no `UNKNOWN` region. Candidate samples are derived deterministically from `comparison_domain` under attested signed-integer bounds; a region that is empty under those bounds is an explicit impossible leaf outcome, never a fabricated sample.

Alternatives are pruned by the minimal non-TRUE leaf rule: a candidate is dropped only when another candidate for the same goal has a proper subset of its non-TRUE leaves, and every outcome combination of a minimal set is kept. This keeps `A=FALSE, B=UNKNOWN` for `A AND B`, but it never emits `A=FALSE, B=TRUE` as a rejection of `A OR B`, because the whole tree is `TRUE` through the other arm. Each alternative's `predicate_id`, pre-order `leaf_path`, concrete `condition`, `sample_values` and `sample_truth` are retained so an independent consumer can recheck the claim without reparsing SQL. Repeated columns, column-to-column comparisons, more than four leaves, accepted-values or CHECK constraints on a referenced column, missing integer bounds and opaque predicates stay explicit `Residual` with stable reasons; a NULL-forbidden column or a two-valued leaf records an impossible `unknown` leaf outcome instead of an alternative.

The optional `to_physical_rejection_alternatives_json(bundle, proof)` emitter returns an **opt-in evidence sidecar** with `kind: "physical_rejection_alternatives"`, `status` (`exact`, `impossible`, or `residual`), `sources`, `terminals`, `reason` and `terminal_id`. Only `exact` contains terminal summaries and their alternatives; `impossible` and `residual` emit classification, reason and an optional per-terminal identity without fabricated alternatives. The sidecar schema is `schema/rejection-alternatives.schema.json`; the active `schema/protocol.schema.json`, `PROTOCOL_VERSION`, Cargo version and root `to_bundle_json` output are unchanged. DuckDB is the only executed native engine. TASK-86 parent acceptance is recorded in `docs/task-86-acceptance-freeze.json` and `docs/task-86-acceptance-audit.md`; TASK-91 release approval remains independent.

### Seeded reachability and global compatibility sidecar (TASK-171)

`physical_seeded_reachability_plan(bundle, goals, snapshots, seeds)` evaluates the TASK-170 rejection-alternative plan first, so its `Impossible` and `Residual` classifications propagate unchanged, and never re-enumerates alternatives or reparses SQL. Seeds are sorted and deduplicated; an empty seed set is a plan-level `Residual` with reason `seeded_seed_set_empty`. Each exact terminal independently selects `stable_seed_index(seed, feasible_count)`, a documented SplitMix64 finalizer over the canonical TASK-170 alternative order, so the same seed always reproduces the same selection. A terminal with no feasible alternative records the per-terminal boundary `seeded_no_feasible_alternative` instead of failing the whole plan. Every terminal reports its feasible, reached and unreached alternative ids and any impossible leaf outcome inherited from TASK-170.

Each seed produces one joint selection per terminal. The selected sample must already make that terminal's canonical predicate tree evaluate to its declared `false` or `unknown` goal; a selection's `rejected_columns` are the columns whose leaf outcome is `FALSE` or `UNKNOWN`, sorted and deduplicated. Global compatibility merges the selected samples in terminal-id order: shared assigned columns must hold equal literals, and enforced NOT NULL/PRIMARY KEY columns must not be assigned NULL. In the bounded one-source two-terminal shape, a shared-column disagreement is `incompatible` with reason `seeded_assignment_conflicting_shared_column`, naming the first conflicting column in canonical order plus the participating terminal ids and their values; a joint conflict is never labelled `Impossible`. `Impossible` remains reserved for TASK-170 typed impossible leaf outcomes and plan deficits, and every residual is propagated unchanged. Multi-source, grouped, windowed, set and CTE terminals stay explicit boundaries owned by TASK-172.

The optional `to_physical_seeded_reachability_json(bundle, proof)` emitter returns an **opt-in evidence sidecar** with `kind: "physical_seeded_reachability"`, `status` (`exact`, `impossible`, or `residual`), `seeds`, `terminals`, `seed_assignments`, `reason` and `terminal_id`. Only `exact` contains the terminal reachability summaries and the per-seed selections with their compatibility classification. The sidecar schema is `schema/seeded-reachability.schema.json`; the active `schema/protocol.schema.json`, `PROTOCOL_VERSION`, Cargo version and root `to_bundle_json` output are unchanged. DuckDB is the only executed native engine; production sampling remains consumer-owned, and sql-tdg generation is not claimed. TASK-86 parent acceptance is recorded in `docs/task-86-acceptance-freeze.json` and `docs/task-86-acceptance-audit.md`; TASK-91 release approval remains independent.

**TASK-85 parent closure:** The parent fixtures exercise the existing additive Rust APIs `physical_joint_distribution_plan`, `physical_joint_terminal_bag_plan`, `physical_joint_tuple_histogram_plan` and `physical_single_tuple_histogram_plan` over one shared source, JOIN/GROUP/HAVING, window/set terminals, correlated tuples and ordered LIMIT/OFFSET pages. The child sidecars stay opt-in evidence, child freezes remain authoritative, and the active emitted root and `schema/protocol.schema.json` are unchanged. Opaque shared predicates and any unproved QUALIFY/ordering law stay typed Residual; native DuckDB bags are diagnostic outside the portable proof. TASK-91 retains independent release approval.

**DuckDB transaction proof (TASK-162):** `physical_duckdb_sql_transaction_plan` and `physical_duckdb_transaction_plan` are opt-in library-side typed physical proof APIs, including closed-world BEGIN, COMMIT and ROLLBACK checkpoints, rather than new fields or statement kinds in the active emitted JSON root. The canonical `schema/protocol.schema.json` and single application/protocol version remain unchanged. Explicit caller-attested enforced constraints may be supplied to the typed `SqlWithEvidence` step; missing enforcement stays Residual. Engine-dependent savepoints and separately propagated ALTER defaults are not certified exact.

**TASK-84 parent closure:** The parent fixtures exercise only these documented additive Rust APIs: `physical_sequential_state_graph_plan` for ordered DDL/DML/MERGE/read scripts, CREATE OR REPLACE and fixed-point idempotence; `physical_duckdb_sql_transaction_plan` for the no-laws failing-script boundary; and `physical_duckdb_sql_transaction_plan_with_laws` for BEGIN/COMMIT/ROLLBACK, DuckDB transactional DDL rollback, savepoints and vendor/session laws. The active emitted root and `schema/protocol.schema.json` are unchanged, and transaction-control SQL is still not a `ProtocolStatement` variant. Savepoints and unproved session laws stay typed Residual; a post-commit read of a relation the same script dropped is Impossible in the canonical DDL/read core and a fail-closed Residual through the transaction wrapper.

### Project-wide terminal snapshot sidecar (TASK-172)

`physical_project_terminal_snapshot_plan(bundle, goals, snapshots)` composes an
arbitrary bounded project of exact row goals over caller-attested complete source
snapshots. Every terminal is dispatched by query shape in the fixed order
`set > window > grouped > row filter` to the canonical TASK-169 row-filter
vector, TASK-121 aggregate-bag, TASK-126/189 window-bag or TASK-72 set-tree
planner. Supplied snapshot relations must equal the union of every terminal's
transitive physical sources; a missing or extra relation is a stable plan-level
`Residual` and no source is silently ignored. Joins, CTEs, opaque predicates and
non-exact goal shapes fail closed with a named reason instead of being flattened
or approximated. No SQL is reparsed and no new operator semantics are added.

The exact result keeps each terminal's complete output bag with duplicate and
SQL NULL occurrences, its aligned exact typed output domains (finite set values,
NULL membership and empty domains), its sorted physical source relations and
shape-specific membership: whole-tree `true`/`false`/`unknown` cells for row
filters, group-correlated HAVING truth and surviving groups for grouped
terminals, selected and NOT TRUE identities for windows, and NULL-safe
positional tuple multiplicities for set trees. Every terminal's caller row target
is enforced against its exact terminal bag for all four shapes, matching the
row-filter planner: a requested-row deficit is `Impossible` with reason
`requested_rows_unreachable`, and a surplus is `Residual` with reason
`requested_rows_below_present_occurrences`. Terminals are ordered by canonical
layer identity and sources by relation name, so the proof is deterministic.
`Impossible` remains reserved for a complete-source requested-row deficit or an
enforced schema contradiction; `Residual` preserves a stable unproved-law reason
and an optional terminal identity.

The optional `to_physical_project_terminal_snapshots_json(bundle, proof)` emitter
returns an **opt-in evidence sidecar** with `kind:
"physical_project_terminal_snapshots"`, `status` (`exact`, `impossible` or
`residual`), `sources`, `terminals`, `reason` and `terminal_id`. Only `exact`
contains sources and terminals; `impossible` and `residual` emit classification,
reason and the optional terminal identity without fabricated rows. The sidecar
schema is `schema/project-terminal-snapshots.schema.json`; the active
`schema/protocol.schema.json`, `PROTOCOL_VERSION`, Cargo version and root
`to_bundle_json` output are unchanged. DuckDB is the only executed native engine;
dbt E2E and sql-tdg generation are not claimed. TASK-86 parent acceptance is recorded in `docs/task-86-acceptance-freeze.json` and `docs/task-86-acceptance-audit.md`; the TASK-91 release gate remains independent.
