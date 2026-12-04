---
id: TASK-169
title: Represent per-source per-terminal TRUE FALSE UNKNOWN and absence vectors
status: Done
assignee: []
created_date: '2026-10-17'
updated_date: '2026-12-04 11:31'
labels: []
milestone: m-3
dependencies:
  - TASK-67
  - TASK-68
  - TASK-69
  - TASK-70
  - TASK-85
references:
  - TASK-86
  - TASK-66
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
**TASK-86 child 1/4.** Represent per-source per-terminal TRUE FALSE UNKNOWN and absence vectors. Implement this scope in its own PR against `main` after dependencies merge. Preserve original TASK-86 AC for separate parent signoff. Never create parent-child dependency cycles.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Before implementing, freeze all named variants and fixture IDs in a task-owned versioned acceptance matrix linked from `docs/coverage-manifest.json`: SQL shape, dialect/parser equivalence, typed output domains (NULL/inclusive-exclusive), exact source and terminal snapshots, TRUE/NOT TRUE/Impossible/Residual proof, source identities, adapter and external-engine evidence. Unverified mandatory cells block Done.
- [x] #2 Implement only the finite listed mandatory families and their stated oracle behavior, preserving strongest sound value domains, cross-source correlation, whole-bag multiplicity, complete downstream outputs and deterministic canonical proof. Do not infer independent witness conjunction, silently discard data, or rely on sql-tdg reparsing.
- [x] #3 Add executable, public-API DuckDB differential cases for positive and rejected or impossible directions, including fixed NULL/duplicate or counterexample scenarios. Compare complete physical inputs, emitted typed protocol claims and full terminal bags/replay artifacts, not only parsing or generated expectations.
- [x] #4 Check the 13 project dialect parser/equivalence cases where meaningful and direct SQL/dbt/ODCS parity for available facts. Record named vendor/session or external consumer limitations, exact evidence required, stable Residual/Impossible classification and explicit review disposition. No unexecuted native-engine claim.
- [x] #5 Verify final-head fmt, strict Clippy, full Rust tests/docs/no-default-features, dbt E2E, active schema/golden and relevant pinned sql-tdg tests. Independently sign off each frozen mandatory cell and its mapped parent AC before Done/merge; TASK-86 stays open until all children and original AC pass.
- [x] #6 The representation is an opt-in evidence sidecar (`kind: "physical_terminal_outcome_vectors"`) produced by a public function, documented in `schema/terminal-outcome-vectors.schema.json` and `docs/protocol.md`; the active `schema/protocol.schema.json`, `PROTOCOL_VERSION`, Cargo version and root `to_bundle_json` output are unchanged.
- [x] #7 Every source row carries one cell per terminal, and the per-row truth is evaluated over the complete canonical predicate tree: `A OR B` is `true` when either arm is `TRUE` even if the other is `FALSE`, `false` only when the whole tree is `FALSE`, and `unknown` only when the whole tree is `UNKNOWN`; a test asserts `A=FALSE,B=TRUE` is present and never negative.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## Agent plan (2026-12-04)

### Scope and contract decision

- Fixture IDs: `86-C169-P` and `86-C169-N` (exactly two, as required by `docs/backlog-child-queue-plan.json`).
- Bounded families: per-terminal membership, column identities, shared lineage, OR rejection semantics.
- Oracle: for `a > 0 OR b > 0`, `a=FALSE, b=TRUE` is output-present, never a negative; `FALSE/FALSE` is rejected; `NULL/FALSE` is `UNKNOWN` and rejected. No single-branch falsification may masquerade as terminal nonmembership.
- Emitted artifact: a new **sidecar only**. No root field, no `schema/protocol.schema.json` change, no `PROTOCOL_VERSION` or Cargo version change. `tests/emission_contract.rs`, `tests/version_contract.rs` and the TASK-85 schema golden must stay green unchanged.
- New sidecar schema: `schema/terminal-outcome-vectors.schema.json`, modeled on `schema/typed-physical-population.schema.json`.
- Assumptions adopted: (1) sidecar not root field; (2) one complete physical source snapshot feeding N row-filtering terminals, with multi-source/grouped/windowed/set/join/CTE terminals explicitly `Residual`; (3) absence means a proven empty terminal in a closed-world snapshot, never a merely FALSE or UNKNOWN row; (4) FALSE and UNKNOWN are distinct per-row cell values, not the collapsed `BooleanTruthCase::NotTrue`; (5) all 13 canonical dialects parse the fixture SQL, a rejection is an explicit parser boundary and semantics are never gated on a dialect name; (6) no new crates, no `unsafe`, deterministic ordering, no sqlparser AST in public protocol types.

### Step 1 (AC #1): author the immutable freeze before implementation

Create `docs/task-169-acceptance-freeze.json` with `version: 1`, `owner: "TASK-169"`, `parent: "TASK-86"`, `frozen_before_semantic_changes: true`, the 13 canonical dialects, typed schema `t(a INTEGER NULL, b INTEGER NULL)`, and these mandatory cases:

1. `86-C169-P-vectors`: two terminals over one shared `t` bag.
   - `T_or`: `SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 OR b > 0`
   - `T_and`: `SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 AND b > 0`
   - Source ordinals: `0: (1,0)`, `1: (-1,1)`, `2: (-1,0)`, `3: (NULL,0)`, `4: (1,NULL)`, `5: (-1,1)` duplicate of ordinal 1.
   - Frozen vectors: `T_or` = [true, true, false, unknown, true, true], requested rows 4; `T_and` = [false, false, false, false, unknown, false], requested rows 1.
   - Explicitly record that ordinal 1 is the `A=FALSE, B=TRUE` present case and ordinal 3 is the `NULL/FALSE` `UNKNOWN` rejection case.
2. `86-C169-P-columns`: `T_a` (`WHERE a > 0`) and `T_b` (`WHERE b > 0`) over the same bag, proving distinct rejection columns and shared lineage.
3. `86-C169-N-impossible`: same P bag, `T_or` requested rows 5. Expected `Impossible` with reason `requested_rows_unreachable`.
4. `86-C169-N-absence`: empty `t`, both terminals requested rows 0. Expected `Exact` with `proven_absent_empty_source`.
5. `86-C169-N-residual`: `WHERE a > 0 OR opaque(b) = 1`. Expected `Residual` with a nonempty reason; no fabricated cells.

Each case records: SQL shape, exact source snapshot, exact DuckDB terminal bags, expected per-row vectors, requested rows, expected classification, typed source and output domains with inclusivity/NULL flags, source identities, column identities, `13` dialect parser cells, adapter evidence for SQL/dbt/ODCS, and `verification_suite`. Include `original_child_ac_map` for child AC 1-5 and `original_parent_ac: [2,4,9,5,6]`. Record vendor boundaries: DuckDB is the only executed engine; no vendor-native or sql-tdg claim.

Do not derive expected vectors by running the implementation. Author them from SQL three-valued logic, then compare.

### Step 2 (AC #2): public 3VL row evaluator

In `src/boolean_witness.rs`:

- Make the existing private `SqlTruth` public (`True`, `False`, `Unknown`) with `pub const fn as_str(self) -> &'static str` returning `"true"`, `"false"`, `"unknown"`. Re-export it from `src/lib.rs`.
- Make the reference collector public as `pub fn referenced_columns(&self) -> Vec<ColumnRef>` on `BooleanRowConstraint`, deterministic and duplicated-free.
- Add `pub fn evaluate_row(&self, values: &BTreeMap<ColumnRef, LiteralValue>) -> Option<SqlTruth>` on `BooleanRowConstraint`. Convert each `LiteralValue` to the existing private `RowScalar` (`Null` -> `None`, `Number` -> parsed `i64`, `Text` -> `String`, other kinds -> `None`) and delegate to the single existing `eval_joint_truth`. Do not duplicate the AND/OR/NOT truth tables.
- Keep `eval_joint_truth` as the only 3VL implementation.

### Step 3 (AC #2, #3): canonical vector plan

Create `src/physical_realization/terminal_vectors.rs` and register it in `src/physical_realization.rs`.

Public types:

```rust
pub enum PhysicalTerminalOutcomeVectorProof {
    Exact(PhysicalTerminalOutcomeVectors),
    Impossible { reason: String },
    Residual { reason: String },
}

pub struct PhysicalTerminalOutcomeVectors {
    sources: Vec<PhysicalWriteState>,          // exactly one closed-world snapshot
    terminals: Vec<PhysicalTerminalSummary>,   // sorted by terminal_id
    rows: Vec<PhysicalSourceRowVector>,        // source insertion order
}

pub struct PhysicalTerminalSummary {
    terminal_id: String,                       // OutcomeGoal layer id
    source_relation: String,
    requested_rows: u64,
    present_rows: u64,
    availability: TerminalAvailability,
    referenced_source_columns: Vec<ColumnRef>,
    output_columns: Vec<String>,
    output_domains: Vec<ColumnDomain>,
}

pub enum TerminalAvailability {
    Present,
    ProvenAbsent { reason: String },           // closed_world_empty_source | no_source_row_satisfies_predicate
}

pub struct PhysicalSourceRowVector {
    row_id: String,                            // "{relation}#{ordinal}"
    values: BTreeMap<ColumnRef, LiteralValue>,
    truths: Vec<TerminalRowTruth>,             // same terminal order as terminals
}

pub struct TerminalRowTruth {
    terminal_id: String,
    truth: SqlTruth,
}
```

Public entry point, consistent with TASK-166/167:

```rust
pub fn physical_terminal_outcome_vectors_plan(
    bundle: &AnalysisBundle,
    goals: &[OutcomeGoal],
    snapshots: &[PhysicalWriteState],
) -> PhysicalTerminalOutcomeVectorProof
```

Algorithm and fail-closed guards:

1. Require exactly one snapshot and a nonempty goal list with distinct layer ids, `rows().is_some()`, `groups().is_none()`, `distributions().is_empty()`.
2. Resolve each goal layer with the existing `query_for(bundle, layer)` helper. Require a query, empty diagnostics, `filter_only_row_shape()`, and no joins; otherwise `Residual`.
3. Require `query.boolean_witness()` with `condition().is_exact()`. Require every referenced column's relation to be `None` or equal to `snapshot.relation()`; rewrite `None` to the snapshot relation. Otherwise `Residual`.
4. Build the source row values keyed by qualified `ColumnRef`. Evaluate every ordinal with `evaluate_row`. Any `None` -> whole proof `Residual` (`unsupported_source_scalar`); never emit a partial vector.
5. Count `SqlTruth::True` per terminal. Compare to `requested_rows`; mismatch -> `Impossible` (`requested_rows_unreachable`). Empty snapshot with positive request -> `Impossible`. Empty snapshot with zero request -> `Exact` with `ProvenAbsent { reason: "closed_world_empty_source" }`.
6. Cross-check against the witness directions: if `qualifying` is `Impossible` but a TRUE was observed, or `rejected` is `Impossible` but a non-TRUE was observed, return `Residual` (`witness_direction_contradiction`).
7. Derive `availability`: `Present` when `present_rows > 0`; otherwise `ProvenAbsent { reason: "no_source_row_satisfies_predicate" }`.
8. Record `output_columns` from `query.output().columns()` and `output_domains` from `query.column_domains()` without recomputation. Sort terminals by `terminal_id`; keep row ordinal order.

### Step 4 (AC #2, #3): deterministic sidecar emission

Create `src/emission/terminal_outcomes.rs`, register and export it in `src/emission.rs`, and re-export from `src/lib.rs`.

```rust
pub fn to_physical_terminal_outcome_vectors_json(
    bundle: &AnalysisBundle,
    proof: &PhysicalTerminalOutcomeVectorProof,
) -> String
```

Sidecar shape:

```json
{
  "protocol_version": "<bundle version>",
  "kind": "physical_terminal_outcome_vectors",
  "status": "exact | impossible | residual",
  "sources": [{"relation": "t"}],
  "terminals": [{
    "terminal_id": "...", "source_relation": "t",
    "requested_rows": 4, "present_rows": 4,
    "availability": "present | proven_absent",
    "absence_reason": null,
    "referenced_source_columns": [{"relation": "t", "name": "a"}],
    "output_columns": ["a_out", "b_out"],
    "output_domains": []
  }],
  "rows": [{
    "row_id": "t#0",
    "values": {"t.a": {"kind": "number", "lexical": "1"}},
    "truths": [{"terminal_id": "...", "truth": "true"}]
  }],
  "reason": null
}
```

`Impossible`/`Residual` emit only the classification and reason, no cells. Reuse `row_to_value`/`source_to_value` and `value_domain_to_value` where their visibility allows; widen visibility only if needed. No root mutation.

Add `schema/terminal-outcome-vectors.schema.json` with `additionalProperties: false`, required `protocol_version`, `kind`, `status`, `sources`, `terminals`, `rows`; status-dependent `reason`.

### Step 5 (AC #4): dialect and adapter parity

- 13 canonical dialects: for `86-C169-P-vectors` and `86-C169-P-columns`, analyze the two terminals under `tests/common/dialects.rs::canonical_dialects()` and assert identical vector JSON ignoring only the input dialect label. Record any parser rejection as an explicit freeze boundary, never as dialect-gated semantics.
- Direct SQL, compiled dbt manifest + catalog, and ODCS physical schema must produce identical vectors for the mandatory P case. Use the TASK-166 adapter pattern and gate ODCS with `#[cfg(feature = "odcs")]`.

### Step 6 (AC #5): verification, audit and manifest registration

- `docs/task-169-acceptance-verification.json`: per mandatory case, the executed command, observed native DuckDB bags, and `passed: true`. The inventory test fails if any mandatory case is missing or false.
- `docs/task-169-acceptance-audit.md`: per-cell signoff, AC mapping to child #1-#5 and parent #2/#4/#9/#5/#6, and explicit residual boundaries.
- `docs/coverage-manifest.json`:
  - Add top-level `task_169_terminal_outcome_vectors` with `owner`, `parent`, `freeze`, `verification`, `fixture_ids`, `original_parent_ac`, `canonical_dialects: 13`, `parser_cells`, `native_engine_attested: "DuckDB only"`, and `parent_task86_signoff: false`.
  - Populate the `outcomes.classification` feature row for all 13 dialects: `parse`/`canonical` = `fixture_tested`, `positive`/`negative` = `not_end_to_end_proven`, `cardinality` = `unverified`, `oracle` = `fixture_duckdb_only` for `duckdb` and `unverified` otherwise, `fixture_ids` = `["86-C169-P","86-C169-N"]`. Add `TASK-169` to `protocol_tasks`.
  - Update the generated `docs/coverage.md` row to the matching `P` marks and owners. Do not change `physical_source_positive`/`physical_source_negative` away from `not_end_to_end_proven`.
- `docs/protocol.md`: new section "Per-terminal source outcome vector sidecar (TASK-169)" stating the sidecar is not the root, the cell meanings, the absence meanings, and the single-source/row-filter boundary.
- `docs/code-map.md`: add a TASK-169 paragraph naming the owner modules and tests.
- Update the lib module docs and `pub use` re-exports for the new types and functions, as required by `AGENTS.md`.

### Deviations from an existing Implementation Plan

None; the ticket has no existing Implementation Plan. The `## Bounded planning scope` section is preserved.

### TDD seams in order

1. `src/boolean_witness.rs` unit tests -> `src/boolean_witness.rs`: 3VL truth table for `a > 0 OR b > 0`: `FALSE/TRUE -> True`, `FALSE/FALSE -> False`, `NULL/FALSE -> Unknown`, `TRUE/NULL -> True`, and `NULL AND FALSE -> False` for the AND case. Then make `SqlTruth` public and add `evaluate_row`/`referenced_columns`.
2. `tests/task_169_terminal_outcome_vectors.rs` -> `src/physical_realization/terminal_vectors.rs` plus `src/physical_realization.rs`/`src/lib.rs` exports: exact P vector matrix, per-terminal counts, duplicate ordinal identity, shared source relation.
3. `tests/task_169_terminal_outcome_vectors.rs` -> `src/physical_realization/terminal_vectors.rs`: `Impossible` on unreachable requested rows, `Residual` on an opaque predicate, `Exact` with `proven_absent_*` on the empty snapshot, and no partial cells.
4. `tests/task_169_terminal_outcome_vectors.rs` -> `src/emission/terminal_outcomes.rs` and `src/emission.rs`: sidecar `kind`/`status`/row order determinism, repeated calls byte-identical, `to_bundle_json` unchanged.
5. `tests/task_169_dialect_matrix.rs` -> no production change expected: all 13 canonical dialects produce identical vectors; if a dialect forces an AST difference, record a parser boundary rather than branching on dialect name.
6. `tests/task_169_adapter_parity.rs` -> no production change expected: direct SQL, dbt manifest + catalog, and ODCS produce identical vectors; ODCS gated by `#[cfg(feature = "odcs")]`.
7. `tests/task_169_acceptance_inventory.rs` -> `docs/task-169-acceptance-freeze.json`, `docs/task-169-acceptance-verification.json`, `schema/terminal-outcome-vectors.schema.json`, `docs/coverage-manifest.json`, `docs/coverage.md`, `docs/protocol.md`, `docs/code-map.md`: freeze shape, exactly two fixture IDs, every mandatory case executed and verified, DuckDB full-bag comparison, 13 dialect cells, manifest linkage, parent AC mapping.

### Checks

Required loop commands:

```text
make check
cargo clippy --all-targets --no-default-features -- -D warnings
cargo test --no-default-features
cargo doc --no-deps --no-default-features
```

Targeted verification:

```text
cargo test --test task_169_terminal_outcome_vectors --test task_169_dialect_matrix --test task_169_adapter_parity --test task_169_acceptance_inventory
cargo test --test coverage_manifest --test backlog_queue_contracts
cargo test --test emission_contract --test version_contract
```

Conditional external gate (record SKIP with evidence if dbt is absent; do not install):

```text
make dbt-e2e
```

### Risks and edge cases

- The dominant risk is over-claiming: `BooleanTruthCase::NotTrue` collapses `FALSE` and `UNKNOWN`. The vector must use `evaluate_row`, never the existing direction labels.
- `NULL OR TRUE` is `TRUE`; `NULL AND FALSE` is `FALSE`, not `UNKNOWN`. Cover both so a naive tri-state shortcut fails.
- Duplicate source values must produce separate cells by ordinal, not one cell per distinct value.
- An empty snapshot must never be described as `Impossible` unless a positive row count was requested; it is `ProvenAbsent` on a zero request.
- Without a typed catalog the boolean witness is residual; tests must build `RelationCatalog`/dbt catalog/ODCS schema. Never guess integer bounds.
- Alias or relation mismatch between the witness columns and the snapshot relation must return `Residual`, not an empty vector.
- Out-of-`i64` numeric literals and unsupported scalar kinds return `None` and make the whole proof `Residual`.
- `tests/coverage_manifest.rs` requires `fixture_tested` cells to carry nonempty `fixture_ids`, `canonical: "fixture_tested"`, `oracle: "fixture_duckdb_only"` only for DuckDB, `positive/negative` unchanged, and the matching `docs/coverage.md` row.
- The sidecar must not appear in the root document; assert `to_bundle_json` is byte-identical before and after the change.
- No new crates, no `unsafe`, and `cargo test --no-default-features` must compile the ODCS-gated test path.

### Amendment 2026-12-04 (round 2 review)

The `T_and` line above says `requested rows 1`; the exact reading is 0. No source row satisfies `a > 0 AND b > 0` in the frozen bag (the rows are FALSE or UNKNOWN only), so `T_and` is 0 present / 0 requested with availability `proven_absent` and reason `no_source_row_satisfies_predicate`. The freeze, tests and `docs/task-169-acceptance-audit.md` use 0 consistently.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Agent-generated 2026-12-04: appended acceptance criteria #6 (opt-in evidence sidecar, root schema/version/output unchanged) and #7 (per-row cells evaluated over the complete canonical predicate tree, with `A=FALSE,B=TRUE` present and never negative), adopted the planner's recommended answers (sidecar not root field, single closed-world snapshot with explicit Residual boundaries, distinct FALSE and UNKNOWN cells, immutable freeze plus separate verification record, fixture-tested manifest cells only), and appended the `## Agent plan (2026-12-04)` Implementation Plan section.

Agent-generated 2026-12-04 (round 2): both review axes returned CHANGES_REQUESTED. Fix round 2 addresses output-vs-source domains, frozen domain assertions, adapter over-claim for the N cases, missing fail-closed cases, surplus classification, freeze basis/amendment, residual reason traceability, evaluate_row scope, the validated requested-rows value, typed absence reason and the task-177 amendment record. The plan is amended so the AND terminal's exact request is 0, matching the freeze and audit.

Agent-generated 2026-12-04 (publish): PR https://github.com/phdah/sql-semantic-protocol/pull/209 opened on ralph/task-169-terminal-outcome-vectors. Checks at HEAD c2040a2: cargo fmt --check 0; cargo clippy --all-targets --all-features -- -D warnings 0; cargo test 0; cargo doc --no-deps 0; cargo clippy --all-targets --no-default-features -- -D warnings 0; cargo test --no-default-features 0; cargo doc --no-deps --no-default-features 0; task-169 targeted suites plus coverage_manifest, backlog_queue_contracts, emission_contract, version_contract and TASK-177 drift suites 0; make dbt-e2e SKIP because the lane has no dbt binary. Two review axes returned CHANGES_REQUESTED on round 1 and the round 2 fix (HEAD c2040a2) resolved every blocking finding; the tester re-verified PASS. TASK-86 and TASK-91 remain open.

Agent-generated 2026-12-04 (round 3 fix): reworked PR #209 after the changes-requested review. Hard finding resolved: output domains now delegate literal classification to the canonical `physical_realization::rank_bags::exact_domain` helper instead of the removed inline `literal_expression`, so a decimal selected output value is `LiteralType::Decimal` and never over-claimed as `Integer`; derivation is no longer duplicated. Added `tests/task_169_terminal_outcome_vectors.rs::decimal_output_values_are_classified_as_decimal_not_integer` (decimal output domain fixture) and `decimal_predicate_source_values_fail_closed` (decimal predicate scalar returns `unsupported_source_scalar`). Smells addressed: the reason-module comment now states what the module actually owns; output column name/source pairs use a private `OutputColumn` struct and per-terminal counts/domains live in `TerminalEvaluation` instead of parallel vectors; the duplicated TASK-169 test scaffolding is extracted to `tests/common/task_169.rs` and reused by the three suites. `docs/task-169-acceptance-audit.md` records the canonical decimal classification and the fail-closed predicate boundary. Checks at HEAD d762b6c with CARGO_PROFILE_TEST_DEBUG=0/CARGO_PROFILE_DEV_DEBUG=0 to fit the lane disk: fmt 0; clippy all-features 0; cargo test 0 (2335 passed); cargo doc 0; no-default-features clippy/test/doc 0; targeted TASK-169 plus coverage_manifest, backlog_queue_contracts, emission_contract, version_contract and TASK-177 suites 0; make dbt-e2e SKIP because the lane has no dbt binary. Independent tester returned STATUS: PASS. TASK-86 and TASK-91 remain open.

Agent-generated 2026-12-04 (reviewer signoff): PR https://github.com/phdah/sql-semantic-protocol/pull/209 reviewed at head f1368b74ebf9087a61a8a1a36486b09363ecb2aa. Standards APPROVED and Spec APPROVED; tester STATUS: PASS (fmt, strict clippy all-features and no-default-features, cargo test 2335 passed, no-default-features test 2228 passed, docs, make check, targeted TASK-169 and contract suites all green; make dbt-e2e SKIP because the lane has no dbt binary, the conditional boundary recorded in the plan). Integration check against origin/main clean. Acceptance criteria 1 through 7 verified against the diff and checked; TASK-86 and TASK-91 remain open. Marked Done with the PR link and removing in-review as the merge bookkeeping.
<!-- SECTION:NOTES:END -->

## Bounded planning scope

- **Stable fixture IDs:** `86-C169-P`, `86-C169-N`.
- **Finite variants:** per-terminal membership; column identities; shared lineage; OR rejection semantics.
- **Independent oracle/verification baseline:** For A OR B, A=FALSE B=TRUE => output present, never negative; FALSE/FALSE => rejected; NULL/FALSE => UNKNOWN rejected.
- **Conditional/external evidence boundary:** No single-branch falsification masquerades as terminal nonmembership. Owner TASK-169; release disposition pending review.
- **Original parent AC:** #2, #4, #9, #5, #6.

## Next

Next: [TASK-170](task-170%20-%20enumerate-all-constructive-rejection-alternatives-with-provenance.md), only after completion and merge.
