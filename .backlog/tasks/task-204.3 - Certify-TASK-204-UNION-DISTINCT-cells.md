---
id: TASK-204.3
title: Certify TASK-204 UNION DISTINCT cells
status: To Do
assignee: []
created_date: '2026-12-06T21:08:00Z'
updated_date: '2026-12-06T21:36:00Z'
labels: []
milestone: m-3
dependencies:
  - TASK-204.2
references:
  - TASK-204.2
  - TASK-180
  - TASK-194
  - TASK-197
  - docs/task-204-acceptance-freeze.json
  - docs/task-204-union-distinct-acceptance-freeze.json
documentation:
  - docs/backlog-acceptance-contracts.md
parent_task_id: TASK-204
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Own the bounded UNION DISTINCT slice of TASK-204: cases 88-C177-S070 through S073 across all 13 exposed dialects (52 cells). The TASK-204 master freeze is expected-outcome evidence only; this task must independently certify actual implementation semantics and applicable source adapters.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Own exactly cases 88-C177-S070 through 88-C177-S073 across all 13 named dialects, exactly 52 unique cells; use this task's finite acceptance freeze and make no substitutions.
- [ ] #2 Independently inspect the actual UNION DISTINCT implementation and public typed outcomes for every owned cell; verify the strongest sound value domains and physical proof, and correct missing mandatory semantics.
- [ ] #3 Assert public API outcome domains and execute the independent DuckDB source and terminal bag oracles and each frozen Impossible control; cover NULL equality, duplicates, counterexamples and parser/session boundaries.
- [ ] #4 Reconcile all 13 dialect classifications and the case-specific direct-SQL, dbt manifest/catalog, and ODCS source facts; test authoritative dbt catalog.json evidence before promoting dbt type parity. Missing or unequal evidence remains unknown/unsupported and blocks promotion; do not infer parity from another adapter or dialect.
- [ ] #5 Obtain independent review and passing exact-head required implementation CI; record per-cell review/oracle evidence and leave TASK-180 global release flags false until TASK-199 closes.
<!-- AC:END -->
