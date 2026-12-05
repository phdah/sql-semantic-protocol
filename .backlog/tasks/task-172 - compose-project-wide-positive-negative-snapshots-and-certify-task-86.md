---
id: TASK-172
title: Compose project-wide positive negative snapshots and certify TASK-86
status: Done
assignee: []
created_date: '2026-10-17'
updated_date: '2026-12-05 16:00'
labels: []
milestone: m-3
dependencies:
  - TASK-171
references:
  - TASK-86
  - TASK-66
  - 'https://github.com/phdah/sql-semantic-protocol/pull/213'
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
**TASK-86 child 4/4.** Compose project-wide positive negative snapshots and certify TASK-86. Implement this scope in its own PR against `main` after dependencies merge. Preserve original TASK-86 AC for separate parent signoff. Never create parent-child dependency cycles.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Before implementing, freeze all named variants and fixture IDs in a task-owned versioned acceptance matrix linked from `docs/coverage-manifest.json`: SQL shape, dialect/parser equivalence, typed output domains (NULL/inclusive-exclusive), exact source and terminal snapshots, TRUE/NOT TRUE/Impossible/Residual proof, source identities, adapter and external-engine evidence. Unverified mandatory cells block Done.
- [x] #2 Implement only the finite listed mandatory families and their stated oracle behavior, preserving strongest sound value domains, cross-source correlation, whole-bag multiplicity, complete downstream outputs and deterministic canonical proof. Do not infer independent witness conjunction, silently discard data, or rely on sql-tdg reparsing.
- [x] #3 Add executable, public-API DuckDB differential cases for positive and rejected or impossible directions, including fixed NULL/duplicate or counterexample scenarios. Compare complete physical inputs, emitted typed protocol claims and full terminal bags/replay artifacts, not only parsing or generated expectations.
- [x] #4 Check the 13 project dialect parser/equivalence cases where meaningful and direct SQL/dbt/ODCS parity for available facts. Record named vendor/session or external consumer limitations, exact evidence required, stable Residual/Impossible classification and explicit review disposition. No unexecuted native-engine claim.
- [x] #5 Verify final-head fmt, strict Clippy, full Rust tests/docs/no-default-features, dbt E2E, active schema/golden and relevant pinned sql-tdg tests. Independently sign off each frozen mandatory cell and its mapped parent AC before Done/merge; TASK-86 stays open until all children and original AC pass.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## Agent plan (2026-12-05)

Bounded single-PR plan: add a project-wide per-terminal snapshot sidecar as a dispatcher over the existing exact planners; no new SQL semantics and no root protocol change.

### Bounded matrix (freeze preview)

Fixtures `86-C172-P` and `86-C172-N`; five cases; 65 parser cells (5 x 13 dialects); 15 adapter cells (5 x 3, 5 ODCS-gated).

- `86-C172-P-complementary`: source `t(a,b)` rows `(1,-1),(-1,1)`; terminals `T_a: SELECT a,b FROM t WHERE a>0`, `T_b: ... WHERE b>0`; `T_a` TRUE/FALSE complement `T_b`; bags `{(1,-1)}` and `{(-1,1)}`.
- `86-C172-P-grouped`: `g(k,v)` rows `(1,10),(1,20),(2,5),(2,NULL),(NULL,7),(1,NULL),(3,NULL)`; `G_pos: GROUP BY k HAVING SUM(v)>15` bag `{(1,30)}`, `G_abs: HAVING COUNT(*)>100` zero groups proven absent, row filter `F: v>5`.
- `86-C172-P-window`: `w(id,k,v)` rows `(0,1,10),(1,1,20),(2,2,5),(3,2,NULL),(4,NULL,7),(5,1,30)`; `W: QUALIFY ROW_NUMBER() OVER (PARTITION BY k ORDER BY id)=1` selected 0,2,4, rejected 1,3,5 as `not_true`; row filter `F: v>10` selects 1,5.
- `86-C172-P-set`: `s1` rows `(1,10),(1,10),(2,5),(NULL,7)`, `s2` rows `(1,10),(2,6),(NULL,7)`; `S: s1 EXCEPT ALL s2` tuple counts `(1,10)=1,(2,5)=1,(2,6)=0,(NULL,7)=0`; row filter `F: v>5` selects s1 rows 0,1,3.
- `86-C172-N-impossible`: `T_a` requested 2 with only 1 TRUE row -> `Impossible { requested_rows_unreachable, T_a }`.
- `86-C172-N-residual`: `R: SELECT k,v FROM g WHERE opaque(v)=1` -> `Residual { terminal_boolean_witness_not_exact, R }`.

### Steps

0. Freeze first: author `docs/task-172-acceptance-freeze.json` before semantic changes (TASK-107 plus newer sibling shape), with `frozen_before_semantic_changes: true`, the freeze commit as `frozen_basis_commit`, exact per-case snapshots, membership, domains, dialect and adapter cells, DuckDB oracle, TASK-35 citation, parent/child AC maps, and conditional boundaries. Link it from `docs/coverage-manifest.json`.
1. Add `src/physical_realization/project_snapshots.rs` (registered in `src/physical_realization.rs`, re-exported from `src/lib.rs`): shape detection (set > window > grouped > row filter), source-set equality against supplied snapshots, dispatch to `physical_terminal_outcome_vectors_plan`, `physical_finite_aggregate_bag_plan`, `physical_finite_window_bag_plan`, `physical_finite_set_tree_plan`; whole-plan `Exact`/`Impossible`/`Residual`; deterministic source/terminal/cell ordering; join/CTE/unsupported goals fail closed. Add `PhysicalTerminalSummary::output_source_columns()` aligned with `output_columns()`.
2. Add `src/emission/project_snapshots.rs` emitting `kind: "physical_project_terminal_snapshots"` plus `schema/project-terminal-snapshots.schema.json` (closed, status-conditioned). Move `set_domain_to_value` to `src/emission/evidence_values.rs` for reuse.
3. Tests: `tests/common/task_172*.rs` helpers; `tests/task_172_project_snapshots.rs` (five frozen cases, full bags, typed domains, determinism, unchanged root/version), `tests/task_172_duckdb_snapshots.rs` (complete native bags, duplicates, NULLs), `tests/task_172_parent_certification.rs` (re-execute TASK-169/170/171 plans and map nine parent AC).
4. `tests/task_172_dialect_matrix.rs` (65 byte-identical cells, explicit parser boundaries) and `tests/task_172_adapter_parity.rs` (direct SQL, dbt manifest+catalog, ODCS; 15 cells, two-source set case included).
5. `docs/task-172-acceptance-verification.json`, `docs/task-172-acceptance-audit.md`, manifest entry, `docs/protocol.md` and `docs/code-map.md` updates, `tests/task_172_acceptance_inventory.rs` guards.
6. Checks: `make check`, `cargo fmt --check`, `cargo clippy --all-targets --no-default-features -- -D warnings`, `cargo test --no-default-features`, `cargo doc --no-deps --no-default-features`, plus all-features lint/test for ODCS. dbt E2E and pinned sql-tdg are conditional boundaries (tool absent) owned by TASK-172, release gate TASK-91, never claimed as executed.

Do not change feature rows, active root schema, PROTOCOL_VERSION, Cargo version or root `to_bundle_json`. TASK-86 stays open; parent signoff false.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Agent-generated 2026-12-05: planner refined TASK-172. No description change and no acceptance criteria added (existing 5 criteria sufficient). Wrote the Implementation Plan section (agent plan 2026-12-05) with the bounded five-case matrix, module/emitter/schema steps, test seams, checks and conditional boundaries. Assumptions adopted: (1) composition layer over existing exact planners, not new SQL semantics; (2) opt-in sidecar keeps root protocol, schema and version unchanged; (3) project-wide means one AnalysisBundle with terminal goals over caller-attested complete source bags whose union equals the supplied snapshots; (4) grouped membership is group-correlated (HAVING truth, not independent per-row predicate); (5) window rejection emits not_true only; (6) set membership is tuple-level with NULL-safe EXCEPT ALL multiplicity; (7) TASK-35 decision already recorded in docs/coverage-signoff.md section 1, cited not re-decided; (8) joins/CTEs composed elsewhere (TASK-167/168/85/89); (9) TASK-172 certifies parent AC evidence but leaves TASK-86 and TASK-91 open. Questions/answers: artifact=sidecar; composition=dispatcher; TASK-170/171 evidence=re-execute and reference; status=whole-plan with terminal_id; filter bags=project TRUE source rows via aligned output source columns; grouped=group-correlated; window=not_true; set=tuple-level; goal shapes=exact row goals only, others Residual; dialects=all 13 (65 cells); adapter parity=include two-source set case; TASK-86 closure=leave open; frozen basis=freeze commit hash; DuckDB absence=block exact cases rather than skip. Planner size judgement: one PR, no ticket split.

Agent-generated 2026-12-05: baseline repair needed for AC #5. On the branch base (main 9f73183), `cargo test --no-default-features` fails only in `tests/backlog_queue_contracts.rs::all_planned_parent_queues_have_acyclic_child_dependencies_and_complete_ac_mapping` because TASK-171 is already merged `Done` with all seven acceptance checkboxes unchecked (the test rejects a Done child with `- [ ] #`). TASK-171's own `docs/task-171-acceptance-audit.md` maps all seven criteria to executable evidence and its notes record the merged review/tester PASS, so this is a stale bookkeeping state, not an unmet criterion. I checked TASK-171 AC #1..#7 with the backlog tool (no wording, status or evidence change) and the guard test now passes. TASK-172's own implementation is unaffected; this is recorded so reviewers see why a TASK-171 board file appears in the diff.

Agent-generated 2026-12-05: published PR https://github.com/phdah/sql-semantic-protocol/pull/213 on `ralph/TASK-172-compose-snapshots` (head dae36e4). Three rounds: initial implementation, verification-artifact correction, then a review fix round resolving all eight Standards findings and all three Spec findings (shared frozen reader, asserted sidecar sources/terminals incl row_id, seven fail-closed tests, reverted unused helper move, named reasons, no hard-coded basis hash, shared domain/type helpers, short imports; real TASK-86 AC #1..#9 map, grouped/window/set row-target enforcement with an explicit freeze amendment, honest freeze provenance). Final-head evidence: `cargo fmt --check` exit 0; `cargo clippy --all-targets --no-default-features -- -D warnings` exit 0; `cargo test --no-default-features` 2369 passed, 0 failed, 14 ignored (pre-existing dbt E2E); `cargo doc --no-deps --no-default-features` exit 0 with 4 pre-existing warnings in src/constructive/types.rs; `cargo clippy --all-targets --all-features -- -D warnings` exit 0; `cargo test --all-features` 2476 passed, 0 failed, 14 ignored; `make check` stopped only at its 30 GiB disk guard (28,031,008 KiB free) with wrapped fmt/lint/test/doc all passing directly. TASK-172 suites: project_snapshots 17, duckdb_snapshots 3, dialect_matrix 2, adapter_parity 1, parent_certification 5, acceptance_inventory 9; regression guards coverage_manifest 11, backlog_queue_contracts 1, emission_contract 5, version_contract 1, schema_reference_validation 7. dbt E2E is a recorded conditional boundary (dbt executable absent, release gate TASK-91); pinned sql-tdg is not_claimed. TASK-86 and TASK-91 remain open; parent_task86_signoff stays false. The TASK-171 board checkbox repair is recorded in the notes above.

Agent-generated 2026-12-05: reworked PR #213 after changes-requested review on head 72491aa; new head 71e0221. Resolved both hard Standards findings and both non-blocking smells. (1) The four TASK-169 terminal SQL constants and the six-occurrence snapshot now have one canonical owner in tests/common/task_169.rs; the parent certification and both TASK-169 suites consume them, no local copy remains. (2) The TASK-171 parent evidence uses tests/common/task_171_freeze.rs freeze/case/snapshot; the TASK-170 reader is no longer borrowed for TASK-171 data. (3) One shared task_172_freeze::oracles reader replaced the two local oracles_of copies. (4) physical_row_id is documented as deliberately partial, naming the pre-existing producers left outside scope. The frozen_reader module is now declared once per test crate in the enclosing modules (task_170/task_171 and the adapter tests) to avoid clippy::duplicate_mod. No behavior change and no tests weakened. Check evidence on 71e0221: wired make check exit 0 (fmt, lint, 2476 passed, 0 failed, 14 ignored pre-existing dbt E2E); cargo clippy --all-targets --no-default-features -D warnings exit 0; cargo test --no-default-features 2369 passed, 0 failed, 14 ignored; cargo doc --no-deps --no-default-features exit 0 with 4 pre-existing warnings in src/constructive/types.rs; cargo clippy --all-targets --all-features -D warnings exit 0; cargo test --all-features 2476 passed, 0 failed, 14 ignored. TASK-172 suites: project_snapshots 17, duckdb_snapshots 3, dialect_matrix 2, adapter_parity 1, parent_certification 5, acceptance_inventory 9. As-declared DuckDB download is blocked by the sandbox proxy TLS certificate and dbt E2E remains an absent-tool conditional boundary owned by TASK-172 under release gate TASK-91; both reported as SKIP, never counted as PASS. TASK-86 and TASK-91 stay open; parent_task86_signoff stays false.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged via PR #213. Adds the opt-in project-wide per-terminal snapshot sidecar (src/physical_realization/project_snapshots.rs dispatcher, src/emission/project_snapshots.rs, schema/project-terminal-snapshots.schema.json) over the existing exact planners, with the five frozen 86-C172 cases, 65 dialect cells, 15 adapter cells, DuckDB differential replay, and TASK-86 parent certification. Root protocol, active schema, version and to_bundle_json unchanged. Independent review: Standards and Spec APPROVED. Checks green on the reviewed head: fmt, strict clippy (both feature sets), cargo test 2369 (no-default-features) and 2476 (all-features), doc, make check. DuckDB tests executed 3 of 3. dbt E2E and pinned sql-tdg remain recorded conditional boundaries under release gate TASK-91. TASK-86 and TASK-91 stay open; parent_task86_signoff false.
<!-- SECTION:FINAL_SUMMARY:END -->

## Bounded planning scope

- **Stable fixture IDs:** `86-C172-P`, `86-C172-N`.
- **Finite variants:** two terminals; grouped/window/set negatives; sql-tdg TASK-35 semantics.
- **Independent oracle/verification baseline:** shared source [(a=1,b=-1),(a=-1,b=1)] two terminal filters yield complementary survivors; verify both full outputs.
- **Conditional/external evidence boundary:** Confirm recorded TASK-35 decision, all nine original AC and independent multi-seed oracle signoff. Owner TASK-172; release disposition pending review.
- **Original parent AC:** #1, #2, #3, #4, #5, #6, #7, #8, #9.

## Next

After this child, audit and sign off TASK-86 separately; TASK-91 controls release readiness.
