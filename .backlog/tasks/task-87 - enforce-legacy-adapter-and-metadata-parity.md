---
id: TASK-87
title: 'Ensure SQL, dbt, ODCS and schema evidence parity'
status: Done
assignee: []
created_date: '2026-10-09'
updated_date: '2026-12-04 18:26'
labels: []
milestone: m-3
dependencies:
  - TASK-66
  - TASK-68
  - TASK-79
  - TASK-80
  - TASK-81
  - TASK-82
  - TASK-83
  - TASK-173
  - TASK-174
  - TASK-175
  - TASK-176
references:
  - TASK-27
  - TASK-35
  - TASK-57
priority: high
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
New canonical semantics must flow through every source that can supply equivalent facts and must not regress rich dbt artifacts or warehouse metadata.

**Release contract:** This task is a blocking prerequisite for the single protocol 3.0.0 release and sql-tdg milestone m-3. Implement canonical, source-independent, typed obligations; do not reparse SQL in the consumer. Preserve strongest safe value domains through composition, and distinguish exact, impossible and residual for positive and negative cases. Arbitrary unsupported behavior must fail closed and appear in the audited capability matrix.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Map source of truth per fact: compiled model SQL, dependency graph, declared constraints/tests, catalog warehouse schema, ODCS schema evidence and direct SQL DDL.
- [x] #2 Implement same canonical typed evidence across adapters where available; report absent inputs or unsupported metadata as explicit diagnostics, not guessed contracts.
- [x] #3 Cover dbt ephemeral/view/table/incremental materialization evidence without treating SELECT-only manifests as executed stateful writes.
- [x] #4 Resolve schema-qualified identities, quoted names, model tests, FK-only sources, source/target types and cross-layer cardinality obligations.
- [x] #5 Add paired SQL/dbt/ODCS equivalence snapshots and adapter-specific inability/residual tests for new fields.
- [x] #6 Add unit, cross-dialect and differential tests proportional to the feature, including feasible/impossible/NULL/duplicate/residual cases, and update API, protocol JSON schema, docs and relevant adapter paths.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## Agent plan (2026-12-04)

### Interpretation
TASK-87 is a parent closure over the merged children TASK-173, TASK-174, TASK-175 and TASK-176 (all Done, merged on main). This iteration delivers the missing parent-level closure evidence, not new adapter behavior:
1. `docs/task-87-acceptance-freeze.json` v1, frozen before the parent tests: 10 parent fixtures, 130 parent parser cells, enumerated adapter cells, typed expected outcomes, the four child inventories reconciled without reclassification, the six original AC text, AC-to-child and AC-to-fixture maps, conditional boundaries, schema golden, `independent_parent_signoff: false`.
2. `tests/task_87_parent_facts.rs`: public-API oracle for fact ownership, SQL/dbt/ODCS equivalence, FK/key metadata parity, quoted identity, fail-closed diagnostics.
3. `tests/task_87_parent_materializations.rs`: table, view, ephemeral, incremental evidence plus the residual duplicate-key case.
4. `tests/task_87_parent_acceptance.rs`: fail-closed registry (child freeze reconciliation, manifest consistency, original AC text, schema golden, refusal to claim parent signoff or release approval prematurely).
5. `docs/task-87-acceptance-audit.md`: prerequisites, AC crosswalk, fixtures, child reconciliation, boundaries, disclosed child process exceptions, protocol shape, signoff state.
6. `docs/coverage-manifest.json`: one new flat entry `task_87_parent_metadata_parity_acceptance` with `parent_verification_complete: true`, `parent_signed_off: false`, `release_approved: false`, `release_gate: "TASK-91"`, non-empty `remaining_gates`. Do not rewrite child entries or child freezes.
7. `docs/code-map.md`: one TASK-87 parent-closure paragraph next to the TASK-173..176 rows.

No `src/` change expected, no schema/protocol wire change, no version bump, no new dependency, no child-freeze edit. If a parent fixture exposes a real divergence, fix the canonical owner (`src/dbt.rs`, `src/odcs.rs`, `src/relation.rs`, `src/constraints.rs`) with a failing test first; never weaken the fixture.

### Assumptions
1. Parent closure, not child reimplementation; child freezes remain authoritative.
2. "Cross-layer cardinality obligations" (AC #4) means canonical FK plus referenced primary/unique key metadata parity across direct SQL, dbt and ODCS. The protocol has no numeric join-cardinality representation; record that numeric join cardinality remains TASK-85/TASK-88 scope.
3. The 13 dialects are `tests/common/dialects.rs::canonical_dialects()`; `postgres` is an alias of `postgresql`.
4. ODCS is a default feature: ODCS cells run under `make check`/default features and are `#[cfg(feature = "odcs")]` gated so `--no-default-features` stays green.
5. No protocol wire/schema/Cargo/version change expected. Active protocol 2.0.3; schema golden FNV-1a64 stays `c8e2cec50ba37cea`.
6. Same-account child review exceptions are disclosed, not repaired; the parent audit never claims an independent second human review. The Ralph reviewer merge is the independent parent review in this workflow.
7. Ticket reaches Done after the new evidence and full checks are green on the PR head, with `parent_signed_off: false` and `release_approved: false` in the manifest; TASK-91 remains the release gate.

### Frozen parent fixtures (10)
| Fixture | Outcome | Adapters | Typed expectation | Seam | AC |
| --- | --- | --- | --- | --- | --- |
| 87-PARENT-FACTS-P | Exact | direct SQL, dbt compiled SQL/deps/constraint/test, catalog type, ODCS | One relation `raw.orders`; catalog BIGINT wins over manifest INTEGER; compiled code wins over raw_code; one dependency edge; `dbt_constraint`/`dbt_test` provenance with unknown enforcement; ODCS `external_metadata`; DDL `sql_ddl`; output `k` range inclusive lower 1, no upper, `admits_null == Some(false)`; Exact bag `[1,1]` | task_87_parent_facts::compiled_sql_catalog_constraints_and_odcs_keep_one_fact_contract_with_distinct_provenance | 1,2,4,6 |
| 87-PARENT-EQUIV-P | Exact | direct SQL, dbt manifest+catalog, ODCS | Identical identity, column, type `SignedInteger{bits: Some(32)}`, domain `[1, +inf)` inclusive non-null, Exact bag `[1,1]`, TRUE `[0,1]`, FALSE `[3]`, UNKNOWN `[2]`; only provenance/authority differ | task_87_parent_facts::direct_dbt_and_odcs_emit_one_canonical_read_fact_contract | 2,5,6 |
| 87-PARENT-TABLE-P | Exact, execution Unattested | direct SQL, dbt table model | `physical_table`, relation `analytics.filtered`, `unattested`, `create_table` intent, read facts equal direct SQL | task_87_parent_materializations | 3,6 |
| 87-PARENT-VIEW-P | Exact, execution Unattested | direct SQL, dbt view model | `logical_view`, relation present, `create_view` intent, same read facts | task_87_parent_materializations | 3,6 |
| 87-PARENT-EPHEMERAL-P | Exact, execution Unattested | direct SQL, dbt ephemeral model | `inline`, relation absent, no CREATE, same read facts, no materialized write | task_87_parent_materializations | 3,6 |
| 87-PARENT-INCR-R | Residual execution, Exact read surrogate | direct SQL, dbt incremental model | `incremental`, relation present, `unattested`, no conditional mutation/append, no executed target state; DuckDB read surrogate diagnostic for SELECT only | task_87_parent_materializations | 3,5,6 |
| 87-PARENT-FK-P | Exact metadata, enforcement Residual | direct SQL, dbt relationships test + parent constraint, ODCS relationship + parent PK | Identical FK `(raw.orders.parent_id) -> (raw.parents.id)`, identical parent PK `(id)`, identical local/referenced types, all enforcement unknown, no numeric join cardinality claimed | task_87_parent_facts::cross_layer_key_and_source_target_type_metadata_match_across_sql_dbt_and_odcs | 1,2,4,6 |
| 87-PARENT-QUOTED-P | Exact where representable, explicit ODCS boundary | direct SQL, dbt source relation, ODCS physicalName | `"Analytics"."Orders"` resolves to one canonical identity through direct SQL and dbt on postgresql and duckdb; quoted variant not collapsed; ODCS records `not_representable`, never a guessed equivalence | task_87_parent_facts::quoted_qualified_identity_matches_and_odcs_records_its_boundary | 2,4,5,6 |
| 87-PARENT-ABSENT-N | Diagnostic, fail closed | dbt manifest/relationship, ODCS | `MissingDeclaredColumnTypes { relation: "raw.orders", columns: ["k"] }`; `MissingConstraintSchema`; `unresolved_relationship_target` with no fabricated FK; ODCS `odcs_unresolved_data_type` and `odcs_incomplete_source_schema`; ODCS conflict returns `OdcsError::DatatypeConflict` | task_87_parent_facts::absent_types_targets_and_conflicts_fail_closed_with_named_diagnostics | 2,4,5,6 |
| 87-PARENT-DUP-R | Residual | dbt unique test, complete DuckDB source | Duplicate `k = 1` under a declared unique test with unknown enforcement stays Residual, not Exact; FALSE `[3]`, UNKNOWN `[2]` preserved; no fabricated enforcement | task_87_parent_materializations::duplicate_key_with_unknown_test_enforcement_stays_residual | 5,6 |

Totals: 10 fixtures (7 Exact, 2 Residual, 1 Diagnostic). Only DuckDB is executed; no vendor runtime claim.

### Parser and adapter cells
- Each fixture gets 13 cells `<fixture-id>::<dialect>` over the canonical dialect list, 10 x 13 = 130. Nine fixtures use `SELECT k FROM raw.orders WHERE k >= 1` expected `accepted_canonical_equal`; `87-PARENT-QUOTED-P` uses the quoted shape and all 13 canonical dialects accept it, so the freeze records 13 accepted cells; `87-PARENT-ABSENT-N` uses the portable filter with an untyped source and records the observed exact `[1, +inf)` non-null range (`expected_domain: "ranges"`, empty residual reasons and zero source schemas). The registry asserts `parent_parser_cells.len() == case_count * 13` and unique ids.
- Adapter cells freeze the exact enumerated ids per fixture: FACTS-P 7, EQUIV-P 3, TABLE/VIEW/EPHEMERAL/INCR 2 each (8), FK-P 3, QUOTED-P 3, ABSENT-N 5, DUP-R 2, 31 in total. FK-P and QUOTED-P carry no `dbt_catalog` cell, and ABSENT-N's constraint-schema cell is `dbt_manifest_missing_constraint_schema` because the evidence is a manifest path with declared schemas and no warehouse catalog. The registry asserts count equals the enumerated list length; no cell counts as evidence until green.

### AC map
- #1 -> FACTS-P (all fact owners) + FK-P key metadata; child TASK-173.
- #2 -> EQUIV-P, FK-P, QUOTED-P, ABSENT-N, FACTS-P.
- #3 -> TABLE-P, VIEW-P, EPHEMERAL-P, INCR-R; child TASK-174/176.
- #4 -> QUOTED-P, FK-P, FACTS-P tests, ABSENT-N unresolved target; child TASK-175.
- #5 -> EQUIV-P, INCR-R, QUOTED-P, ABSENT-N, DUP-R; child TASK-197 exhaustive parity as cross-family evidence.
- #6 -> all 10 fixtures, 130 parser cells, adapter cells, schema golden assertion.

### TDD seams (in order)
1. `tests/task_87_parent_acceptance.rs::parent_freeze_reconciles_every_child_case_and_parser_cell_without_reclassification` (first red: missing freeze/manifest entry; reconciles 31 child cases, 312 parser cells, 78 adapter cells with per-child normalizers for `cases`/`variants` and `dialect_cells`/`parser_equivalence_cells`).
2. `task_87_parent_facts.rs::compiled_sql_catalog_constraints_and_odcs_keep_one_fact_contract_with_distinct_provenance`.
3. `task_87_parent_facts.rs::direct_dbt_and_odcs_emit_one_canonical_read_fact_contract` (assert canonical projection, not provenance).
4. `task_87_parent_facts.rs::cross_layer_key_and_source_target_type_metadata_match_across_sql_dbt_and_odcs`.
5. `task_87_parent_facts.rs::quoted_qualified_identity_matches_and_odcs_records_its_boundary`.
6. `task_87_parent_facts.rs::absent_types_targets_and_conflicts_fail_closed_with_named_diagnostics`.
7. `task_87_parent_materializations.rs::dbt_table_view_ephemeral_and_incremental_preserve_read_facts_and_unattested_execution`.
8. `task_87_parent_materializations.rs::duplicate_key_with_unknown_test_enforcement_stays_residual`.
9. `task_87_parent_acceptance.rs::parent_signoff_cannot_be_claimed_before_final_ci_and_release_approval`.
10. `task_87_parent_acceptance.rs::active_protocol_schema_matches_recorded_golden_digest`.
11. Registry guard: the ticket still contains the exact six frozen AC lines.

Each semantic fixture is a characterization test over merged child behavior. A red fixture is a discovered defect: fix the canonical owner with a failing unit test first, or stop blocked with the exact cell; never weaken the fixture.

### Files
| File | Change |
| --- | --- |
| `docs/task-87-acceptance-freeze.json` | New v1 parent inventory |
| `tests/task_87_parent_facts.rs` | New |
| `tests/task_87_parent_materializations.rs` | New |
| `tests/task_87_parent_acceptance.rs` | New |
| `docs/task-87-acceptance-audit.md` | New |
| `docs/coverage-manifest.json` | Add parent entry; child entries untouched |
| `docs/code-map.md` | Add TASK-87 parent paragraph |
| `.backlog/tasks/task-87 - ...` | Status/AC/plan/notes/PR via backlog tools |
| `src/*` | Only for a discovered defect, failing test first |

Protocol surface: no change. `schema/protocol.schema.json` stays byte-identical at digest `c8e2cec50ba37cea`, version 2.0.3, no Cargo change. No `docs/protocol.md` or `docs/adapters.md` duplication.

### Checks
`cargo fmt --check`; `make check`; `cargo clippy --all-targets --no-default-features -- -D warnings`; `cargo test --no-default-features`; `cargo doc --no-deps --no-default-features`; `cargo clippy --all-targets --all-features -- -D warnings`; `cargo test --all-features`; the three new targets; regression targets task_173..176 and coverage_manifest (optionally task_196/197 parity targets).

### Open questions and adopted answers
1. Parent-evidence PR over merged children, not reimplementation. Adopted.
2. AC #4 does not require numeric join-cardinality inference; assert FK+key metadata basis and record the numeric boundary. Adopted.
3. New `task-87-acceptance-freeze.json` v1; child freezes immutable. Adopted.
4. Do not set `parent_signed_off: true` or flip child `parent_closed`; record verification complete with non-empty remaining gates. Adopted.
5. Check parent ACs and mark Done only after new targets and full checks are green on the final head with the PR URL recorded. Adopted.
6. ODCS cells gated by `#[cfg(feature = "odcs")]`; both feature sets must pass. Adopted.
7. A real divergence stops the fixture round: failing test at the canonical owner, fix, or blocked with the cell and reason. Adopted.
8. Freeze each dialect's observed quoted-fixture classification, including explicit parser rejections; no parser change. Adopted.
9. No full emitted-document snapshot; assert the documented canonical projection plus provenance. Adopted.
10. A schema digest mismatch stops the iteration; never update the golden to match an accidental change. Adopted.

### Risks and stop conditions
- DuckDB build dependency: the lane may lack `target/duckdb-download`; copy the pinned 1.5.6 prebuilt from `/run/sandbox/source/target/duckdb-download`; never download at runtime. If unavailable, stop blocked with `duckdb-prebuilt`.
- A real parity defect or a requirement for new numeric cardinality/wire semantics is a blocked or scope finding, not a fixture weakening.
- Feature-gating hygiene: no unused imports under `--no-default-features`; strict Clippy must stay green.
- Child freeze shape drift (TASK-174 `variants`/`parser_equivalence_cells`) needs per-child normalizers that fail on count/id drift.
- No split needed; the work is one bounded parent-evidence PR comparable to the TASK-85 parent closure.

### Correction 2026-12-04 (review fix round)
The fixture table above is reconciled in place with the frozen maps and the executed evidence: FACTS-P maps to AC `1,2,4,6`; the materialization fixtures map to `3,6` (INCR-R to `3,5,6`); FK-P maps to `1,2,4,6`; QUOTED-P and ABSENT-N map to `2,4,5,6`; the freeze `parent_ac` values remain authoritative. FK-P and QUOTED-P carry no `dbt_catalog` adapter cell because those fixtures have no catalog input, and every case adapter list equals its `adapter_cells` names, enforced by the acceptance registry. The parent adapter-cell total is 31 (was 33 in the first draft), and the AC #6 impossible case is registered as `87-PARENT-IMPOSSIBLE-CHILD`, child-owned TASK-176 evidence with `parent_reowned: false`, not a parent-reclassified fixture.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Agent-generated 2026-12-04: planner refined TASK-87 as a parent-closure iteration over merged children TASK-173..176. No description written (already present, kept verbatim), no acceptance criteria added (the six original ACs are sufficient; parent-closure obligations live in the frozen inventory), and the plan was written to the empty Implementation Plan field. Adopted assumptions: parent evidence only; cross-layer cardinality means FK plus referenced key metadata parity (numeric join cardinality stays TASK-85/88); 13 canonical dialects; ODCS feature-gated; no protocol wire/schema/version change; parent_signed_off stays false until independent parent review; TASK-91 remains the release gate. Selected from milestone m-3 by board order with all dependencies Done; 0 open ralph PRs (max_in_flight_prs 1). Groma: unmarked, no scan/curation step.

PR #210 (https://github.com/phdah/sql-semantic-protocol/pull/210) opened on branch ralph/TASK-87-adapter-metadata-parity. Two implement-and-verify rounds plus one review fix round: round 1 coder+tester PASS; Standards review APPROVED, Spec review CHANGES_REQUESTED on AC #6 impossible registration and two non-executable dbt_catalog adapter cells; round 2 fix registered 87-PARENT-IMPOSSIBLE-CHILD (child TASK-176 evidence, parent_reowned false), dropped the two dbt_catalog cells, corrected adapter counts 33->31 across freeze/manifest/audit/code-map/acceptance test, and tester re-verified PASS. Evidence: cargo fmt --check, make check, clippy no-default-features/all-features with -D warnings, test no-default-features/all-features, cargo doc no-default-features, the three new targets (6/2/4) and task_173..176 plus coverage_manifest regressions all exit 0. Review was run once; no second review round. parent_signed_off and release_approved stay false; TASK-91 retains the release gate. All six original ACs are evidenced and await independent reviewer confirmation.

Review fix round 1 (current iteration): removed the two stale `dbt_catalog` entries from FK-P and QUOTED-P `cases[].adapters`, aligned the ABSENT-N and DUP-R case adapter lists with their exact `adapter_cells` names, and added a registry assertion that every case adapter list equals its adapter cells (fresh red at FK-P length 4 vs 3, then green). Extracted `tests/common/task_87_freeze.rs` (freeze/case) and `tests/common/task_87_output.rs` (row, source_state, inclusive-lower/no-NULL domain assertion, DuckDB scalar helper), included by `#[path]` in all three parent targets, removing the duplicated helpers. Reconciled the plan fixture table in place with the freeze AC and adapter maps. Checks after the fix: cargo fmt --check; make check; clippy no-default-features/all-features with -D warnings; test no-default-features/all-features; cargo doc no-default-features; the three task_87 targets under both feature sets (4/6/2) all exit 0.

Review fix round 2026-12-04 (PR #210): fixed both changes-requested findings. (1) Removed the two non-executable dbt_catalog entries from 87-PARENT-FK-P and 87-PARENT-QUOTED-P in docs/task-87-acceptance-freeze.json and added tests/task_87_parent_acceptance.rs reconciliation that every case adapters list equals its adapter_cells entries (red first: 'declared adapter list length left: 4 right: 3', then green). (2) Extracted the duplicated helpers into tests/common/task_87_freeze.rs (freeze/case) and tests/common/task_87_output.rs (row/source_state/inclusive-lower-no-NULL assertion/DuckDB scalar), included by #[path] in the three targets, not via tests/common/mod.rs. Plan fixture table updated in place for the adapter counts and AC columns. Honest residual: the parser/adapter bullet in the plan still shows the old FK-P 4 / QUOTED-P 4 cell counts; the trailing Correction 2026-12-04, the audit and the freeze (31 cells) are authoritative and the acceptance registry enforces them. Checks on ac1254e: cargo fmt --check 0, make check 0, clippy --all-targets --no-default-features -D warnings 0, cargo test --no-default-features 0, cargo doc --no-deps --no-default-features 0, clippy --all-targets --all-features -D warnings 0, cargo test --all-features 0, three TASK-87 targets 6/2/4 pass under both feature sets, regressions task_173/174/175/176/coverage_manifest pass. Standards reviewer APPROVED; Spec reviewer APPROVED (non-blocking plan-bullet staleness only). PR label changes-requested cleared; ticket in-review. parent_signed_off and release_approved remain false; TASK-91 retains the release gate. PR: https://github.com/phdah/sql-semantic-protocol/pull/210

Review fix round 2 (2026-12-04, commit 84f66a4 on PR #210): answered the second changes-requested review. (1) Spec hard: replaced the fabricated untyped ABSENT-N parser-cell labels (MissingDeclaredColumnTypes, unresolved_source_schema_explicit) with the observed direct-SQL outcome. Probe: analyze_inputs on the portable filter with no source schema yields no source schema, no residual condition and the exact Ranges [1, +inf) non-null domain for all 13 dialects. The freeze now records expected_domain ranges, exclusive-free lower {inclusive: true, value: 1}, null upper, admits_null false, expected_residual_reasons [], expected_source_schemas 0; the facts test executes every cell and asserts the real domain, condition exactness, empty residuals and empty source schemas (red first on the fabricated label). The genuine dbt/ODCS diagnostics (MissingDeclaredColumnTypes, MissingConstraintSchema, unresolved_relationship_target, ODCS unresolved/type-conflict) remain asserted on the ABSENT-N dbt/ODCS path. (2) Spec secondary: removed the unread bags block from 87-PARENT-QUOTED-P; no test or registry referenced it. (3) Standards: moved shared FILTER, direct-read bundle, direct catalog builder and exact read proof into tests/common/task_87_output.rs by #[path]; targets keep their own histogram/domain/final-state assertions. Non-blocking: JSON fixture parse errors name their file; the stale plan bullet (ABSENT-N named diagnostic, FK-P/QUOTED-P 4 cells) is disclosed here and in the audit but not rewritten in the plan. Tester PASS on 84f66a4: cargo fmt --check, make check, clippy -D warnings no-default/all-features, cargo test no-default/all-features, cargo doc --no-deps --no-default-features, three TASK-87 targets 6/2/4 and task_173..176 plus coverage_manifest regressions all green under both feature sets. PR: https://github.com/phdah/sql-semantic-protocol/pull/210. parent_signed_off and release_approved stay false; TASK-91 retains the release gate.

Review fix round 3 (2026-12-04, commit 987edaa on PR #210): answered the third changes-requested review. (1) Standards: replaced the duplicated PhysicalWriteState::new four-row construction at tests/task_87_parent_materializations.rs with the shared source_state("raw.orders") helper and removed the now-unused PhysicalWriteState import. (2) Standards: extracted the duplicated DuckDB CREATE SCHEMA raw / CREATE TABLE raw.orders(k INTEGER) / INSERT (1),(1),(NULL),(0) seed into tests/common/task_87_output.rs::seed_orders and call it from task_87_parent_facts.rs and task_87_parent_materializations.rs. Non-blocking items left as disclosed: the plan parser/adapter bullet still shows the superseded FK-P 4 / QUOTED-P 4 cell counts (freeze, audit, manifest and acceptance registry are authoritative at 31), and tests/common/task_87_freeze.rs stays a per-task copy by design. Tester PASS on 987edaa: make check, clippy -D warnings with and without default features, cargo test with and without default features, cargo doc --no-deps --no-default-features, the three TASK-87 targets 6/2/4, and task_173/174/175/176 plus coverage_manifest regressions (9/7/15/7/11) all exit 0. parent_signed_off and release_approved stay false; TASK-91 remains the release gate. PR: https://github.com/phdah/sql-semantic-protocol/pull/210

Review fix round 4 (2026-12-04, commit f922757 on PR #210): answered the fourth changes-requested review. (1) Standards blocking: replaced the remaining inlined DuckDB seed in the first task_87_parent_materializations test with tests/common/task_87_output.rs::seed_orders plus a second execute_batch holding only the task87_table and task87_view statements. (2) Non-blocking: moved filter_domain into tests/common/task_87_output.rs and reused it from exact_read_proof, removing the local duplicate in task_87_parent_facts.rs and pruning the now-unused imports. No src/schema/Cargo change, no test weakened or skipped. DuckDB prebuilt 1.5.6 copied from the host cache; nothing downloaded at runtime. Tester PASS on f922757: cargo fmt --check, make check, clippy -D warnings with and without default features, cargo test with and without default features, cargo doc --no-deps --no-default-features, the three TASK-87 targets (6/2/4) and regressions task_173_metadata_authority 13, task_174_materializations 9, task_175_adapter_boundaries 18, task_176_adapter_write_parity 11, coverage_manifest 11 all exit 0. Non-blocking residual: the plan parser/adapter bullet still shows the superseded FK-P 4 / QUOTED-P 4 counts; the freeze, audit, manifest and acceptance registry are authoritative at 31 adapter cells. parent_signed_off and release_approved stay false; TASK-91 retains the release gate. PR: https://github.com/phdah/sql-semantic-protocol/pull/210

Review fix round 5 (2026-12-04, commit d79d58b on PR #210): answered the fifth changes-requested review. (1) Standards/Spec: renamed the 87-PARENT-ABSENT-N adapter cell and case adapter entry from `dbt_catalog_missing_constraint_schema` to `dbt_manifest_missing_constraint_schema`, because the evidence is the `analyze_dbt_manifest_with_schemas` path and requires no warehouse catalog; the parent adapter-cell total stays 31 and FK-P/QUOTED-P are untouched. (2) Standards/Spec: added `odcs_incomplete_source_schema` to the frozen 87-PARENT-ABSENT-N diagnostics and to docs/task-87-acceptance-audit.md, asserted it in the frozen-diagnostics check, and replaced the two loose ODCS `contains` assertions with a set-equality reconciliation between the observed `odcs_*` diagnostic codes and the frozen `odcs_*` codes (red first: the new frozen-diagnostics assertion failed before the freeze edit, then green). (3) Non-blocking: corrected the stale plan parser/adapter bullets in place (13 accepted quoted cells, no parser_rejected claims, observed untyped range outcome, FK-P 3 / QUOTED-P 3, 31 total) and updated the ABSENT-N fixture row. Tester PASS on d79d58b: cargo fmt --check, make check, clippy -D warnings with and without default features, cargo test with and without default features, cargo doc --no-deps --no-default-features, the three TASK-87 targets 6/2/4 under both feature sets, and regressions task_173_metadata_authority 13, task_174_materializations 9, task_175_adapter_boundaries 18, task_176_adapter_write_parity 11, coverage_manifest 11 all exit 0. No src/schema/Cargo change, no test weakened. PR label changes-requested cleared; ticket stays in-review. parent_signed_off and release_approved stay false; TASK-91 retains the release gate. PR: https://github.com/phdah/sql-semantic-protocol/pull/210

Reviewer merge iteration 2026-12-04: both axes APPROVED and tester PASS on PR head fabfe5478211b3d01b38841ca393d7addcec7056; integration against origin/main clean; audit comment posted (https://github.com/phdah/sql-semantic-protocol/pull/210#issuecomment-7420421755). Marking Done with the PR link, all six acceptance criteria checked, and in-review removed as the merge bookkeeping. parent_signed_off and release_approved remain false; TASK-91 retains the release gate. PR: https://github.com/phdah/sql-semantic-protocol/pull/210
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
TASK-87 parent closure merged in PR #210: docs/task-87-acceptance-freeze.json v1 (10 parent fixtures, 130 executed parser cells across 13 dialects, 31 adapter cells, child inventory reconciliation), the three TASK-87 parent test targets over merged children TASK-173..176 (fact ownership, SQL/dbt/ODCS equivalence, materialization evidence with unattested execution, FK/key and quoted-identity parity, fail-closed diagnostics, duplicate-key Residual, impossible AC #6 child evidence), docs audit, coverage-manifest parent entry with parent_signed_off and release_approved false, and a code-map paragraph. No src, schema, protocol-wire or Cargo change. Checks green on both feature sets; TASK-91 remains the release gate.
<!-- SECTION:FINAL_SUMMARY:END -->

## Reviewed finite acceptance contract (2026-10-16)

The existing **AC #1..#6 remain required**. Interpret and verify them through the frozen TASK-87 row of [the backlog acceptance contracts](../../docs/backlog-acceptance-contracts.md), additive to the approved TASK-66 feature/dialect inventory. This specifies a finite **minimum exactness floor**, not permission to omit named feature families or mark unimplemented mandatory cases `Residual`.

1. **Mandatory exact core:** Exact core: authoritative dbt manifest compiled SQL/dependencies/constraints and catalog datatypes, direct SQL DDL and ODCS schema mapped to one canonical fact contract.
2. **Mandatory cross-operator / adapter evidence:** Exact composition: parity for one table model, one view/ephemeral model and one incremental/write scenario with source identity and typed domain checks.
3. **Conditional and non-exact boundary:** Inventory conditional: unavailable warehouse introspection, schema-qualified ambiguous names, unknown test enforcement and FK-only metadata, with explicit diagnostics.

**Acceptance sign-off:** Before implementation, register each original named AC variant as a versioned feature/dialect cell and freeze fixture IDs in `docs/coverage-manifest.json`. Every mandatory core cell needs typed output domains (including NULL and interval inclusivity), positive/rejected membership and `Exact`/`Impossible` physical-source proof as applicable, complete DuckDB source/terminal oracles where executable, and representable SQL/dbt/ODCS parity plus 13-dialect parser equivalence evidence. Conditional cells need a documented parser/runtime boundary, typed `Residual` or justified `Impossible`, named owner, and explicit release disposition, **not a shortcut for missing implementation**. Sign off AC #1..#6 only after required cells and final CI are verified. Do not approve independent release gates through this task.

## Delivery guidance

Implement in the protocol repository before releasing 3.0.0. Do not solve missing protocol facts through sql-tdg heuristics. Update the machine-readable coverage manifest and cross-repo dependency map in TASK-66/91. Independent implementation PRs may land on main while 3.0.0 remains held; no intermediate releases are required.

## Bounded dependency-ordered child execution queue (2026-10-17)

TASK-87 is an **independent parent signoff** and cannot be closed from a narrow passing CI subset. All original AC remain mandatory and unchecked until every child below is Done and merged. Choose first unfinished child with satisfied upstream dependencies; no child depends on TASK-87. `docs/backlog-child-queue-plan.json` is the versioned planning inventory, and each child must register a frozen, executable task-specific acceptance matrix before semantics change.

- **[TASK-173](task-173%20-%20freeze-authoritative-metadata-fact-ownership-and-absence-laws.md)** (1/4): dbt compiled SQL/dependencies/constraints; catalog types; ODCS fields; direct DDL. Fixtures `87-C173-P`, `87-C173-N`.
- **[TASK-174](task-174%20-%20certify-dbt-ephemeral-view-table-and-incremental-semantics.md)** (2/4): dbt materialization tags; producer/write identity; executed vs unexecuted model. Fixtures `87-C174-P`, `87-C174-N`.
- **[TASK-175](task-175%20-%20resolve-schema-aliases-fk-only-source-and-adapter-limitations.md)** (3/4): schema-qualified quoted names; tests; FK-only evidence; missing warehouse metadata. Fixtures `87-C175-P`, `87-C175-N`.
- **[TASK-176](task-176%20-%20certify-sql-dbt-odcs-paired-canonical-parity-across-writes.md)** (4/4): three adapter pairs: table, view/ephemeral, incremental/write; typed source constraints. Fixtures `87-C176-P`, `87-C176-N`.

**Original AC ownership:** #1 -> TASK-173, TASK-174, TASK-175, TASK-176; #2 -> TASK-173, TASK-174, TASK-175, TASK-176; #3 -> TASK-174, TASK-176; #4 -> TASK-173, TASK-175, TASK-176; #5 -> TASK-173, TASK-174, TASK-175, TASK-176; #6 -> TASK-173, TASK-174, TASK-175, TASK-176.

**No premature Done:** mandatory typed exactness cannot be deferred as residual; unverified cells block completion. Positive/NOT TRUE rows, nullable interval output domains, full DuckDB bags, adapter/13-dialect evidence, reviewed conditional vendor cases and final CI are necessary. TASK-91 remains a distinct release decision after TASK-87 closure.
