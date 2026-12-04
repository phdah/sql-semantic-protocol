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

| Parent AC | Evidence |
| --- | --- |
| 3 | Public-API seeded plan plus 39 dialect cells and SQL/dbt/ODCS adapter cell tests. |
| 7 | Per-seed selections, reached/unreached alternative ids and typed domains. |
| 8 | Compatible/incompatible/impossible/residual dispositions with stable reasons. |
| 9 | Frozen matrix, verification JSON, audit and coverage-manifest linkage. |
| 5 | Executed fmt, strict Clippy, tests, docs and target tests; conditional dbt E2E recorded. |
| 6 | Opt-in sidecar only; root schema, `PROTOCOL_VERSION`, Cargo version and `to_bundle_json` unchanged. |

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
