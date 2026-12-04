---
id: TASK-170
title: Enumerate all constructive rejection alternatives with provenance
status: Done
assignee: []
created_date: '2026-10-17'
updated_date: '2026-12-04 22:18'
labels: []
milestone: m-3
dependencies:
  - TASK-169
references:
  - TASK-86
  - TASK-66
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
**TASK-86 child 2/4.** Enumerate all constructive rejection alternatives with provenance. Implement this scope in its own PR against `main` after dependencies merge. Preserve original TASK-86 AC for separate parent signoff. Never create parent-child dependency cycles.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Before implementing, freeze all named variants and fixture IDs in a task-owned versioned acceptance matrix linked from `docs/coverage-manifest.json`: SQL shape, dialect/parser equivalence, typed output domains (NULL/inclusive-exclusive), exact source and terminal snapshots, TRUE/NOT TRUE/Impossible/Residual proof, source identities, adapter and external-engine evidence. Unverified mandatory cells block Done.
- [x] #2 Implement only the finite listed mandatory families and their stated oracle behavior, preserving strongest sound value domains, cross-source correlation, whole-bag multiplicity, complete downstream outputs and deterministic canonical proof. Do not infer independent witness conjunction, silently discard data, or rely on sql-tdg reparsing.
- [x] #3 Add executable, public-API DuckDB differential cases for positive and rejected or impossible directions, including fixed NULL/duplicate or counterexample scenarios. Compare complete physical inputs, emitted typed protocol claims and full terminal bags/replay artifacts, not only parsing or generated expectations.
- [x] #4 Check the 13 project dialect parser/equivalence cases where meaningful and direct SQL/dbt/ODCS parity for available facts. Record named vendor/session or external consumer limitations, exact evidence required, stable Residual/Impossible classification and explicit review disposition. No unexecuted native-engine claim.
- [x] #5 Verify final-head fmt, strict Clippy, full Rust tests/docs/no-default-features, dbt E2E, active schema/golden and relevant pinned sql-tdg tests. Independently sign off each frozen mandatory cell and its mapped parent AC before Done/merge; TASK-86 stays open until all children and original AC pass.
- [x] #6 The enumeration is exposed only as an opt-in evidence sidecar (`kind: "physical_rejection_alternatives"`) produced by a public function and documented in a new `schema/rejection-alternatives.schema.json` plus `docs/protocol.md`; the active `schema/protocol.schema.json`, `PROTOCOL_VERSION`, Cargo version and root `to_bundle_json` output are unchanged.
- [x] #7 Every structurally enumerated alternative is emitted exactly once as feasible (with a complete jointly satisfiable sample that the canonical predicate tree evaluates to the declared `false` or `unknown` goal), impossible (typed stable reason), or residual (typed stable reason); no candidate is silently dropped, and a single-arm falsification of `A OR B` while the other arm passes is never emitted as a rejection alternative.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## Agent plan (2026-12-04)

Bounded contract: fixture ids `86-C170-P` and `86-C170-N`; schema `t(a INTEGER NULL, b INTEGER NULL)` (plus `c` for the nested case), 32-bit signed bounds. Six frozen mandatory cases, 78 parser cells (6 x 13 dialects), 18 adapter cells (6 ODCS-gated). One PR. No ticket split.

### Step 1 (AC #1): author the immutable freeze before any semantic change
Create `docs/task-170-acceptance-freeze.json` (version 1, owner TASK-170, parent TASK-86, `frozen_before_semantic_changes: true`, fixture ids, original parent AC 2/4/7/9/5/6, child AC map 1..7, 13 dialects, dialect/adapter/vendor/oracle policy, frozen basis commit, amendments []). The oracle policy states alternatives are authored by hand from SQL 3VL and the minimal non-TRUE leaf rule, never from the implementation; each sample is re-evaluated with the canonical predicate tree; `Impossible` is reserved for a requested-row deficit or an empty type region.

Frozen cases (source bag in ordinal order; duplicate `(1,1)` kept):
- `86-C170-P-and`: `SELECT a AS a_out, b AS b_out FROM t WHERE a > 0 AND b > 0`; bag `(1,1),(-1,1),(1,-1),(NULL,1),(1,NULL),(1,1)`; present 2/2; truths `[true,false,false,unknown,unknown,true]`.
- `86-C170-P-or`: `... WHERE a > 0 OR b > 0`; bag adds `(-1,0),(NULL,0)`; present 6/6; truths `[true,true,true,true,true,true,false,unknown]`.
- `86-C170-P-nested`: `SELECT a AS a_out,b AS b_out,c AS c_out FROM t WHERE (a > 0 AND b > 0) OR c > 0`; bag `(1,1,0),(1,1,1),(-1,0,1),(0,0,0)`; present 3/3; truths `[true,true,true,false]`.
- `86-C170-P-twovalued`: `... WHERE a IS NOT NULL AND b > 0`; bag `(1,1),(1,0),(NULL,1),(1,NULL)`; present 1/1; truths `[true,false,false,unknown]`.
- `86-C170-N-absence`: `... WHERE a > 5 AND b > 5`; same bag as P-and; present 0/0; availability proven_absent `no_source_row_satisfies_predicate`; truths all false.
- `86-C170-N-residual`: `... WHERE a > 0 AND opaque(b) = 1`; same bag; residual `terminal_boolean_witness_not_exact` with terminal_id null.

Frozen output domains (exact terminal bags, inclusive set bounds): P-and `a_out [1]`, `b_out [1]`; P-or `a_out [1,-1,NULL]`, `b_out [1,-1,NULL]`; P-nested `a_out [1,-1]`, `b_out [1,0]`, `c_out [0,1]`; P-twovalued `a_out [1]`, `b_out [1]`; N-absence empty domains. Conjunctive terminals narrow referenced columns (ranges with inclusivity); disjunctive keep unbounded with NULL admitted.

Frozen alternatives (complete row spec; every leaf constrained; alternative id `{goal}/{col}={outcome};...` in canonical pre-order):
- P-and: `false/t.a=false;t.b=true` (a=0,b=1), `false/t.a=true;t.b=false` (a=1,b=0), `unknown/t.a=true;t.b=unknown` (a=1,b=NULL), `unknown/t.a=unknown;t.b=true` (a=NULL,b=1).
- P-or: `false/t.a=false;t.b=false` (0,0), `unknown/t.a=false;t.b=unknown` (0,NULL), `unknown/t.a=unknown;t.b=false` (NULL,0), `unknown/t.a=unknown;t.b=unknown` (NULL,NULL). The `a=false,b=true` counterexample must be absent.
- P-nested: 8 alternatives: false (a=0,b=1,c=0) and (a=1,b=0,c=0); unknown (0,1,NULL), (NULL,1,0), (NULL,1,NULL), (1,0,NULL), (1,NULL,0), (1,NULL,NULL).
- P-twovalued: false (NULL,1) and (0,0); unknown (0,NULL). Impossible leaf outcome: column t.a, outcome unknown, reason `two_valued_predicate_has_no_unknown`.
- N-absence: same AND shape over `> 5`: false (5,6) and (6,5); unknown (6,NULL) and (NULL,6); plus absence reason.

Frozen conditional boundaries (trigger shape -> stable reason; disposition not claimed, owner TASK-170, release gate TASK-91): opaque leaf -> propagated `terminal_boolean_witness_not_exact`; repeated column `a > 0 AND a < 5` -> `alternative_repeated_predicate_column`; non-assignable `a > 0 AND b < c` -> `alternative_leaf_not_row_assignable`; >4 leaves -> `alternative_predicate_too_wide`; AcceptedValues/CheckComparison on a referenced column -> `alternative_column_constraint_unproven`; NULL-forbidden column with comparison -> impossible `column_does_not_admit_null`; multi-source/join/group/window/set/CTE -> inherited TASK-169 reason.

### Step 2 (AC #2): enumeration module
2a. In `src/physical_realization/terminal_vectors.rs` store the mapped canonical `BooleanRowConstraint` in `PhysicalTerminalSummary` and add `pub fn condition(&self) -> &BooleanRowConstraint`. No emitted sidecar change.
2b. New `src/physical_realization/rejection_alternatives.rs`, registered in `physical_realization.rs` and re-exported from `lib.rs`. Types: `PhysicalRejectionAlternativesProof { Exact(PhysicalRejectionAlternatives), Impossible{reason, terminal_id: Option<String>}, Residual{reason, terminal_id} }`, `PhysicalRejectionAlternatives { snapshot, terminals }`, `TerminalRejectionAlternatives { terminal_id, predicate_id, source_relation, requested_rows, present_rows, availability, referenced_source_columns, source_domains, output_columns, output_domains, alternatives, impossible_outcomes }`, `RejectingAlternative { alternative_id, goal (False|Unknown), requirements, sample_values: BTreeMap<ColumnRef, LiteralValue>, sample_truth }`, `RejectionRequirement { leaf_path, column, outcome (True|False|Unknown), condition (Comparison{operator,literal}|NullTest{negated}) }`, `ImpossibleLeafOutcome { leaf_path, column, outcome, reason }`. Docs on every public item; derive Debug/Clone/PartialEq/Eq.
Entry point `pub fn physical_rejection_alternatives_plan(bundle, goals, snapshots) -> PhysicalRejectionAlternativesProof`. Algorithm: call `physical_terminal_outcome_vectors_plan` first and propagate Impossible/Residual with terminal_id None; per exact terminal collect leaves in pre-order (guards: <=4 leaves, distinct columns, IntegerComparison or NullTest only, else Residual with terminal_id); TRUE region = original comparison, FALSE = `negated_comparison_operator`, UNKNOWN = `IsNull{negated:false}` (NullTest has no UNKNOWN -> impossible `two_valued_predicate_has_no_unknown`); derive domains with `crate::domain::comparison_domain`, NULL region requires nullable column else impossible `column_does_not_admit_null`; pick deterministic sample from the range (lower adjusted for exclusivity, else upper, else 0) clamped to `physical_integer_evidence`; Empty -> impossible `integer_region_empty_under_type_bounds`, Unknown/missing -> Residual `alternative_integer_bounds_missing`; validate each leaf with `evaluate_row`; enumerate all outcome tuples (<=3^4), evaluate the whole tree, keep only False/Unknown, None sample -> Residual `alternative_sample_incomplete`; apply minimal violated-set rule (drop when another same-goal tuple has a strictly smaller non-TRUE leaf set) keeping all combinations of a minimal set; sort by goal then id, dedupe; mismatch sample truth -> Residual `alternative_sample_contradicts_canonical_tree`; copy TASK-169 summary fields; sort terminals by id. Stable reasons in one private `mod reason`.

### Step 3 (AC #2,#3, DoD): deterministic sidecar
`src/emission/rejection_alternatives.rs` (registered and re-exported): `to_physical_rejection_alternatives_json(bundle, proof)`. Keys `protocol_version`, `kind: "physical_rejection_alternatives"`, `status` exact|impossible|residual, `sources`, `terminals`, `reason`, `terminal_id`. Byte-identical repeated calls; root document untouched. New `schema/rejection-alternatives.schema.json` with `additionalProperties: false`, shared columnRef/columnDomain defs, condition oneOf, scalar sample values, status-dependent reason.

### Step 4 (AC #4): dialect and adapter parity
`tests/task_170_dialect_matrix.rs`: all six cases under the 13 canonical dialects emit sidecar bytes identical to the generic baseline (78 cells). `tests/task_170_adapter_parity.rs`: direct SQL, compiled dbt manifest+catalog and ODCS (cfg feature) emit identical sidecars for the five exact cases and identical residual status/reason for the residual case (18 cells, 6 ODCS-gated). Record DuckDB as the only executed native engine; no vendor/sql-tdg claim.

### Step 5 (AC #3): native DuckDB differential
`tests/task_170_duckdb_rejections.rs` (public API only, in-memory DuckDB): create the frozen table and insert the complete bag including NULLs and the duplicate; compare full terminal bags, multiplicities and emitted output domains; assert TASK-169 truth cells via CASE WHEN; for every feasible alternative evaluate the predicate on a one-row VALUES relation from `sample_values` and assert the truth equals `sample_truth`; for P-or assert `(-1,1)` is present and no alternative id contains `false/t.a=false;t.b=true`; for N-absence assert the empty bag and absence reason; do not execute the residual case and record that boundary.

### Step 6 (AC #5): verification, audit, manifest, docs
`docs/task-170-acceptance-verification.json` (owner, parent, freeze, audit, case ids, 13 dialects, per-case status/verdict/native/parser/adapter cells, `total_parser_dialect_cells: 78`); `docs/task-170-acceptance-audit.md` (per-cell signoff table, child AC 1..7 map, parent AC 2/4/7/9/5/6 map, impossible/absence classification, residual dispositions, TASK-86/TASK-91 stay open); `docs/coverage-manifest.json` top-level `task_170_rejection_alternatives` (owner, parent, freeze, verification, audit, fixtures, 13 dialects, 78 parser cells, 18 adapter cells, `native_engine_attested: "DuckDB only"`, emitter, schema, `active_root_unchanged: true`, `protocol_version_unchanged: true`, `root_to_bundle_json_unchanged: true`, `parent_task86_signoff: false`, status implementation_complete_pending_review_and_merge); do not change feature rows or `docs/coverage.md`; add `docs/protocol.md` "Constructive rejection alternatives sidecar (TASK-170)" subsection and a `docs/code-map.md` paragraph.

### TDD seams (in order)
1. unit tests in `rejection_alternatives.rs`: leaf region/sample derivation, empty region, missing bound, NotNull column; minimal violated-set selection for AND/OR/nested; fail-closed self-check.
2. `tests/task_170_rejection_alternatives.rs`: frozen alternative sets/ids/samples/truths/impossible outcomes for all six cases; absence and residual propagation plus every conditional boundary reason; sidecar kind/status, determinism, unchanged root `to_bundle_json`, `PROTOCOL_VERSION`, `schema/protocol.schema.json`.
3. Existing TASK-169 suites stay green after `condition()`.
4. DuckDB, dialect matrix, adapter parity suites.
5. `tests/task_170_acceptance_inventory.rs`: freeze shape, two fixture ids, six cases, 78/18 cells, schema shape, manifest linkage, parent AC map, verification completeness.
Shared fixtures: new `tests/common/task_170.rs` reusing `tests/common/task_169.rs` and `tests/common/dialects.rs`; do not copy.

### Additive deviations
`PhysicalTerminalSummary::condition()` (TASK-169 JSON unchanged) and widen `ComparisonOperator::as_str` from `pub(crate)` to `pub` with docs, so operator spelling has one owner. No new crate, no version bump, no root schema change, no feature-matrix change.

### Checks
`make check`; `cargo clippy --all-targets --no-default-features -- -D warnings`; `cargo test --no-default-features`; `cargo doc --no-deps --no-default-features`. Targeted: `cargo test --test task_170_rejection_alternatives --test task_170_duckdb_rejections --test task_170_dialect_matrix --test task_170_adapter_parity --test task_170_acceptance_inventory`, plus TASK-169 suites, `coverage_manifest`, `backlog_queue_contracts`, `emission_contract`, `version_contract`. Conditional dbt-e2e records SKIP when dbt is absent; never install.

### Open questions (adopted)
1. Alternatives constrain every leaf (complete row spec), so `a=-1,b=1` / `a=1,b=-1` are literal instances.
2. Separate sidecar; TASK-169 contract stays byte-identical.
3. Use the additive `condition()` accessor and call the TASK-169 plan first.
4. Stable identity is `{goal}/{col=outcome;...}`, no hashing or ordinal.
5. Repeated-column predicates are Residual `alternative_repeated_predicate_column`.
6. Empty type region is an impossible leaf outcome, not a fabricated sample or residual.
7. Proven absence is a terminal-level proof, not a row alternative.
8. No feature-matrix or `docs/coverage.md` change.
9. Per-terminal guard failures are `Residual { reason, terminal_id: Some(..) }`.
10. `ComparisonOperator::as_str` becomes public with a doc comment.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Agent-generated 2026-12-04: added acceptance criteria #6 (opt-in sidecar and unchanged root/version) and #7 (complete feasible/impossible/residual enumeration, no single-arm OR falsification); wrote the Implementation Plan section with the freeze-first bounded matrix, module/emitter/schema design, TDD seams, checks and adopted answers.

PR #211 https://github.com/phdah/sql-semantic-protocol/pull/211 opened from `ralph/task-170-constructive-rejection-alternatives` (commits 9ed6d15 plan, 3639a5b implementation, a2b8f5a standards fix). Checks: `cargo fmt --check`, strict Clippy (no-default-features and all-features), `cargo test --no-default-features`, `cargo test`, `cargo doc --no-deps --no-default-features`, targeted TASK-170/TASK-169 suites, `advanced_target_validation`, `coverage_manifest`, `backlog_queue_contracts`, `emission_contract` and `version_contract` all exit 0. `make check` skipped on its 30 GiB disk guard with all components run directly; `make dbt-e2e` skipped because dbt is absent (not installed), while compiled dbt manifest+catalog parity executed in `tests/task_170_adapter_parity.rs`. One standards fix round aligned sidecar sample value encoding with `schema/rejection-alternatives.schema.json` and added a real emitted-sidecar schema conformance test. TASK-86 and TASK-91 remain open.

Agent-generated 2026-12-04: review fix round on PR #211 (HEAD c2ed3b7). Fixed every CHANGES_REQUESTED finding. Standards: single owner for `relation.column` naming (`ColumnRef::qualified_name`), shared test fixtures in `tests/common/task_170_freeze.rs` and `tests/common/layer.rs`, named `SidecarFields` instead of the five-tuple, `terminal_alternatives` split into focused helpers, and the public `ComparisonOperator::as_str` deviation withdrawn back to `pub(crate)` because it has no external consumer. Spec: frozen typed source/reference/output domain cells now asserted with bounds and inclusivity, plan-level `Impossible` propagation covered end to end (sidecar `status: impossible`), adapter parity now asserts 12 mandatory cells plus 6 ODCS cells (18 with features, 12 without) so a disabled ODCS path fails the count, and the dbt E2E absence is recorded in the freeze as conditional boundary `dbt_e2e_executable_absent` with owner TASK-170 and release gate TASK-91. Verification on c2ed3b7: `make check`, `cargo fmt --check`, strict Clippy (no-default-features and all-features), `cargo test` (both feature sets), `cargo doc --no-deps --no-default-features`, targeted TASK-170 suites (24 tests) and TASK-169 regressions (16 tests) all exit 0; dbt E2E remains a recorded boundary because `dbt` is absent and was never installed. Ticket stays open; TASK-86 and TASK-91 remain open.

Reviewer merge gate 2026-12-04 on head 7ecbd3c: Standards APPROVED, Spec APPROVED, tester PASS (make check and every declared check reproduced; dbt E2E SKIP as the recorded conditional boundary dbt_e2e_executable_absent with release gate TASK-91). No path-rule matches. PR #211 https://github.com/phdah/sql-semantic-protocol/pull/211 squash-merged into main, carrying this Done state. TASK-86 stays open for parent signoff; TASK-91 remains the release gate.
<!-- SECTION:NOTES:END -->

## Bounded planning scope

- **Stable fixture IDs:** `86-C170-P`, `86-C170-N`.
- **Finite variants:** multiple AND/OR choices; independent FALSE/UNKNOWN; column-specific branches.
- **Independent oracle/verification baseline:** WHERE a>0 AND b>0, choose a=-1,b=1 or a=1,b=-1 => two feasible rejected-column alternatives.
- **Conditional/external evidence boundary:** All provable alternatives for fixed fixture, not arbitrary SQL trees; gaps residual. Owner TASK-170; release disposition pending review.
- **Original parent AC:** #2, #4, #7, #9, #5, #6.

## Next

Next: [TASK-171](task-171%20-%20specify-seeded-reachability-and-global-compatibility.md), only after completion and merge.
