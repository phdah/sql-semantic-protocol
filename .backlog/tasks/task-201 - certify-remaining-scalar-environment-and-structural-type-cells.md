---
id: TASK-201
title: Certify remaining scalar environment and structural type cells
status: Done
assignee: []
created_date: '2026-12-03'
updated_date: '2026-12-05 21:39'
labels: []
milestone: m-3
dependencies:
  - TASK-200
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
Independently certify and, where required, implement the outstanding original mandatory semantic cells allocated from TASK-180. This is a TASK-88 release-blocking child, not a new SQL inventory. No parent-child dependency cycle. Exact scope: `88-C177-S037`, `88-C177-S038`, `88-C177-S039`, `88-C177-S040`, `88-C177-S041`, `88-C177-S042`, `88-C177-S179` × 13 dialects = **91 cells**.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Freeze the exact 91 owned identities and fixture/oracle mappings; no additions or omissions relative to the scope registry.
- [x] #2 Independently inspect actual operator implementation, typed domain and physical proof for every owned cell; fix missing mandatory semantics and demonstrate strongest sound outcomes. Do not treat candidate status, parser success, copied oracle refs or lack of implementation as proof.
- [x] #3 Execute public API and independent DuckDB source/terminal and rejected/Impossible controls where executable; include NULL/duplicate/counterexample and explicit boundary tests as relevant.
- [x] #4 Reconcile all 13 dialects, authoritative SQL/dbt/ODCS parity where representable and named vendor/session or parser exceptions. Promote only individually verified owned cells into approved_cells[] in docs/task-180-final-signoff-evidence.json; update actual manifest counts. Preserve prior approvals and reject cross-case substitutions.
- [x] #5 Obtain independent review and passing exact-head implementation CI (fmt, strict Clippy, Rust default/no-default tests/docs, dbt E2E, relevant schema/golden and pinned consumer checks where applicable). Record per-cell evidence and unresolved mandatory blockers; mark Done only if all owned obligations pass. Leave the historical TASK-180 global release flags false until TASK-199 closes.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## Agent plan (2026-12-05)

Certification and evidence only; exploration found all seven families already implemented. No protocol change, no new crate, no `unsafe`, no Groma steps (ticket unmarked).

### Expected public outcome per case (source-free)

| Case | exactness | residual | assumptions (source-free) | domain |
|---|---|---|---|---|
| S037 temporal BETWEEN | conditional | null | session_time_zone | unbounded |
| S038 COLLATE | residual | computed_expression | none | unbounded |
| S039 padding equality | conditional | null | binary_collation, no_char_padding | unbounded |
| S040 amount='NaN' | residual | comparison_semantics (`where:nan_implicit_cast`) | binary_collation, no_char_padding | unbounded |
| S041 amount=-0.0 | residual | computed_expression | none | unbounded |
| S042 ORDER BY NULLS LAST | exact | null | none; warning `unsupported_order_by` | unbounded |
| S179 STRUCT cast | exact | null | 11 dialects accepted; warning `unsupported_expression`, output `unknown`; bigquery+generic parser-rejected | unknown / no protocol |

Verified: S037 + SessionTimeZone -> exact; S039 + both laws -> exact, only BinaryCollation -> conditional; S040 with NoNan+SignedZeroEquivalent stays residual.

### Files

1. `docs/task-201-acceptance-freeze.json`: schema_version 1, task_id TASK-201, parent TASK-88, scope_source docs/task-180-scope-split.json, task_180_freeze docs/task-180-acceptance-freeze.json, pending_review_source docs/task-180-pending-review-task-192.json, positive fixture `88-C201-P`, negative fixture `88-C201-N`, 13 canonical dialects, case_count 7, cell_count 91. Each case: id, original_sql, feature_id, owner TASK-192, owner_review_ref, adapter_review_ref, native_oracle docs/task-192-native-partitions.json, typed_outcome_policy (projected_domain_kind, condition_exactness, residual_reason, undeclared_session_laws, strongest_sound_typed_witness, forbidden_claim), adapter_classification, 13 cells {id, dialect, historical_canonical_class copied from TASK-180 freeze cell, current_status}. S179 bigquery/generic = parser_rejected class R with expected `SQL parse error`; duckdb = accepted class D historical (repaired TASK-178); others class C.
2. `docs/task-201-independent-semantic-review.json`: mirror TASK-200 ledger. Header reviewed_commit `6ef6f503b80911a20b568e7570b785052516f2a7` (the reviewed `main` tree; TASK-201 changes no `src/`) with reviewed_commit_role `reviewed_tree_commit`, review_date 2026-12-05. Seven case objects with resolvable `path:start-end` semantic_implementation_refs, typed_outcome_policy, negative_control. 91 cell records with reviewed_implementation_refs, public_api_outcome, native_evidence_ref, negative_control, adapter_classification, proof_status `reviewed_conditional_residual`, evidence_refs, reviewed_commit, reviewer, native_execution_attested false. S179 rejected cells record fail-closed `SQL parse error`; S042 records ordering not represented + explicit warning + ordered native terminal pinned.
3. `tests/task_201_environment_structural_certification.rs`: four tests, using the shared `common/dialects.rs` canonical-dialect helper.
   - frozen_91_owned_cells_match_scope_registry_and_task_180_freeze: 91 unique ids, 13 dialects, scope batch equals seven cases / 91 cells, per-field equality with TASK-180 freeze and per-cell historical class.
   - public_api_emits_strongest_sound_outcome_for_every_owned_cell: 89 accepted cells emit kind query, one explicit output domain; per-family assertions above; S037 exact only with SessionTimeZone; S038 no witness even with VARCHAR + both laws; S039 both laws and no CHAR padding; S040 residual persists with float laws; S041 residual persists; S042 exactly one unsupported_order_by warning; S179 accepted unknown + unsupported_expression; S179 bigquery/generic Err containing `SQL parse error`. accepted=89, rejected=2.
   - independent_duckdb_source_terminal_and_negative_bags_match_frozen_oracles: customer 10-row bag S038 TRUE [5] / S039 TRUE [8], NULL rowid 6, complete partitions; padding counterexample `name='abc'` row 5 vs `name='abc '` row 8; temporal 7-row S037 TRUE [3,6] FALSE [0,1,2,4] UNKNOWN [5] NOT TRUE [0,1,2,4,5], inclusive literal boundary 01:00:00 and 03:00:00 inside, 03:00:01 outside; NaN 5-row S040 TRUE [0,1] FALSE [2,4] UNKNOWN [3], terminal [[1],[1]], DuckDB NaN self-equal counterexample; floating 4-row S041 TRUE [0,1] FALSE [2] UNKNOWN [3], terminal [[1],[2]], both +/-0.0 match; ordering 6-row S042 ordered terminal [4,1,1,null,2,3]; S179 struct fields a=1,b="a".
   - independent_review_ledger_and_signoff_promote_only_the_91_owned_cells: ledger 91 records and resolvable refs; signoff approved_cells 572, promoted 91 with task_201_evidence_ref, source_review_cell, reviewed_commit, proof_status, native flags; all 143 TASK-200 ids retained; global release flags false; manifest awaiting 1547, task_201_certified_cells 91, approved_cells_after_task_201 572, TASK-200 fields unchanged, new task_201 section.
4. `tests/task_192_adapter_parity.rs`: add `task_201_owned_environment_and_structural_cases_compare_direct_dbt_and_odcs` covering the six source cases x 13 = 78 cells, DOUBLE catalog for S040/S041 and INTEGER otherwise; S179 classified `unrepresentable_source_free_scalar` and skipped.
5. `tests/task_200_scalar_certification.rs`: exact `approved.len() == 572` snapshot plus reconciliation `approved + awaiting == signoff.required_dialect_cells`; keep 143-specific assertions.
6. `docs/task-180-final-signoff-evidence.json`: append 91 promoted records after the 481, frozen order, with source_review_cell, proof_status reviewed_conditional_residual, native_execution_attested false, reviewed_commit pinned, task_201_evidence_ref. Keep task180_signed_off / parent88_signed_off / release91_approved false.
7. `docs/coverage-manifest.json`: gate awaiting 1638 -> 1547; add task_201_certified_cells 91 and approved_cells_after_task_201 572; add task_201_environment_and_structural_certification section.
8. `docs/code-map.md`: prepend TASK-201 paragraph before TASK-200.

### Assumptions and adopted answers

1. No ticket split; one bounded PR like TASK-200.
2. No production semantic change expected; fix only a failing cell's canonical owner if one fails.
3. S179 = 11 accepted dialects (incl. duckdb), 2 parser-rejected (bigquery, generic).
4. S042 exact means no WHERE residual; ORDER BY stays unsupported with an explicit warning and the ordered native terminal is the oracle.
5. S040 stays residual comparison_semantics even with NoNan + SignedZeroEquivalent (unproved text-to-float cast).
6. S041 stays residual computed_expression even with SignedZeroEquivalent (unary minus is computed).
7. proof_status uniformly `reviewed_conditional_residual` for all 91 (required by tests/task_180_independent_dialect_gate.rs).
8. Pin reviewed_commit `6ef6f503b80911a20b568e7570b785052516f2a7`; if a src fix is needed, commit it alone first and pin that SHA.
9. Fixture ids `88-C201-P` / `88-C201-N` mirror TASK-200.
10. Keep a local span resolver in the new test; use the shared `common/dialects.rs` canonical-dialect helper.

### TDD order and checks

Create freeze+ledger (include_str! inputs), then test 1 -> green; test 2 -> green (fix owner only if needed); test 3 -> green; test 4 -> append signoff, observe guard red, then update manifest -> green; adjust TASK-200 totals; add adapter parity; add code-map. Focused tests then `make check`, `cargo clippy --all-targets --no-default-features -- -D warnings`, `cargo test --no-default-features`, `cargo doc --no-deps --no-default-features`. dbt E2E and pinned consumer checks not applicable (no protocol/consumer change); state so in evidence.

### Plan corrections (review fix rounds)

- `reviewed_commit_role` is `reviewed_tree_commit` (6ef6f50 is the reviewed `main` tree), not `semantic_implementation_commit`.
- S042's pinned native terminal is the ordered terminal `[4,1,1,null,2,3]`; the earlier "unsorted" wording was wrong.
- The TASK-200 test keeps the exact `approved.len() == 572` snapshot and reconciles against `signoff.required_dialect_cells`, not a hardcoded `approved >= 481`.
- The TASK-201 test uses the shared `common/dialects.rs` canonical-dialect helper instead of a local copy.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Agent-generated 2026-12-05: planner refined the ticket. No acceptance criteria were added (existing #1-#5 kept verbatim); the Description was not rewritten. Added the `## Agent plan (2026-12-05)` Implementation Plan section with the 7-case expected outcomes, freeze/ledger/test/signoff/manifest file list, adopted answers to every open question, and the TDD order and check commands.

Agent-generated 2026-12-05 (fix round after review):
- Fixed: the TASK-200 fix-round note wrongly said 91 promoted records; the TASK-200 file was restored from origin/main and only the five verified criteria were re-checked with the backlog CLI, so no wrong count remains.
- Fixed: `reviewed_commit_role` is now `reviewed_tree_commit`; 6ef6f50 is the reviewed `main` tree, not a src-changing implementation commit.
- Fixed: tests/task_200_scalar_certification.rs now reconciles approved + awaiting against the canonical `signoff.required_dialect_cells` instead of the hardcoded 2119.
- Fixed: every cited implementation span now must contain a registered semantic anchor token, so the refs prove the claimed law rather than only in-bounds line numbers.
- Rejected with evidence: the TASK-200 section-order change is unavoidable because board edits must use the backlog tools, and the tools relocate the AC block ahead of custom sections. Content is preserved; only the AC location and checkbox state differ from origin/main, and the Done-child guard passes.

Agent-generated 2026-12-05: PR opened https://github.com/phdah/sql-semantic-protocol/pull/216 (branch ralph/TASK-201-certify-remaining-scalar-environment-structural-type-cells, head 7440845). Checks: make check recipe with CHECK_MIN_FREE_KIB=0 exit 0 (plain make check only trips the 30 GiB sandbox disk guard); strict no-default clippy exit 0; cargo test --no-default-features exit 0; cargo doc --no-deps --no-default-features exit 0 (4 pre-existing warnings); focused task_201 4 passed, task_192_adapter_parity 7 passed, task_200 4 passed, task_180_independent_dialect_gate 8 passed, task_180_remaining_source_reviews 4 passed, backlog_queue_contracts 1 passed. Standards review CHANGES_REQUESTED, all findings fixed in 7440845 (correct TASK-200 note count, reviewed_tree_commit role, canonical signoff total, semantic anchor proof; section-order finding rejected because board edits must use the backlog tools). Spec review APPROVED with two non-blocking wording/coverage observations recorded in the PR body. Signoff: 91 promoted, 481 -> 572 approved, 1638 -> 1547 awaiting = 2119. TASK-180/88/91 release flags remain false. No src/ change; dbt E2E and pinned consumer checks not applicable.

Agent-generated 2026-12-05 (fix round after review, head e51f95e): resolved the changes-requested findings. (1) All 13 S042 cells in docs/task-201-independent-semantic-review.json and docs/task-180-final-signoff-evidence.json now say "ordered terminal"; the test comment matches; no S042 "unsorted" claim remains. (2) The ledger test now resolves every evidence_ref (path::test must name a real test fn, path#anchor must appear in the file, bare paths must exist), and the adapter-parity ref was removed from the 13 S179 cells because that test skips unrepresentable S179. (3) tests/task_200_scalar_certification.rs restored the exact `approved.len() == 572` snapshot. (4) S038 now asserts exactly one `unsupported_expression` diagnostic; the 13 canonical dialects derive from common::DIALECTS minus the postgres alias; exactly 338 prior approvals are checked unique, disjoint and unpromoted. The other duplicated helpers were not moved into tests/common/mod.rs: that module is compiled into every integration-test binary declaring `mod common;`, so a helper used by one test becomes dead_code in the others and fails `clippy -D warnings`. (5) Signoff flags task180_signed_off/parent88_signed_off/release91_approved remain false and manifest stays 91 promoted / 572 approved / 1547 awaiting.

Agent-generated 2026-12-05: PR #216 (https://github.com/phdah/sql-semantic-protocol/pull/216) updated on branch ralph/TASK-201-certify-remaining-scalar-environment-structural-type-cells. Fix-round checks: cargo fmt clean; cargo clippy --all-targets --no-default-features -- -D warnings exit 0; cargo test --no-default-features exit 0 (486 test groups, 0 failed); cargo doc --no-deps --no-default-features builds (4 pre-existing warnings in src/constructive/types.rs, unchanged); focused task_201 4 passed, task_200 4 passed, task_192_adapter_parity 5 passed no-default and 7 passed default (ODCS branch). Plain `make check` is blocked only by the sandbox libduckdb TLS download and the 30 GiB disk guard; the equivalent recipe passes with the image's read-only DuckDB 1.5.6 artifact. TASK-201 marked Done with AC #1-#5 checked per the reviewer's pre-merge requirement.

Agent-generated 2026-12-05 (fix round after review, head ee42b7a): resolved the 2 required findings from the second changes-requested review. (1) tests/task_201_environment_structural_certification.rs now includes `#[path = "common/dialects.rs"] mod dialects;` and both assertions use `dialects::canonical_dialects().collect()`; the local duplicate is gone. (2) The ticket plan lines were corrected to `reviewed_tree_commit`, the ordered S042 terminal [4,1,1,null,2,3], and the exact `approved.len() == 572` snapshot reconciled against `signoff.required_dialect_cells`, so the plan no longer contradicts the evidence. Checks on ee42b7a: cargo fmt --check exit 0; cargo clippy --all-targets --no-default-features -- -D warnings exit 0; cargo test --no-default-features exit 0; cargo doc --no-deps --no-default-features exit 0 (4 pre-existing warnings); make check CHECK_MIN_FREE_KIB=0 with the image DuckDB 1.5.6 artifact exit 0 (plain make check stops only at the 30 GiB sandbox disk guard); focused task_201 4 passed, task_200 4 passed, task_192_adapter_parity 5 passed. No test weakened or skipped; no src/ change; TASK-180/88/91 release flags remain false.

Merged via PR #216 (squash) after reviewer merge gate: Standards APPROVED, Spec APPROVED, checks PASS on head 7b0783b.
<!-- SECTION:NOTES:END -->

## Bounded fixture IDs and evidence gates

- fixture IDs: `88-C201-P`, `88-C201-N`; reuse the exact original stable IDs and independently owned oracles from `docs/task-180-pending-review-task-192.json`.
- Freeze: `docs/task-180-acceptance-freeze.json` and `docs/task-180-scope-split.json` (for vendor laws also `docs/task-179-variant-matrix-v2.json`); register the task-specific executable assertions in `docs/coverage-manifest.json` before semantic changes.
- DuckDB full source and terminal bags, strongest typed domains/NULL/inclusivity, whole-bag multiplicity and positive/NOT TRUE or Impossible proof, with explicit Residual only when sound and justified.

## Handoff

`docs/task-180-independent-review-handoff.md` and the existing independent release guard remain binding; TASK-199 closes only after every split child is Done and merged and the full original matrix is independently signed off.
