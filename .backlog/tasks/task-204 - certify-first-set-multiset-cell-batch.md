---
id: TASK-204
title: Certify first set multiset cell batch
status: In Progress
assignee: []
created_date: '2026-12-03'
updated_date: '2026-12-06T20:59:00Z'
labels: []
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
## Acceptance-freeze preparation
1. Derive a TASK-204-owned machine-readable freeze for the exact 11 immutable cases `88-C177-S066` through `88-C177-S076` crossed with all 13 exposed dialects (143 cells), from `docs/task-180-acceptance-freeze.json`, `docs/task-180-scope-split.json`, and the authoritative TASK-194 source/oracle/review records.
2. Record each original SQL, operator law, output column/type/nullability, complete typed source-arm bag and stable row identities, exact terminal multiset, non-emitted candidate multiset, impossible count control, parser/canonical classification, source/terminal execution oracle, SQL/dbt/ODCS parity evidence, and explicit non-claims about vendor-native execution. Distinguish frozen expectations/candidate records from certification evidence to be collected by implementation.
3. Map each of the five original TASK-204 criteria to finite freeze, implementation, native oracle, adapter parity/promotion, and independent review/CI obligations. Record exact task-family partition only after the freeze is validated; never convert the parent to Draft while children refer to TASK-204.
4. Add a focused contract test that checks the artifact's schema/version, exact scope identity set and 143 dialect cells against the authoritative registries, unique IDs, original SQL and evidence references, expected bags/types, per-cell parser classifications, and criterion ownership. Run that focused test and relevant existing TASK-194 checks.
5. Update TASK-204 plan/notes/references and modified-file paths. Commit the freeze and contract test on the TASK-204 branch. Only then clear the local parked stop and rerun Ralph; stop again if the planner cannot create bounded child acceptance criteria covering all five original criteria.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Restarted TASK-204 prerequisite work after Ralph safely blocked because no task-specific finite acceptance freeze exists. The TASK-180/TASK-194 artifacts contain authoritative source fixtures, bags, dialect classifications, and review references; the new TASK-204 artifact must freeze those inputs without treating prior candidate review as TASK-204 certification.

Acceptance freeze prepared from the authoritative TASK-180 scope split and TASK-194/197 records: 11 fixed cases × 13 dialects = 143 cells, with typed unbounded INTEGER output domains, complete source and terminal bags, non-emitted candidates, Impossible controls, adapter references, non-claims, five original-AC mappings, and a 3-family split proposal. Freeze test added; validation is in progress. This inventory freezes expected scope and outcomes only; it is not TASK-204 implementation certification.

Acceptance-freeze preparation is separately tracked as child TASK-204.1 so its bounded outcome can be independently reviewed. TASK-204 remains the certification umbrella; its remaining criteria require bounded certification children after the freeze child merges.
<!-- SECTION:NOTES:END -->

## Handoff

`docs/task-180-independent-review-handoff.md` and the existing independent release guard remain binding; TASK-199 closes only after every split child is Done and merged and the full original matrix is independently signed off.
