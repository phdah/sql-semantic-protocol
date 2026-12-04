---
id: TASK-215
title: Revalidate vendor session laws batch three
status: To Do
assignee: []
created_date: '2026-12-03'
updated_date: '2026-12-03'
labels: []
milestone: m-3
dependencies:
  - TASK-214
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
Independently revalidate already recorded bounded vendor/session dispositions allocated from TASK-180. This is a TASK-88 release-blocking child, not a new SQL inventory. No parent-child dependency cycle. Exact scope: `88-C179-025`, `88-C179-026`, `88-C179-027`, `88-C179-028`, `88-C179-029`, `88-C179-030`, `88-C179-031`, `88-C179-032`, `88-C179-033`, `88-C179-034`, `88-C179-035`, `88-C179-036`, `88-C179-037` × 13 dialects = **169 cells**.
<!-- SECTION:DESCRIPTION:END -->

## Bounded fixture IDs and evidence gates

- fixture IDs: `88-C215-P`, `88-C215-N`; reuse the exact original stable IDs and independently owned oracles from `docs/task-180-vendor-residual-decisions.json`.
- Freeze: `docs/task-180-acceptance-freeze.json` and `docs/task-180-scope-split.json` (for vendor laws also `docs/task-179-variant-matrix-v2.json`); register the task-specific executable assertions in `docs/coverage-manifest.json` before semantic changes.
- DuckDB controls do not certify another engine; record engine/version/session/catalog and full source/terminal/rejected bags if claiming native execution. Otherwise justify explicit Residual, preserving any mandatory implementation blockers.

## Acceptance Criteria

<!-- AC:BEGIN -->
- [ ] #1 Freeze the exact 169 owned identities and fixture/oracle mappings; no additions or omissions relative to the scope registry.
- [ ] #2 Independently inspect actual operator implementation, typed domain and physical proof for every owned cell; fix missing mandatory semantics and demonstrate strongest sound outcomes. Check each existing conditional's actual engine/session assumptions; no vendor execution claim without attestation.
- [ ] #3 Execute public API and independent DuckDB source/terminal and rejected/Impossible controls where executable; include NULL/duplicate/counterexample and explicit boundary tests as relevant.
- [ ] #4 Reconcile all 13 dialects, authoritative SQL/dbt/ODCS parity where representable and named vendor/session or parser exceptions. Revalidate only owned records in vendor_boundary_review.approved_dispositions; preserve bounded residuals only when justified.
- [ ] #5 Obtain independent review and passing exact-head implementation CI (fmt, strict Clippy, Rust default/no-default tests/docs, dbt E2E, relevant schema/golden and pinned consumer checks where applicable). Record per-cell evidence and unresolved mandatory blockers; mark Done only if all owned obligations pass. Leave the historical TASK-180 global release flags false until TASK-199 closes.
<!-- AC:END -->

## Handoff

`docs/task-180-independent-review-handoff.md` and the existing independent release guard remain binding; TASK-199 closes only after every split child is Done and merged and the full original matrix is independently signed off.
