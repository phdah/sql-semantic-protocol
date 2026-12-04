# SQL generator release coverage inventory

**Scope decisions approved 2026-10-09**, with addendums on seeded randomized per-terminal rejection, a unified dbt + scripted DML/DDL E2E gate, future-extensible opaque semantics, and exact canonical equivalence across 13 parsing dialects. [Approved requirements](coverage-signoff.md). **TASK-66 is complete as the reviewed inventory and cross-repo task handoff; feature evidence and 3.0.0 release sign-off remain pending under TASK-67..91.** This is the scope inventory for the planned single protocol **3.0.0** release and sql-tdg milestone **m-3**, not a statement that every feature works.

The authoritative, machine-readable source is [`coverage-manifest.json`](coverage-manifest.json). Each `?` and `unverified` status is an **explicit open release-proof requirement**, not unfinished inventory work or an approved capability claim. [`tests/coverage_manifest.rs`](../tests/coverage_manifest.rs) checks each dialect/feature cell, parser fixtures and DuckDB SQL oracles. Adding or extending a dialect or semantic feature requires updating the manifest and corresponding tests.

## TASK-177 variant/dialect parser freeze (in progress)

The [versioned TASK-177 inventory](task-177-acceptance-freeze.json) records every
one of the 251 TASK-66 variants against all 13 exposed parsing dialects,
for 3,263 explicit cells. It preserves **156 fixture-tested**, **105
representative-only** and **3,002 unverified** cells from exact variant-level
evidence without inheriting a feature-level sample. A separate, now pinned
[251-case SQL sample suite](task-177-parser-samples.json) and
[3,263-cell observed parser snapshot](task-177-parser-snapshot.json) classify
**3,208 parsed** and **55 rejected** exact SQL examples. The same
samples are also pinned through the public analyzer: **3,092 protocol
returns**, **116 explicit Unsupported** and **55 parser rejections**, with
zero public API errors. The 116 cells retain
[named blocking semantic owners](task-177-analysis-boundaries.json), not
release-approved residual status. All rejected pairs
retain their [12 named boundary families](task-177-parser-boundaries.json)
with owner and pending review disposition. None of these parser results
proves variant-wide semantics or changes the original release-blocking
evidence baseline. The public-API
[contract test](../tests/task_177_dialect_inventory.rs) guards the complete
cross-product and compares two named portable SQL fixtures against closed-world
DuckDB TRUE, NOT TRUE and UNKNOWN bags.

**Not certified:** A named SQL parser sample is not a variant-wide semantic
proof, an adapter parity result or an external vendor engine attestation. All
unverified/representative-only cases and missing full typed/domain/terminal
oracles remain release-blocking. TASK-177 stays In Progress; TASK-88 and the
3.0.0 gate remain open.

## TASK-67 canonical witness foundation

PR #89 adds a normalized typed local witness algebra covering Boolean, join,
group/HAVING, window/ROW_NUMBER, subquery membership and set tuple counts.
It preserves independent qualifying/rejected evidence, explicit residual cases
and pending intermediate-producer obligations. This is **not** physical-source
DAG proof, per-dialect exhaustive conformance, or generator sign-off. Existing
unverified cells remain release-blocking for their TASK-68..91 owners.

## Evidence semantics

- **P**: one named fixture successfully parses and returns an analysis for that dialect. This does **not** independently certify that canonical semantics, value domains or exact terminal membership are correct.
- **?**: no verified fixture for this exact dialect/feature pair. It is **not** an exclusion and **not** supported by assertion.
- **Operator-local**: an existing typed local witness may describe an operator, but the upstream physical-source DAG proof, constructive positive/negative cases, and exact cardinality have **not** yet been certified.
- **E**: only DuckDB fixture execution is available in this repository. Even E is one exercised SQL shape, not an engine-version or arbitrary-workload guarantee.
- **Release blocking**: every uncertified in-scope combination remains blocking until resolved by its owner and independently verified. **Conditionally deferred** means opaque or inherently unprovable cases require typed external evidence before future support; it is not a permanent feature-family exclusion. Safely bounded variants remain release-blocking. Parser and semantic proof for all claimed supported dialect/variant pairs remains mandatory before 3.0.0 sign-off.

Dialect names here are **inventory entries only**, never a production runtime whitelist. The existing `postgres` alias maps to `postgresql`. Engine versions have not been certified for any external vendor; DuckDB fixture tests use the in-process dependency pinned in `Cargo.toml`.

## Dialect by feature, parser evidence only

| Feature | ansi | bigquery | clickhouse | databricks | duckdb | generic | hive | mssql | mysql | postgresql | redshift | snowflake | sqlite | Scope | Protocol owner | sql-tdg owner |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `predicates.integer_ranges` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-70 | TASK-27 |
| `predicates.boolean_logic` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-70 | TASK-27 |
| `predicates.null_truth` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-70 | TASK-26, TASK-27 |
| `predicates.string_pattern` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-70 | TASK-27 |
| `predicates.computed` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-70, TASK-101, TASK-102 | TASK-27 |
| `predicates.temporal` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-70, TASK-79 | TASK-27 |
| `predicates.comparison_environment` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-70, TASK-79 | TASK-27, TASK-33 |
| `joins.inner` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-71 | TASK-25 |
| `joins.outer` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-71 | TASK-25 |
| `joins.semi_anti` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-71 | TASK-25, TASK-26 |
| `joins.non_equi` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-71 | TASK-25, TASK-27 |
| `joins.repeated_source` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-71 | TASK-25 |
| `sets.union_all` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-72, TASK-69 | TASK-24 |
| `sets.union_distinct` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-72, TASK-69 | TASK-24 |
| `sets.intersect` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-72, TASK-69 | TASK-24 |
| `sets.except` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-72, TASK-69 | TASK-24 |
| `sets.alignment` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-72 | TASK-24 |
| `grouping.basic` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-73, TASK-69 | TASK-28 |
| `grouping.advanced` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-73 | TASK-28 |
| `grouping.supergroups` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-73 | TASK-28 |
| `grouping.having` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-73, TASK-68 | TASK-28 |
| `windows.row_number` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-74 | TASK-29 |
| `windows.ranking` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-74 | TASK-29 |
| `windows.frames` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-74 | TASK-29 |
| `windows.qualify` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-74, TASK-68 | TASK-29 |
| `subqueries.exists` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-75 | TASK-26 |
| `subqueries.in` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-75, TASK-69 | TASK-26 |
| `subqueries.scalar_quantified` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-75 | TASK-26 |
| `scopes.cte` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-78, TASK-68 | TASK-24, TASK-25, TASK-26, TASK-28, TASK-29 |
| `scopes.recursive_cte` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Conditional | TASK-78 | TASK-36 |
| `scopes.derived_lateral` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-78, TASK-77 | TASK-26 |
| `ordering.sort` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-76 | TASK-29, TASK-30 |
| `ordering.pagination` | ? | ? | ? | ? | ? | P | ? | ? | ? | ? | ? | ? | ? | Block | TASK-76 | TASK-29, TASK-30 |
| `ordering.sampling` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Conditional | TASK-76 | TASK-30 |
| `relations.advanced_sources` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-77 | TASK-25, TASK-26 |
| `types.structural` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-79 | TASK-27, TASK-31 |
| `schema.constraints` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-79, TASK-87 | TASK-27, TASK-31 |
| `schema.metadata_parity` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-87, TASK-79 | TASK-31, TASK-36 |
| `dml.insert` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-80 | TASK-31 |
| `dml.insert_conflicts` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-80, TASK-82 | TASK-31 |
| `dml.update` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-81 | TASK-31 |
| `dml.delete` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-81 | TASK-31 |
| `dml.merge` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-82 | TASK-31 |
| `ddl.producers` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-83, TASK-78 | TASK-31, TASK-36 |
| `ddl.schema_lifecycle` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-83, TASK-79 | TASK-31 |
| `transactions.ordered_effects` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-84 | TASK-31, TASK-36 |
| `outcomes.cardinality` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-85, TASK-69 | TASK-30 |
| `outcomes.distribution` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-85 | TASK-30 |
| `outcomes.classification` | P | P | P | P | P | P | P | P | P | P | P | P | P | Block | TASK-86, TASK-68, TASK-169 | TASK-35 |
| `outcomes.dag` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-67, TASK-68 | TASK-24, TASK-25, TASK-26, TASK-27, TASK-28, TASK-29, TASK-31, TASK-35 |
| `execution.dialect_equivalence` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-88, TASK-89 | TASK-33, TASK-36 |
| `execution.dbt_fixture` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Block | TASK-89, TASK-91 | TASK-36 |
| `execution.unsupported_opaque` | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | Conditional | TASK-66, TASK-88, TASK-91 | TASK-33, TASK-36 |

**Coverage counts:** 18 parser fixtures (including a known residual); 10 DuckDB SQL oracle cases; 11 recorded downstream dbt models. **Every row** currently has `physical_source_positive = not_end_to_end_proven`, `physical_source_negative = not_end_to_end_proven`, and `output_cardinality = unverified`. This prevents the local witnesses for TASK-58..65 from being mistaken for complete constructive generator plans. The manifest also expands **251 named syntax/semantic variants across 13 dialects (3,263 logical variant cells)** from fail-closed defaults, with only fixture-backed sparse overrides. The matrix above shows **representative parser evidence**, not proof of every variant in its family. Each variant inherits `variant_evidence_defaults` unless an independent fixture justifies an override. The manifest contains existing local witness status, all dialect records, variant evidence and fixture IDs.

## Generator acceptance ownership

| sql-tdg task | Required protocol tasks | Intended coverage |
| --- | --- | --- |
| TASK-24 | 68, 69, 72, 85 | Bag-aware sets, overlaps, NULLs, branch absence, nested/source DAGs |
| TASK-25 | 68, 69, 71 | Outer/semi/anti/non-equi/self joins and composite paths |
| TASK-26 | 68, 75 | Correlated EXISTS, IN/NOT IN, NULL and nested subqueries |
| TASK-27 | 70, 79 | Typed coupled predicates, casts, patterns, computation |
| TASK-28 | 68, 69, 73 | GROUP BY, HAVING, aggregate results, duplicate contributions |
| TASK-29 | 68, 74, 76 | Partition ordering, rank/QUALIFY, ties and frames |
| TASK-30 | 69, 85 | Exact/bounded terminal cardinality and distributions |
| TASK-31 | 79..84 | INSERT/UPDATE/DELETE/MERGE/UPSERT, before/after and DDL |
| TASK-32 | 68, 85, 86 | Isolated scenarios for incompatible terminal outcomes |
| TASK-33 | 66, 88 | Generator dialect evidence and engine/version status |
| TASK-35 | 68, 86 | Rejected classification per terminal output, negative absence |
| TASK-36 | 89, 91 | Pinned candidate, dbt `make all` and terminal SQL oracles |

sql-tdg **TASK-43** pins the protocol release-candidate SHA prior to publication. The final sign-off belongs to protocol **TASK-91**. Do **not** merge Release Please PR #79 until the final fixture and matrix are accepted.

## Committed dbt and scripted SQL workload inventory

The manifest tracks each of the 11 SQL models currently in `sql-tdg/tests/fixtures/dbt_core_project/models/`. This is an explicit fixture snapshot, not a claim that the project passes the current generator. In particular:

- `aggregate_summary` and `independent_return_summary`: grouped counts and MAX; the first also exercises HAVING.
- `ranked_orders`: joined sources feeding ROW_NUMBER and QUALIFY.
- `subquery_orders` and `unioned_orders`: EXISTS and UNION ALL on composed models.
- `stg_orders`, `stg_customers`, `enriched_orders`, `final_orders`, `derived_orders`, `boundary_final_orders`: typed filters, CASE, joins and compositional lineage.

Scripted oracle inputs are separately mapped for INSERT, UPDATE, DELETE, MERGE and CTAS/replace. The local protocol test files demonstrate partial analyses and some DuckDB behavior, but **none** proves that sql-tdg generates a complete prestate/source/afterstate witness. `make all` in sql-tdg's dbt fixture remains the final TASK-36 acceptance gate, with its default 100 matching and 10 rejected rows and no target.

## Triage and remaining executable evidence

All in-scope families above have a concrete downstream and upstream task owner. The release-blocking gaps map to protocol TASK-67..90 and to downstream TASK-24..31/35/36, with task-level proof requirements. Where current implementation is operator-local, the missing proof belongs to **TASK-67** (shared typed witness algebra) and **TASK-68** (physical-source DAG realization). A parser success cannot close either.

The maintainer **approved scope decisions 1–4** on 2026-10-09, with the addendums in [coverage-signoff.md](coverage-signoff.md). Remaining work is engineering and evidence: full per-terminal seeded negative alternatives, mandatory dbt and DML/DDL `make all`, exact canonical equivalence tests for every claimed variant/dialect, explicit typed conditional deferrals, and documentation that DuckDB tests do not establish native vendor-engine certification.

Unparseable SQL is not an implicit capability. Until parser-boundary regression fixtures exist for a dialect-specific variant, its cell remains `?`; semantic unsupported-but-parseable variants must eventually carry a typed residual or failure reason and a negative generator test. TASK-88 owns per-dialect parser boundaries, engine-specific laws, NULL/collation/timezone assumptions and executable oracle attribution.

## Reproducible evidence

`tests/coverage_manifest.rs` uses the manifest as fixture input, checks 18 named parser fixtures and four **exact canonical protocol equivalence** baselines across all 13 dialects (the sole ignored field is source dialect provenance), checks generic unsupported LIMIT diagnostics and Snowflake MINUS parsing, and runs ten DuckDB SQL oracles for feasible, impossible, NULL, duplicate-result, and output-snapshot cases. These tests do **not** certify downstream data generation or adapter parity. TASK-87 owns dbt/catalog/ODCS adapter parity; TASK-89 owns full compiled dbt and cross-operator oracle coverage.

**Required release sequence:** scope decisions are **approved**; land TASK-67..90 implementations and complete parser/canonical equivalence evidence across all supported dialects (with proven fail-closed conditional deferrals), run sql-tdg pinned-candidate integration including default `--rejected 10`, multi-seed negative coverage and mandatory dbt plus scripted DML/DDL `make all`, verify TASK-91, then publish one 3.0.0 release. Future TASK-92 is not required to publish 3.0.0 unless a deferred capability is newly advertised as supported.

## Approved engineering gates (not final release approval)

The maintainer approved [scope decisions 1–4](coverage-signoff.md) on 2026-10-09. The protocol must carry typed per-terminal negative alternatives that downstream can sample with a deterministic seed, across every provably rejectable predicate/column, and verify absence across full SQL execution. The downstream dbt fixture `make all` must invoke a required DuckDB DML/DDL script harness as well as native dbt model DAGs and assert complete source/target results. Unsupported opaque functions, stochastic behaviors, recursion and vendor laws are *future-extensibility cases*, not permanent exclusions; unsupported evidence fails closed today. For semantically equivalent shared SQL, all thirteen supported parsing dialects must emit equivalent canonical protocol outcomes rather than merely parse successfully; executable DuckDB E2E is distinct from unverified native vendor-engine execution.

## TASK-69 local bag/count proof checkpoint

The canonical constructive IR now emits typed physical closed-world obligations for unmatched join partners, subquery inner relations and absent candidate tuples in set branches. The independently usable Rust count laws carry complete source/tuple identities, alias coupling and SQL NULL-sensitive per-key bag histograms; DuckDB oracle tests verify duplicate cancellations, NULL, grouping, ranking, DML state counts and mixed many-to-many outer joins. The adapter-neutral proof serialization shares the existing dbt/SQL composition path, with explicit residual behavior for unproved type/collation, upstream multiplicity, partial statements or producer realizability.

This is **operator-local evidence**, not whole-graph generator certification. The unchanged variant/dialect cells remain release-blocking until TASK-68, TASK-88/89 and the downstream sql-tdg physical-source acceptance tests supply their required evidence. The inventory's `task_69_operator_local_evidence` records the checkpoint without upgrading unsupported variants.

**TASK-79 schema proof checkpoint:** Direct SQL DDL typed schemas, portable default declarations, ODCS scalar defaults, physical integer/decimal/time/UUID guards and a closed-world multi-relation FK/PK feasibility API now have focused Rust and DuckDB tests. Typed Arrow-style nested source populations, conservative typed JSON document witnesses and checked integer generated-column INSERT/UPDATE/MERGE value production have focused proof paths. The typed ordered DML subset also proves scalar filters, canonical attested INSERT default omissions and scalar UPDATE/DELETE without replacing nested Arrow values. Unattested identity/sequence allocation, unproved coercion and vendor-specific enforcement remain explicit residuals. The bounded local TASK-79 physical schema/witness AC are verified against the traceable evidence in `docs/task-79-proof-scope.md`. This does not upgrade any variant/dialect cell or prove full downstream data generation or protocol 3.0.0 release readiness; see `task_79_schema_evidence` in the machine-readable manifest.


### TASK-177 predicate and adapter differential scope

The [complete-source predicate cases](task-177-predicate-oracles.json) certify
25 original TASK-66 SQL samples against fully pinned physical DuckDB source bags.
The [native regression](../tests/task_177_predicate_oracles.rs) checks complete
terminal bags, TRUE/FALSE/UNKNOWN and NOT TRUE source occurrence partitions,
NULL, duplicate values and ten strongest typed inclusion-set/interval bounds.
The [adapter parity regression](../tests/task_177_predicate_adapter_parity.rs)
asserts those ten bounded output facts through direct SQL DDL, dbt compiled
model metadata and representable ODCS physical types. Unexecuted native vendor
engines, remaining parser variants and arbitrary adapter materializations retain
their original release-blocking review disposition.

### TASK-177 full canonical dialect equivalence matrix

The [complete 251-case x 13-dialect public comparison](task-177-equivalence-snapshot.json)
is tested through the
[public protocol equivalence regression](../tests/task_177_canonical_equivalence.rs).
Of 3,263 samples, 3,069 produce identical full protocol documents (after
normalizing the input dialect name), 23 produce differing documents, 116 are
explicitly Unsupported and 55 are rejected by sqlparser. The
[23-cell canonical drift register](task-177-canonical-drift-boundaries.json)
pins first differing public JSON paths for five original variant samples.
The [native DuckDB drift oracle](../tests/task_177_cross_dialect_native_oracles.rs)
covers grouped subtotal and real NULL groups, duplicate-key LATERAL source
identities and STRUCT field values on complete pinned inputs. Protocol
document equality is not native engine or strongest typed outcome proof.

TASK-177 has [an explicit original-SQL physical proof ledger](task-177-physical-proof-ledger.json):
228 of 251 distinct original SQL examples have first-party native DuckDB
source and terminal output or state oracles; 23 still lack them. The new evidence is owned by `task-177-native-expansion.json` (bags, ordering,
PIVOT and multi-terminal SQL), `task-177-write-oracles.json` (complete DML
pre/post-state), `task-177-predicate-environment-oracles.json` (fixed
string/timezone/floating semantics), `task-177-schema-lifecycle-oracles.json`
(constraints, DDL and transaction rollback), and `task-177-window-oracles.json`
(ranking and window frames), with matching public native integration tests.
These are local original-SQL executions, not cross-vendor or canonical strongest
value-domain proofs. S181 now also has an exact native GEOMETRY type and POINT WKT
oracle; S176 is explicitly rejected by the DuckDB BLOB length binder, and S242
has a valid native EXPLAIN plan without a stable complete plan oracle.

Two additional dedicated
positive/Impossible goldens are separate from those examples. Only ten
portable examples have the narrower strongest typed SQL/dbt/ODCS adapter
parity check. Three exact syntax forms are DuckDB-native rejections,
and the name-aligned output case remains canonically unsupported. No
independent per-cell signoff or vendor-session approval has been granted.

### TASK-177 bounded completion does not certify TASK-88

As of 2026-11-09, [TASK-177](../.backlog/tasks/task-177%20-%20freeze-task-66-feature-by-13-dialect-parser-coverage.md) is **Done for parser/analyzer evidence freezing only**. See the [scope split and original AC transfer](task-177-scope-split.md). TASK-178 owns strongest shared-AST canonical equality, TASK-179 vendor/session laws, [TASK-191](../.backlog/tasks/task-191%20-%20adjudicate-task-177-parser-and-native-boundaries.md) the 55 parser / 116 Unsupported / 23 original native exception reviews, and TASK-180 global independent typed-domain, source, terminal, adapter and review signoff. No full-matrix or vendor-engine certification is implied by this bounded Done status. TASK-88 and the release gate remain open.
