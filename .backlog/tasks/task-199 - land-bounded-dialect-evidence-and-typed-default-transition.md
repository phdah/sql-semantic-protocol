---
id: TASK-199
title: Land bounded dialect evidence and typed default transition
status: Done
assignee: []
created_date: '2026-12-03'
updated_date: '2026-12-03'
labels: []
milestone: m-3
dependencies:
  - TASK-191
references:
  - TASK-88
  - TASK-180
  - TASK-66
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Land PR #206's existing bounded implementation and evidence infrastructure without certifying the entire release matrix. Maintainer-requested scope split; TASK-180 retains its original AC #2/#5 and final release gate. No production behavior is removed, no candidate promoted, and no release flag is enabled.
<!-- SECTION:DESCRIPTION:END -->

## Bounded fixture IDs and evidence gates

- fixture IDs: `88-C199-P`, `88-C199-N`; reuse `88-C180-P/N` and immutable 163-case/13-dialect acceptance freeze.
- DuckDB source/terminal differential evidence and explicit Residual/Impossible boundaries; SQL/dbt/ODCS evidence as available.
- Scope and exact follow-up cell ownership: [scope split](../../docs/task-180-scope-split.json); linked from `docs/coverage-manifest.json`.

## Acceptance Criteria

<!-- AC:BEGIN -->
- [x] #1 Freeze and reconcile all 2,119 original identities, preserving immutable original source SQL, owner/adapter references and complete candidate coverage without asserting final certification.
- [x] #2 Land the source-typed S220 SET DEFAULT canonical schema transition and future omitted-column default, including supported literal types, raw untyped Unsupported behavior, public wire schema, documentation and tests; preserve all other explicit semantic gaps.
- [x] #3 Land executable public-API/native DuckDB differential fixtures and fail-closed regression gates covering the bounded evidence, including NULL, duplicates, negative and impossible paths.
- [x] #4 Preserve 13-dialect and representable adapter checks, all 338 existing approvals, 1,781 outstanding original cells and 481 bounded vendor dispositions without native vendor claims. Allocate all outstanding cells to smaller tasks; TASK-180, TASK-88 and TASK-91 remain blocked.
- [x] #5 Record successful bounded implementation CI at `13861619c025d2bafeb1f351ec3d1d8c201cef40` ([CI](https://github.com/phdah/sql-semantic-protocol/actions/runs/47193938753)) and the existing independent review of original AC #1/#3/#4 plus builder standards fix round. Require fresh CI and review on the scope-split PR before merge; full exact-head pinned consumer/release certification belongs to TASK-180, not this bounded preparation.
<!-- AC:END -->

## Implementation Notes

The prior Ralph review found original AC #1/#3/#4 met and AC #2/#5 incomplete; the builder fixed the reported standards findings. The implementation head passed repository CI. The split changes backlog/ownership only, not the semantic proof ledger. Independent review and CI of this scope split remain normal PR merge gates. The breaking public enum/wire change remains declared on PR #206. No release signoff is implied.
