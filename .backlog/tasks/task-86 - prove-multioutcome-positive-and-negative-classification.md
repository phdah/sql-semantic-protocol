---
id: TASK-86
title: Define exact multi-terminal qualifying and rejected witness contracts
status: Done
assignee: []
created_date: '2026-10-09'
updated_date: '2026-12-05 17:49'
labels: []
milestone: m-3
dependencies:
  - TASK-67
  - TASK-68
  - TASK-69
  - TASK-70
  - TASK-85
  - TASK-169
  - TASK-170
  - TASK-171
  - TASK-172
references:
  - sql-tdg TASK-35
  - 'https://github.com/phdah/sql-semantic-protocol/pull/214'
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Whole-project dbt generation must preserve all terminals while producing deliberate per-outcome negatives. The upstream contract must express the chosen semantics, not let downstream infer rejection.

**Release contract:** This task is a blocking prerequisite for the single protocol 3.0.0 release and sql-tdg milestone m-3. Implement canonical, source-independent, typed obligations; do not reparse SQL in the consumer. Preserve strongest safe value domains through composition, and distinguish exact, impossible and residual for positive and negative cases. Arbitrary unsupported behavior must fail closed and appear in the audited capability matrix.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Coordinate with sql-tdg TASK-35: record maintainer-approved meaning of rejected source rows across terminals; do not choose semantics implicitly.
- [x] #2 Represent per-source-row membership vector for each terminal outcome with positive, FALSE/UNKNOWN nonmembership, proven absence, shared lineage and counterfactual membership where relevant.
- [x] #3 Prove jointly feasible positive/negative rows for shared and disjoint sources, conflicting terminal filters, grouping and row-shaping, maintaining all enforced constraints.
- [x] #4 Expose per-terminal provenance and stable outcome identities and independently classify impossible vs residual negative directions.
- [x] #5 Add executable full-db-project fixture tests showing exact presence/absence in every targeted terminal output.
- [x] #6 Add unit, cross-dialect and differential tests proportional to the feature, including feasible/impossible/NULL/duplicate/residual cases, and update API, protocol JSON schema, docs and relevant adapter paths.
- [x] #7 Enumerate all provably constructive per-terminal rejecting alternatives with typed predicate/column identities (including composed Boolean expressions), independent FALSE/UNKNOWN/absence proofs and provenance; the generator may choose among them without SQL reparsing.
- [x] #8 Specify a deterministic seeded-randomized selection contract that can reach every feasible alternative across seeds; demonstrate different rejected columns, preserve shared constraints, and distinguish globally impossible versus residual alternatives.
- [x] #9 Counterexamples such as falsifying one arm of A OR B while B passes must **not** be considered rejected; prove nonmembership of each selected terminal after all alternative branches/lineage paths.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## Agent plan (2026-12-05)

### Interpretation

TASK-86 is the independent parent closure over the merged children TASK-169, TASK-170, TASK-171 and TASK-172 (all Done, merged on main at head `4837157`). This iteration delivers parent-level executable evidence, an acceptance audit and the parent coverage-manifest entry. It does not reimplement child semantics and does not reclassify a child case, parser cell or adapter cell.

There is no existing Implementation Plan on the ticket, so this is the first plan.

### Frozen parent inventory

`docs/task-86-acceptance-freeze.json` v1 is authored and frozen before the parent tests. It records eight child fixture IDs, the nine original AC text, the child inventory, five parent fixtures, 65 parent parser cells (5 fixtures x 13 canonical dialects), seven parent oracles, zero new parent adapter cells, 57 preserved child adapter cells, the conditional boundaries and the protocol schema golden.

| Fixture | Composition | Frozen parent outcome | Parent AC | Child sources | Parent seam |
| --- | --- | --- | --- | --- | --- |
| `86-PARENT-MEMBERSHIP-P` | TASK-169 OR/AND vectors plus column terminals over one six-row source | Exact. OR present rows `4`, truths `[true,true,false,unknown,true,true]`; AND present rows `0`, proven absent with `no_source_row_satisfies_predicate`, truths `[false,false,false,false,unknown,false]`. `t#1` is present through the TRUE right arm; `t#3` is UNKNOWN, distinct from FALSE. Duplicate occurrences `t#1` and `t#5` keep separate row identities. Both terminals reference `t.a`/`t.b` and the same source relation. | 2, 4, 9 | `86-C169-P-vectors`, `86-C169-P-columns` | `task_86_parent_vectors::task_169_operand_vectors_keep_positive_false_unknown_and_proven_absence` |
| `86-PARENT-COUNTERFACTUAL-N` | TASK-170 exact alternatives over `AND`, `OR`, nested and two-valued predicates, plus TASK-172 set zero-count tuples | Exact. Every feasible alternative is emitted once with typed leaf predicates, column identities, complete joint samples and whole-predicate FALSE/UNKNOWN truth. The OR fixture never emits `false/t.a=false;t.b=true`; a single-arm falsification is not a rejection. The two-valued fixture records the typed impossible leaf `two_valued_predicate_has_no_unknown`. OR counterfactual samples are absent from the physical source. TASK-172 set zero-count tuples `(NULL,7)` and `(2,6)` stay absent from the terminal bag. | 2, 7, 9 | `86-C170-P-and`, `86-C170-P-or`, `86-C170-P-nested`, `86-C170-P-twovalued`, `86-C170-N-absence`, `86-C172-P-set` | `task_86_parent_vectors::task_170_counterfactual_samples_are_whole_tree_rejections_and_never_single_arm` |
| `86-PARENT-CONFLICT-P` | TASK-171 seeded shared source plus incompatible terminal filters over seeds `0..=15` | Exact. Seeds are deterministic and sorted. Reached alternative IDs equal feasible IDs for both terminals. Selections demonstrate the distinct rejected columns `t.a` and `t.b`. The enforced NOT NULL on `t.a` preserves the shared constraint and removes NULL samples. The incompatible fixture is compatible exactly on seeds `{0,7,12,13}` and conflicts on `t.a` otherwise, with no fabricated combined row. The typed impossible leaf `two_valued_predicate_has_no_unknown` is preserved. | 3, 7, 8 | `86-C171-P-seeded`, `86-C171-N-incompatible` | `task_86_parent_composition::task_171_seeded_selection_reaches_every_feasible_alternative_with_distinct_columns` |
| `86-PARENT-PROJECT-P` | TASK-172 four positive project cases: complementary row filters, grouped HAVING, window QUALIFY and set EXCEPT ALL | Exact. Nine terminals over the frozen project sources with complete terminal bags: complementary TRUE/FALSE survivors, grouped key-1 survivor plus zero-group absence, window selected IDs `0,2,4` and NOT TRUE IDs `1,3,5`, and set NULL-safe duplicate multiplicity with zero-count tuple absence. Shared lineage, stable terminal IDs, output columns and typed output domains are asserted. Native DuckDB replay remains the TASK-172 child oracle and is re-run on the parent head. | 2, 3, 4, 5, 6 | `86-C172-P-complementary`, `86-C172-P-grouped`, `86-C172-P-window`, `86-C172-P-set` | `task_86_parent_composition::task_172_project_snapshots_show_exact_presence_and_absence_in_every_terminal` |
| `86-PARENT-NEGATIVE-N` | TASK-170/171/172 negative oracles | Plan-level Impossible is separately classified from Residual. TASK-172 `86-C172-N-impossible` is `Impossible { requested_rows_unreachable }` with no fabricated sources or terminals. TASK-172 `86-C172-N-residual` and TASK-170/TASK-171 residual oracles keep `terminal_boolean_witness_not_exact` with their terminal identity and no rows. No negative direction is promoted to an exact terminal. | 4, 8 | `86-C170-N-residual`, `86-C171-N-residual`, `86-C172-N-impossible`, `86-C172-N-residual` | `task_86_parent_composition::task_172_negative_oracles_distinguish_impossible_from_residual` |

Totals: 5 parent fixtures (4 Exact, 1 Impossible and Residual), 65 parent parser cells, seven parent oracles, 0 new parent adapter cells, 57 preserved child adapter cells.

### Child inventory reconciliation

The parent normalizes each child freeze without rewriting it.

| Child | Freeze | Cases | Parser cells | Adapter cells | Parent AC field |
| --- | --- | --- | --- | --- | --- |
| TASK-169 | `docs/task-169-acceptance-freeze.json` v1 | 5 | 65 | 15 derived from 5 cases x SQL/dbt/ODCS, since this freeze has no `total_adapter_cells` | `original_parent_ac`: `[2,4,9,5,6]` |
| TASK-170 | `docs/task-170-acceptance-freeze.json` v1 | 6 | 78 | 18 | `original_parent_ac`: `[2,4,7,9,5,6]` |
| TASK-171 | `docs/task-171-acceptance-freeze.json` v1 | 3 | 39 | 9 | `original_parent_ac`: `[3,7,8,9,5,6]` |
| TASK-172 | `docs/task-172-acceptance-freeze.json` v1 | 5 | 65 | 15 | `original_parent_ac`: `[1,2,3,4,5,6,7,8,9]` |
| **Total** | | **19** | **247** | **57** | |

`task_86_parent_acceptance.rs` reads each child freeze directly, verifies the recorded field names, fixture IDs, dialect list, counts and unique IDs, and derives the 19/247/57 totals. It derives child completion from the child ticket files (`status: Done`, no `- [ ] #`) and records the merged main head and child PR evidence in the audit. It does not rewrite the stale child manifest `status` fields or the child `parent_task86_signoff: false` fields.

### Acceptance-criterion map

- **#1** is child-owned by TASK-172 `task_35_decision` and `tests/task_172_acceptance_inventory.rs::task_35_decision_is_cited_not_redecided`. The parent records `parent_reowned: false`.
- **#2** -> `86-PARENT-MEMBERSHIP-P`, `86-PARENT-COUNTERFACTUAL-N`, `86-PARENT-PROJECT-P`.
- **#3** -> `86-PARENT-CONFLICT-P`, `86-PARENT-PROJECT-P`.
- **#4** -> `86-PARENT-MEMBERSHIP-P`, `86-PARENT-CONFLICT-P`, `86-PARENT-PROJECT-P`, `86-PARENT-NEGATIVE-N`.
- **#5** -> `86-PARENT-PROJECT-P` plus the TASK-172 DuckDB replay re-run in the checks.
- **#6** -> all five parent fixtures, 65 parent parser cells, 57 reconciled child adapter cells, the root/sidecar schema golden and the audit/docs.
- **#7** -> `86-PARENT-COUNTERFACTUAL-N`, `86-PARENT-CONFLICT-P`.
- **#8** -> `86-PARENT-CONFLICT-P`.
- **#9** -> `86-PARENT-MEMBERSHIP-P`, `86-PARENT-COUNTERFACTUAL-N`, `86-PARENT-PROJECT-P`.

The `ac_to_child` map is copied exactly from the ticket's original ownership table: `#2 -> TASK-169/170/172`; `#3 -> TASK-171/172`; `#4 -> TASK-169/170/172`; `#5 -> all four`; `#6 -> all four`; `#7 -> TASK-170/171/172`; `#8 -> TASK-171/172`; `#9 -> all four`.

### TDD seams, in order

1. `tests/task_86_parent_acceptance.rs::parent_freeze_reconciles_nine_original_ac_and_all_child_cells_without_reclassification` (first red: missing freeze, manifest entry and child reconciliation). Asserts the five parent fixtures, 65 parser cells, 0 parent adapter cells, 19 child cases, 247 child parser cells, 57 child adapter cells, the 13 canonical dialects, the AC maps and the nine verbatim AC lines.
2. `tests/task_86_parent_acceptance.rs::parent_parser_cells_cover_every_fixture_and_canonical_dialect`. Asserts exactly `fixture_ids x canonical_dialects`, unique cell IDs and a frozen expected classification for every cell.
3. `tests/task_86_parent_vectors.rs::task_169_operand_vectors_keep_positive_false_unknown_and_proven_absence`. Re-executes TASK-169 over the six-row source and proves positive, FALSE, UNKNOWN, proven absence, shared lineage and the OR right-arm counterexample.
4. `tests/task_86_parent_vectors.rs::task_169_or_right_arm_pass_is_membership_not_rejection`. Asserts the `A=FALSE,B=TRUE` row is present through the complete OR tree and is never reported as nonmembership.
5. `tests/task_86_parent_vectors.rs::task_170_counterfactual_samples_are_whole_tree_rejections_and_never_single_arm`. Re-executes every TASK-170 exact case, asserts complete sample truth, counterfactual absence for the OR samples, the typed two-valued impossible leaf and the forbidden single-arm OR alternative.
6. `tests/task_86_parent_composition.rs::task_171_seeded_selection_reaches_every_feasible_alternative_with_distinct_columns`. Re-executes TASK-171 for seeds `0..=15`, asserts reached equals feasible, both rejected columns and the enforced NOT NULL preservation.
7. `tests/task_86_parent_composition.rs::task_171_conflicting_terminal_filters_preserve_shared_constraints`. Asserts the compatible seed set `{0,7,12,13}`, the `t.a` conflict on other seeds and no fabricated combined row.
8. `tests/task_86_parent_composition.rs::task_172_project_snapshots_show_exact_presence_and_absence_in_every_terminal`. Re-executes the four positive TASK-172 cases and asserts complete bags, terminal IDs, membership, domains, zero-group and zero-count-tuple absence.
9. `tests/task_86_parent_composition.rs::task_172_negative_oracles_distinguish_impossible_from_residual`. Asserts `requested_rows_unreachable` versus `terminal_boolean_witness_not_exact`, terminal identities and no fabricated rows.
10. `tests/task_86_parent_acceptance.rs::parent_signoff_cannot_be_claimed_before_final_ci_and_review`. Asserts `parent_signed_off: false`, `release_approved: false`, `release_gate: "TASK-91"` and non-empty remaining gates in both the freeze and the manifest.
11. `tests/task_86_parent_acceptance.rs::active_protocol_schema_and_sidecar_schemas_match_recorded_goldens`. Computes the root schema FNV-1a64 `c8e2cec50ba37cea`, asserts `2.0.3`, and parses the four sidecar schema files.
12. `tests/task_86_parent_acceptance.rs::every_original_parent_ac_is_mapped_to_parent_or_child_owned_evidence`. Asserts all nine AC have an owner; AC #1 is child-owned TASK-172 evidence and #2..#9 have parent fixtures.
13. `tests/task_86_parent_acceptance.rs::ticket_ac_guard_keeps_the_nine_original_criteria_verbatim`. Asserts the ticket still contains the nine frozen criteria and that no child fixture or child freeze was edited.

Every semantic parent fixture is a characterization test over merged child behavior. A red fixture is a discovered defect: fix the canonical owner with a failing unit test first, or stop blocked with the exact cell. Never weaken the parent or child fixture.

### Files

| File | Change |
| --- | --- |
| `docs/task-86-acceptance-freeze.json` | New v1 parent inventory |
| `tests/common/task_86_freeze.rs` | New shared freeze and child-freeze readers; not added to `tests/common/mod.rs` |
| `tests/task_86_parent_vectors.rs` | New membership, counterfactual and A OR B evidence |
| `tests/task_86_parent_composition.rs` | New seeded, project and negative evidence |
| `tests/task_86_parent_acceptance.rs` | New registry, AC map, manifest and schema guard |
| `docs/task-86-acceptance-audit.md` | New acceptance audit and AC crosswalk |
| `docs/coverage-manifest.json` | Add one flat `task_86_parent_multioutcome_acceptance` entry; child entries untouched |
| `docs/code-map.md` | Add one TASK-86 parent-closure paragraph |
| `docs/protocol.md` | Update the four existing "TASK-86 parent signoff ... remain independent" sentences to record parent closure and keep TASK-91 as the release gate |
| `.backlog/tasks/task-86 - ...` | Plan, notes, AC/status bookkeeping and PR link via the backlog tools |
| `src/*`, `schema/*`, `Cargo.toml` | No change expected; only a discovered defect would change the canonical owner, with a failing test first |

Parent manifest entry fields: `owner: "TASK-86"`, `status: "parent_evidence_verified_pending_final_ci_and_parent_review"`, `freeze`, `freeze_version: 1`, the five `fixture_ids`, `parent_ac: [1..9]`, `children: [TASK-169, TASK-170, TASK-171, TASK-172]`, `children_done_and_merged: true`, `child_cases_preserved: 19`, `parser_cells_preserved: 247`, `adapter_cells_preserved: 57`, `canonical_dialects: 13`, `parent_case_count: 5`, `parent_parser_cells: 65`, `parent_adapter_cells: 0`, the three parent oracle paths, `acceptance_audit`, the derived verification flags, `parent_verification_complete: true`, `parent_signed_off: false`, `release_approved: false`, `release_gate: "TASK-91"` and a non-empty `remaining_gates`.

### Checks

- `cargo fmt --check`
- `make check`
- `cargo clippy --all-targets --no-default-features -- -D warnings`
- `cargo test --no-default-features`
- `cargo doc --no-deps --no-default-features`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-features`
- `cargo test --test task_86_parent_vectors`
- `cargo test --test task_86_parent_composition`
- `cargo test --test task_86_parent_acceptance`
- Regression: `task_169_acceptance_inventory`, `task_170_acceptance_inventory`, `task_171_acceptance_inventory`, `task_172_acceptance_inventory`, `task_172_parent_certification`, `task_169_adapter_parity`, `task_170_adapter_parity`, `task_171_adapter_parity`, `task_172_adapter_parity`, `task_169_duckdb`/`task_170_duckdb`/`task_171_duckdb`/`task_172_duckdb` targets, `backlog_queue_contracts` and `coverage_manifest`.
- `git diff --exit-code origin/main...HEAD -- src schema Cargo.toml Cargo.lock` must be empty.

### Open questions and adopted answers

1. Parent closure over merged children, not child reimplementation. Adopted.
2. Five parent composition fixtures over the frozen child cases. Adopted.
3. AC #2 counterfactual membership is TASK-170 counterfactual samples plus TASK-172 zero-count tuples; no new protocol field. Adopted.
4. AC #5 is satisfied at the frozen minimum floor by TASK-172 plus DuckDB replay; dbt-core E2E remains an explicit conditional boundary with owner TASK-86 and release gate TASK-91. Adopted.
5. Zero new parent adapter cells; reconcile 57 child cells and re-run child adapter targets. Adopted.
6. Leave stale child manifest/verification status fields untouched; derive child completion from ticket state plus merged main. Adopted.
7. `parent_signed_off` and `release_approved` stay false; TASK-91 remains the release gate. Adopted.
8. AC #1 stays checked and cites TASK-172's `task_35_decision`; no parent fixture re-decides it. Adopted.
9. Check AC #2..#9 at the reviewer merge after parent evidence and independent review; TASK-91 is the release gate, not the parent AC gate. Adopted.
10. Mark TASK-86 Done after reviewer approval and merge, mirroring TASK-85/TASK-87. Adopted.
11. A parent fixture divergence fixes the canonical owner with a failing test first, or stops blocked with the exact cell; never weaken a fixture. Adopted.
12. No ticket split; one bounded parent-closure PR. Adopted.

### Risks and stop conditions

- DuckDB build dependency: the lane may lack `target/duckdb-download`; copy the pinned 1.5.6 prebuilt from `/run/sandbox/source/target/duckdb-download`; never download or install at runtime. If unavailable, stop blocked with `duckdb-prebuilt`.
- `make check` has a 30 GiB free-space guard. A guard exit is an environment capacity boundary, not a test failure. Run the wrapped commands directly and record the exact exit.
- Child freeze shape drift: TASK-169 has no `total_adapter_cells`, while TASK-170/171/172 do. The parent derives TASK-169's 15 adapter cells from the per-case `adapters` policy and fails on any count or ID drift.
- `tests/task_172_parent_certification.rs` asserts the TASK-172 artifact keeps `parent_task86_signoff: false` and `task91_release_gate: "open"`. Do not edit that child artifact or its test; keep parent evidence in new files.
- AC #5 must not be expanded into a new dbt-core project without a separate reviewed scope change. The frozen floor and the explicit `dbt_e2e_executable_absent` boundary protect the bounded PR.
- No child cell may be reclassified or skipped. A red child cell is a blocking finding, not a residual to absorb.
- `docs/protocol.md` currently says TASK-86 parent signoff remains independent. Update only those stale sentences; do not duplicate the child sidecar sections.
- The backlog queue guard requires a Done parent to have no unchecked AC. Check #2..#9 only after the reviewer approves and the full check set is green on the final head.
- Do not add the new common module to `tests/common/mod.rs`; include it by `#[path]` in the parent targets only, to avoid dead-code warnings in the many other test crates.
- Groma is unmarked; no scan, curation or freshness step.

### Size judgement

No ticket split. This is one bounded parent-closure PR: one freeze, three test targets, one audit, one manifest entry, two documentation updates and ticket bookkeeping. It is comparable to the completed TASK-85 and TASK-87 parent closures. No `src/`, schema-wire, Cargo or version change is expected.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Agent-generated 2026-12-05: planner refined TASK-86 as a parent-closure iteration over merged children TASK-169..172. No description change (already present, kept verbatim). No acceptance criteria added: the nine original ACs and the reviewed 2026-10-16 finite acceptance contract are sufficient; parent-closure obligations live in the frozen parent inventory. Wrote the Implementation Plan section (agent plan 2026-12-05) with the five parent fixtures, child inventory reconciliation (19 cases, 247 parser cells, 57 adapter cells), the AC-to-fixture map, 13 TDD seams, files, manifest entry shape, checks, adopted assumptions and risks. Groma: ticket unmarked, no scan or curation step. Selection: milestone m-3, all dependencies Done, 0 open ralph PRs (max_in_flight_prs 1).

Agent-generated 2026-12-05: published PR https://github.com/phdah/sql-semantic-protocol/pull/214 on branch ralph/task-86-multioutcome-witness-contracts (head c51f496). Three rounds, all tester PASS. Round 1: parent freeze, three parent targets, audit, coverage-manifest entry, code-map and protocol.md updates. Round 2: removed a future-red assertion that pinned AC checkboxes, so the AC guard now reads the nine numbered criterion texts regardless of state. Round 3: resolved the Standards review blocking finding by reusing canonical fixture-input helpers through tests/common/task_86_input.rs, derived the TASK-169 adapter count from per-case verified statuses (57 total preserved), added oracle test-name existence checks, corrected the audit #8 wording, tightened the freeze provenance, and added the explicit dbt_e2e_executable_absent conditional boundary (owner TASK-86, release gate TASK-91). Spec review APPROVED; Standards review CHANGES_REQUESTED was fixed. Final-head evidence: cargo fmt --check exit 0; clippy no-default-features exit 0; cargo test --no-default-features exit 0; cargo doc --no-deps --no-default-features exit 0 (four pre-existing warnings); clippy all-features exit 0; cargo test --all-features exit 0; task_86_parent_acceptance 6, task_86_parent_vectors 4, task_86_parent_composition 4; child and guard regressions pass; git diff origin/main...HEAD -- src schema Cargo.toml Cargo.lock empty; clean tree. make check stops only at its 30 GiB disk guard (27,653,156 KiB free) with the wrapped targets green directly. dbt-core E2E is an explicit conditional boundary with release gate TASK-91; sql-tdg is not claimed. parent_signed_off and release_approved stay false; AC #2..#9 remain unchecked here for independent reviewer signoff and merge.

Agent-generated 2026-12-05 reviewer iteration: PR #214 reviewed at head 57733e2 with a clean merge-tree against origin/main. Standards REVIEWER APPROVED, Spec REVIEWER APPROVED, tester STATUS PASS (make check, fmt, clippy no-default and all-features, test no-default and all-features, doc, three parent targets 6/4/4, backlog_queue_contracts, child regressions, coverage_manifest; src/schema/Cargo diff empty; tree clean). AC #2 through #9 checked against the executable evidence; #1 already met by the TASK-172 cite. Ticket set Done and squash-merged so Done lands with the PR. parent_signed_off and release_approved stay false; TASK-91 remains the release gate.
<!-- SECTION:NOTES:END -->

## Reviewed finite acceptance contract (2026-10-16)

The existing **AC #1..#9 remain required**. Interpret and verify them through the frozen TASK-86 row of [the backlog acceptance contracts](../../docs/backlog-acceptance-contracts.md), additive to the approved TASK-66 feature/dialect inventory. This specifies a finite **minimum exactness floor**, not permission to omit named feature families or mark unimplemented mandatory cases `Residual`.

1. **Mandatory exact core:** Exact core: each source row has per-terminal positive, FALSE, UNKNOWN or absence membership with stable lineage; A OR B rejection requires both arms fail.
2. **Mandatory cross-operator / adapter evidence:** Exact composition: two simultaneous terminal filters over shared inputs with at least two distinct feasible rejection columns, seeded deterministic reachability and complete DuckDB terminal snapshots.
3. **Conditional and non-exact boundary:** Inventory conditional: grouped/window/set rejected alternatives and counterfactuals; record all provably constructive alternatives for frozen fixture predicates, not arbitrary formulas.

**Acceptance sign-off:** Before implementation, register each original named AC variant as a versioned feature/dialect cell and freeze fixture IDs in `docs/coverage-manifest.json`. Every mandatory core cell needs typed output domains (including NULL and interval inclusivity), positive/rejected membership and `Exact`/`Impossible` physical-source proof as applicable, complete DuckDB source/terminal oracles where executable, and representable SQL/dbt/ODCS parity plus 13-dialect parser equivalence evidence. Conditional cells need a documented parser/runtime boundary, typed `Residual` or justified `Impossible`, named owner, and explicit release disposition, **not a shortcut for missing implementation**. Sign off AC #1..#9 only after required cells and final CI are verified. Do not approve independent release gates through this task.

## Delivery guidance

Implement in the protocol repository before releasing 3.0.0. Do not solve missing protocol facts through sql-tdg heuristics. Update the machine-readable coverage manifest and cross-repo dependency map in TASK-66/91. Independent implementation PRs may land on main while 3.0.0 remains held; no intermediate releases are required.

## Maintainer decision (2026-10-09)

Per-terminal rejected-row classification and **seeded randomized rejecting predicate/column selection** are approved in [docs/coverage-signoff.md](../../docs/coverage-signoff.md). The protocol owns enumerated constructive alternatives and proof; sql-tdg TASK-35 owns unbiased or explicitly disclosed sampling over eligible choices using its injected RNG. Approval completes decision criterion #1 only; no implementation or E2E acceptance is implied.

## Bounded dependency-ordered child execution queue (2026-10-17)

TASK-86 is an **independent parent signoff** and cannot be closed from a narrow passing CI subset. All original AC remain mandatory; preserve previously checked AC #1 while requiring every remaining AC and the completed evidence to be independently reviewed once all children are Done and merged. Choose first unfinished child with satisfied upstream dependencies; no child depends on TASK-86. `docs/backlog-child-queue-plan.json` is the versioned planning inventory, and each child must register a frozen, executable task-specific acceptance matrix before semantics change.

- **[TASK-169](task-169%20-%20represent-per-source-per-terminal-true-false-unknown-and-absence-vectors.md)** (1/4): per-terminal membership; column identities; shared lineage; OR rejection semantics. Fixtures `86-C169-P`, `86-C169-N`.
- **[TASK-170](task-170%20-%20enumerate-all-constructive-rejection-alternatives-with-provenance.md)** (2/4): multiple AND/OR choices; independent FALSE/UNKNOWN; column-specific branches. Fixtures `86-C170-P`, `86-C170-N`.
- **[TASK-171](task-171%20-%20specify-seeded-reachability-and-global-compatibility.md)** (3/4): stable deterministic RNG seed selection; every feasible rejection alternative; shared constraints. Fixtures `86-C171-P`, `86-C171-N`.
- **[TASK-172](task-172%20-%20compose-project-wide-positive-negative-snapshots-and-certify-task-86.md)** (4/4): two terminals; grouped/window/set negatives; sql-tdg TASK-35 semantics. Fixtures `86-C172-P`, `86-C172-N`.

**Original AC ownership:** #1 -> TASK-172; #2 -> TASK-169, TASK-170, TASK-172; #3 -> TASK-171, TASK-172; #4 -> TASK-169, TASK-170, TASK-172; #5 -> TASK-169, TASK-170, TASK-171, TASK-172; #6 -> TASK-169, TASK-170, TASK-171, TASK-172; #7 -> TASK-170, TASK-171, TASK-172; #8 -> TASK-171, TASK-172; #9 -> TASK-169, TASK-170, TASK-171, TASK-172.

**No premature Done:** mandatory typed exactness cannot be deferred as residual; unverified cells block completion. Positive/NOT TRUE rows, nullable interval output domains, full DuckDB bags, adapter/13-dialect evidence, reviewed conditional vendor cases and final CI are necessary. TASK-91 remains a distinct release decision after TASK-86 closure.
