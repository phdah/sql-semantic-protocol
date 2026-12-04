---
id: TASK-88
title: Verify all exposed SQL dialects and dialect-specific semantic laws
status: To Do
assignee: []
created_date: '2026-10-09'
updated_date: '2026-12-03'
labels: []
milestone: m-3
dependencies: 
  - TASK-66
  - TASK-70
  - TASK-71
  - TASK-72
  - TASK-73
  - TASK-74
  - TASK-75
  - TASK-76
  - TASK-77
  - TASK-79
  - TASK-80
  - TASK-81
  - TASK-82
  - TASK-83
  - TASK-177
  - TASK-178
  - TASK-192
  - TASK-193
  - TASK-194
  - TASK-195
  - TASK-196
  - TASK-197
  - TASK-179
  - TASK-180
  - TASK-191
  - TASK-199
  - TASK-200
  - TASK-201
  - TASK-202
  - TASK-203
  - TASK-204
  - TASK-205
  - TASK-206
  - TASK-207
  - TASK-208
  - TASK-209
  - TASK-210
  - TASK-211
  - TASK-212
  - TASK-213
  - TASK-214
  - TASK-215
references: 
  - 'TASK-47'
  - 'TASK-51'
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Parser support does not prove executed semantics. A release-quality protocol needs a feature-by-dialect conformance map with comparison and DML/DDL differences captured.

**Release contract:** This task is a blocking prerequisite for the single protocol 3.0.0 release and sql-tdg milestone m-3. Implement canonical, source-independent, typed obligations; do not reparse SQL in the consumer. Preserve strongest safe value domains through composition, and distinguish exact, impossible and residual for positive and negative cases. Arbitrary unsupported behavior must fail closed and appear in the audited capability matrix.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria

<!-- AC:BEGIN -->
- [ ] #1 Drive the canonical feature inventory for all exposed dialects: ANSI, BigQuery, ClickHouse, Databricks, DuckDB, generic, Hive, MSSQL, MySQL, PostgreSQL, Redshift, Snowflake and SQLite.
- [ ] #2 Check shared AST shapes across all parse-capable dialects and focused variants such as QUALIFY, TOP, FETCH, MINUS, BY NAME sets, UPSERT, INSERT OVERWRITE, MERGE, ASOF/APPLY and CREATE OR REPLACE.
- [ ] #3 Declare laws for NULL ordering, bag/tuple equality, implicit coercion, identifier casing, collations, floating/timestamp semantics, transaction behavior and DML match multiplicity.
- [ ] #4 Distinguish parse, canonical proof, generator-ready witness and actual engine execution. Require real-engine oracle for each supported engine claim; mark other engines unverified.
- [ ] #5 Fail CI on missing matrix entries, unreviewed residuals and any newly parsed form incorrectly treated as exact.
- [ ] #6 Add unit, cross-dialect and differential tests proportional to the feature, including feasible/impossible/NULL/duplicate/residual cases, and update API, protocol JSON schema, docs and relevant adapter paths.
- [ ] #7 Require CI parser and canonical-equivalence tests for **all 13 exposed dialects** and every reviewed shared/dialect-specific supported variant. For semantically equivalent SQL, compare exact parser-independent protocol outcomes, value-domain bounds/inclusivity, lineage, membership proof, cardinality, write effects and residual state, excluding only dialect provenance metadata.
- [ ] #8 When SQL syntax or engine semantics genuinely differ, declare explicit dialect/session assumptions and equivalence mappings; block any unverified advertised semantic support. Native vendor-engine execution evidence remains distinct from parsing/canonical proof and DuckDB oracles.
<!-- AC:END -->


## Reviewed finite acceptance contract (2026-10-16)

The existing **AC #1..#8 remain required**. Interpret and verify them through the frozen TASK-88 row of [the backlog acceptance contracts](../../docs/backlog-acceptance-contracts.md), additive to the approved TASK-66 feature/dialect inventory. This specifies a finite **minimum exactness floor**, not permission to omit named feature families or mark unimplemented mandatory cases `Residual`.

1. **Mandatory exact core:** Complete inventory: all 13 project dialects crossed with the approved TASK-66 feature/variant IDs and parser statuses; no implicit skipping of parse-capable variants.
2. **Mandatory cross-operator / adapter evidence:** Exact equivalence: for each approved shared semantic class assert equal canonical domains, lineage, membership, cardinality and write effects, with minimal AST-specific SQL fixtures.
3. **Conditional and non-exact boundary:** Conditional boundaries: vendor-dependent NULL order, collation, floating/timezone, coercion, DML match/transaction rules get version/session assumptions; native engine claims only when executed.

**Acceptance sign-off:** Before implementation, register each original named AC variant as a versioned feature/dialect cell and freeze fixture IDs in `docs/coverage-manifest.json`. Every mandatory core cell needs typed output domains (including NULL and interval inclusivity), positive/rejected membership and `Exact`/`Impossible` physical-source proof as applicable, complete DuckDB source/terminal oracles where executable, and representable SQL/dbt/ODCS parity plus 13-dialect parser equivalence evidence. Conditional cells need a documented parser/runtime boundary, typed `Residual` or justified `Impossible`, named owner, and explicit release disposition, **not a shortcut for missing implementation**. Sign off AC #1..#8 only after required cells and final CI are verified. Do not approve independent release gates through this task.

## Delivery guidance

Implement in the protocol repository before releasing 3.0.0. Do not solve missing protocol facts through sql-tdg heuristics. Update the machine-readable coverage manifest and cross-repo dependency map in TASK-66/91. Independent implementation PRs may land on main while 3.0.0 remains held; no intermediate releases are required.

## Maintainer decision (2026-10-09)

Approved [13-dialect canonical-equivalence acceptance](../../docs/coverage-signoff.md): parsing runs in CI without vendor databases and equivalent SQL in every supported dialect must emit **semantically identical canonical protocol outcomes**, not only parse. DuckDB executes the equivalent common SQL and validates actual generated data. Externally unavailable engines must never be marked execution-certified. Fixture baseline tests in TASK-66 are representative, not sufficient for TASK-88 acceptance.

## TASK-108 completed handoff (2026-10-17)

TASK-70/108 completed the expression-specific 13-parser, 546-cell audit. The 14 reviewed conditional dialect cells and all remaining native vendor engine/session/collation requirements stay owned by TASK-88's independent global dialect-law acceptance and TASK-91's publication gate.

## Bounded dependency-ordered child execution queue (2026-10-17; expanded 2026-11-10)

TASK-88 is an **independent parent signoff** and cannot be closed from a narrow passing CI subset. All original AC remain mandatory and unchecked until every child below is Done and merged. TASK-177's Done status is bounded to the observed parser/analyzer freeze; TASK-191 owns its outstanding parser/native exception dispositions and does not waive parent acceptance. Choose first unfinished child with satisfied upstream dependencies; no child depends on TASK-88. `docs/backlog-child-queue-plan.json` is the versioned planning inventory, and each child must register a frozen, executable task-specific acceptance matrix before semantics change.

- **[TASK-177](task-177%20-%20freeze-task-66-feature-by-13-dialect-parser-coverage.md)** (1/5, bounded freeze Done, merge pending): 13 named dialects; every reviewed variant; parser accepted/unsupported statuses. Fixtures `88-C177-P`, `88-C177-N`.
- **[TASK-178](task-178%20-%20certify-canonical-equivalence-for-shared-dialect-ast-variants.md)** (original 2/5; **bounded baseline Done, PR #197 merge pending**): 163-case/13-parser *observation* inventory, representative independent DuckDB/typed/adapter oracles and fail-closed AST normalization. Original complete semantics are carried by TASK-192..197 and TASK-180, not waived.
- **[TASK-192](task-192%20-%20certify-predicate-and-structural-type-outcomes.md)**: strongest typed predicate/structural-type and three-valued outcome proofs, 43 cases / 559 cells.
- **[TASK-193](task-193%20-%20certify-join-and-correlated-source-instance-bags.md)**: joins/correlated source identity and full multiset positive/negative oracles, 24 cases / 312 cells.
- **[TASK-194](task-194%20-%20certify-set-operator-bags-and-alignment.md)**: set-operator NULL/multiset and alignment oracles, 22 cases / 286 cells.
- **[TASK-195](task-195%20-%20certify-window-grouping-and-ordering-outcomes.md)**: grouping/window/pagination strong physical output and conditional ordering evidence, 36 cases / 468 cells.
- **[TASK-196](task-196%20-%20certify-schema-write-and-ddl-state-outcomes.md)**: schema, DML and DDL complete state and typed outcome evidence, 38 cases / 494 cells.
- **[TASK-197](task-197%20-%20close-cross-adapter-typed-semantic-parity.md)**: cross-family SQL/dbt/ODCS typed parity and explicit nonrepresentable adapter boundaries over all 163 reused original cases.
- **[TASK-179](task-179%20-%20classify-conditional-session-and-vendor-execution-laws.md)** (original 3/5; after TASK-197): NULL ordering; collations; implicit coercion; FLOAT/timezone; DML/transaction; name case. Fixtures `88-C179-P`, `88-C179-N`.
- **[TASK-191](task-191%20-%20adjudicate-task-177-parser-and-native-boundaries.md)** (original 4/5; after TASK-179): adjudicate 55 parser rejects, 116 analyzer Unsupported cells and 23 unresolved original native outcomes with reviewed conditional dispositions. Original fixture identities remain unchanged; TASK-178/179 still own canonical/vendor laws.
- **[TASK-180](task-180%20-%20independently-certify-complete-dialect-matrix-and-gate-ci.md)**: bounded PR #206 preparation, typed S220, executable evidence and fail-closed gate; no release approval.
- **[TASK-200](task-200%20-%20certify-remaining-scalar-comparison-and-arithmetic-cells.md)**: Certify remaining scalar comparison and arithmetic cells; 143 cells.
- **[TASK-201](task-201%20-%20certify-remaining-scalar-environment-and-structural-type-cells.md)**: Certify remaining scalar environment and structural type cells; 91 cells.
- **[TASK-202](task-202%20-%20certify-first-join-source-instance-cell-batch.md)**: Certify first join source-instance cell batch; 156 cells.
- **[TASK-203](task-203%20-%20certify-remaining-join-and-lateral-cell-batch.md)**: Certify remaining join and lateral cell batch; 156 cells.
- **[TASK-204](task-204%20-%20certify-first-set-multiset-cell-batch.md)**: Certify first set multiset cell batch; 143 cells.
- **[TASK-205](task-205%20-%20certify-remaining-set-alignment-cell-batch.md)**: Certify remaining set alignment cell batch; 130 cells.
- **[TASK-206](task-206%20-%20certify-grouping-and-first-window-cell-batch.md)**: Certify grouping and first window cell batch; 130 cells.
- **[TASK-207](task-207%20-%20certify-remaining-window-cell-batch.md)**: Certify remaining window cell batch; 156 cells.
- **[TASK-208](task-208%20-%20certify-ordering-pagination-and-sampling-cells.md)**: Certify ordering pagination and sampling cells; 182 cells.
- **[TASK-209](task-209%20-%20certify-schema-and-constraint-cell-batch.md)**: Certify schema and constraint cell batch; 143 cells.
- **[TASK-210](task-210%20-%20certify-insert-conflict-and-overwrite-cell-batch.md)**: Certify insert conflict and overwrite cell batch; 117 cells.
- **[TASK-211](task-211%20-%20certify-update-delete-and-merge-cell-batch.md)**: Certify update delete and merge cell batch; 104 cells.
- **[TASK-212](task-212%20-%20certify-remaining-write-and-ddl-state-cells.md)**: Certify remaining write and ddl state cells; 130 cells.
- **[TASK-213](task-213%20-%20revalidate-vendor-session-laws-batch-one.md)**: Revalidate vendor session laws batch one; 156 cells.
- **[TASK-214](task-214%20-%20revalidate-vendor-session-laws-batch-two.md)**: Revalidate vendor session laws batch two; 156 cells.
- **[TASK-215](task-215%20-%20revalidate-vendor-session-laws-batch-three.md)**: Revalidate vendor session laws batch three; 169 cells.
- **[TASK-199](task-199%20-%20independently-sign-off-final-dialect-release-gate.md)**: final independent gate after TASK-215, inheriting all original TASK-180 AC and exact-head CI.


**Original AC ownership after split:** #1 -> TASK-177 freeze, TASK-191 parser/Unsupported dispositions, TASK-180 independent final; #2 -> TASK-192..196 typed canonical families, TASK-197 adapter parity, TASK-180 final; #3 -> TASK-179 vendor/session, TASK-180 final; #4 -> TASK-192..197, TASK-179/191 conditional/native, TASK-180; #5 -> TASK-192..197, TASK-179/191, TASK-180; #6 -> TASK-192..197, TASK-179, TASK-180; #7 -> TASK-177 observed parser, TASK-178 baseline, TASK-192..197 full semantic proofs, TASK-191 exceptions, TASK-180 final; #8 -> TASK-192..197, TASK-179/191, TASK-180. TASK-178's baseline Done status does **not** certify the original complete TASK-88 matrix. [Exact ownership and original TASK-178 AC handoff](../../docs/task-178-scope-split.md).

**No premature Done:** mandatory typed exactness cannot be deferred as residual; unverified cells block completion. Positive/NOT TRUE rows, nullable interval output domains, full DuckDB bags, adapter/13-dialect evidence, reviewed conditional vendor cases and final CI are necessary. TASK-91 remains a distinct release decision after TASK-88 closure.


## TASK-178 maintainer-approved scope split (2026-11-10)

PR #197 lands only the bounded portable baseline. The original 163 mandatory SQL variants across 13 parser dialects remain allocated without omissions to TASK-192..196 (43 + 24 + 22 + 36 + 38 = 163), with TASK-197 cross-adapter closure, TASK-179 vendor laws, TASK-191 parser/native exceptions and TASK-180 independent full-matrix signoff. The historical initial seven-case freeze deviation remains recorded; no unproved original-cell semantics become Exact or approved Residual. TASK-88 and TASK-91 remain **To Do** and release-blocked. Start the next implementation with TASK-192 after PR #197 merges. [Scope split](../../docs/task-178-scope-split.md).

## TASK-180 maintainer-directed scope split (2026-12-03)

PR #206 is bounded to TASK-180. TASK-200..212 own 1,781 outstanding original cells, TASK-213..215 revalidate 481 vendor dispositions, and TASK-199 inherits all original global acceptance. [Exact ownership registry](../../docs/task-180-scope-split.json). All 17 new children are closure dependencies; all eight original parent AC remain unchanged and unchecked. TASK-91 remains release-blocked. TASK-198 is unrelated Ralph configuration work.

The original TASK-180 global signoff mappings in the historical ownership documents now resolve to TASK-199 through the scope registry. Bounded TASK-180 is complete only for evidence preparation; the original release gate is still open.
