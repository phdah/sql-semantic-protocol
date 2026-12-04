# TASK-169 acceptance audit

Owner: TASK-169 (parent TASK-86). Freeze: `docs/task-169-acceptance-freeze.json`
(version 1). Verification: `docs/task-169-acceptance-verification.json`.
This audit maps the frozen mandatory cases to child acceptance criteria #1-#5
and original parent AC #2, #4, #9, #5, #6. TASK-86 remains open until all four
children and the original parent criteria pass independent signoff.

## Frozen mandatory cells

| Case | Fixture | Classification | Native DuckDB | Parser cells | SQL / dbt / ODCS |
| --- | --- | --- | --- | --- | --- |
| `86-C169-P-vectors` | `86-C169-P` | Exact | Full source and both terminal bags | 13 | verified |
| `86-C169-P-columns` | `86-C169-P` | Exact | Full source and both terminal bags | 13 | verified |
| `86-C169-N-impossible` | `86-C169-N` | Impossible (`requested_rows_unreachable`) | Full observed source/bag | 13 | verified |
| `86-C169-N-absence` | `86-C169-N` | Exact (`closed_world_empty_source`) | Full empty source/bags | 13 | verified |
| `86-C169-N-residual` | `86-C169-N` | Residual (`terminal_boolean_witness_not_exact`) | Not executed: opaque function | 13 | verified (all five cases) |

The exact `P-vectors` rows are authored from SQL three-valued logic, not from
the implementation. `t#1` is `a=-1, b=1`, so `a > 0 OR b > 0` is present through
the TRUE right arm even though the left arm is FALSE; it is never reported as a
negative. `t#3` is `a=NULL, b=0`, so the OR is UNKNOWN and is kept distinct from
FALSE. `t#1` and `t#5` are separate occurrences with equal values and remain two
cells.

## Plan count resolution

The frozen vector for `a > 0 AND b > 0` is
`[false, false, false, false, unknown, false]`, which contains no TRUE
occurrence. The implementation plan's prose listed `requested rows 1` for that
terminal, which would make the positive fixture Impossible and would discard the
authored vector. The freeze instead records `requested rows 0`, the only count
consistent with both the authored vector and the `P` (exact) fixture. This is a
count correction, not a semantic change: the terminal is reported as
`proven_absent` with reason `no_source_row_satisfies_predicate`. The OR fixture,
its four present rows, and the `A=FALSE,B=TRUE` present case are unchanged.

The immutable basis is commit `a8c8eb0` (the plan commit carrying the
planner-authored OR/AND vectors). The freeze records `frozen_basis_commit` and a
dated `amendments` entry for the `T_and` count correction, so
`frozen_before_semantic_changes` is reconciled to a named basis instead of a
loose assertion.

## Source domains versus output domains

Each exact terminal carries two distinct domain maps. `source_domains` are the
analysis layer's derived domains for the referenced source columns, keyed by a
qualified source `ColumnRef` such as `t.a`. `output_domains` are derived from the
complete realized terminal rows of the single closed-world snapshot, keyed by
the unqualified output column name such as `a_out`, with exact non-NULL values,
explicit NULL membership and the empty domain for an empty terminal. The
output-domain claim is exact only because the snapshot is complete and
closed-world; it is not a general unbounded-query guarantee. The acceptance
inventory asserts both maps against the frozen typed expectations rather than
copying `query.column_domains()` or a DuckDB bag.

Output-domain literals are classified by the canonical
`physical_realization::rank_bags::exact_domain` helper, the same owner used by
other physical plans. A decimal value on a selected output column is therefore
reported as `Decimal`, never silently over-claimed as `Integer`
(`tests/task_169_terminal_outcome_vectors.rs`,
`decimal_output_values_are_classified_as_decimal_not_integer`). A decimal value
that the predicate itself must read is still outside the exact row-witness
scalar contract and fails closed as `unsupported_source_scalar`
(`decimal_predicate_source_values_fail_closed`).

## Requested-row direction

`Impossible` is reserved for a requested-row deficit
(`present_rows < requested_rows`, reason `requested_rows_unreachable`). A
requested count already surpassed by the complete source
(`present_rows > requested_rows`) is a stable `Residual` exactness failure with
reason `requested_rows_below_present_occurrences`. Both directions are tested.

## Child acceptance criteria mapping

- **Child AC #1 (freeze):** `docs/task-169-acceptance-freeze.json` version 1
  names exactly two fixture IDs, five mandatory cases, 13 dialect cells per
  case (65 total), typed source/output domains with NULL and inclusivity flags,
  exact source and terminal bags, source/column identities, adapter evidence and
  vendor boundaries. `tests/task_169_acceptance_inventory.rs` fails on any
  missing or false mandatory cell.
- **Child AC #2 (finite families):** `src/physical_realization/terminal_vectors.rs`
  implements only per-terminal membership, column identities, shared lineage and
  OR rejection semantics over one closed-world snapshot. Whole-tree 3VL and
  whole-bag multiplicity are preserved; unrelated or unproved shapes return
  `Residual`.
- **Child AC #3 (public API DuckDB differential):**
  `tests/task_169_terminal_outcome_vectors.rs` and
  `tests/task_169_acceptance_inventory.rs` execute the public API and compare
  complete physical inputs, typed claims and full native DuckDB terminal bags,
  including NULL and duplicate occurrences.
- **Child AC #4 (dialects/adapters):** `tests/task_169_dialect_matrix.rs`
  verifies all 13 canonical dialects against identical sidecars with no
  dialect-gated semantics. `tests/task_169_adapter_parity.rs` drives **all five
  frozen cases** through direct SQL, compiled dbt manifest plus catalog, and
  (feature-gated) ODCS physical schema, asserting identical sidecars per case.
  Only DuckDB is executed; no vendor-native or sql-tdg claim is made.
- **Child AC #5 (final-head checks):** the loop runs `make check`,
  `cargo clippy --all-targets --no-default-features -- -D warnings`,
  `cargo test --no-default-features`, and
  `cargo doc --no-deps --no-default-features`. `make dbt-e2e` is recorded as a
  SKIP when the `dbt` binary is absent, which is the lane environment boundary.

## Original parent AC mapping

- **Parent AC #2:** every source row carries one cell per terminal over the
  complete canonical predicate tree; `A=FALSE,B=TRUE` is present.
- **Parent AC #4:** 13 canonical dialect parser/equivalence cells and direct
  SQL/dbt/ODCS parity for the same facts; native evidence is DuckDB only.
- **Parent AC #9:** impossibility requires a complete attested source; an empty
  source with a zero target is proven absence, not Impossible.
- **Parent AC #5:** all mandatory cells are executed and signed off in the
  verification record; the active schema and golden output remain unchanged.
- **Parent AC #6:** the representation is the opt-in
  `kind: "physical_terminal_outcome_vectors"` sidecar produced by a public
  function, documented in `schema/terminal-outcome-vectors.schema.json` and
  `docs/protocol.md`; `schema/protocol.schema.json`, `PROTOCOL_VERSION`, the
  Cargo version and root `to_bundle_json` output are unchanged.

## Residual and vendor boundaries

- Multi-source, grouped, windowed, set, join and CTE terminals are explicit
  `Residual`; they are not silently evaluated as row filters.
- A requested count already surpassed by the complete source is a stable
  `Residual` exactness failure (`requested_rows_below_present_occurrences`), not
  `Impossible`; `Impossible` is reserved for a deficit
  (`requested_rows_unreachable`).
- Opaque predicates, non-`i64` numeric literals, boolean/unsupported scalar
  kinds, missing referenced columns, unsupported unqualified output projections
  and source-identity mismatches return the whole proof `Residual` with stable
  reasons; no partial cells are emitted.
- `dbt` is an adapter over compiled model SQL plus authoritative catalog
  metadata; `ODCS` supplies physical schema facts. Neither asserts warehouse
  execution.
- The TASK-177 parser artifacts retain the owner rows required by the drift
  tests. Their top-level `amendments` records document the 2026-12-04
  owner-only extension for variants V233-V235 and samples S233-S235 without
  changing their truthful `frozen_date` or any acceptance evidence.
- DuckDB is the only executed native engine. No vendor/session law, sql-tdg
  generation, scheduling or rendering oracle is claimed. TASK-86 parent signoff
  and TASK-91 release approval remain open.
