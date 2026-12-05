# TASK-172 acceptance audit: project-wide terminal snapshots

Owner: TASK-172. Parent: TASK-86. Frozen basis commit: `1f1cf38`.
Freeze: `docs/task-172-acceptance-freeze.json` (version 1).
Verification: `docs/task-172-acceptance-verification.json`.

This audit covers the finite TASK-172 bounded matrix only. It certifies child
evidence but does not close TASK-86, which retains its original acceptance
criteria, and it does not substitute for the independent TASK-91 release gate.

## Frozen cases and cells

| Case | Fixture | Classification | Parser cells | Native DuckDB | Direct SQL | Compiled dbt | ODCS | Disposition |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `86-C172-P-complementary` | `86-C172-P` | Exact | 13 | executed | 1 | 1 | 1 gated | verified |
| `86-C172-P-grouped` | `86-C172-P` | Exact | 13 | executed | 1 | 1 | 1 gated | verified |
| `86-C172-P-window` | `86-C172-P` | Exact | 13 | executed | 1 | 1 | 1 gated | verified |
| `86-C172-P-set` | `86-C172-P` | Exact | 13 | executed | 1 | 1 | 1 gated | verified |
| `86-C172-N` (two oracles) | `86-C172-N` | Impossible + Residual | 13 | impossible executed, residual not | 1 | 1 | 1 gated | verified |

Totals: 65 parser/dialect cells, ten mandatory adapter cells, five ODCS-gated
adapter cells (15 when the feature is enabled). DuckDB is the only executed
native engine; no vendor-native, session-law, dbt E2E or sql-tdg claim is made.

The plan fixes five counted cases and 5 x 13 = 65 parser cells plus 5 x 3 = 15
adapter cells, while naming six exact oracle ids. The negative fixture is
therefore one counted case row that owns the two individually resolved oracles
`86-C172-N-impossible` and `86-C172-N-residual`. Both oracles are executed,
mapped and counted through the row.

## Per-case evidence

- Complementary: two row-filter terminals over one shared source; each row's
  whole-tree truth cell and the two full complementary terminal bags are
  replayed in DuckDB.
- Grouped: `GROUP BY k HAVING SUM(v) > 15` proves the key-1 group survives while
  NULL, key-2 and key-3 groups do not; `COUNT(*) > 100` proves zero surviving
  groups natively. Group membership is group-correlated, never an independent
  per-row predicate.
- Window: `ROW_NUMBER() ... = 1` selects rows 0, 2 and 4 and rejects rows 1, 3
  and 5 as NOT TRUE; the selected and rejected identities partition the source.
- Set: `s1 EXCEPT ALL s2` preserves NULL tuple equality and duplicate
  multiplicity; the complete candidate tuple universe includes zero-count
  tuples and their absence is asserted.
- Negative impossible: the requested two rows exceed the one native TRUE row,
  so the whole plan is `Impossible { requested_rows_unreachable }` and emits no
  fabricated sources or terminals.
- Negative residual: the opaque predicate propagates
  `terminal_boolean_witness_not_exact` with its terminal identity and no rows.

## Child acceptance criteria map

1. Freeze before semantic changes: versioned freeze, five counted cases, six
   named oracles, 65 parser cells, 15 adapter cells, complete snapshots, typed
   domains, membership and conditional boundaries.
2. Finite listed families over the existing exact planners with the strongest
   sound domains, whole-bag multiplicity and deterministic proof; no new SQL
   semantics, independent witness conjunction, silent discard or sql-tdg
   reparsing.
3. Public-API DuckDB differential over complete source bags, emitted typed
   claims, full terminal bags and multiplicities, including NULL, duplicate and
   impossible rows.
4. Thirteen canonical dialects and SQL/dbt/ODCS parity; named dbt/ODCS
   enforcement, join/CTE and external-consumer boundaries stay explicit.
5. Final-head fmt, strict Clippy, full Rust tests/docs/no-default-features,
   active schema/golden disposition and the TASK-172 map to all nine parent
   acceptance criteria.

## Original parent TASK-86 acceptance map

| Parent AC | Bounded executable evidence here | Remains for TASK-86 / TASK-91 |
| --- | --- | --- |
| 1 | `src/physical_realization/project_snapshots.rs` composes project terminals; `tests/task_172_project_snapshots.rs` checks every frozen snapshot. | Arbitrary project DAGs and join/CTE composition stay with TASK-167/168/85/89. |
| 2 | Each terminal delegates to the canonical TASK-169/aggregate/window/set planner; no SQL reparsing. | New SQL operator families remain separately bounded tasks. |
| 3 | `tests/task_172_duckdb_snapshots.rs` replays complete native bags and truth cells. | Vendor-native execution and session laws remain TASK-179/TASK-191. |
| 4 | `tests/task_172_dialect_matrix.rs` covers 65 parser cells; `tests/task_172_adapter_parity.rs` covers 15 adapter cells. | Native non-DuckDB engines and sql-tdg consumer integration remain TASK-88/89/91. |
| 5 | `tests/task_172_project_snapshots.rs` asserts bags, domains, determinism and root invariance; verification records all checks. | Final release approval stays TASK-91. |
| 6 | Exact terminals preserve finite set values, NULL membership and empty domains. | Stronger symbolic domains with unproved evidence stay Residual. |
| 7 | Row-filter, grouped, window and set terminals preserve whole-bag multiplicity and NOT TRUE identities. | Broader correlated DAGs remain TASK-85/89. |
| 8 | TASK-35 is cited from `docs/coverage-signoff.md` section 1; exact snapshots and positive/NOT TRUE directions are frozen. | Release-time consumer generation quality remains sql-tdg TASK-35/36. |
| 9 | TASK-86 and TASK-91 stay open; child evidence is bounded to this matrix. | Parent and release signoffs are independent. |

## Conditional boundaries

- `column_does_not_admit_null`: enforced-key evidence stays with the existing
  planners; no project snapshot promotes it to a fabricated row.
- `dbt_constraint_enforcement_unknown` and
  `odcs_constraint_enforcement_unknown`: adapter parity covers nullable schema
  facts only.
- `project_terminal_join_or_cte_not_supported`: joins and CTEs fail closed with
  a stable reason rather than being flattened or approximated.
- `terminal_boolean_witness_not_exact`: opaque predicates propagate the
  row-filter planner's stable Residual.
- `sql_tdg_external_consumer_not_claimed`: no sql-tdg checkout is present in the
  lane and no generation or rendering claim is made.
- `dbt_e2e_executable_absent`: the dbt executable is absent from the lane image;
  compiled manifest plus catalog parity is executed instead.

## Verification run

At the final head, `cargo fmt --check`, strict Clippy under no-default and
all-features, `cargo test` under no-default and all-features, the six TASK-172
suites and the backlog regression guard were run and pass. `make -k fmt lint
test doc` exits 0, so every wrapped component passes. `make check` itself stops
before the wrapped targets on its 30 GiB disk guard (exit 2, about 26.7 GiB
free against `CHECK_MIN_FREE_KIB` 31457280); this is an environment
capacity boundary, not a test failure. `cargo doc --no-deps
--no-default-features` passes with four pre-existing unresolved-link warnings in
`src/constructive/types.rs`. No check fails at the final head.

## Baseline note: TASK-171 board repair

The merged TASK-171 board file was `Done` with its seven acceptance checkboxes
unchecked, which `tests/backlog_queue_contracts.rs` rejects. Its executable
evidence already existed in `docs/task-171-acceptance-audit.md` and
`docs/task-171-acceptance-verification.json`; commit `a67ce97` only checked the
seven boxes and updated the timestamp, without changing TASK-171 semantics or
evidence. That bookkeeping repair is what makes the backlog guard pass here. It
is a baseline note, not a denial of TASK-172's own verification.

## Recorded pre-implementation discrepancy

The window plan text spelled `ORDER BY id`. The canonical TASK-126/189 window
planner refuses an implicit NULL ordering because it depends on dialect or
session law. The frozen SQL was corrected to `ORDER BY id NULLS FIRST`; the
fixture `id` values are never NULL, so selected/rejected identities, bags and
typed domains are unchanged. The correction is recorded in the freeze and
verification under `pre_implementation_discrepancies`, not silently edited.

## Closure status

TASK-172 implementation is complete pending independent review and merge.
TASK-86 remains open until all children and its original acceptance criteria are
independently verified. TASK-91 remains an independent open release gate.
