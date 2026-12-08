---
id: TASK-204
title: Certify first set multiset cell batch
status: In Progress
assignee: []
created_date: '2026-12-03'
updated_date: '2026-12-08 13:28'
labels:
  - in-review
milestone: m-3
dependencies:
  - TASK-203
references:
  - TASK-88
  - TASK-180
  - TASK-199
  - TASK-66
  - docs/task-204-acceptance-freeze.json
  - docs/task-194-acceptance-freeze.json
  - docs/task-194-independent-semantic-review.json
  - docs/task-194-independent-bag-review.json
  - docs/task-180-acceptance-freeze.json
  - docs/task-180-scope-split.json
  - docs/task-197-acceptance-ledger-v2.json
  - tests/task_204_acceptance_freeze.rs
  - TASK-204.1
  - 'https://github.com/phdah/sql-semantic-protocol/pull/219'
modified_files:
  - docs/task-204-acceptance-freeze.json
  - tests/task_204_acceptance_freeze.rs
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Independently certify and, where required, implement the outstanding original mandatory semantic cells allocated from TASK-180. This is a TASK-88 release-blocking child, not a new SQL inventory. No parent-child dependency cycle. Exact scope: `88-C177-S066`, `88-C177-S067`, `88-C177-S068`, `88-C177-S069`, `88-C177-S070`, `88-C177-S071`, `88-C177-S072`, `88-C177-S073`, `88-C177-S074`, `88-C177-S075`, `88-C177-S076` × 13 dialects = **143 cells**.
<!-- SECTION:DESCRIPTION:END -->

## Bounded fixture IDs and evidence gates

- fixture IDs: `88-C204-P`, `88-C204-N`; reuse the exact original stable IDs and independently owned oracles from `docs/task-180-pending-review-task-194.json`.
- Freeze: `docs/task-180-acceptance-freeze.json` and `docs/task-180-scope-split.json` (for vendor laws also `docs/task-179-variant-matrix-v2.json`); register the task-specific executable assertions in `docs/coverage-manifest.json` before semantic changes.
- DuckDB full source and terminal bags, strongest typed domains/NULL/inclusivity, whole-bag multiplicity and positive/NOT TRUE or Impossible proof, with explicit Residual only when sound and justified.

## Acceptance Criteria

<!-- AC:BEGIN -->
- [ ] #1 Freeze the exact 143 owned identities and fixture/oracle mappings; no additions or omissions relative to the scope registry.
- [ ] #2 Independently inspect actual operator implementation, typed domain and physical proof for every owned cell; fix missing mandatory semantics and demonstrate strongest sound outcomes. Do not treat candidate status, parser success, copied oracle refs or lack of implementation as proof.
- [ ] #3 Execute public API and independent DuckDB source/terminal and rejected/Impossible controls where executable; include NULL/duplicate/counterexample and explicit boundary tests as relevant.
- [ ] #4 Reconcile all 13 dialects, authoritative SQL/dbt/ODCS parity where representable and named vendor/session or parser exceptions. Promote only individually verified owned cells into approved_cells[] in docs/task-180-final-signoff-evidence.json; update actual manifest counts. Preserve prior approvals and reject cross-case substitutions.
- [ ] #5 Obtain independent review and passing exact-head implementation CI (fmt, strict Clippy, Rust default/no-default tests/docs, dbt E2E, relevant schema/golden and pinned consumer checks where applicable). Record per-cell evidence and unresolved mandatory blockers; mark Done only if all owned obligations pass. Leave the historical TASK-180 global release flags false until TASK-199 closes.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## TASK-204 child execution queue

1. TASK-204.1 freezes the master 143-cell inventory and contract test; complete review and merge this bounded prerequisite before certification starts.
2. TASK-204.2 certifies UNION ALL cases S066-S069 (52 cells) using docs/task-204-union-all-acceptance-freeze.json.
3. TASK-204.3 certifies UNION DISTINCT cases S070-S073 (52 cells) using docs/task-204-union-distinct-acceptance-freeze.json; it depends on TASK-204.2 being Done and merged.
4. TASK-204.4 certifies INTERSECT cases S074-S076 (39 cells) using docs/task-204-intersect-acceptance-freeze.json; it depends on TASK-204.3 being Done and merged.
5. TASK-204.5 verifies the complete per-cell evidence, independent review and exact-head CI across all three certification children; it depends on TASK-204.4 being Done and merged.

Ownership of original criteria: #1 TASK-204.1; #2-#4 TASK-204.2 through TASK-204.4 for their exact case slices; #5 each certification child for its own independent review/CI plus TASK-204.5 for aggregate closure. Keep TASK-204 active with stable identity and preserve its original criteria until all closure requirements are independently verified. TASK-180 global release flags remain false until TASK-199 closes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Restarted TASK-204 prerequisite work after Ralph safely blocked because no task-specific finite acceptance freeze exists. The TASK-180/TASK-194 artifacts contain authoritative source fixtures, bags, dialect classifications, and review references; the new TASK-204 artifact must freeze those inputs without treating prior candidate review as TASK-204 certification.

Acceptance freeze prepared from the authoritative TASK-180 scope split and TASK-194/197 records: 11 fixed cases × 13 dialects = 143 cells, with typed unbounded INTEGER output domains, complete source and terminal bags, non-emitted candidates, Impossible controls, adapter references, non-claims, five original-AC mappings, and a 3-family split proposal. Freeze test added; validation is in progress. This inventory freezes expected scope and outcomes only; it is not TASK-204 implementation certification.

Acceptance-freeze preparation is separately tracked as child TASK-204.1 so its bounded outcome can be independently reviewed. TASK-204 remains the certification umbrella; its remaining criteria require bounded certification children after the freeze child merges.

Replaced generic family owners with named bounded child tasks and explicit serial dependencies after independent review found the generic mapping insufficient. No original TASK-204 acceptance criterion was changed or checked.

Fix round addressed reviewer findings: added assertions for the explicit five-criterion child ownership mapping and serial dependency graph; the existing exact 143 identities and non-overlapping child partition checks remain. Removed unrelated .cargo/config.toml parallelism change, restoring jobs = 4. Tester PASS on exact fix commit: make check exit 0; no-default Clippy exit 0; no-default tests exit 0; no-default docs exit 0. Docs emitted four unresolved-link warnings in unchanged src/constructive/types.rs. Standards and Spec reviewers approved current HEAD.

PR #219 rework published at https://github.com/phdah/sql-semantic-protocol/pull/219. Fix 1c096af separates adapter default-deny policy assertions into their own focused test; the existing contract test directly asserts five child ownership mappings and the exact serial dependency graph. Fix f5d6d63 updates TASK-204.5 AC #3 to assign actual manifest-count updates and verification to the sign-off child, addressing the Spec review finding. Standards reviewer approved; Spec finding was addressed in the fix round, with no repeat review per loop procedure. Tester PASS on updated exact head: make check exit 0; no-default Clippy exit 0; no-default tests exit 0; no-default docs exit 0; git diff --check exit 0. Docs emitted four unresolved-link warnings in unchanged src/constructive/types.rs.

Fix-round independent tester verification of PR #219 exact head: configured make check, no-default strict Clippy, no-default tests, no-default docs, and focused `cargo test --test task_204_acceptance_freeze` all exited 0; focused test passed 8 tests. Docs emitted four unresolved-link warnings in unchanged `src/constructive/types.rs`. Review findings remain addressed in the PR diff.
<!-- SECTION:NOTES:END -->

## Handoff

`docs/task-180-independent-review-handoff.md` and the existing independent release guard remain binding; TASK-199 closes only after every split child is Done and merged and the full original matrix is independently signed off.
