---
id: TASK-204.1
title: Freeze TASK-204 set-multiset acceptance cells
status: In Progress
assignee: []
created_date: '2026-12-06T20:57:00Z'
updated_date: '2026-12-06T20:59:00Z'
labels: []
milestone: m-3
dependencies: []
references:
  - TASK-180
  - TASK-194
  - TASK-197
  - docs/task-180-scope-split.json
  - docs/task-180-acceptance-freeze.json
  - docs/task-194-acceptance-freeze.json
  - docs/task-194-independent-bag-review.json
  - docs/task-197-acceptance-ledger-v2.json
  - docs/task-204-acceptance-freeze.json
  - tests/task_204_acceptance_freeze.rs
documentation:
  - docs/backlog-acceptance-contracts.md
modified_files:
  - docs/task-204-acceptance-freeze.json
  - tests/task_204_acceptance_freeze.rs
parent_task_id: TASK-204
priority: high
type: task
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-204 spans a 143-cell certification batch, but the Ralph loop requires a bounded, independently reviewable work order for acceptance-freeze preparation before that certification can be partitioned. This child owns only the finite expected-outcome inventory and its contract test; it does not claim semantic implementation certification. TASK-204 remains the stable parent for the remaining implementation and certification obligations.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Freeze exactly TASK-204's 11 original case IDs crossed with all 13 named dialects and verify there are exactly 143 unique cells with no scope substitutions.
- [ ] #2 Record each case's original SQL, output columns/types/nullability and strongest safely proven typed domains; distinguish open-world domains from closed-world execution bags.
- [ ] #3 Record exact source-arm and terminal multisets, non-emitted candidate bags, Impossible controls and oracle references, while marking prior candidate/review evidence as not TASK-204 certification and external vendor-native execution unattested.
- [ ] #4 Record every dialect's original parser/canonical classification and SQL/dbt/ODCS evidence applicability or explicit boundary without asserting unverified adapter parity.
- [ ] #5 Map the five original TASK-204 acceptance criteria to bounded owners; freeze only the acceptance inventory and contract test, leaving implementation, oracle execution, adapter promotion, independent review and CI to their explicitly named certification children.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Validate the existing TASK-204 freeze against TASK-180's immutable scope registry and TASK-194/197's source, bag, and adapter records; do not treat these prior records as TASK-204 certification.
2. Run the focused contract test for all 11 cases × 13 dialects, plus formatting, diff, and JSON checks.
3. Keep the parent TASK-204 active with stable identity and preserve its original five acceptance criteria; record this child as the owner of the finite freeze and test only.
4. Submit the freeze artifact and test under this bounded child task for independent review and required CI. Do not mark the parent criteria for semantic certification complete.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
This child was created to give the already-prepared freeze-only change an accurate bounded task scope after the reviewer correctly blocked submitting it as completion of TASK-204. The freeze is a preimplementation inventory, not semantic certification.
<!-- SECTION:NOTES:END -->
