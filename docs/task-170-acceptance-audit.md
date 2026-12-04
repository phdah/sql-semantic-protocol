# TASK-170 acceptance audit

Owner: TASK-170 (parent TASK-86). Freeze:
`docs/task-170-acceptance-freeze.json` (version 1). Verification:
`docs/task-170-acceptance-verification.json`. Schema:
`schema/rejection-alternatives.schema.json`. This audit maps the six frozen
mandatory cases to child acceptance criteria #1-#7 and original parent AC #2,
#4, #5, #6, #7 and #9. TASK-86 and the TASK-91 release gate remain open.

## Frozen mandatory cells

| Case | Fixture | Classification | Feasible alternatives | Impossible leaf outcomes | Native DuckDB | Parser cells | SQL / dbt / ODCS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `86-C170-P-and` | `86-C170-P` | Exact | 4 | 0 | Full source, truth cells, terminal bag and samples | 13 | verified |
| `86-C170-P-or` | `86-C170-P` | Exact | 4 | 0 | Full source, truth cells, terminal bag and samples | 13 | verified |
| `86-C170-P-nested` | `86-C170-P` | Exact | 8 | 0 | Full source, truth cells, terminal bag and samples | 13 | verified |
| `86-C170-P-twovalued` | `86-C170-P` | Exact | 3 | 1 (`two_valued_predicate_has_no_unknown`) | Full source, truth cells, terminal bag and samples | 13 | verified |
| `86-C170-N-absence` | `86-C170-N` | Exact | 4 | 0 | Full source, truth cells and empty terminal bag | 13 | verified |
| `86-C170-N-residual` | `86-C170-N` | Residual (`terminal_boolean_witness_not_exact`) | 0 | 0 | Not executed: opaque function | 13 | verified |

The frozen alternatives are authored by hand from SQL three-valued logic and
the minimal non-TRUE leaf rule, never from the implementation. Each complete
sample row is re-evaluated against the canonical predicate tree, and the DuckDB
differential independently rebuilds a one-row relation from `sample_values` to
check the declared `false` or `unknown` goal.

## Single-arm falsification

`86-C170-P-or` keeps the occurrence `a=-1, b=1`. The left arm is FALSE and the
right arm is TRUE, so the whole `a > 0 OR b > 0` tree is TRUE and the row is
present. The plan never emits `false/t.a=false;t.b=true` as a rejection
alternative. The DuckDB suite asserts both the present occurrence and the
absence of that alternative id.

## Repeated columns and minimal sets

For `a > 0 AND b > 0`, the alternatives are `(a=FALSE, b=TRUE)` and
`(a=TRUE, b=FALSE)` for FALSE, and `(a=TRUE, b=UNKNOWN)` plus
`(a=UNKNOWN, b=TRUE)` for UNKNOWN. Combinations such as `(a=FALSE, b=FALSE)`
and `(a=UNKNOWN, b=UNKNOWN)` have a strictly larger non-TRUE leaf set and are
dropped. For `(a > 0 AND b > 0) OR c > 0` the two FALSE and six UNKNOWN
alternatives follow the two minimal sets `{a,c}` and `{b,c}`; a leaf that is
TRUE in a passing arm is never reported as a rejection.

## Impossible and residual classification

`Impossible` at the plan level is only propagated from a TASK-169 requested-row
deficit; per-terminal leaf impossibilities are explicit typed records. The
`a IS NOT NULL AND b > 0` fixture records `unknown` for `t.a` as impossible
with reason `two_valued_predicate_has_no_unknown`. An enforced NOT NULL or
primary-key constraint on a referenced comparison column records
`column_does_not_admit_null`. An empty comparison region under the attested
signed-integer bounds records
`integer_region_empty_under_type_bounds`; it is not a fabricated sample. The
analyzer canonicalizes a plain out-of-range comparison to a self-comparison
before this plan, so the empty-region branch is covered by a focused unit test
rather than a public fixture. The missing-bounds branch
(`alternative_integer_bounds_missing`) is a defensive guard; TASK-169 already
returns Residual when integer evidence is absent.

The opaque residual case propagates `terminal_boolean_witness_not_exact` with a
null `terminal_id` and emits no terminals. Conditional per-terminal guards name
the terminal: `alternative_repeated_predicate_column`,
`alternative_leaf_not_column_literal_comparison`, `alternative_predicate_too_wide`,
`alternative_column_constraint_unproven` and `alternative_integer_bounds_missing`.
Join, CTE, grouped, windowed and set terminals inherit the TASK-169 Residual
reason with a null `terminal_id`. Each conditional boundary has a named owner
(TASK-170), release gate (TASK-91) and explicit review disposition in the
freeze.

## Artifact and root contract

The sidecar is emitted only through
`to_physical_rejection_alternatives_json`, with
`kind: "physical_rejection_alternatives"`. The active
`schema/protocol.schema.json`, `PROTOCOL_VERSION`, Cargo package version and
root `to_bundle_json` output are unchanged; the opt-in sidecar schema is
`schema/rejection-alternatives.schema.json`. Every emitted sidecar for all six
frozen cases is validated against that schema, and `sample_values` use the
canonical typed scalar objects shared with the other evidence sidecars. The
implementation does not add a
new crate, does not use `unsafe`, does not reparse SQL and does not claim any
vendor engine beyond DuckDB.

The sandbox image did not expose a system `libduckdb`. The host repository's
prebuilt download at
`/run/sandbox/source/target/duckdb-download/x86_64-unknown-linux-gnu/1.5.6`
was selected through `DUCKDB_LIB_DIR` (and `LD_LIBRARY_PATH` at runtime); no
runtime download or install was performed.

The `dbt` executable is absent from the lane image, so the separate
`make dbt-e2e` target was not run and no runtime install was attempted. The
compiled dbt manifest+catalog path is still executed by
`tests/task_170_adapter_parity.rs`; a native dbt-core run remains a release
gate, not a fabricated claim. The freeze records this as the conditional
boundary `dbt_e2e_executable_absent` with owner TASK-170 and release gate
TASK-91, and the verification file points at that boundary.

`make check` passed once with 36.8 GiB free. A later rerun tripped the make
target's 30 GiB free-space guard at 28533612 KiB available. This is not a test
failure: `cargo fmt --check`,
`cargo clippy --all-targets --all-features -- -D warnings`, `cargo test` and
`cargo doc --no-deps` were rerun directly and passed, as were their
`--no-default-features` variants.

## Child acceptance criteria mapping

- **Child AC #1 (freeze):** `docs/task-170-acceptance-freeze.json` version 1
  names two fixture ids, six mandatory cases, 13 dialect cells per case (78
  total), 18 adapter cells, complete source snapshots, exact alternatives with
  samples and truths, impossible leaf outcomes, typed output domains and
  conditional boundaries. `frozen_before_semantic_changes` is true over basis
  commit `9ed6d15`, where the matrix was authored; the machine-readable JSON was
  transcribed in implementation commit `3639a5b`; `amendments` is empty.
- **Child AC #2 (finite families):** only the six listed families and their
  stated oracle behavior are implemented. The plan preserves strongest sound
  output domains, whole-bag multiplicity, complete downstream terminal outputs
  and deterministic canonical proof. It does not infer independent witness
  conjunction or rely on sql-tdg reparsing.
- **Child AC #3 (DuckDB differential):** `tests/task_170_duckdb_rejections.rs`
  creates the frozen table, inserts the complete bag with NULLs and the
  duplicate, compares complete source and terminal bags, compares frozen truth
  cells through SQL three-valued logic, and re-evaluates every feasible sample
  on a one-row relation. The residual case is not executed.
- **Child AC #4 (dialect and adapter parity):**
  `tests/task_170_dialect_matrix.rs` checks all 13 canonical dialects for all
  six cases (78 cells). `tests/task_170_adapter_parity.rs` checks direct SQL,
  compiled dbt manifest+catalog and feature-gated ODCS (18 cells, 6
  ODCS-gated). DuckDB is the only executed native engine; no vendor or sql-tdg
  claim is made.
- **Child AC #5 (verification and signoff):** final-head fmt, strict Clippy,
  full Rust tests, docs and no-default-features checks are recorded in the
  verification file. Each frozen mandatory cell is executed and mapped to the
  parent AC. `tests/task_170_acceptance_inventory.rs` guards the freeze shape,
  counts, schema, manifest linkage and parent map. Final independent reviewer
  signoff and PR merge remain integration gates; TASK-86 stays open.
- **Child AC #6 (opt-in sidecar):** the enumeration is exposed only through the
  public `physical_rejection_alternatives_plan` function and the
  `to_physical_rejection_alternatives_json` sidecar. The new schema and
  `docs/protocol.md` subsection document it. The active root schema,
  `PROTOCOL_VERSION`, Cargo version and root `to_bundle_json` output are
  unchanged, asserted by `tests/task_170_rejection_alternatives.rs` and the
  acceptance inventory.
- **Child AC #7 (complete enumeration):** every structural alternative is
  emitted exactly once as feasible (with a complete joint sample re-evaluated
  to the declared goal), impossible (typed stable reason) or residual (typed
  stable reason). No candidate is silently dropped, and a single-arm
  falsification of `a > 0 OR b > 0` is never emitted as a rejection.

## Parent acceptance criteria mapping

- **Parent AC #2:** constructive row alternatives are enumerated over one
  complete closed-world source with the strongest sound output domains.
- **Parent AC #4:** 13-dialect parser/equivalence and direct SQL / dbt / ODCS
  parity for the available source facts.
- **Parent AC #5:** native DuckDB differential evidence for complete physical
  inputs, claims and terminal bags, including NULL and duplicates.
- **Parent AC #6:** dialect-injected semantics with no dialect gating; all 13
  canonical dialects emit byte-identical sidecars.
- **Parent AC #7:** unsupported or unproved constructs remain explicit
  Residual or Impossible with stable reasons instead of silent omission.
- **Parent AC #9:** the opt-in sidecar leaves the active root, version and
  consumer contract unchanged.

TASK-86 remains open until all four children and its original criteria pass
independent signoff. TASK-91 remains the independent release gate.
