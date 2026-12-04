---
id: TASK-85
title: Construct exact final cardinality and distribution targets across DAGs
status: Done
assignee: []
created_date: '2026-10-09'
updated_date: '2026-12-04 02:31'
labels: []
milestone: m-3
dependencies:
  - TASK-67
  - TASK-68
  - TASK-69
  - TASK-71
  - TASK-72
  - TASK-73
  - TASK-74
  - TASK-75
  - TASK-76
  - TASK-79
  - TASK-165
  - TASK-166
  - TASK-167
  - TASK-168
references:
  - TASK-64
  - 'https://github.com/phdah/sql-semantic-protocol/pull/208'
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Current OutcomeWitness provides disconnected recipes for narrow standalone shapes; downstream TASK-30 needs cross-operator, multi-column output goals.

**Release contract:** This task is a blocking prerequisite for the single protocol 3.0.0 release and sql-tdg milestone m-3. Implement canonical, source-independent, typed obligations; do not reparse SQL in the consumer. Preserve strongest safe value domains through composition, and distinguish exact, impossible and residual for positive and negative cases. Arbitrary unsupported behavior must fail closed and appear in the audited capability matrix.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Support requested rows/groups/distincts, full histograms, NULL rates, duplicate frequencies and multi-column correlations across connected terminal transformations.
- [x] #2 Combine join multiplicity, WHERE/QUALIFY, aggregates/HAVING, set ALL/DISTINCT, windows/frames, LIMIT/OFFSET and schema constraints into a whole-physical-source witness.
- [x] #3 Prove feasible, impossible and residual separately; distinguish output cardinality from source row counts and expose stable offending constraints for conflicts.
- [x] #4 Allow shared source assignments and multiple compatible terminal goals with global feasibility rather than independently satisfiable recipes.
- [x] #5 Execute full output histograms and counts across a cross-operator suite; include impossible target and shared-source conflict fixtures.
- [x] #6 Add unit, cross-dialect and differential tests proportional to the feature, including feasible/impossible/NULL/duplicate/residual cases, and update API, protocol JSON schema, docs and relevant adapter paths.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## Agent plan (2026-12-03)

Adopted reading: TASK-85 is a **parent closure** task over already-merged children TASK-165, TASK-166, TASK-167, TASK-168 (their freezes stay authoritative; no reclassification, no reimplementation). Follows the merged TASK-84/PR #207 parent-closure precedent: a parent freeze, parent-owned fixtures at the public API seam, child-inventory reconciliation, an audit, a coverage-manifest parent entry, and `parent_signed_off: false` until fresh PR-head CI and the independent parent review. No production `src/` change, no schema or protocol-version change (2.0.3, schema golden FNV-1a64 `bf72ccc77023590e`). TASK-91 retains independent release approval. TASK-85 is unmarked for groma, so no groma steps.

Adopted answers to the planner's open questions:
1. Q1 A: parent closure over merged children.
2. Q2 A: per-child helper adapters in the parent acceptance test; never rewrite child freezes.
3. Q3 A: no new emitted JSON root or schema change; record the schema golden and shared `PROTOCOL_VERSION`.
4. Q4 A: preserve child conditional cells and disclosed process exceptions, cite child owner and disposition, add parent Residual fixtures for the same boundaries.
5. Q5 A: ten parent fixtures (5 Exact, 3 Impossible, 2 Residual).
6. Q6 A: keep `parent_signed_off: false`, `parent_verification_complete: true`, `release_approved: false`, explicit `remaining_gates`.
7. Q7 A: full per-AC crosswalk, fixture inventory, both child freeze shapes, conditional boundaries, protocol-shape statement, pending signoff.
8. Q8 A: 13-dialect parser-equivalence loop for the parent SELECT fixtures; reconcile child adapter evidence instead of a new parent adapter suite.
9. Q9 A: reuse existing stable gap/reason strings (`PhysicalProofGap`, `PhysicalJointTerminalProof`, `PhysicalSingleTupleProof`, `OutcomeGoalStatus`).
10. Q10 A: no version bump; TASK-91 stays the release gate.
11. Q11 A: add a `docs/protocol.md` parent-closure paragraph and fix stale code-map rows plus a parent row.

### Parent inventory (10 fixtures, 130 parent parser-dialect cells)
- `85-PARENT-SHARED-P` (Exact, AC 1,3,4,5,6): `t(k INTEGER)` source `[1,1,2,NULL]`; two terminals whole 4 rows `{1:2,2:1,NULL:1}` and filtered `WHERE k = 1` 2 rows `{1:2}`; duplicate rows 1; NULL fraction 1/4; non-NULL domain 1..2 inclusive, nullable. Native DuckDB: whole `[1,1,2,NULL]`, filtered `[1,1]`.
- `85-PARENT-SHARED-N` (Impossible, AC 1,3,5,6): same source; filtered `{2:2}` contradicts `WHERE k = 1`; separate `SELECT DISTINCT k` rows 2 with `{1:2}` is `Unsatisfiable` with reason containing `DISTINCT permits at most one row per value, including NULL`.
- `85-PARENT-SHARED-R` (Residual, AC 1,3,4,6): `WHERE opaque(k)`; `WitnessDirection::Residual` reason containing `non_invertible_transformation`; no fabricated source/terminal.
- `85-PARENT-JOIN-P` (Exact, AC 1,2,4,5,6): `l(id,k,v)` rows `(l0,1,10),(l1,1,20),(l2,2,30),(l3,NULL,40)`, `r(id,k,v)` rows `(r0,1,10),(r1,1,20)`; join `GROUP BY l.k HAVING COUNT(*) >= 2` gives one group `(1,4)` over 4 selected of 8 pairs; window `COUNT(*) OVER (PARTITION BY k)` gives `[(1,2),(1,2),(2,1),(NULL,1)]`; typed domains `k 1..2` nullable, `n 4..4`, `copies 1..2`, inclusive; snapshot-order reversal identical.
- `85-PARENT-JOIN-N` (Impossible, AC 2,3,4,5,6): join goal `n {5:1}` contradicts complete shared bags; reason contains `requested terminal count or typed histogram contradicts the complete shared source bags`; no terminal bag.
- `85-PARENT-SET-P` (Exact, AC 1,2,4,5,6): join `HAVING COUNT(*) = 4` plus `UNION ALL` set of 6 rows `v {10:2,20:2,30:1,40:1}`; `v` domain 10..40 inclusive.
- `85-PARENT-TUPLE-P` (Exact, AC 1,2,4,5,6): window tuple histogram `{(1,2):2,(2,1):1,(NULL,1):1}` matches the closed window bag; marginals alone insufficient.
- `85-PARENT-TUPLE-N` (Impossible, AC 1,3,5,6): same marginals, wrong pairs `{(1,1):2,(2,2):1,(NULL,1):1}`; reason contains `requested correlated tuple histogram contradicts the complete terminal bag`.
- `85-PARENT-LIMIT-P` (Exact, AC 1,2,3,5,6): `ORDER BY v LIMIT 3` yields `(1,10),(1,20),(2,30)` with selected `l#0..l#2`, rejected `l#3`; `LIMIT 2 OFFSET 1` yields `(1,20),(2,30)` with selected `l#1,l#2`; wrong tuple `{(1,10):1,(1,30):1}` is Impossible with `requested tuple histogram contradicts the complete page or QUALIFY bag`.
- `85-PARENT-FANOUT-R` (Residual, AC 1,2,3,6): `QUALIFY ROW_NUMBER() OVER (PARTITION BY k ORDER BY v) = 1`; implicit NULL ordering unproved, `PhysicalSingleTupleProof::Residual`; native DuckDB bag diagnostic only; owner TASK-168.

### Child inventory reconciliation
Total 27 child cases, 351 parser cells, 13 canonical dialects (filter the 14-name test list, excluding the `postgres` alias). TASK-165 v3: 8 cases, 7 mandatory/1 conditional, Exact 3/Impossible 4/Residual 1, 104 cells, `.cases` + `.expected.classification` + `.requirement`. TASK-166 v2: 6 cases, 4/2, Exact 2/Impossible 2/Residual 2, 78 cells, `.cases` shape. TASK-167 v2: 6 cases, 5/1, Exact 2/Impossible 3/Residual 1, 78 cells, `.matrix` + `.expected` string + `.requirement`. TASK-168 v2: 7 cases, 6 required/1 conditional, Exact 3/Impossible 2/Residual 2, 91 cells, `.matrix` + `.expectation` + `.required` boolean, fixture ids in `.fixtures`. Parent AC mapping from child `original_parent_ac`: 1 -> 165,166,167,168; 2 -> 167,168; 3 -> 165,166,168; 4 -> 166,167,168; 5,6 -> all four.

### Files to add
1. `docs/task-85-parent-acceptance-freeze.json` (v1, owner TASK-85, kind `parent-independent-closure-verification`, ten fixtures, child_inventory, parent_ac_mapping, protocol_schema_golden, conditional_boundaries, `independent_parent_signoff: false`, `release_gate: "TASK-91 retains independent release approval"`).
2. `tests/task_85_parent_shared.rs`: 13-dialect loop plus native DuckDB bags; shared source two terminals, conflict plus DISTINCT Unsatisfiable, opaque Residual.
3. `tests/task_85_parent_terminals.rs`: join/group/window, impossible join, UNION ALL set, correlated tuple pair and wrong-pair conflict, LIMIT/OFFSET pages, QUALIFY Residual, native DuckDB bags.
4. `tests/task_85_parent_acceptance.rs`: `include_str!` parent freeze, four child freezes, coverage manifest; per-child shape helpers; child case/parser-cell preservation without reclassification; AC mapping; manifest flags; schema golden digest.
5. `docs/task-85-parent-acceptance-audit.md`: scope, merged prerequisites, per-AC crosswalk, parent fixtures, child reconciliation, conditional boundaries plus disclosed child process exceptions, protocol shape, signoff state.

### Files to modify
6. `docs/coverage-manifest.json`: add flat `task_85_parent_cardinality_distribution_acceptance` entry (`parent_verification_complete: true`, `parent_signed_off: false`, `release_approved: false`, nonempty `remaining_gates`); leave child entries and their `parent_signed_off: false` unchanged.
7. `docs/protocol.md`: TASK-85 parent-closure paragraph (child sidecars opt-in; active root and schema unchanged; Residual boundaries; TASK-91 gate).
8. `docs/code-map.md`: refresh stale TASK-166/167/168 rows and add a TASK-85 parent row.

### TDD seams / checks
Public-API integration tests with `include_str!` freeze. Targeted: `cargo test --test task_85_parent_shared`, `--test task_85_parent_terminals`, `--test task_85_parent_acceptance`. Regression: the four child families and `--test task_84_parent_acceptance`. Full: `cargo fmt --check`, `make check`, `cargo clippy --all-targets --no-default-features -- -D warnings`, `cargo test --no-default-features`, `cargo doc --no-deps --no-default-features`, plus all-features clippy/test/doc.

### Risks and boundaries
- If a mandatory parent fixture returns Residual instead of Exact, do not weaken it: record the actual result and stop with a scope finding.
- `PhysicalJointTerminalProof::Impossible` is relative to the supplied complete snapshots; say so in freeze and audit.
- Do not edit child freezes; parent reconciliation must fail on drift.
- Do not update the schema golden to match an accidental change; if the digest differs from `bf72ccc77023590e`, investigate first.
- Native DuckDB artifacts only as already present; never install or download.
- No migrations, auth, secrets, `.env` or deletions; no path-rule stop.

## Agent plan (2026-12-04 fix round 2)

Superseding counts only; the original plan above stays verbatim. The parent freeze now records **twelve** fixtures (**7 Exact, 3 Impossible, 2 Residual**) and **156** parent parser cells (twelve fixtures times thirteen canonical dialects). Two fixtures were added in this fix round:

- `85-PARENT-SET-D` (Exact, AC 1,2,4,5,6): the same JOIN and two complete source bags with `SELECT v FROM l UNION SELECT v FROM r`; UNION DISTINCT deduplicates to four rows `{10:1,20:1,30:1,40:1}` over the same assignment, domain 10..40 without NULL, source order reversed.
- `85-PARENT-SCHEMA-P` (Exact, AC 2,3,5,6): the JOIN/window witness with an enforced NOT NULL on `l.v` supplied through the public constraint enrichment API; the conforming snapshot stays Exact and a snapshot with `l3.v = NULL` is Impossible with `enforced NOT NULL violated`.

CHECK, UNIQUE and FOREIGN KEY families on a multi-source whole-source witness remain an explicit conditional boundary owned by the physical-realization constraint owner and the TASK-91 release gate; no claim is made about them. The coverage-manifest `child_adapter_dialect_oracles_verified` flag is now derived from each child freeze's authoritative adapter records and asserted against the derivation, not asserted as a constant.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Agent-generated 2026-12-03: planner returned STATUS DONE. Recorded the parent-closure reading over merged TASK-165..168, all eleven questions with recommended answers, the ten-fixture parent inventory, the 27-case/351-cell child reconciliation for both freeze shapes, files to add/modify, TDD seams, checks, and risks. This run added no acceptance criteria and wrote no description (the ticket already has both); the new `## Agent plan (2026-12-03)` section was appended because the Implementation Plan field was empty. No migrations, auth, secrets, `.env` files or deletions; no path-guard stop. groma: unmarked.

Agent-generated 2026-12-04: parent closure implemented and published as PR #208 (https://github.com/phdah/sql-semantic-protocol/pull/208). Added `docs/task-85-parent-acceptance-freeze.json` (v1, ten parent fixtures 5 Exact/3 Impossible/2 Residual, 130 parent parser cells, 27 child cases/351 child parser cells from TASK-165..168 without reclassification, schema golden FNV-1a64 bf72ccc77023590e for 2.0.3), `tests/task_85_parent_shared.rs` (6), `tests/task_85_parent_terminals.rs` (10), `tests/task_85_parent_acceptance.rs` (3), `tests/common/dialects.rs` and `tests/common/hash.rs`, `docs/task-85-parent-acceptance-audit.md`, a coverage-manifest parent entry (`parent_verification_complete: true`, `parent_signed_off: false`, `release_approved: false`), and docs/protocol.md plus docs/code-map.md updates. No src/, schema/, dependency or child-freeze change. Plan corrections recorded: TUPLE-N wrong pairs preserve both marginals; FANOUT-R actual Residual reason is `rank query has no supported ranking function`; JOIN-P copies histogram `{1:2,2:2}`. Review: Spec APPROVED; Standards CHANGES_REQUESTED on six findings (AC #4 snapshot-reversal over-claim, AC #1 typed-domain over-claim, hand-duplicated fixture data, parser-cell shape assumption, reason-owner attribution, duplicated helpers) and all six plus the four Spec non-blocking notes were fixed in c2cbee6. Tester round 2 on c2cbee6: make check 0, fmt 0, clippy no-default and all-features 0, cargo test 0 (2312 passed), cargo test --no-default-features 0 (2205 passed), docs 0 (4 pre-existing warnings), parent targets 6+10+3 pass, regression 4+6+6+11+4 pass. Parent signoff stays pending fresh PR-head CI and the independent parent review; AC remain unchecked and status In Progress by design. TASK-91 retains release approval. groma: unmarked.

Agent-generated 2026-12-04 review fix round 1 (PR #208): fixed the four blocking findings. F1: `tests/task_84_parent_acceptance.rs` now declares `tests/common/hash.rs` with `#[path = "common/hash.rs"] mod hash;` and calls `hash::fnv1a64`; the duplicate local helper is deleted. F2: new `tests/common/task_85_freeze.rs` (`freeze`, `case`) and `tests/common/task_85_output.rs` (`constraint_value`, `distribution`) hold the formerly duplicated helpers and are included with `#[path]` only by the three TASK-85 parent targets; `task_85_parent_acceptance.rs` uses the shared `case()` for `85-PARENT-FANOUT-R`. Neither helper module is declared in `tests/common/mod.rs`: about 30 other integration-test crates include `common`, so a shared declaration would emit dead-code warnings under `cargo clippy --all-targets -- -D warnings`. F3: `wrong_window_pairs_with_identical_marginals_are_impossible` now derives and compares both the wrong-pair and the true closed-bag `k`/`copies` marginals against the frozen `tuple_goal.marginals` before the Impossible assertion. F4: the SHARED-P histogram/statistics test now takes the analyzer feasible `SourceRows` source distribution, asserts it equals the frozen histogram, then runs the statistics, min/max and NULL-membership checks; the test is renamed `..._typed_bounds`. The audit AC #1 sentence now distinguishes SHARED-P analyzer-derived source histogram values from the terminal fixtures that assert typed `ValueDomain`s. Checks: cargo fmt --check 0, make check 0, clippy no-default 0, test no-default 0, clippy all-features 0, test all-features 0, targeted four parent targets 6+10+3+4 pass. Environment note: libduckdb-sys could not download the prebuilt library in this sandbox, so the existing prebuilt `1.5.6` cache was copied from the host clone's `target/duckdb-download`; no download, install or source change.

Agent-generated 2026-12-04 tester round 3 (PR #208 fix round): STATUS PASS on 8286d46. cargo fmt --check 0; make check 0 (2312 passed, 14 pre-existing ignored); cargo clippy --all-targets --no-default-features -D warnings 0; cargo test --no-default-features 0 (2205 passed); cargo doc --no-deps --no-default-features 0 (4 pre-existing src/constructive/types.rs warnings); cargo clippy --all-targets --all-features -D warnings 0; cargo test --all-features 0 (2312 passed); targeted parent targets 6+10+3+4 pass. Verified single fnv1a64, shared freeze/output helper modules, TUPLE-N marginal assertions and SHARED-P analyzer-derived source histogram. No src/, schema, dependency or child-freeze change. groma: unmarked. Pushed to the existing PR branch; the reviewer re-picks PR #208.

Agent-generated 2026-12-04 re-attempt (PR #208): recovery record label changes-requested, reason reviewer changes-requested. Latest review on head 471662b: Standards APPROVED, Spec CHANGES_REQUESTED with two blocking findings. (1) AC #2 audit claims set ALL/DISTINCT and schema constraints are reconciled, but only UNION ALL is exercised and no relation constraint reaches the parent seam. (2) The coverage-manifest child_adapter_dialect_oracles_verified flag is asserted from a self-authored boolean instead of derived from the child freeze adapter evidence. This run reworks the same PR branch as a fix round; it never opens a second PR and never pushes backlog files to main.

Agent-generated 2026-12-04 review fix round 2 (PR #208): resolved both blocking findings with evidence rather than a self-authored assertion. B1: added parent fixture `85-PARENT-SET-D` (UNION DISTINCT over the same two complete source bags, deduplicated to four rows and the 10..40 non-NULL domain, source order reversed) and `85-PARENT-SCHEMA-P` (enforced NOT NULL on `l.v` at the joint join/window seam: conforming snapshot Exact, `l3.v = NULL` snapshot Impossible with `enforced NOT NULL violated`). The freeze now records twelve fixtures, 7 Exact/3 Impossible/2 Residual and 156 parent parser cells; CHECK/UNIQUE/FK families remain an explicit conditional boundary owned by the physical-realization constraint owner and the TASK-91 release gate. B2: `tests/task_85_parent_acceptance.rs` derives `child_adapter_dialect_oracles_verified` from each child freeze (`source_adapters`, `cases[].adapter_evidence`, `adapter_policy`, `matrix[].adapter_cells`) and asserts the manifest flag equals that derivation. Also added `///` docs to the shared TASK-85 helpers, routed the coverage-manifest dialect filter through `tests/common/dialects.rs`, removed the duplicated hardcoded schema digest, narrowed the audit's inclusive-bound wording, and refreshed the docs/code-map.md parent row. No src/, schema/, dependency, protocol-version or child-freeze change.

Agent-generated 2026-12-04 tester PASS (PR #208 fix round 2, head 9f939c1): make check exit 0 (2314 passed, 0 failed, 14 ignored); cargo fmt --check exit 0; cargo clippy --all-targets --no-default-features -- -D warnings exit 0; cargo test --no-default-features exit 0 (2207 passed, 0 failed, 14 ignored); cargo doc --no-deps --no-default-features exit 0 (4 pre-existing src/constructive/types.rs warnings); targeted task_85_parent_shared 6, task_85_parent_terminals 12, task_85_parent_acceptance 3, task_84_parent_acceptance 4 all pass. git diff origin/main...HEAD -- src schema is empty; the four child freeze blobs are identical to origin/main. Environment: CARGO_PROFILE_DEV_DEBUG=0/CARGO_PROFILE_TEST_DEBUG=0 overrides and the already-present prebuilt DuckDB 1.5.6 cache; no download, install or file edit. The branch is pushed and the PR is back to the reviewer.

Agent-generated 2026-12-04 reviewer signoff (PR #208, head e99de94): Standards APPROVED (0 blocking, 3 non-blocking smells), Spec APPROVED (0 blocking, 3 non-blocking notes; prior B1/B2 answered), tester STATUS PASS (make check 2314 passed, no-default 2207 passed, all-features clippy/test/doc green, targeted parent targets 6+12+3+4 pass, schema golden bf72ccc77023590e for 2.0.3). Milestone m-3 trace confirmed and groma not required. Acceptance criteria checked and ticket set Done so the squash merge carries the completed state; TASK-91 retains independent release approval and this PR approves no release.
<!-- SECTION:NOTES:END -->

## Reviewed finite acceptance contract (2026-10-16)

The existing **AC #1..#6 remain required**. Interpret and verify them through the frozen TASK-85 row of [the backlog acceptance contracts](../../docs/backlog-acceptance-contracts.md), additive to the approved TASK-66 feature/dialect inventory. This specifies a finite **minimum exactness floor**, not permission to omit named feature families or mark unimplemented mandatory cases `Residual`.

1. **Mandatory exact core:** Exact core: one shared physical source satisfying two terminal goals (rows, groups, duplicates/NULL distributions), including an incompatible goal with Impossible, and an unprovable goal with Residual.
2. **Mandatory cross-operator / adapter evidence:** Exact composition: bounded join -> filter -> GROUP/HAVING with output frequency and column domains; another joined/grouped or window/set terminal shares the same closed source bag.
3. **Conditional and non-exact boundary:** Inventory conditional: full tuple histograms, multi-column correlations, LIMIT/QUALIFY/window/set interaction and higher DAG fanout; each enumerated goal needs source/terminal oracle and explicit gap.

**Acceptance sign-off:** Before implementation, register each original named AC variant as a versioned feature/dialect cell and freeze fixture IDs in `docs/coverage-manifest.json`. Every mandatory core cell needs typed output domains (including NULL and interval inclusivity), positive/rejected membership and `Exact`/`Impossible` physical-source proof as applicable, complete DuckDB source/terminal oracles where executable, and representable SQL/dbt/ODCS parity plus 13-dialect parser equivalence evidence. Conditional cells need a documented parser/runtime boundary, typed `Residual` or justified `Impossible`, named owner, and explicit release disposition, **not a shortcut for missing implementation**. Sign off AC #1..#6 only after required cells and final CI are verified. Do not approve independent release gates through this task.

## Delivery guidance

Implement in the protocol repository before releasing 3.0.0. Do not solve missing protocol facts through sql-tdg heuristics. Update the machine-readable coverage manifest and cross-repo dependency map in TASK-66/91. Independent implementation PRs may land on main while 3.0.0 remains held; no intermediate releases are required.

## Bounded dependency-ordered child execution queue (2026-10-17)

TASK-85 is an **independent parent signoff** and cannot be closed from a narrow passing CI subset. All original AC remain mandatory and unchecked until every child below is Done and merged. Choose first unfinished child with satisfied upstream dependencies; no child depends on TASK-85. `docs/backlog-child-queue-plan.json` is the versioned planning inventory, and each child must register a frozen, executable task-specific acceptance matrix before semantics change.

- **[TASK-165](task-165%20-%20prove-standalone-output-count-and-typed-distribution-goals.md)** (1/4): rows; groups; distinct; NULL fraction; duplicate count; column histogram. Fixtures `85-C165-P`, `85-C165-N`.
- **[TASK-166](task-166%20-%20compose-shared-source-positive-and-impossible-terminal-goals.md)** (2/4): two terminals one physical source; compatible and conflicting count/NULL goals. Fixtures `85-C166-P`, `85-C166-N`.
- **[TASK-167](task-167%20-%20compose-join-filter-group-and-another-window-set-terminal.md)** (3/4): join->WHERE->GROUP/HAVING; additional window or set output; correlated tuples. Fixtures `85-C167-P`, `85-C167-N`.
- **[TASK-168](task-168%20-%20classify-correlations-fanout-and-certify-task-85-goals.md)** (4/4): tuple histograms; multicolumn correlation; LIMIT/QUALIFY/window/set fanout. Fixtures `85-C168-P`, `85-C168-N`.

**Original AC ownership:** #1 -> TASK-165, TASK-166, TASK-167, TASK-168; #2 -> TASK-167, TASK-168; #3 -> TASK-165, TASK-166, TASK-168; #4 -> TASK-166, TASK-167, TASK-168; #5 -> TASK-165, TASK-166, TASK-167, TASK-168; #6 -> TASK-165, TASK-166, TASK-167, TASK-168.

**No premature Done:** mandatory typed exactness cannot be deferred as residual; unverified cells block completion. Positive/NOT TRUE rows, nullable interval output domains, full DuckDB bags, adapter/13-dialect evidence, reviewed conditional vendor cases and final CI are necessary. TASK-91 remains a distinct release decision after TASK-85 closure.
