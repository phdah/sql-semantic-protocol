# TASK-171 acceptance audit: seeded reachability and global compatibility

Owner: TASK-171. Parent: TASK-86. Frozen basis commit: `058167b`.
Freeze: `docs/task-171-acceptance-freeze.json` (version 1).
Verification: `docs/task-171-acceptance-verification.json`.

This audit covers the finite TASK-171 bounded matrix only. It does not close
TASK-86, which retains its original acceptance criteria, and it does not
substitute for the independent TASK-91 release gate.

## Frozen cases and cells

| Case | Fixture | Classification | Parser cells | Native DuckDB | Direct SQL | Compiled dbt | ODCS | Disposition |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `86-C171-P-seeded` | `86-C171-P` | Exact | 13 | executed | 1 | 1 | 1 gated | verified |
| `86-C171-N-incompatible` | `86-C171-N` | Exact | 13 | executed | 1 | 1 | 1 gated | verified |
| `86-C171-N-residual` | `86-C171-N` | Residual | 13 | not executed (opaque) | 1 | 1 | 1 gated | verified |

Totals: 39 parser/dialect cells, six mandatory adapter cells, three
ODCS-gated adapter cells (nine when the feature is enabled). DuckDB is the only
executed native engine; no vendor-native or session-law claim is made.

## Per-seed signoff

| Case | Seeds | Compatible | Incompatible | Reached alternatives |
| --- | --- | --- | --- | --- |
| `86-C171-P-seeded` | 0..=15 | 16 | 0 | T1 {0,1,2}, T2 {0,1} |
| `86-C171-N-incompatible` | 0..=15 | 0, 7, 12, 13 | 1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 14, 15 | T1 {0,1,2,3}, T2 {0,1,2,3} |
| `86-C171-N-residual` | none | none | none | no selections (propagated residual) |

Every incompatible seed names the same shared column `t.a`, both terminal
identities in terminal-id order, and the conflicting literals. Each selected
alternative independently reproduces its declared `false` or `unknown` goal in
DuckDB. Compatible seeds replay the merged union row without fabricating a
combined row for incompatible seeds.

## Child acceptance criteria map

1. Freeze before semantic changes: versioned freeze, two fixture ids, 39 parser
   cells, nine adapter cells, complete snapshots, alternatives, typed domains,
   impossible outcomes, seed matrix and conditional boundaries.
2. Finite canonical TASK-170 alternatives with strongest sound domains and
   deterministic proof; no re-enumeration, reparsing or independent witness
   conjunction.
3. Public-API DuckDB differential over complete source bags, emitted typed
   claims, complete terminal bags and per-seed replay samples.
4. Thirteen canonical dialects and SQL/dbt/ODCS parity for the same nullable
   source facts; named dbt/ODCS enforcement and external-consumer boundaries.
5. Final-head fmt, strict Clippy, full Rust tests/docs/no-default-features,
   active schema/golden and the conditional dbt E2E disposition.
6. Opt-in `physical_seeded_reachability` sidecar, new schema and docs; active
   root, `PROTOCOL_VERSION`, Cargo version and `to_bundle_json` unchanged.
7. Compatible, incompatible, impossible and residual joint classifications
   with no silently dropped feasible alternative or conflict.

## Original parent TASK-86 acceptance map

Each row cites the executable evidence this child owns and states the bounded
part proven here plus what the parent still needs from TASK-172.

| Parent AC | Bounded executable evidence here | Remains for TASK-86 / TASK-172 |
| --- | --- | --- |
| 3 | Joint feasibility over one shared source and two terminals: per-seed compatible merge, conflicting shared column and enforced NOT NULL impossible leaf in `tests/task_171_seeded_reachability.rs`, replayed against complete native source and terminal bags in `tests/task_171_duckdb_seeded.rs`. | Disjoint or multiple sources, grouping, row-shaping, window/set/CTE composition and full project-wide constraint preservation stay in TASK-172. |
| 7 | Every feasible TASK-170 alternative is selected: `tests/task_171_seeded_reachability.rs` asserts reached ids equal feasible ids, rejected columns, impossible outcomes and typed domains; `tests/task_171_duckdb_seeded.rs` re-evaluates each selected whole-terminal predicate from its complete sample. No re-enumeration or SQL reparsing. | Complete grouped/window/set and project-wide alternative enumeration stays in TASK-172. |
| 8 | `tests/task_171_seeded_reachability.rs` checks the SplitMix64 seeded selections over 0..=15, both rejected columns, every feasible alternative reached, enforced NOT NULL preservation and Impossible/Residual provenance; `tests/task_171_duckdb_seeded.rs` replays compatible and incompatible seeds. | Distribution quality and consumer RNG remain sql-tdg/TASK-91; project-wide seeds stay in TASK-172. |
| 9 | Per-seed whole-tree nonmembership replay: `tests/task_171_duckdb_seeded.rs` re-evaluates each selected alternative's complete sample against the full terminal predicate on native bags, and `tests/task_171_seeded_reachability.rs` asserts the frozen selection reaches its declared whole-predicate FALSE/UNKNOWN goal with no unreached feasible alternative or dropped conflict. | The composed A OR B counterexample across all alternative branches and lineage paths remains with TASK-170/TASK-172 for parent signoff. |
| 5 | Executable fixture/terminal presence-absence: `tests/task_171_duckdb_seeded.rs` rebuilds the complete source bag and compares every complete terminal output bag; `tests/task_171_seeded_reachability.rs` asserts requested/present rows, availability and typed source/output domains for each frozen terminal. | Full-db-project fixture coverage across every project terminal stays in TASK-172. |
| 6 | Unit tests in `src/physical_realization/seeded_reachability.rs`; cross-dialect `tests/task_171_dialect_matrix.rs` (39 cells); differential `tests/task_171_adapter_parity.rs` (SQL/dbt/ODCS, nine cells) plus `tests/task_171_seeded_reachability.rs` and `tests/task_171_duckdb_seeded.rs` covering feasible, impossible, NULL, duplicate and residual cases. The additive sidecar schema and docs are `schema/seeded-reachability.schema.json` and `docs/protocol.md`; the active root schema is unchanged. | Additional parent families and project-wide composition stay in TASK-172. |

## Conditional boundaries

- Enforced NOT NULL / PRIMARY KEY on an assigned column: the NULL alternative is
  a TASK-170 `column_does_not_admit_null` impossible leaf outcome. Owner
  TASK-171, release gate TASK-91.
- `dbt_constraint_enforcement_unknown` and
  `odcs_constraint_enforcement_unknown`: adapter parity covers nullable schema
  facts only. Owner TASK-171, release gate TASK-91.
- `terminal_query_not_single_source_row_filter`: multi-source, grouped,
  windowed, set and CTE composition is deferred to TASK-172.
- `sql_tdg_external_consumer_not_claimed`: distribution quality and rendering
  remain consumer-owned.
- `dbt_e2e_executable_absent`: the dbt executable is absent from the lane image;
  compiled manifest plus catalog parity is executed instead.

## Recorded pre-implementation discrepancy

The planning text typed row 5 of N/T2 as `false`. SQL three-valued logic
evaluates `NULL > 5 AND 1 > 0` as `UNKNOWN`, and TASK-169/TASK-170 are
authoritative. The freeze records the corrected `unknown` truth cell under
`pre_implementation_discrepancies`; `present_rows`, alternative order, seed
indices, compatibility and typed domains are unchanged.

## Closure status

TASK-171 implementation is complete pending independent review and merge.
TASK-86 remains open until all children and its original acceptance criteria are
independently verified. TASK-91 remains an independent open release gate.
