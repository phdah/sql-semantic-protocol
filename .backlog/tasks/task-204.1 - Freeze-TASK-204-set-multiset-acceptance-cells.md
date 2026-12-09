---
id: TASK-204.1
title: Freeze TASK-204 set-multiset acceptance cells
status: In Progress
assignee: []
created_date: '2026-12-06T20:57:00Z'
updated_date: '2026-12-09 08:01'
labels:
  - in-review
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
  - TASK-204.2
  - TASK-204.3
  - TASK-204.4
  - TASK-204.5
documentation:
  - docs/backlog-acceptance-contracts.md
modified_files:
  - docs/task-204-acceptance-freeze.json
  - docs/task-204-union-all-acceptance-freeze.json
  - docs/task-204-union-distinct-acceptance-freeze.json
  - docs/task-204-intersect-acceptance-freeze.json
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
- [ ] #4 Record case-specific direct-SQL, dbt manifest/catalog, and ODCS evidence paths and fact scopes, every dialect's parser/canonical classification, and explicit boundaries. TASK-197 is prior source-fact context only; authoritative dbt catalog.json evidence is unattested until tested. Apply default-deny: missing or unequal adapter evidence is unknown/unsupported and blocks promotion; do not infer parity from another source, dialect, or prior status.
- [ ] #5 Map all five original TASK-204 criteria to the named children TASK-204.1 through TASK-204.5, with exact family/cell ownership and dependencies; provide a finite per-child case/dialect freeze for TASK-204.2, TASK-204.3, and TASK-204.4. This task freezes scope only and does not claim certification; implementation, oracles, adapter promotion, independent review and CI remain owed by the named children.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Validate the existing TASK-204 freeze against TASK-180's immutable scope registry and TASK-194/197's source, bag, and adapter records; do not treat these prior records as TASK-204 certification.
2. Run the focused contract test for all 11 cases × 13 dialects, plus formatting, diff, and JSON checks.
3. Keep the parent TASK-204 active with stable identity and preserve its original five acceptance criteria; record this child as the owner of the finite freeze and test only.
4. Submit the freeze artifact and test under this bounded child task for independent review and required CI. Do not mark the parent criteria for semantic certification complete.

## Agent plan (2026-12-08)
1. Preserve all frozen JSON contract assertions and existing acceptance criteria.
2. Add a separate integration test using the public `analyze_sql` and `dialect_from_name` APIs on a representative frozen set-operation case; assert stable output columns and set-operation structure without claiming certification of all cells.
3. Run the focused contract test and every configured check to completion on PR #219, recording each command, exit status, and result.
4. Keep TASK-204 active and unchanged; this child remains inventory-only.

## Agent plan (2026-12-09)
1. Run the focused contract test for criteria #1-#5, including exact child ownership, case IDs, and dependencies: `cargo test --test task_204_acceptance_freeze`.
2. Run the configured full check: `make check`. If either check fails, fix the narrow cause and rerun the failing check and `make check`.
3. Confirm the final diff is clean with `git diff --check`; report each command and exit status.

TDD seams: `tests/task_204_acceptance_freeze.rs::task_204_freeze_assigns_acceptance_criteria_and_dependencies` verifies exact child requirements, owners, case IDs, and dependencies. Commands: focused test, `make check`, and `git diff --check`.

Assumptions: intended child IDs include `88-C177-`; recovery is verification-focused and preserves scope. If the prior DuckDB `UnknownIssuer` recurs, distinguish environment failure from test assertion failure.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
This child was created to give the already-prepared freeze-only change an accurate bounded task scope after the reviewer correctly blocked submitting it as completion of TASK-204. The freeze is a preimplementation inventory, not semantic certification.

Named certification ownership is now frozen to TASK-204.2 (UNION ALL S066-S069, 52 cells), TASK-204.3 (UNION DISTINCT S070-S073, 52 cells), TASK-204.4 (INTERSECT S074-S076, 39 cells), and TASK-204.5 (aggregate closure). Each certification child has its own finite 13-dialect slice artifact; execution is serial through dependencies beginning at TASK-204.1.

Resolved independent review feedback by recording the exact SQL/dbt/ODCS source-fact scope and evidence paths per case; carried forward prior adapter evidence as historical context only, explicitly marked TASK-204 reconciliation pending, and added a tested default-deny rule that missing or unequal adapter facts remain unknown/unsupported and block promotion. Child freezes now include source setup and full source bags rather than relying on the master artifact.

Made adapter applicability source-specific: direct SQL DDL, dbt manifest and catalog.json responsibilities, and ODCS metadata are recorded separately. The existing referenced adapter test supplies manifest source columns but no catalog.json, so dbt catalog evidence is explicitly unattested and blocks dbt-type promotion until tested; no cross-adapter inference is allowed.

Resolved the Standards review finding by adding direct exact-set and uniqueness assertions for case IDs, every case's 13 dialect IDs, stable case/dialect cell identities, and non-overlapping child case partitions; the focused contract test passes.

Agent-generated 2026-12-08: recorded planner assumptions and adopted the recommendation to keep the JSON contract test and add a separate public-API assertion; no acceptance criteria or description were changed. Added an Agent plan (2026-12-08) section.

Fix round 1 review response: added `representative_frozen_union_all_uses_public_analysis_api` in `tests/task_204_acceptance_freeze.rs`. It calls the public dialect resolver and `analyze_sql`, then asserts the output column and UNION ALL structure; this is representative API coverage, not certification of the 143 cells.

Check evidence from coder round 1: configured `make check` exit 0; `cargo clippy --all-targets --no-default-features -- -D warnings` exit 0; `cargo test --no-default-features` exit 0; `cargo doc --no-deps --no-default-features` exit 0; focused `cargo test --test task_204_acceptance_freeze` exit 0; `git diff --check` exit 0. The doc run emitted four pre-existing unresolved-link warnings in unchanged `src/constructive/types.rs`. Initial `make check` attempt exited 2 due formatting; formatting was fixed and rerun successfully. Initial focused test exited 101 during DuckDB setup with `UnknownIssuer`; rerunning with the configured `NO_PROXY` environment passed.

Review-fix round 2: Standards reviewer requested focused tests instead of one large contract test; split it into focused scope/cell, source-bag/domain, dialect-classification, child-partition, ownership/dependency, and adapter-evidence tests without removing assertions. Spec reviewer approved. Coder checks: `make check` exit 0; `cargo test --test task_204_acceptance_freeze` exit 0 (7 tests); `git diff --check` exit 0. Independent tester round 2: configured `make check` exit 0; no-default Clippy exit 0; no-default tests exit 0; no-default docs exit 0; focused test exit 0 (7 tests); `git diff --check` exit 0. Docs emitted four pre-existing unresolved-link warnings in unchanged `src/constructive/types.rs`. Reviewer is not rerun per one-review workflow.

PR #219: https://github.com/phdah/sql-semantic-protocol/pull/219. Independent Standards review requested test separation and the fix round split the contract checks into seven focused tests; Spec approved. Exact-head tester PASS on round 2: configured `make check`, no-default Clippy, no-default tests, no-default docs, focused contract test (7 tests), and `git diff --check` all exited 0. No ticket criteria are marked complete; parent TASK-204 remains active.

Recovery gap: make check completed with exit 2 because `task_204_freeze_assigns_acceptance_criteria_and_dependencies` expected case IDs without the `88-C177-` prefix. The coder corrected the IDs but had not verified the correction. Recovery plan: rerun the focused test, configured checks, and diff check; fix any narrow failures and rerun as needed.

Recovery verification on PR #219: fixed child criterion requirement and cell ownership assertions plus case IDs. Coder focused test passed (8 tests); configured make check, no-default Clippy, no-default tests, no-default docs, and git diff --check all passed. Independent tester confirmed exact HEAD 699f8274f44a342ee0ecdcbcf5bbd3747def455c: focused test (8), configured make check, no-default Clippy, no-default tests, no-default docs, and git diff --check all exited 0. Docs emitted four existing unresolved-link warnings in unchanged src/constructive/types.rs. No failures or skips.
<!-- SECTION:NOTES:END -->
