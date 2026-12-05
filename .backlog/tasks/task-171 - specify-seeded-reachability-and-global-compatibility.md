---
id: TASK-171
title: Specify seeded reachability and global compatibility
status: Done
assignee: []
created_date: '2026-10-17'
updated_date: '2026-12-05 12:24'
labels: []
milestone: m-3
dependencies:
  - TASK-170
references:
  - TASK-86
  - TASK-66
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
**TASK-86 child 3/4.** Specify seeded reachability and global compatibility. Implement this scope in its own PR against `main` after dependencies merge. Preserve original TASK-86 AC for separate parent signoff. Never create parent-child dependency cycles.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Before implementing, freeze all named variants and fixture IDs in a task-owned versioned acceptance matrix linked from `docs/coverage-manifest.json`: SQL shape, dialect/parser equivalence, typed output domains (NULL/inclusive-exclusive), exact source and terminal snapshots, TRUE/NOT TRUE/Impossible/Residual proof, source identities, adapter and external-engine evidence. Unverified mandatory cells block Done.
- [ ] #2 Implement only the finite listed mandatory families and their stated oracle behavior, preserving strongest sound value domains, cross-source correlation, whole-bag multiplicity, complete downstream outputs and deterministic canonical proof. Do not infer independent witness conjunction, silently discard data, or rely on sql-tdg reparsing.
- [ ] #3 Add executable, public-API DuckDB differential cases for positive and rejected or impossible directions, including fixed NULL/duplicate or counterexample scenarios. Compare complete physical inputs, emitted typed protocol claims and full terminal bags/replay artifacts, not only parsing or generated expectations.
- [ ] #4 Check the 13 project dialect parser/equivalence cases where meaningful and direct SQL/dbt/ODCS parity for available facts. Record named vendor/session or external consumer limitations, exact evidence required, stable Residual/Impossible classification and explicit review disposition. No unexecuted native-engine claim.
- [ ] #5 Verify final-head fmt, strict Clippy, full Rust tests/docs/no-default-features, dbt E2E, active schema/golden and relevant pinned sql-tdg tests. Independently sign off each frozen mandatory cell and its mapped parent AC before Done/merge; TASK-86 stays open until all children and original AC pass.
- [ ] #6 The seeded selection contract is exposed only as an opt-in evidence sidecar (`kind: "physical_seeded_reachability"`) produced by a public function and documented in a new schema plus `docs/protocol.md`; for the frozen seed set 0..=15 it reproduces byte-identical selections per seed and every frozen feasible alternative is reached, while the active root schema, `PROTOCOL_VERSION`, Cargo version and `to_bundle_json` output are unchanged.
- [ ] #7 Every per-seed joint selection is classified as compatible, incompatible (typed conflicting shared column plus terminal identities and values), impossible (only a TASK-170 proven impossible leaf outcome) or residual (propagated stable reason); no locally feasible alternative is labelled globally Impossible, and no feasible alternative or conflict is silently dropped.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## Bounded planning scope review (2026-12-04)

The finite matrix is sound to freeze and implement from what exists.

- TASK-170 already owns the authoritative alternative enumeration (`src/physical_realization/rejection_alternatives.rs::physical_rejection_alternatives_plan`, :1032), stable alternative ids, complete samples, impossible leaf outcomes and residual propagation. TASK-171 must not re-enumerate or reparse SQL.
- Conservative reading of "seeded deterministic RNG selection": a total deterministic function of the seed over the canonical TASK-170 alternative order. Use a documented SplitMix64 finalizer as a stable reference mapping; do not add a crate. Production sampling remains sql-tdg's injected RNG; the protocol owns the contract, reachability proof and reference mapping, not distribution quality.
- Global compatibility is bounded to one shared source with two terminals. Merge the selected per-terminal `sample_values`; shared assigned columns must agree and enforced NOT NULL/PK constraints must hold. A joint conflict is `incompatible`, never `Impossible`.
- `Impossible` is reserved for TASK-170 typed impossible leaf outcomes and plan-level deficits. `Residual` is propagated unchanged.
- Multi-source, grouped, windowed, set, CTE and project-wide composition remain TASK-172.

## Agent plan

### Step 1 (AC #1): freeze the matrix before semantic changes

Create `docs/task-171-acceptance-freeze.json` version 1: owner TASK-171, parent TASK-86, `frozen_before_semantic_changes: true`, `frozen_basis_commit` = pre-implementation commit hash, `freeze_transcription` note, `amendments: []`, fixture ids `["86-C171-P", "86-C171-N"]`, 13 canonical dialects, `original_parent_ac: [3,7,8,9,5,6]`, child AC map 1..7, `total_parser_dialect_cells: 39`, `total_adapter_cells: 9`, `odcs_gated_adapter_cells: 3`, native engine "DuckDB only".

Frozen cases:

1. `86-C171-P-seeded`, fixture `86-C171-P`, classification Exact.
   - Schema `t(a INTEGER NULL, b INTEGER NULL, c INTEGER NULL)`; bag `(1,1,1) (-1,1,1) (1,-1,1) (NULL,1,1) (1,0,1) (1,1,1)`.
   - T1 `SELECT a AS a_out, b AS b_out FROM t WHERE a IS NOT NULL AND b > 0`, requested 3; truths `[true,true,false,false,false,true]`.
   - T2 `SELECT c AS c_out FROM t WHERE c > 0`, requested 6; truths all true.
   - T1 alternatives: `false/t.a=false;t.b=true` sample (a=NULL,b=1); `false/t.a=true;t.b=false` (0,0); `unknown/t.a=true;t.b=unknown` (0,NULL). T1 impossible outcome: `t.a` unknown, reason `two_valued_predicate_has_no_unknown`.
   - T2 alternatives: `false/t.c=false` c=0; `unknown/t.c=unknown` c=NULL.
   - Output domains: T1 a_out set {-1,1}, b_out {1}; T2 c_out {1}. Source domains: T1 a not-null unbounded, b > 0; T2 c > 0.
   - Seeds 0..=15: T1 index `mix(seed) % 3`, T2 index `mix(seed) % 2`, all compatible; reachability T1 {0,1,2}, T2 {0,1}.
2. `86-C171-N-incompatible`, fixture `86-C171-N`, classification Exact.
   - Schema `t(a INTEGER NULL, b INTEGER NULL)`; bag `(1,1) (6,1) (-1,1) (1,-1) (NULL,1) (0,1) (2,0) (6,0)`.
   - T1 `SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 AND b > 0`, requested 2; truths `[true,true,false,false,unknown,false,false,false]`.
   - T2 `SELECT a AS a2_out, b AS b2_out FROM t WHERE a > 5 AND b > 0`, requested 1; truths `[false,true,false,false,false,false,false,false]`.
   - T1 alternatives in canonical order: `false/t.a=false;t.b=true` (0,1); `false/t.a=true;t.b=false` (1,0); `unknown/t.a=true;t.b=unknown` (1,NULL); `unknown/t.a=unknown;t.b=true` (NULL,1).
   - T2 alternatives in canonical order: `false/t.a=false;t.b=true` (5,1); `false/t.a=true;t.b=false` (6,0); `unknown/t.a=true;t.b=unknown` (6,NULL); `unknown/t.a=unknown;t.b=true` (NULL,1).
   - Seeds 0..=15: both index `mix(seed) % 4`; index 3 compatible (NULL,1 in both); seeds 0,7,12,13 compatible, all others incompatible on `t.a`; reachability both terminals {0,1,2,3}.
   - Output domains: T1 a_out {1,6}, b_out {1}; T2 a2_out {6}, b2_out {1}.
3. `86-C171-N-residual`, fixture `86-C171-N`, classification Residual, reason `terminal_boolean_witness_not_exact`, terminal_id null; SQL `SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 AND opaque(b) = 1`; same bag; no selections.

Freeze conditional boundaries: `enforced_not_null_constraint` (direct SQL/external metadata, `column_does_not_admit_null`, owner TASK-171, release gate TASK-91), `dbt_constraint_enforcement_unknown`, `odcs_constraint_enforcement_unknown`, `multi_source_group_window_set_terminal` (TASK-172), `sql_tdg_external_consumer_not_claimed`, `dbt_e2e_executable_absent`.

Link the freeze from `docs/coverage-manifest.json` with a new top-level `task_171_seeded_reachability` entry following the TASK-169/170 pattern.

### Step 2 (AC #2, #6, #7): seeded reachability module

Create `src/physical_realization/seeded_reachability.rs`, register it in `src/physical_realization.rs`, re-export in `src/lib.rs`.

Public types:
- `PhysicalSeededReachabilityProof::{Exact(PhysicalSeededReachability), Impossible{reason,terminal_id}, Residual{reason,terminal_id}}`.
- `PhysicalSeededReachability { snapshot, seeds, terminals }`.
- `TerminalSeededReachability { terminal_id, predicate_id, source_relation, requested_rows, present_rows, availability, referenced_source_columns, source_domains, output_columns, output_domains, feasible_alternative_ids, reached_alternative_ids, unreached_alternative_ids, impossible_outcomes, boundary }`.
- `SeedAssignment { seed, selections: Vec<SeedSelection>, compatibility: GlobalCompatibility }`.
- `SeedSelection { terminal_id, alternative_id, goal, rejected_columns, sample_values }`.
- `GlobalCompatibility::{Compatible{combined_sample_values}, Incompatible{reason,column,terminal_ids,values}}`.
- `stable_seed_index(seed: u64, len: usize) -> Option<usize>` using SplitMix64 finalizer constants `0x9E37_79B9_7F4A_7C15`, `0xBF58_476D_1CE4_E5B9`, `0x94D0_49BB_1331_11EB`; `None` for len 0; no panic/divide-by-zero.
- `physical_seeded_reachability_plan(bundle, goals, snapshots, seeds: &[u64]) -> PhysicalSeededReachabilityProof`:
  1. Call `physical_rejection_alternatives_plan`; propagate Impossible and Residual unchanged.
  2. Sort/dedup seeds ascending. Empty set -> `Residual{reason:"seeded_seed_set_empty",terminal_id:None}`.
  3. Per exact terminal select `stable_seed_index(seed, feasible_count)`; zero feasible alternatives -> per-terminal `boundary` reason `seeded_no_feasible_alternative`, no selection, no whole-plan failure.
  4. `rejected_columns` from requirements whose outcome is False or Unknown, sorted/deduped.
  5. Merge selected `sample_values` in terminal-id order. Compatible iff shared assigned columns have equal literal values and enforced NotNull/PrimaryKey constraints on assigned columns hold. Incompatible uses first conflicting column in canonical order and reason `seeded_assignment_conflicting_shared_column`.
  6. Record per-terminal reachability over the supplied seed set. Frozen fixtures only assert complete coverage for 0..=15.
- Reuse TASK-170 accessors; do not change its types or sidecar.

### Step 3 (AC #6): opt-in sidecar and schema

Create `src/emission/seeded_reachability.rs`, register in `src/emission.rs`, re-export `to_physical_seeded_reachability_json` from `src/lib.rs`. Top-level keys: `protocol_version`, `kind: "physical_seeded_reachability"`, `status` (exact|impossible|residual), `seeds`, `terminals`, `seed_assignments`, `reason`, `terminal_id`; only exact carries terminals and assignments. Reuse existing emission helpers (`exact_scalar`, `column_ref_to_value`, `column_domain_to_value`).

Create `schema/seeded-reachability.schema.json` with `additionalProperties:false`, status-conditioned reason/terminal_id, same column/domain/scalar `$defs` shape as `schema/rejection-alternatives.schema.json`, and a compatibility oneOf. Do not change `schema/protocol.schema.json`, `PROTOCOL_VERSION`, `Cargo.toml` or `to_bundle_json`.

Update `docs/protocol.md` with a "Seeded reachability and global compatibility sidecar (TASK-171)" subsection and add a `docs/code-map.md` paragraph naming the new owner.

### Step 4 (AC #3): public-API tests

Create `tests/common/task_171.rs` and `tests/common/task_171_freeze.rs` following the TASK-169/170 pattern; reuse `tests/common/layer.rs` and `tests/common/dialects.rs`; reuse/re-export the generic readers from `tests/common/task_170_freeze.rs` rather than copying large helpers.

`tests/task_171_seeded_reachability.rs`:
- Build the two-statement bundles and call the plan with seeds 0..=15; assert exact per-seed selections, goals, samples, compatibility against the freeze.
- Assert reached_alternative_ids equals the full feasible set and unreached is empty; T1 selections include rejected columns t.a and t.b.
- Assert P carries `two_valued_predicate_has_no_unknown`; N-residual propagates status/reason with no selections.
- Assert N-incompatible seeds {0,7,12,13} compatible and the rest incompatible on t.a with correct terminal ids/values.
- Assert identical bytes for repeated calls; validate sidecar against the new schema via `tests/common/schema.rs`; assert `to_bundle_json`, `PROTOCOL_VERSION`, Cargo version and `schema/protocol.schema.json` unchanged.
- Boundary test on P with enforced NOT NULL b: `column_does_not_admit_null` impossible outcome, no selected sample assigns NULL to b, deterministic sidecar.

`tests/task_171_duckdb_seeded.rs` (in-memory DuckDB, public API only):
- Recreate each frozen table and insert the complete bag including duplicate P rows; compare complete terminal bags and typed domains.
- For every seed/selected alternative evaluate the terminal predicate on a one-row relation built from sample_values and assert the declared false/unknown goal.
- Compatible seeds: build the union row and assert both predicates reach their goals. Incompatible seeds: assert each alternative still reaches its own goal and the shared column values differ; do not fabricate a combined row.
- Do not execute the opaque residual case; record the boundary.

### Step 5 (AC #4): dialect and adapter parity

`tests/task_171_dialect_matrix.rs`: all 3 cases under the 13 canonical dialects, byte-identical sidecars (39 cells); any parser rejection recorded explicitly in the freeze, never skipped silently.

`tests/task_171_adapter_parity.rs`: direct SQL, compiled dbt manifest+catalog and feature-gated ODCS for the nullable facts of all 3 cases (9 cells, 3 ODCS-gated); byte-identical sidecars. Enforced-NOT-NULL boundary is direct-SQL only; record `dbt_constraint_enforcement_unknown` and `odcs_constraint_enforcement_unknown` with owner TASK-171 and release gate TASK-91. Do not install dbt or query a vendor engine.

### Step 6 (AC #5): verification, manifest and docs

- `docs/task-171-acceptance-verification.json`: owner, parent, freeze, audit, case ids, 13 dialects, 39 parser cells, 9 adapter cells, per-case native/parser/adapter status, verification commands, conditional boundaries.
- `docs/task-171-acceptance-audit.md`: per-cell signoff table, child AC 1..7 map, parent AC 3/7/8/9/5/6 map, compatible/incompatible/impossible/residual dispositions, explicit statement that TASK-86 and TASK-91 remain open.
- `docs/coverage-manifest.json`: add `task_171_seeded_reachability` with freeze/verification/audit links, fixture ids, counts, `native_engine_attested: "DuckDB only"`, emitter, schema, `active_root_unchanged`, `protocol_version_unchanged`, `root_to_bundle_json_unchanged`, `parent_task86_signoff: false`, implementation status.
- Update `docs/protocol.md` and `docs/code-map.md`.
- `tests/task_171_acceptance_inventory.rs`: guard freeze shape, 3 cases, 39/9 counts, seed matrix completeness, reachability, compatibility counts, manifest linkage, parent/child AC maps, schema presence, verification completeness.

## TDD seams

1. Unit tests in `src/physical_realization/seeded_reachability.rs`: `stable_seed_index` sequences for len 2/3/4; rejected-column extraction; compatible merge; conflicting shared column with terminal ids; enforced NOT NULL boundary; empty seed set; empty alternatives; Impossible/Residual propagation.
2. `tests/task_171_seeded_reachability.rs`: frozen per-seed selections, reachability, reproducibility, compatibility, schema conformance, unchanged root/version, constraint boundary.
3. `tests/task_171_duckdb_seeded.rs`: complete native bags and per-seed replay.
4. `tests/task_171_dialect_matrix.rs`: 39 byte-identical dialect cells.
5. `tests/task_171_adapter_parity.rs`: 9 adapter cells (3 ODCS-gated).
6. `tests/task_171_acceptance_inventory.rs`: frozen artifacts and counts.

## Verification per AC

- #1 freeze JSON + inventory test.
- #2 module + public-API tests; no SQL reparsing, no new enumeration.
- #3 DuckDB test with complete input, claim and terminal replay.
- #4 dialect matrix 39 cells + adapter parity 9 cells with named boundaries.
- #5 verification JSON, audit, manifest; declared checks pass; TASK-86 stays open.
- #6 sidecar schema conformance, byte-identical repeats, full 0..=15 reachability, unchanged root/PROTOCOL_VERSION/Cargo version/to_bundle_json.
- #7 compatibility/impossible/residual assertions; no feasible alternative labelled Impossible; no silent drop.

## Checks

```
cargo fmt --check
cargo clippy --all-targets --no-default-features -- -D warnings
cargo test --no-default-features
cargo doc --no-deps --no-default-features
make check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features --test task_171_seeded_reachability --test task_171_duckdb_seeded --test task_171_dialect_matrix --test task_171_adapter_parity --test task_171_acceptance_inventory
```

Also run TASK-169/170 regressions and `coverage_manifest`, `emission_contract`, `version_contract`, `backlog_queue_contracts` tests if present. If `make check` trips its disk guard, run every component directly and record it. `make dbt-e2e` is conditional on the absent dbt executable; compiled manifest+catalog parity always runs.

## Questions and adopted answers

1. No `rand` crate: in-module SplitMix64 reference selector; production RNG stays consumer-owned.
2. Independent per-terminal selection, then classify joint compatibility (guarantees per-terminal reachability; no false requirement that one row satisfy all terminals).
3. Global compatibility = union check over shared assigned columns + enforced constraints; each alternative already proves its whole-tree goal.
4. Impossible only from TASK-170 typed impossible leaf outcomes/plan deficits; Residual only propagated; joint conflicts are `incompatible` (`seeded_assignment_conflicting_shared_column`).
5. New opt-in sidecar kind `physical_seeded_reachability` plus new schema; TASK-170 output and active root unchanged.
6. Seeds are `&[u64]`, sorted ascending and deduped before emission; freeze uses 0..=15.
7. Zero feasible alternatives -> per-terminal boundary `seeded_no_feasible_alternative`, no fabricated row.
8. Empty seed set -> `Residual{reason:"seeded_seed_set_empty"}`.
9. Constraint evidence across adapters: enforced-NOT-NULL is direct-SQL/external-metadata only; dbt/ODCS record `*_constraint_enforcement_unknown` boundaries.
10. Project-wide and sql-tdg claims deferred to TASK-172/TASK-91; `sql_tdg_external_consumer_not_claimed`.
11. Freeze basis commit asserted as a non-empty hex hash with `frozen_before_semantic_changes: true`, not a brittle hardcoded hash.

## Risks

- Alternative-order drift: freeze depends on TASK-170 canonical order; assert it; reordering needs a reviewed freeze amendment.
- Mixer coverage proven only for N 2/3/4 over 0..=15; future fixtures need an explicit seed set.
- Alternative-id collisions across terminals: key selections by terminal id + alternative id and freeze sample values.
- dbt/ODCS constraints are `ConstraintEnforcement::Unknown`; never promote silently.
- Global compatibility claims only sample agreement plus per-alternative proofs; no combined row for incompatible seeds.
- Zero alternatives/seeds must return typed boundaries, not panics.
- `make check` disk guard, dbt E2E and pinned sql-tdg are lane boundaries; run available checks directly and record each.

## Ticket split

No ticket split. One module, one sidecar, one schema and a 3-case matrix fit one PR, mirroring TASK-170. Multi-source and project-wide composition stay in TASK-172.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Agent-generated 2026-12-04: planner refinement. Added acceptance criteria #6 and #7 (seeded sidecar contract and joint compatibility classification). Description kept verbatim. Added the `## Implementation Plan` section with the bounded 3-case matrix, TDD seams, checks, adopted assumptions and risks. No ticket split: TASK-172 retains multi-source and project-wide composition; TASK-86 stays open.

Agent-generated 2026-12-04: published PR https://github.com/phdah/sql-semantic-protocol/pull/212 on `ralph/task-171-seeded-reachability` (head 71f4628). Final-head evidence: `cargo fmt --check` exit 0; `cargo clippy --all-targets --no-default-features -- -D warnings` exit 0; `cargo clippy --all-targets --all-features -- -D warnings` exit 0; `cargo test --no-default-features` exit 0; `cargo test` 2435 passed, 0 failed, 14 ignored (dbt E2E); `cargo doc --no-deps --no-default-features` exit 0 with 4 pre-existing warnings in `src/constructive/types.rs`; TASK-171 targets 19 passed; TASK-170 regressions plus manifest/emission/version/queue contracts 42 passed. `make check` reached only its 30 GiB disk guard (28.3 GiB free) and every wrapped component passed when run directly. `make dbt-e2e` is a recorded conditional boundary (dbt executable absent, release gate TASK-91). Review: Spec APPROVED; Standards CHANGES_REQUESTED, all actionable findings fixed in 71f4628 (board-status finding rejected: the board is orchestrator-owned). The freeze records a `pre_implementation_discrepancies` correction: N/T2 row `(NULL,1)` is UNKNOWN under 3VL. TASK-86 and TASK-91 remain open.

Agent-generated 2026-12-05: re-attempting TASK-171, previously labelled changes-requested. Prior reason (host recovery record): reviewer changes-requested; plan: rework PR #212 to answer the review comments. PR #212 head aa0c52b had both reviewer axes CHANGES_REQUESTED with checks PASS. This iteration runs a fix round on the same branch; no second PR.

Agent-generated 2026-12-05: rework fix round on PR #212 (branch `ralph/task-171-seeded-reachability`, head bcb16b8). Findings resolved: (1) duplicated emission helpers extracted to the canonical `src/emission/evidence_values.rs` and called by both rejection-alternatives and seeded-reachability sidecars; (2) `SidecarFields` doc corrected to six roles; (3) `docs/task-171-acceptance-audit.md` parent TASK-86 AC map now cites bounded executable evidence per parent AC 3, 5, 6, 7, 8, 9 and states what remains for TASK-172 (parent signoff stays false); (4) duplicated frozen-case input builders shared via `tests/common/task_171_input.rs` and the generic schema/analyze pair via `tests/common/typed_analysis.rs`; (5) `reason` module narrowed to `pub(super)`; (6) freeze reader docs corrected; (7) `enforced_not_null_columns` computed once per terminal and filtered via canonical `!RelationConstraint::admits_null()` (behavior identical, verified at `src/constraints.rs:522`). No behavior, protocol output or frozen matrix value changed; 19 TASK-171 tests and 42 TASK-170/contract regressions pass. Final-head evidence: `cargo fmt --check` exit 0; `cargo clippy --all-targets --no-default-features -- -D warnings` exit 0; `cargo test --no-default-features` 2328 passed, 0 failed, 14 pre-existing dbt E2E ignored; `cargo doc --no-deps --no-default-features` exit 0 with 4 pre-existing warnings in `src/constructive/types.rs`; `cargo clippy --all-targets --all-features -- -D warnings` exit 0; TASK-171 targets 19 passed; TASK-170 and manifest/emission/version/queue regressions 42 passed. `make check` tripped its 30 GiB disk guard (28,340,432 KiB free) and every wrapped component passed when run directly, including `cargo test` 2435 passed, 0 failed. `make dbt-e2e` SKIP: dbt executable absent, recorded conditional boundary under release gate TASK-91. No test skipped or weakened. TASK-86 and TASK-91 remain open.

Agent-generated 2026-12-05: re-attempting TASK-171 (host recovery record: changes-requested). The fix round was already committed on PR #212 at bcb16b8 and the ticket was set in-review at 14add7b; this builder run re-verified the current head 14add7b with no source change. Tester STATUS: PASS. cargo fmt --check; cargo clippy --all-targets --no-default-features -- -D warnings; cargo test --no-default-features (2328 passed, 0 failed, 14 dbt-E2E ignored); cargo doc --no-deps --no-default-features (exit 0, 4 pre-existing warnings in src/constructive/types.rs); make check (fmt/lint/test/doc, 2435 passed, 0 failed, 14 ignored, no disk guard); cargo clippy --all-targets --all-features -- -D warnings; cargo test --all-features (2435 passed, 0 failed, 14 ignored); TASK-171 targets 19 passed; TASK-170 and manifest/emission/version/queue regressions 42 passed. make dbt-e2e SKIP: dbt executable absent, recorded conditional boundary under release gate TASK-91. No test skipped or weakened. The changes-requested label is already cleared; PR #212 stays open with ralph and the ticket stays in-review. TASK-86 and TASK-91 remain open.

Agent-generated 2026-12-05: rework fix round 2 on PR #212 (branch `ralph/task-171-seeded-reachability`, head 38e1503), answering the latest review (Spec APPROVED, Standards CHANGES_REQUESTED). Fixed both remaining Standards findings with no behavior, protocol, schema or frozen-matrix change: (1) `tests/task_171_seeded_reachability.rs` now imports the shared canonical `task_171::freeze_data::frozen_reader::literal` (same reader TASK-170 uses) and the duplicated local `frozen_plain_literal` was deleted; the distinct typed-scalar `frozen_scalar` and `frozen_bound` remain. (2) `tests/task_171_duckdb_seeded.rs` now consumes the shared frozen-case input builders `tests/common/task_171_input.rs` (`bundle_for`, `goals`, `statements`, `columns`); the local `planned` re-implementation, `terminal_sqls` and local `columns` were deleted and `create_table`/`insert_row` take `&[&str]`. No finding rejected. Final-head evidence (38e1503): `cargo fmt --check` exit 0; `cargo clippy --all-targets --no-default-features -- -D warnings` exit 0; `cargo test --no-default-features` 2328 passed, 0 failed, 14 pre-existing dbt E2E ignored; `cargo doc --no-deps --no-default-features` exit 0 with 4 pre-existing warnings in `src/constructive/types.rs`; `cargo clippy --all-targets --all-features -- -D warnings` exit 0; `cargo test --all-features` 2435 passed, 0 failed, 14 ignored; focused TASK-171 targets 19 passed (8+2+1+1+7); TASK-170 rejection alternatives 13 passed and TASK-170 rest plus manifest/emission/version/queue contract regressions 29 passed. `make check` tripped its 30 GiB disk guard (28,091,660 KiB free) and every wrapped fmt/lint/test/doc component passed when run directly. `make dbt-e2e` SKIP: dbt executable absent, recorded conditional boundary under release gate TASK-91. No test skipped or weakened. TASK-86 and TASK-91 remain open; PR #212 stays open and the ticket stays in-review.

Merged via PR #212 (head f4d930e). Reviewer decision merged: Standards APPROVED, Spec APPROVED, tester PASS on head f4d930e. TASK-86 and TASK-91 remain open.
<!-- SECTION:NOTES:END -->

## Bounded planning scope

- **Stable fixture IDs:** `86-C171-P`, `86-C171-N`.
- **Finite variants:** stable deterministic RNG seed selection; every feasible rejection alternative; shared constraints.
- **Independent oracle/verification baseline:** Seeds 0..15 must visit two distinct rejected columns and reproduce identical assignments per same seed.
- **Conditional/external evidence boundary:** Do not label unverified alternative globally Impossible; preserve joint physical constraints. Owner TASK-171; release disposition pending review.
- **Original parent AC:** #3, #7, #8, #9, #5, #6.

## Next

Next: [TASK-172](task-172%20-%20compose-project-wide-positive-negative-snapshots-and-certify-task-86.md), only after completion and merge.
