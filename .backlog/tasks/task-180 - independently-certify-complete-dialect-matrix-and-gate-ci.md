---
id: TASK-180
title: Independently certify complete dialect matrix and gate CI
status: Done
assignee: []
created_date: '2026-10-17'
updated_date: '2026-12-04'
labels: []
milestone: m-3
dependencies:
  - TASK-191
references:
  - TASK-88
  - TASK-199
  - TASK-66
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Land PR #206's existing bounded implementation and evidence infrastructure without certifying the entire release matrix. Maintainer-requested scope split; TASK-199 inherits the original TASK-180 AC #2/#5 and final release gate. No production behavior is removed, no candidate promoted, and no release flag is enabled.
<!-- SECTION:DESCRIPTION:END -->

## Bounded fixture IDs and evidence gates

- fixture IDs: `88-C180-P`, `88-C180-N`; reuse immutable 163-case/13-dialect acceptance freeze.
- DuckDB source/terminal differential evidence and explicit Residual/Impossible boundaries; SQL/dbt/ODCS evidence as available.
- Scope and exact follow-up cell ownership: [scope split](../../docs/task-180-scope-split.json); linked from `docs/coverage-manifest.json`.

## Acceptance Criteria

<!-- AC:BEGIN -->
- [x] #1 Freeze and reconcile all 2,119 original identities, preserving immutable original source SQL, owner/adapter references and complete candidate coverage without asserting final certification.
- [x] #2 Land the source-typed S220 SET DEFAULT canonical schema transition and future omitted-column default, including supported literal types, raw untyped Unsupported behavior, public wire schema, documentation and tests; preserve all other explicit semantic gaps.
- [x] #3 Land executable public-API/native DuckDB differential fixtures and fail-closed regression gates covering the bounded evidence, including NULL, duplicates, negative and impossible paths.
- [x] #4 Preserve 13-dialect and representable adapter checks, all 338 existing approvals, 1,781 outstanding original cells and 481 bounded vendor dispositions without native vendor claims. Allocate all outstanding cells to smaller tasks; TASK-199, TASK-88 and TASK-91 remain blocked.
- [x] #5 Record successful bounded implementation CI at `13861619c025d2bafeb1f351ec3d1d8c201cef40` ([CI](https://github.com/phdah/sql-semantic-protocol/actions/runs/47193938753)) and the existing independent review of original AC #1/#3/#4 plus builder standards fix round. Require fresh passing repository CI before the maintainer manually merges this bounded PR; full exact-head pinned consumer/release certification belongs to TASK-199, not this bounded preparation.
<!-- AC:END -->

## Implementation Notes

The prior Ralph review found original AC #1/#3/#4 met and AC #2/#5 incomplete; the builder fixed the reported standards findings. The implementation head passed repository CI. The split changes backlog ownership and queue-contract tests; three equivalent Boolean simplifications address Rust 1.95 strict Clippy without changing semantic behavior or the proof ledger. The maintainer explicitly authorizes bounded scope and manual merge after passing CI; a new Ralph approval is not a condition of this PR. Independent final semantic certification remains mandatory in the follow-up tasks. The breaking public enum/wire change remains declared on PR #206. No release signoff is implied.

## Ralph delivery identity

PR #206 retains its original TASK-180 assignment and branch. This bounded delivery is Done; the original broad AC #2/#5 and independent final signoff are transferred without waiver to [TASK-199](task-199%20-%20independently-sign-off-final-dialect-release-gate.md), after TASK-200..215. The existing `task180_signed_off` ledger flag is the **historical full-matrix gate**, not this bounded ticket's lifecycle status. It remains false until TASK-199 passes. The original task description, acceptance criteria and historical notes are preserved in TASK-199.

## Maintainer merge policy (2026-12-04)

Retain the Ralph PR label and TASK-180 delivery identity. The old blocked review concerns superseded scope, not the current delivery. Merge manually after normal repository checks pass; do not require a new Ralph review of this scope split. TASK-200..215 and TASK-199 retain all remaining work and independent review requirements. The active schema digest checks introduced on main by TASK-84/85 are reconciled to the intentional typed SET DEFAULT change, with prior digest retained and no test weakened.
