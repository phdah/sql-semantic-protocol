---
id: TASK-202
title: Certify first join source-instance cell batch
status: Done
assignee: []
created_date: '2026-12-03'
updated_date: '2026-12-05 23:28'
labels: []
milestone: m-3
dependencies:
  - TASK-201
references:
  - TASK-88
  - TASK-180
  - TASK-199
  - TASK-66
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Independently certify and, where required, implement the outstanding original mandatory semantic cells allocated from TASK-180. This is a TASK-88 release-blocking child, not a new SQL inventory. No parent-child dependency cycle. Exact scope: `88-C177-S043`, `88-C177-S044`, `88-C177-S045`, `88-C177-S046`, `88-C177-S047`, `88-C177-S048`, `88-C177-S049`, `88-C177-S050`, `88-C177-S051`, `88-C177-S052`, `88-C177-S053`, `88-C177-S054` × 13 dialects = **156 cells**.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Freeze the exact 156 owned identities and fixture/oracle mappings; no additions or omissions relative to the scope registry.
- [x] #2 Independently inspect actual operator implementation, typed domain and physical proof for every owned cell; fix missing mandatory semantics and demonstrate strongest sound outcomes. Do not treat candidate status, parser success, copied oracle refs or lack of implementation as proof.
- [x] #3 Execute public API and independent DuckDB source/terminal and rejected/Impossible controls where executable; include NULL/duplicate/counterexample and explicit boundary tests as relevant.
- [x] #4 Reconcile all 13 dialects, authoritative SQL/dbt/ODCS parity where representable and named vendor/session or parser exceptions. Promote only individually verified owned cells into approved_cells[] in docs/task-180-final-signoff-evidence.json; update actual manifest counts. Preserve prior approvals and reject cross-case substitutions.
- [x] #5 Obtain independent review and passing exact-head implementation CI (fmt, strict Clippy, Rust default/no-default tests/docs, dbt E2E, relevant schema/golden and pinned consumer checks where applicable). Record per-cell evidence and unresolved mandatory blockers; mark Done only if all owned obligations pass. Leave the historical TASK-180 global release flags false until TASK-199 closes.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## Agent plan (2026-12-05)

### Assumptions (recorded, adopted)

1. Exact scope is the 12 cases in `docs/task-180-scope-split.json` batch `TASK-202` (S043..S054) times 13 canonical dialects, 156 cells. No additions, omissions or duplicate tasks.
2. Ticket fixture handles `88-C202-P` / `88-C202-N` are the task-local evidence header (as TASK-201 did). Immutable per-case fixture identities stay `88-C180-P` / `88-C180-N` from `docs/task-180-acceptance-freeze.json`; no new SQL is invented.
3. All 156 cells are parser-accepted by the public analyzer. Only S054 has a native DuckDB spelling boundary (`LEFT SEMI` rejected by the engine; equivalent `SEMI JOIN` is executable). No cell is `parser_rejected`.
4. Strongest sound outcome means the typed output domain. Ordinary equality on INNER and LEFT SEMI excludes SQL NULL from participating key domains. Outer, null-safe and anti joins stay nullable. Expected: 65 cells `set_exclude_null` (S043, S044, S045, S046, S054) and 91 `unbounded`. Condition exactness exact for the 52 pure inner-equality cells (S043..S046), residual for the other 104.
5. Composite/NATURAL multi-key (S045, S046) and `IS NOT DISTINCT FROM` (S047) keep explicit residual join witnesses. A single-comparison witness cannot represent a multi-key conjunction or null-safe match without over-claiming; these are sound and justified residuals.
6. The only production semantic fix is the LEFT SEMI ordinary-equality NOT NULL domain. No protocol/schema/version change.
7. S054 proof status `reviewed_conditional_residual`; other 143 `Exact`, matching `docs/task-180-pending-review-task-193.json`.
8. No ticket split: 156 cells comparable to TASK-200 (143) and TASK-201 (91), same templates and immutable TASK-193 source instance.
9. Unmarked ticket: no Groma steps.

### Open questions and adopted answers

1. Fixture IDs: C202 at top level, C180 per-case provenance, reuse TASK-193 source bags.
2. S054: all 156 `current_status: accepted`; case-level native boundary `original_LEFT_SEMI_rejected_by_duckdb_parser`; native execution uses `SEMI JOIN`; S054 proof residual.
3. S054 source fix: widen equality domain wrapper in `src/analysis/domains.rs` to `JoinKind::Inner | JoinKind::LeftSemi`, restricted to ordinary `Eq` conjunctions. Exclude RightSemi, anti joins and null-safe equality.
4. Composite/null-safe witnesses: keep explicit residual; record reason in freeze and ledger.
5. Proof status: 143 `Exact` and 13 `reviewed_conditional_residual` (enforced by `tests/task_180_remaining_source_reviews.rs`).
6. Reviewed commit: implement and commit the src fix first, pin that SHA with `reviewed_commit_role: semantic_implementation_commit`.
7. Adapter parity: all 12 x 13 direct/dbt/ODCS domain and condition-signature parity; S054 source-facts only, never native vendor execution.
8. One bounded PR.

### Expected outcome per case

| Case | Join | Arity | Condition | Projected domain | Join witness |
|---|---|---|---|---|---|
| S043 | inner | 1 | exact | exclude NULL on `orders.id` | exact |
| S044 | inner | 1 | exact | exclude NULL, coalesced lineage | exact |
| S045 | inner NATURAL | 1 | exact | exclude NULL, coalesced lineage | residual `join_condition_not_single_column_comparison` |
| S046 | inner composite | 1 | exact | exclude NULL on `orders.id` | residual `join_condition_not_single_column_comparison` |
| S047 | inner null-safe | 1 | residual `column_comparison` | unbounded, admits NULL | residual `null_safe_comparison_not_supported` |
| S048 | left | 1 | residual `outer_join` | unbounded | exact with right null extension |
| S049 | right | 1 | residual `outer_join` | unbounded | exact with left null extension |
| S050 | full | 1 | residual `outer_join` | unbounded | exact with both null extensions |
| S051 | left + `r.id IS NULL` | 1 | residual `outer_join` | unbounded | exact |
| S052 | left | 2 | residual `outer_join` | unbounded both columns | exact |
| S053 | left multiple matches | 1 | residual `outer_join` | unbounded | exact, unbounded matches |
| S054 | left semi | 1 | residual `unsupported_join_kind` | exclude NULL after fix | exact matched + left_unmatched |

Equality lists: S043 1, S044 1, S045 2, S046 2, S047 0, S048..S054 1 each; assert and record.

### TDD seams

- `tests/task_193_join_nullability.rs::semi_join_equality_excludes_null_on_the_preserved_key` (new, red then green): public `analyze_sql` law for S054 across 13 dialects; negatives S047, LEFT/RIGHT/FULL, LEFT ANTI stay nullable.
- `tests/task_202_join_certification.rs::frozen_156_owned_cells_match_scope_registry_and_task_180_freeze`: 12 cases, 156 unique ids, 13 canonical dialects, per-case equality with TASK-180 freeze, per-cell historical class, 143 Exact + 13 residual.
- `tests/task_202_join_certification.rs::public_api_emits_strongest_sound_join_outcome_for_every_owned_cell`: join kind, arity, lineage, condition status/reason, strongest domain, equality list, witness direction/residual.
- `tests/task_202_join_certification.rs::independent_duckdb_source_terminal_and_negative_bags_match_frozen_oracles`: complete source/terminal bags, occurrence counts, NULL extension, duplicate multiplicity, S054 native rejection and SEMI equivalent, S047 null-safe counterexample.
- `tests/task_202_join_certification.rs::independent_review_ledger_and_signoff_promote_only_the_156_owned_cells`: ledger refs resolve, 156 records, promotion set equality, prior 572 approvals preserved, counts, false release flags.
- `tests/task_193_adapter_parity.rs::task_202_owned_join_cases_compare_direct_dbt_and_odcs`: source-fact parity for 156 cells, no native claim.
- Keep green: `task_180_independent_dialect_gate`, `task_180_remaining_source_reviews`, `task_200_scalar_certification`, `task_201_environment_structural_certification` gates.

### Ordered steps

1. Freeze and register (AC #1): generate `docs/task-202-acceptance-freeze.json`; add `task_202_join_source_instance_certification` section to `docs/coverage-manifest.json` (12/156, evidence test names, flags false); create the freeze test.
2. Red test (AC #2): add the semi-join nullability test; confirm it fails on S054.
3. Fix (AC #2): widen the equality domain wrapper in `src/analysis/domains.rs` to `JoinKind::Inner | JoinKind::LeftSemi`; document the TRUE-match law and anti/null-safe boundary; focused test green; commit alone; capture SHA.
4. Public outcome test (AC #2): add the 156-cell public API test. If S044/S045 is unexpectedly unbounded, fix the coalesced output-domain mapping in the same semantic commit; never freeze unbounded.
5. Native test (AC #3): DuckDB source/terminal/negative from `docs/task-193-acceptance-freeze.json` and `docs/task-193-source-instance-matrix-v2.json`; S054 rejection plus SEMI bag; NULL-key exclusion; S047 null-safe vs ordinary; explicit NULL counts.
6. Ledger (AC #4): create `docs/task-202-independent-semantic-review.json` with 12 cases and 156 cell records with resolvable implementation refs/anchors; extend the test to resolve every ref.
7. Promote and reconcile (AC #4): append 156 signoff records after the 572, scope order S043..S054 and canonical dialect order, with `task_202_evidence_ref`; update manifest (awaiting 1547 -> 1391, task_202 156, approved 728); update TASK-200/TASK-201 snapshots 572 -> 728 and prior-approval filters; run gates.
8. Adapter parity (AC #4): direct/dbt/ODCS test in `tests/task_193_adapter_parity.rs` for 156 cells, default and no-default features.
9. Docs and checks (AC #5): update `docs/semantics.md`, `docs/protocol.md`, `docs/code-map.md`; run full checks; independent review at exact head; fix findings; leave TASK-180 global flags false; mark Done only when all owned obligations pass.

### Artifact files

Create: `docs/task-202-acceptance-freeze.json`, `docs/task-202-independent-semantic-review.json`, `tests/task_202_join_certification.rs`.
Update: `src/analysis/domains.rs`, `tests/task_193_join_nullability.rs`, `tests/task_193_adapter_parity.rs`, `docs/task-180-final-signoff-evidence.json`, `docs/coverage-manifest.json`, `tests/task_200_scalar_certification.rs`, `tests/task_201_environment_structural_certification.rs`, `docs/semantics.md`, `docs/protocol.md`, `docs/code-map.md`.

### Freeze and count reconciliation

- Derive ids from the TASK-202 batch in `docs/task-180-scope-split.json`; assert owner TASK-193, cell_count 156, kind original_independent_review.
- For each id take 13 cells from `docs/task-180-acceptance-freeze.json` and `review_status` from `docs/task-180-pending-review-task-193.json`; emit `{id: case/dialect, dialect, historical_canonical_class, source_review_status, current_status: accepted}`.
- Assert 12 cases, 156 unique ids, 13 dialects equal `canonical_dialects()`, 143 Exact + 13 residual, 52 condition-exact + 104 residual, 65 null-excluding + 91 unbounded.
- Counts: task_200 143, after_task_200 481, task_201 91, after_task_201 572, task_202 156, after_task_202 728, awaiting 1391, approved + awaiting == 2119.

### Promotion rules and evidence

- Promote only from the TASK-202 ledger; append after all 572 prior records in scope order; never hand-copy ids/statuses.
- Assert promoted set == freeze set; every `task_202_evidence_ref` == `docs/task-202-independent-semantic-review.json#{id}`; `source_review_cell` == `docs/task-180-pending-review-task-193.json#{id}`; status matches ledger; prior 572 unchanged; S054 residual; other 143 Exact; no cross-case substitution; release flags false.
- Per cell: resolvable `path:start-end` implementation refs with anchors; public outcome; native matrix ref with complete bags; negative control; adapter classification; proof status; reviewed commit; reviewer; `native_execution_attested: false`; evidence refs.

### Checks

`cargo fmt --check`, `cargo clippy --all-targets --no-default-features -- -D warnings`, `cargo test --no-default-features`, `cargo doc --no-deps --no-default-features`, `make check`; focused task_202, task_193_join_nullability, task_180 gates, task_200, task_201, task_193_adapter_parity with and without `--no-default-features`.

### Risks

- LEFT SEMI over-claim: restrict refinement to ordinary `Eq`; negative coverage for null-safe/outer/anti; no RightSemi.
- Coalesced USING/NATURAL domain: fix a missing mapping rather than freeze a weaker domain.
- Line drift after src edit: re-derive refs/anchors; resolver must fail on stale spans.
- Proof-status mismatch enforced by `task_180_remaining_source_reviews`.
- Count drift caught by approved + awaiting == 2119.
- Adapter over-claim for S054: source facts only.
- Sandbox disk guard: never weaken or skip a test; record environment-only issues.
- Common-helper dead code under strict Clippy: keep helpers local, reuse only `tests/common/dialects.rs`.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Agent-generated 2026-12-05: planner refinement. Description kept verbatim (already present); no acceptance criteria added (the existing five are sufficient and stay verbatim); implementation plan written as `## Agent plan (2026-12-05)` with assumptions, adopted open-question answers, per-case expected outcomes, TDD seams, ordered steps, artifact files, freeze/count reconciliation, promotion rules, per-cell evidence and risks.

Agent-generated 2026-12-05: PR opened https://github.com/phdah/sql-semantic-protocol/pull/217 (branch ralph/TASK-202-certify-first-join-source-instance-cell-batch, head 5f95e8f). Fixed the two over-claim findings from Standards review: coalesced USING/NATURAL domain union is now gated to the recorded coalesced projection indices, and the domain relation pass resolves local CTE outputs instead of re-resolving a shadowing CTE as a physical relation. Spec review APPROVED. Checks: cargo fmt exit 0; strict no-default clippy exit 0; cargo test --no-default-features exit 0 (all targets); cargo doc exit 0 with 4 pre-existing warnings in unchanged src/constructive/types.rs; make check blocked only by the 30 GiB sandbox disk guard, make check CHECK_MIN_FREE_KIB=0 exit 0; focused task_202 8 passed, task_193_join_nullability 3, task_193_adapter_parity 5 (ODCS default), task_180 gates 8+4, task_200 4, task_201 4. Signoff: 156 promoted, 572 -> 728 approved, 1547 -> 1391 awaiting = 2119; 143 Exact + 13 reviewed_conditional_residual. TASK-180/88/91 release flags remain false. Ticket marked Done with AC #1-#5 checked per project convention.

Reviewer merge 2026-12-05: Standards APPROVED, Spec APPROVED, checks PASS on head c6e15b9; audit comment https://github.com/phdah/sql-semantic-protocol/pull/217#issuecomment-7447597034. Removing in-review at merge.
<!-- SECTION:NOTES:END -->

## Bounded fixture IDs and evidence gates

- fixture IDs: `88-C202-P`, `88-C202-N`; reuse the exact original stable IDs and independently owned oracles from `docs/task-180-pending-review-task-193.json`.
- Freeze: `docs/task-180-acceptance-freeze.json` and `docs/task-180-scope-split.json` (for vendor laws also `docs/task-179-variant-matrix-v2.json`); register the task-specific executable assertions in `docs/coverage-manifest.json` before semantic changes.
- DuckDB full source and terminal bags, strongest typed domains/NULL/inclusivity, whole-bag multiplicity and positive/NOT TRUE or Impossible proof, with explicit Residual only when sound and justified.

## Handoff

`docs/task-180-independent-review-handoff.md` and the existing independent release guard remain binding; TASK-199 closes only after every split child is Done and merged and the full original matrix is independently signed off.
