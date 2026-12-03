---
id: TASK-84
title: Prove stateful SQL scripts and ordered read/write compositions
status: Done
assignee: []
created_date: '2026-10-09'
updated_date: '2026-12-03 23:01'
labels: []
milestone: m-3
dependencies:
  - TASK-67
  - TASK-68
  - TASK-69
  - TASK-78
  - TASK-80
  - TASK-81
  - TASK-82
  - TASK-83
  - TASK-161
  - TASK-162
  - TASK-163
  - TASK-164
references:
  - TASK-23
  - TASK-65
  - 'https://github.com/phdah/sql-semantic-protocol/pull/207'
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Isolated DML effects do not prove a multi-statement dataset's final output or generate prestate for migration and incremental model workloads.

**Release contract:** This task is a blocking prerequisite for the single protocol 3.0.0 release and sql-tdg milestone m-3. Implement canonical, source-independent, typed obligations; do not reparse SQL in the consumer. Preserve strongest safe value domains through composition, and distinguish exact, impossible and residual for positive and negative cases. Arbitrary unsupported behavior must fail closed and appear in the audited capability matrix.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Define typed script state graph with schema and row-state before/after each statement, dependency ordering, multi-write targets, create/drop/replace lifecycle and statement-local snapshots.
- [x] #2 Support transactional BEGIN/COMMIT/ROLLBACK/SAVEPOINT where engine evidence permits; model dialect auto-commit, temporary tables and isolation as assumptions/residuals.
- [x] #3 Prove consistent initial and final source/target datasets and negative cases under sequential INSERT/UPDATE/DELETE/MERGE/DDL scripts, including overwrite and idempotence.
- [x] #4 Expose deterministic ordered change plans and exact output/mutation counts without requiring consumer SQL parsing or replay of an inferred IR.
- [x] #5 E2E execute interleaved writes/reads/DDL and compare all intermediate and final state snapshots, including failing/rolled-back transactions.
- [x] #6 Add unit, cross-dialect and differential tests proportional to the feature, including feasible/impossible/NULL/duplicate/residual cases, and update API, protocol JSON schema, docs and relevant adapter paths.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## Agent plan (2026-12-03)

Adopted reading: TASK-84 is a **parent closure** task, consistent with TASK-82/83 and the ticket's own "parent signoff, not a single implementation PR" note. Children TASK-161..164 are Done and merged; their freezes stay authoritative. This PR re-verifies AC #1..#6 at the public API seam over the merged child work; it does not reimplement TASK-161..164.

Adopted answers to the planner's open questions:
1. AC #6 needs no new emitted JSON for scripts/transactions. Keep the active root and `schema/protocol.schema.json` unchanged; record the additive-Rust-API boundary in the audit (matches `docs/protocol.md` TASK-161/162 notes and the TASK-82/83 precedent).
2. SAVEPOINT is a typed `Residual` owned by TASK-162/163; the pinned DuckDB path does not certify it. Never synthesize partial rollback.
3. "Failing transactions" = native replay of rolled-back DML/DDL plus a proven `Impossible` script whose native execution errors at the same step. Runtime abort recovery, deferral and isolation stay Residual.
4. Idempotence = exact state fixed point under repeated identical MERGE, with physical UPDATE counts reported separately; plus a repeated DELETE with zero deletions. Never equate state equality with zero actions.
5. No new parent 13-dialect equivalence test. The acceptance registry verifies the child 13-dialect matrices and pinned cell counts; the parent script is intentionally non-portable (MERGE/DDL/transaction controls).
6. Set `parent_signed_off: true` on the four child manifest entries without touching child freezes or classifications.

Other assumptions:
- Only `CREATE OR REPLACE TABLE t AS SELECT ...` from an authoritative source is exact. Schema-only `CREATE OR REPLACE TABLE` stays unsupported and outside this closure.
- No existing Implementation Plan block was present.
- No migrations, auth, secrets, `.env` files or deletions; no path-guard stop.

### Files to add
1. `docs/task-84-parent-acceptance-freeze.json` (v1, owner `TASK-84`, `independent_parent_signoff: false`, `release_gate: "TASK-91"`).
   - `fixture_ids`: the seven parent fixtures below.
   - `child_inventory`: per child, active freeze path, version, fixture ids, case ids with raw classification, 13-dialect list, pinned parser/adapter counts:
     - TASK-161: 7 cases (3 Exact, 2 Impossible, 2 Residual), `parser_statement_cells` 351, `parser_dialect_cells` 91, `adapter_cells` 21.
     - TASK-162: 10 cases (8 `exact_required`, 2 `conditional`), `dialect_parser_cells` 91.
     - TASK-163: 8 cases (3 mandatory, 5 conditional), `dialect_parser_cells` 104.
     - TASK-164: 8 cases (5 Exact, 1 Impossible, 2 Residual), `dialect_parser_cells` 598.
     - Total 33 child cases; no reclassification.
   - `parent_ac_mapping`: 1 -> [161,163,164]; 2 -> [162,163,164]; 3 -> [161,162,163,164]; 4 -> [161,162,164]; 5 -> [161,162,163,164]; 6 -> [161,162,163,164].
   - `cases`: programs, initial catalogs, per-step mutation counts, read TRUE/NOT TRUE ordinals, final bags, typed INTEGER domains (frequencies, NULL, inclusive bounds). Do not copy protocol output into the freeze; derive expectations from SQL and native DuckDB.
2. `tests/task_84_parent_scripts.rs`: sequential graph, replace/overwrite and idempotence cases.
3. `tests/task_84_parent_transactions.rs`: transaction, failing, savepoint and session-law cases.
4. `tests/task_84_parent_acceptance.rs`: freeze/manifest/child reconciliation.
5. `docs/task-84-parent-acceptance-audit.md`, modelled on `docs/task-83-parent-acceptance-audit.md`.

### Files to modify
6. `docs/coverage-manifest.json`: add `task_84_parent_script_acceptance` (owner, freeze/version, fixture ids, parent AC list, children, `child_cases_preserved: 33`, oracle paths, audit path, `parent_signed_off: true`, `release_approved: false`, `implementation_and_protocol_shape_unchanged: true`). Set `parent_signed_off: true` on TASK-161..164 entries.
7. `docs/protocol.md`: short "TASK-84 parent closure" paragraph: parent cases prove the documented additive APIs; active root/schema unchanged; transaction control SQL is still not a `ProtocolStatement` variant.
8. Ticket: check AC #1..#6 and set status Done at publish, with a closure note.

### Parent fixtures
- `84-PARENT-MIXED-P` (Exact, `physical_sequential_state_graph_plan`, empty initial catalog): CREATE t/s; INSERT t (1,10),(2,NULL),(2,NULL); INSERT s (1,30),(3,50); MERGE t USING s ON id matched UPDATE v=s.v, not-matched INSERT; SELECT WHERE v>=20; UPDATE t SET v=40 WHERE id=2; DELETE WHERE v=40; SELECT; DROP s; SELECT. Counts: t insert 3; s insert 2; MERGE inserted 1 updated 1; UPDATE updated 2; DELETE deleted 2; DROP deleted 2. First read surviving [0,3], rejected [1,2] (NULL UNKNOWN), output [(1,30),(3,50)]. Final t=[(1,30),(3,50)], s absent. Assert every before/after equals native catalog, edges never point forward, repeated plan equal.
- `84-PARENT-REPLACE-P` (Exact): CREATE t, INSERT 3 rows; CREATE s, INSERT (7,70),(8,NULL); `CREATE OR REPLACE TABLE t AS SELECT id,v FROM s`; SELECT WHERE v>=70. Replace inserted 2, updated 0, deleted 3; surviving [0], rejected [1], output [(7,70)]; final t=[(7,70),(8,NULL)], s unchanged.
- `84-PARENT-IDEMPOTENT-P` (Exact): t (1,10),(2,20), s (2,20),(3,30); two identical MERGE id matched UPDATE v=s.v, not-matched INSERT. First inserted 1 updated 1; second inserted 0 updated 2, state fixed point; repeated DELETE WHERE v=999 deleted 0 twice; final t=[(1,10),(2,20),(3,30)].
- `84-PARENT-ROLLBACK-P` (Exact, `physical_duckdb_sql_transaction_plan_with_laws` with `DuckDbTransactionalDdlRollback`): CREATE t and INSERT (1,10),(2,NULL); BEGIN; CREATE u and INSERT (9,90); MERGE into t; DELETE id=2; ROLLBACK; BEGIN; UPDATE id=1 v=20; INSERT (3,30); COMMIT; SELECT WHERE v>=20; DROP t. Rollback restores t=[(1,10),(2,NULL)] and removes u; commit yields t=[(1,20),(2,NULL),(3,30)]; surviving [0,2], rejected [1], output [(1,20),(3,30)]. Compare every checkpoint to native DuckDB including post-ROLLBACK generation.
- `84-PARENT-FAILING-N` (Impossible): CREATE t, INSERT (1,10); BEGIN; DROP t; COMMIT; SELECT from t -> canonical Impossible at final SELECT; native DuckDB errors at same statement; no fabricated rows.
- `84-PARENT-SAVEPOINT-N` (Residual): BEGIN; SAVEPOINT x; ROLLBACK TO SAVEPOINT x; RELEASE SAVEPOINT x -> typed Residual with pinned native DuckDB boundary.
- `84-PARENT-SESSION-LAW-N` (Residual): separate assertions for `TemporaryTableLifetime`, `DeferredForeignKeyChecks`, `ConcurrentIsolation`, `VendorImplicitDdlCommit`, `VendorTransactionOptions`, each Residual with reason containing TASK-163 and the law key; `DuckDbTransactionalDdlRollback` on a script with no DDL rollback witness must be Residual.

### TDD seams
- `tests/task_84_parent_scripts.rs` (public `physical_sequential_state_graph_plan`): AC #1 per-statement schema/row snapshots, edges, multi-write targets, create/replace/drop lifecycle; AC #3 initial/final consistency under INSERT/UPDATE/DELETE/MERGE/DDL, overwrite and fixed-point idempotence; AC #4 exact counts, membership and determinism.
- `tests/task_84_parent_transactions.rs` (public `physical_duckdb_sql_transaction_plan_with_laws`): AC #2 BEGIN/COMMIT/ROLLBACK and DDL rollback exactness, savepoint/session laws as typed residual; AC #5 native E2E interleaved writes/reads/DDL plus failing and rolled-back paths.
- `tests/task_84_parent_acceptance.rs` (freeze plus `docs/coverage-manifest.json`): AC #6 child case accounting (33 cases, no reclassification), 13-dialect lists, adapter parity flags, parent AC mapping, unchanged public protocol shape. Per-child helpers because classification fields differ (`classification`, `exact_required`/`conditional`, `mandatory`).
- Regression seams: `cargo test --test task_161_sequential_graph`, `--test task_162_transactions`, `--test task_163_session_laws`, `--test task_164_mixed_scripts`, `--test task_82_parent_merge`, `--test task_83_parent_lifecycle`.

### Native oracle rules
Integration tests only, public API plus `include_str!` freeze. Enumerate `information_schema.tables` filtered to `table_schema='main' AND table_type='BASE TABLE'`, read full sorted bags, build `RelationSchema` from `information_schema.columns`. MERGE action counts via `RETURNING merge_action` as in `tests/task_82_parent_merge.rs`.

### Checks
`cargo fmt --check`; `cargo clippy --all-targets --all-features -- -D warnings`; `cargo clippy --all-targets --no-default-features -- -D warnings`; `cargo test`; `cargo test --no-default-features`; `cargo doc --no-deps`; `cargo doc --no-deps --no-default-features`; `make check`.

### Risks and boundaries
- Replace probe: if `CREATE OR REPLACE TABLE ... AS SELECT` is not exact, do not downgrade the case or AC #1; record the actual typed classification and stop with a scope finding.
- Freeze must be independently authored; native replay is the intermediate oracle, frozen expectations the semantic oracle.
- Repeated MERGE may report UPDATE actions with unchanged state; never equate state equality with zero actions.
- Savepoints, temp tables, FK deferral, isolation, implicit DDL commit, vendor options stay Residual owned by TASK-163. Parser acceptance is never engine proof.
- `make check` runs all features; tests must also pass `--no-default-features` and not depend on the `odcs` feature.
- Manifest honesty: child classifications/freezes are not rewritten; only mutable signoff flags and the new parent entry change.
- Groma: TASK-84 is unmarked, so no groma steps apply.

### Conditional boundaries
LIKE/CLONE copying, TEMP/TRANSIENT visibility, vendor materialized-view refresh and implicit DDL transaction laws stay explicit conditional Residuals. TASK-91 release approval remains separate.

## Agent plan (2026-12-03) review fix round

The 2026-12-03 review requested changes. Adopted conservative resolution: the parent signoff stays pending until final PR-head CI and the independent parent review, so no signoff flag is claimed early.

1. Keep `parent_signed_off` / `parent_closed` false in the mutable coverage manifest for TASK-161..164 and in the parent entry; revert the four merged child acceptance test edits (TASK-161/162/163/164) so the authoritative child freezes are unchanged.
2. Add native DuckDB action-count assertions for the MERGE, UPDATE, DELETE and DROP steps in both parent script and transaction targets; MERGE uses `RETURNING merge_action` as TASK-82 does, DML uses `RETURNING`, and DROP compares the pre-drop native row count.
3. Cite the TASK-162 `conditional_release_disposition` for savepoint and state AC #2 as partial under that owner-approved boundary in the audit and freeze.
4. Correct the audit pre-registration wording: the freeze and tests were authored together; no pre-registration claim.
5. Enforce the unchanged protocol shape with a recorded golden digest of `schema/protocol.schema.json` (plus the shared `PROTOCOL_VERSION`), not an object-only assertion; reconcile child manifest flags against child freezes so drift is detectable.
6. Correct the earlier ticket note about review; keep TASK-84 In Progress with AC unchecked and make the PR body state that evidence is complete and signoff awaits the parent review.

No new emitted JSON root, schema change, dependency or runtime install.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Agent-generated 2026-12-03: picked by the builder lane; starting exploration and planning.

Agent-generated 2026-12-03: planner returned STATUS DONE. Adopted reading: TASK-84 is a parent closure over already-merged TASK-161..164; no reimplementation and no new emitted JSON root/schema. Recorded all six open questions with recommended answers (Q1 A no new JSON; Q2 A SAVEPOINT Residual; Q3 A rolled-back + Impossible failing script; Q4 A state fixed point with physical actions; Q5 A registry verifies child dialect matrices; Q6 A set child parent_signed_off true). Added the Agent plan section with seven parent fixtures, add/modify file list, TDD seams, native oracle rules, checks and risks. No acceptance criteria added; no migrations/auth/secrets/.env/deletes; no path-rule stop.

Agent-generated 2026-12-03: parent closure implemented and published as PR #207 (https://github.com/phdah/sql-semantic-protocol/pull/207). Added `docs/task-84-parent-acceptance-freeze.json` (7 parent fixtures, 33 child cases, no reclassification), `tests/task_84_parent_scripts.rs` (mixed, CREATE OR REPLACE, repeated-MERGE/DELETE), `tests/task_84_parent_transactions.rs` (ROLLBACK, failing post-COMMIT read, SAVEPOINT and five session-law Residuals), `tests/task_84_parent_acceptance.rs` (freeze/manifest/child reconciliation), `docs/task-84-parent-acceptance-audit.md`, the coverage-manifest parent entry plus child `parent_signed_off`/`parent_closed`, and a `docs/protocol.md` boundary paragraph. Three pre-existing `clippy::nonminimal_bool` lints were rewritten semantics-preservingly so the lane checks pass. Evidence: `make check` exit 0; `cargo clippy --all-targets --no-default-features -- -D warnings` exit 0; `cargo test --no-default-features` exit 0 (all suites 0 failed; TASK-84 targets 3+4+2 pass); `cargo doc --no-deps --no-default-features` exit 0 (4 pre-existing rustdoc warnings only); all-features clippy and test also pass. Review: Spec APPROVED; Standards CHANGES_REQUESTED on four findings (step-local native read, before-snapshot assertions, missing `physical_duckdb_sql_transaction_plan` in protocol.md, audit wording) and all four were fixed in commit bbd1eea. A review fix round is allowed by the lane rules; final PR-head CI and the independent parent review remain gates, so parent signoff stays pending. TASK-91 release approval remains separate.

Agent-generated 2026-12-03: review on head a928ca0 returned changes-requested (findings 1-8). Adopted the conservative signoff reading: parent verification evidence is complete but `parent_signed_off` stays false until final PR-head CI and the independent parent review. The prior plan line that set the four child manifest flags true is superseded; child freezes and their tests stay authoritative and unchanged. Fix round covers native MERGE/UPDATE/DELETE/DROP action counts, the TASK-162 savepoint citation and AC #2 partial status, audit wording, a real schema golden check, the ticket note correction, and PR/ticket reconciliation.

Agent-generated 2026-12-03: fix round complete on the working tree, no commit. Reverted the TASK-161..164 child test edits to origin/main and restored the child manifest signoff values to match the unchanged child freezes (TASK-161 `parent_signed_off` false; TASK-162/163/164 `parent_closed` false; no added child `parent_signed_off`). Added a reconciliation test that fails on manifest/freeze drift. Both parent test targets now assert native DuckDB action counts: MERGE via `RETURNING merge_action`, INSERT/UPDATE/DELETE via `RETURNING id`, DROP via the pre-drop relation row count, and CREATE OR REPLACE via pre/post row counts; corrupting a frozen count makes the test fail. Cited TASK-162's `conditional_release_disposition` and `savepoint_executable_boundary` for `84-C162-N-savepoint` in the audit and parent freeze, and stated AC #2 as partial (BEGIN/COMMIT/ROLLBACK exact; SAVEPOINT Residual). Corrected the audit pre-registration wording and recorded an FNV-1a 64 golden digest plus shared `PROTOCOL_VERSION` for `schema/protocol.schema.json`. The parent manifest entry keeps `parent_signed_off` false with `parent_verification_complete` true and explicit remaining gates. TASK-84 remains In Progress with AC #1..#6 unchecked: evidence is complete and signoff, PR body and final CI/review remain pending. Checks: `cargo fmt --check` 0; `cargo clippy --all-targets --no-default-features -- -D warnings` 0; `cargo test --no-default-features` 0; `cargo doc --no-deps --no-default-features` 0 (4 pre-existing rustdoc warnings); `cargo clippy --all-targets --all-features -- -D warnings` 0; `cargo test` 0; `make check` 0. Local DuckDB linking used the already-present `/run/sandbox/source/target/duckdb-download/.../1.5.6` artifacts because the sandbox download path fails its TLS check; nothing was installed or upgraded.

Agent-generated 2026-12-03: review fix round committed as 31a2f83 and pushed to PR #207. Tester on 31a2f83: make check 0; cargo fmt --check 0; cargo clippy --all-targets --no-default-features -- -D warnings 0; cargo test --no-default-features 0 (2186 passed, 0 failed); cargo doc --no-deps --no-default-features 0 (4 pre-existing rustdoc warnings); cargo clippy --all-targets --all-features -- -D warnings 0; cargo test 0 (2293 passed, 0 failed); TASK-84 targets 11 passed; reverted child targets 18 passed. PR body rewritten to state that evidence is complete and parent signoff remains pending fresh PR-head CI and the independent parent review; the changes-requested label was cleared so the reviewer re-picks the same PR. Ticket stays In Progress with AC #1..#6 unchecked by design; the reviewer merge is the parent review gate.

Agent-generated 2026-12-03: reviewer iteration approved PR #207 at head 1853d93. Standards APPROVED, Spec APPROVED, tester PASS on the full .ralph/loop.yaml checks (make check, no-default-features clippy and test, docs, all-features clippy and test, fmt) plus the three TASK-84 parent targets (3 + 4 + 4). The integration check against origin/main exits 0. Path matches: none under migrations, auth, secrets or .env; no deletions; three behavior-neutral clippy::nonminimal_bool rewrites recorded. TASK-84 carries no groma label. All six acceptance criteria are checked; AC #2 is partial only for the SAVEPOINT Residual under TASK-162's owner-approved conditional_release_disposition. Reviewer marks the ticket Done and squash-merges so the Done state lands with the code.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Parent closure over merged TASK-161..164 proving stateful SQL scripts and ordered read/write compositions. Adds docs/task-84-parent-acceptance-freeze.json (7 parent fixtures, 33 child cases with no reclassification), tests/task_84_parent_scripts.rs (mixed CREATE/INSERT/MERGE/UPDATE/DELETE/DROP, CREATE OR REPLACE, repeated-MERGE and repeated-DELETE fixed points), tests/task_84_parent_transactions.rs (BEGIN/COMMIT/ROLLBACK with native DuckDB checkpoints, failing post-DROP read, SAVEPOINT and five session-law Residuals), tests/task_84_parent_acceptance.rs (freeze/manifest/child reconciliation, FNV-1a 64 schema golden digest plus shared PROTOCOL_VERSION), docs/task-84-parent-acceptance-audit.md, a docs/coverage-manifest.json parent entry with parent_signed_off false, and a docs/protocol.md boundary paragraph. Native DuckDB action counts are asserted for MERGE (RETURNING merge_action), INSERT/UPDATE/DELETE (RETURNING id) and DROP (pre-drop row count). No emitted protocol root or schema change. AC #2 is partial only for the SAVEPOINT Residual owned by TASK-162's owner-approved boundary. Checks: make check, cargo fmt --check, no-default-features and all-features clippy -D warnings, cargo test (2293 passed), cargo test --no-default-features (2186 passed), cargo doc, and the TASK-84 targets all pass on the merged head. TASK-91 retains independent release approval.
<!-- SECTION:FINAL_SUMMARY:END -->

## Reviewed finite acceptance contract (2026-10-16)

The existing **AC #1..#6 remain required**. Interpret and verify them through the frozen TASK-84 row of [the backlog acceptance contracts](../../docs/backlog-acceptance-contracts.md), additive to the approved TASK-66 feature/dialect inventory. This specifies a finite **minimum exactness floor**, not permission to omit named feature families or mark unimplemented mandatory cases `Residual`.

1. **Mandatory exact core:** Exact core: deterministic script with INSERT, UPDATE, DELETE, MERGE and table lifecycle, checking complete before/after snapshots at each step.
2. **Mandatory cross-operator / adapter evidence:** Exact composition: transaction BEGIN/COMMIT/ROLLBACK and nested SAVEPOINT on a supported DuckDB path, verifying rollback and independent output reads.
3. **Conditional and non-exact boundary:** Inventory conditional: engine isolation, implicit DDL commits, deferred FK checks and concurrent transactions; no fabricated cross-engine transaction equivalence.

**Acceptance sign-off:** Before implementation, register each original named AC variant as a versioned feature/dialect cell and freeze fixture IDs in `docs/coverage-manifest.json`. Every mandatory core cell needs typed output domains (including NULL and interval inclusivity), positive/rejected membership and `Exact`/`Impossible` physical-source proof as applicable, complete DuckDB source/terminal oracles where executable, and representable SQL/dbt/ODCS parity plus 13-dialect parser equivalence evidence. Conditional cells need a documented parser/runtime boundary, typed `Residual` or justified `Impossible`, named owner, and explicit release disposition, **not a shortcut for missing implementation**. Sign off AC #1..#6 only after required cells and final CI are verified. Do not approve independent release gates through this task.

## Delivery guidance

Implement in the protocol repository before releasing 3.0.0. Do not solve missing protocol facts through sql-tdg heuristics. Update the machine-readable coverage manifest and cross-repo dependency map in TASK-66/91. Independent implementation PRs may land on main while 3.0.0 remains held; no intermediate releases are required.

## Bounded dependency-ordered child implementation queue (2026-10-17)

TASK-84 is a **parent signoff**, not a single implementation PR. Preserve all original AC and only sign them off independently after all children are Done and merged. Pick the first unfinished dependency-ready child. Parent depends on the children only for closure; no child depends on its parent. Scope and fixed fixture IDs are in `docs/backlog-child-queue-plan.json`.

- **[TASK-161](task-161%20-%20define-sequential-typed-state-graph-across-dml-ddl.md)** (1/4): INSERT/UPDATE/DELETE/MERGE/DDL; per-step before/after, producer/read identity. IDs `84-C161-P`, `84-C161-N`.
- **[TASK-162](task-162%20-%20prove-duckdb-begin-commit-rollback-savepoint-transitions.md)** (2/4): BEGIN/COMMIT; ROLLBACK; SAVEPOINT/release/rollback-to; negative replay. IDs `84-C162-P`, `84-C162-N`.
- **[TASK-163](task-163%20-%20classify-auto-commit-implicit-ddl-and-engine-isolation-boundaries.md)** (3/4): DDL implicit commits; temp tables; FK deferral; concurrent isolation; dialect transaction laws. IDs `84-C163-P`, `84-C163-N`.
- **[TASK-164](task-164%20-%20certify-ordered-mixed-script-state-and-final-targets.md)** (4/4): mixed DDL,DML,MERGE/read; output counts; dbt/ODCS; dialects. IDs `84-C164-P`, `84-C164-N`.

**Original AC mapping:** #1 -> TASK-161, TASK-163, TASK-164; #2 -> TASK-162, TASK-163, TASK-164; #3 -> TASK-161, TASK-162, TASK-163, TASK-164; #4 -> TASK-161, TASK-162, TASK-164; #5 -> TASK-161, TASK-162, TASK-163, TASK-164; #6 -> TASK-161, TASK-162, TASK-163, TASK-164.

**No premature completion:** Each child freezes and verifies its own exact expected source/target data, output domains, dual-direction witnesses, parser/dialect/adapter cells, and final CI; the parent gets separate whole-AC closure. A conditional vendor limitation must name an owner and approved evidence boundary; it cannot hide a mandatory unimplemented family.
