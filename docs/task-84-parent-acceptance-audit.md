# TASK-84 independent parent acceptance audit

Scope: independently reconcile the six original TASK-84 acceptance criteria with the merged TASK-161..164 work. This is a parent closure verification, not a TASK-91 release approval and not an independent reviewer identity.

## Merged prerequisites

| Child | Merged implementation | Acceptance freeze | Executable evidence |
| --- | --- | --- | --- |
| TASK-161 | [#188](https://github.com/phdah/sql-semantic-protocol/pull/188) | `docs/task-161-acceptance-freeze.json` v2 (7 cases) | `tests/task_161_sequential_graph.rs`, `tests/task_161_full_oracles.rs`, `tests/task_161_four_snapshots.rs`, `tests/task_161_dialect_matrix.rs`, `tests/task_161_adapter_parity.rs` |
| TASK-162 | [#189](https://github.com/phdah/sql-semantic-protocol/pull/189) | `docs/task-162-acceptance-freeze.json` v3 (10 cases) | `tests/task_162_transactions.rs`, `tests/task_162_sql_frontend.rs`, `tests/task_162_dialect_matrix.rs`, `tests/task_162_adapter_parity.rs` |
| TASK-163 | [#190](https://github.com/phdah/sql-semantic-protocol/pull/190) | `docs/task-163-acceptance-freeze.json` v3 (8 cases) | `tests/task_163_session_laws.rs`, `tests/task_163_dialect_matrix.rs`, `tests/task_163_adapter_parity.rs` |
| TASK-164 | [#191](https://github.com/phdah/sql-semantic-protocol/pull/191) | `docs/task-164-acceptance-freeze.json` v6 (8 cases) | `tests/task_164_mixed_scripts.rs`, `tests/task_164_dialect_matrix.rs`, `tests/task_164_adapter_parity.rs` |

All four children are Done and merged on `main`. Their 33 frozen cases retain their own classifications, review histories, dialect and adapter boundaries. Inventory counts are not evidence of execution.

## Original acceptance criterion crosswalk

| Parent AC | Independent reconciliation |
| --- | --- |
| #1 Typed script state graph with before/after schema and row state, ordering, multi-write targets and lifecycle | TASK-161 proves the public ordered state graph and snapshots. TASK-163 adds DuckDB transactional DDL rollback. TASK-164 certifies mixed ordered scripts. The new parent `84-PARENT-MIXED-P` and `84-PARENT-REPLACE-P` assert every canonical catalog against native DuckDB and never allow a forward edge. |
| #2 BEGIN/COMMIT/ROLLBACK/SAVEPOINT with engine evidence and explicit auto-commit, temporary and isolation residuals | **Partial under the owner-approved TASK-162 boundary.** BEGIN/COMMIT/ROLLBACK are exact through TASK-162 and the parent `84-PARENT-ROLLBACK-P` native checkpoints. SAVEPOINT stays Residual because the pinned DuckDB 1.10506.0 engine rejects it, citing `docs/task-162-acceptance-freeze.json` `conditional_release_disposition` for `84-C162-N-savepoint` and `native_oracles.savepoint_executable_boundary` (`tests/task_162_sql_frontend.rs`). TASK-163 proves native DuckDB DDL rollback and keeps vendor/session laws Residual. TASK-164 composes rollback and session boundaries. Parent `84-PARENT-SAVEPOINT-N` and `84-PARENT-SESSION-LAW-N` keep the unproved savepoint/session laws typed Residual. |
| #3 Consistent initial/final datasets and negatives under INSERT/UPDATE/DELETE/MERGE/DDL, overwrite and idempotence | The parent mixed script, CREATE OR REPLACE overwrite, repeated MERGE fixed point and repeated-zero DELETE all freeze complete bags and physical action counts. A post-DROP read is Impossible in the canonical DDL/read core and fails natively at the same SELECT. |
| #4 Deterministic ordered change plans and exact output/mutation counts without consumer reparse | Parent scripts assert deterministic repeated plans, exact INSERT/UPDATE/DELETE counts including unchanged fixed-point UPDATE actions, TRUE/NOT TRUE source occurrence ordinals, complete read bags and terminal typed domains. |
| #5 E2E interleaved writes/reads/DDL with all intermediate/final snapshots and failing/rolled-back transactions | Parent `84-PARENT-MIXED-P`, `84-PARENT-REPLACE-P`, `84-PARENT-IDEMPOTENT-P` and `84-PARENT-ROLLBACK-P` replay every statement against native DuckDB. `84-PARENT-FAILING-N` proves the DDL/read contradiction and native failure; the wrapper's post-commit read remains a typed Residual rather than a fabricated row set. |
| #6 Unit, cross-dialect and differential tests, API, protocol JSON schema, docs and adapters | Child matrices retain 13 parser dialect identities and SQL/dbt/ODCS parity where representable. The parent freeze indexes all 33 child cases and their raw classification fields without reclassification. Parent tests reconcile the freeze, mutable coverage manifest and child inventories. No production behavior, emitted root or active schema shape changes; only semantics-preserving `clippy::nonminimal_bool` rewrites are included. |

## Parent-owned frozen fixtures

`docs/task-84-parent-acceptance-freeze.json` v1 and the parent tests were authored together in this change; the freeze expectations are independent of the canonical interpreter, while native DuckDB replay is the intermediate oracle. The freeze records the seven fixed fixtures, expected catalogs, typed INTEGER/NULL frequencies and inclusive bounds, read TRUE/NOT TRUE ordinals and physical action counts.

- `84-PARENT-MIXED-P`: CREATE/INSERT two tables, MERGE, filtered read, multi-row UPDATE, DELETE, second read, DROP source and third read. First read survives source ordinals 0 and 3 and rejects 1 and 2 (NULL UNKNOWN). Final `t = [(1,30),(3,50)]`; `s` is absent.
- `84-PARENT-REPLACE-P`: CREATE OR REPLACE TABLE AS SELECT deletes three old rows and inserts two source rows. The filtered read survives ordinal 0 and rejects ordinal 1 (NULL). Both `t` and `s` keep the complete `[(7,70),(8,NULL)]` bag.
- `84-PARENT-IDEMPOTENT-P`: two identical MERGEs. The first inserts key 3 and updates key 2; the second inserts nothing but records two matched UPDATE actions. The target bag is a fixed point. Two identical zero-match DELETEs each report zero deletions.
- `84-PARENT-ROLLBACK-P`: a transaction creates and populates `u`, merges into `t`, deletes, then ROLLBACK removes `u` and restores the complete pre-BEGIN `t`. A second transaction updates key 1, inserts key 3 and COMMITs. The final filtered read survives ordinals 0 and 2 and rejects ordinal 1. A final DROP removes `t` without inventing a terminal bag.
- `84-PARENT-FAILING-N`: the canonical CREATE/INSERT/DROP/SELECT core is `Impossible("SELECT references dropped relation t")`; the full BEGIN/DROP/COMMIT/SELECT script errors at the same native SELECT.
- `84-PARENT-SAVEPOINT-N`: SAVEPOINT/ROLLBACK TO/RELEASE remains a typed Residual under TASK-162's owner-approved boundary. The freeze cites `docs/task-162-acceptance-freeze.json` `conditional_release_disposition` for `84-C162-N-savepoint` and its `native_oracles.savepoint_executable_boundary`: `tests/task_162_sql_frontend.rs` proves the pinned DuckDB engine rejects the controls instead of the protocol synthesizing partial rollback.
- `84-PARENT-SESSION-LAW-N`: temporary-table lifetime, deferred foreign keys, concurrent isolation, vendor implicit DDL commit and vendor transaction options each stay Residual with `TASK-163` and the law key. DuckDB transactional DDL rollback without a DDL rollback witness is also Residual.

## Child inventory reconciliation

The parent freeze indexes **33** child cases with no reclassification:

| Child | Raw frozen classification | Count |
| --- | --- | --- |
| TASK-161 | Exact / Impossible / Residual | 3 / 2 / 2 |
| TASK-162 | exact_required / conditional | 8 / 2 |
| TASK-163 | mandatory / conditional | 3 / 5 |
| TASK-164 | Exact / Impossible / Residual | 5 / 1 / 2 |

`tests/task_84_parent_acceptance.rs` compares each child's own immutable freeze, including its distinct classification field (`classification`, `exact_required`/`conditional`, `mandatory`), fixture roots, 13-dialect list and pinned parser/adapter counts. Child classifications are never rewritten by the parent.

## Transaction wrapper boundary

The canonical DDL/read core of `84-PARENT-FAILING-N` is a proven contradiction and native DuckDB errors at the final SELECT. The public transaction wrapper does not retain drop provenance after COMMIT, so that wrapped final read is a typed `Residual` at step 5 rather than an `Impossible` transaction. The parent test asserts that fail-closed result instead of fabricating a post-commit catalog. This is an explicit TASK-162/TASK-163 composition boundary, not a downgrade of the DDL/read contradiction.

## Conditional boundaries and gates

SAVEPOINT/ROLLBACK TO/RELEASE, temporary-table lifetime, deferred foreign-key checks, concurrent isolation, vendor implicit DDL commit, vendor transaction options and LIKE/CLONE visibility remain conditional Residuals with named child owners. Parser acceptance is never engine proof. These conditions do not hide a mandatory portable Exact case.

No production behavior, analyzer or interpreter outcome, adapter outcome or emitted protocol wire shape is changed by this parent verification PR; the only production edits are semantics-preserving `clippy::nonminimal_bool` rewrites. Parent and child frozen expectations remain the semantic oracle; native DuckDB replay is an independent intermediate oracle.

**TASK-84 parent closure (2026-12-03):** The parent freeze, public-API script and transaction tests, and child-inventory reconciliation are recorded in the working tree. Original AC #1..#6 have complete parent evidence under the documented boundaries above, with AC #2 partial only for the owner-approved SAVEPOINT Residual. `parent_signed_off` and the child closure flags remain false until fresh PR-head CI and the independent parent review pass; TASK-91 retains independent release approval.
