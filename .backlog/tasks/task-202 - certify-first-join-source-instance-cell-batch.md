---
id: TASK-202
title: Certify first join source-instance cell batch
status: To Do
assignee: []
created_date: '2026-12-03'
updated_date: '2026-12-03'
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

## Bounded fixture IDs and evidence gates

- fixture IDs: `88-C202-P`, `88-C202-N`; reuse the exact original stable IDs and independently owned oracles from `docs/task-180-pending-review-task-193.json`.
- Freeze: `docs/task-180-acceptance-freeze.json` and `docs/task-180-scope-split.json` (for vendor laws also `docs/task-179-variant-matrix-v2.json`); register the task-specific executable assertions in `docs/coverage-manifest.json` before semantic changes.
- DuckDB full source and terminal bags, strongest typed domains/NULL/inclusivity, whole-bag multiplicity and positive/NOT TRUE or Impossible proof, with explicit Residual only when sound and justified.

## Acceptance Criteria

<!-- AC:BEGIN -->
- [ ] #1 Freeze the exact 156 owned identities and fixture/oracle mappings; no additions or omissions relative to the scope registry.
- [ ] #2 Independently inspect actual operator implementation, typed domain and physical proof for every owned cell; fix missing mandatory semantics and demonstrate strongest sound outcomes. Do not treat candidate status, parser success, copied oracle refs or lack of implementation as proof.
- [ ] #3 Execute public API and independent DuckDB source/terminal and rejected/Impossible controls where executable; include NULL/duplicate/counterexample and explicit boundary tests as relevant.
- [ ] #4 Reconcile all 13 dialects, authoritative SQL/dbt/ODCS parity where representable and named vendor/session or parser exceptions. Promote only individually verified owned cells into approved_cells[] in docs/task-180-final-signoff-evidence.json; update actual manifest counts. Preserve prior approvals and reject cross-case substitutions.
- [ ] #5 Obtain independent review and passing exact-head implementation CI (fmt, strict Clippy, Rust default/no-default tests/docs, dbt E2E, relevant schema/golden and pinned consumer checks where applicable). Record per-cell evidence and unresolved mandatory blockers; mark Done only if all owned obligations pass. Leave the historical TASK-180 global release flags false until TASK-199 closes.
<!-- AC:END -->

## Handoff

`docs/task-180-independent-review-handoff.md` and the existing independent release guard remain binding; TASK-199 closes only after every split child is Done and merged and the full original matrix is independently signed off.
