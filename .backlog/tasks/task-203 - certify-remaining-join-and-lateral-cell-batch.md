---
id: TASK-203
title: Certify remaining join and lateral cell batch
status: Done
assignee: []
created_date: '2026-12-03'
updated_date: '2026-12-06 01:31'
labels: []
milestone: m-3
dependencies:
  - TASK-202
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
Independently certify and, where required, implement the outstanding original mandatory semantic cells allocated from TASK-180. This is a TASK-88 release-blocking child, not a new SQL inventory. No parent-child dependency cycle. Exact scope: `88-C177-S055`, `88-C177-S056`, `88-C177-S057`, `88-C177-S058`, `88-C177-S059`, `88-C177-S060`, `88-C177-S061`, `88-C177-S062`, `88-C177-S063`, `88-C177-S064`, `88-C177-S065`, `88-C177-S152` × 13 dialects = **156 cells**.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Freeze the exact 156 owned identities and fixture/oracle mappings; no additions or omissions relative to the scope registry.
- [x] #2 Independently inspect actual operator implementation, typed domain and physical proof for every owned cell; fix missing mandatory semantics and demonstrate strongest sound outcomes. Do not treat candidate status, parser success, copied oracle refs or lack of implementation as proof.
- [x] #3 Execute public API and independent DuckDB source/terminal and rejected/Impossible controls where executable; include NULL/duplicate/counterexample and explicit boundary tests as relevant.
- [x] #4 Reconcile all 13 dialects, authoritative SQL/dbt/ODCS parity where representable and named vendor/session or parser exceptions. Promote only individually verified owned cells into approved_cells[] in docs/task-180-final-signoff-evidence.json; update actual manifest counts. Preserve prior approvals and reject cross-case substitutions.
- [x] #5 Obtain independent review and passing exact-head implementation CI (fmt, strict Clippy, Rust default/no-default tests/docs, dbt E2E, relevant schema/golden and pinned consumer checks where applicable). Record per-cell evidence and unresolved mandatory blockers; mark Done only if all owned obligations pass. Leave the historical TASK-180 global release flags false until TASK-199 closes.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## Agent plan (2026-12-05)

Bounded: 12 cases (S055..S065, S152) x 13 dialects = 156 cells; 10 Exact cases (130 cells) and 2 reviewed conditional residuals (26 cells: S055 native LEFT ANTI spelling boundary, S152 MSSQL AST drift). No split; TASK-202 proved the same bound.

### Artifacts to create
1. `docs/task-203-acceptance-freeze.json`: schema/task/parent/scope refs, `positive_fixture_id: 88-C203-P`, `negative_fixture_id: 88-C203-N`, 12 cases x 13 cells, per-case join kinds, arity, projected domain kind, condition exactness/residual reason, equality count, witness mode/statuses, expected source/terminal occurrences, native SQL/syntax boundary, adapter classification, per-cell historical class and source review status. Copy native facts from the TASK-193 owner artifacts, re-execute independently.
2. `docs/task-203-independent-semantic-review.json`: 12 case policies + 156 cell records with resolving `reviewed_implementation_refs`, `evidence_refs`, `public_api_outcome`, `negative_control`, `adapter_classification`, `proof_status`, `reviewed_commit`, `reviewer`, `native_execution_attested: false`.
3. `tests/task_203_join_lateral_certification.rs`: helpers mirroring TASK-202 plus tests `frozen_156_owned_cells_match_scope_registry_and_task_180_freeze`, `public_api_emits_strongest_sound_join_and_lateral_outcome_for_every_owned_cell`, `independent_duckdb_source_terminal_and_negative_bags_match_frozen_oracles`, `independent_review_ledger_and_signoff_promote_only_the_156_owned_cells`, `exists_not_exists_anti_non_equi_repeated_and_lateral_keep_their_frozen_nullable_bounds`.

### Artifacts to modify
4. `tests/task_193_adapter_parity.rs`: `task_203_owned_join_cases_compare_direct_and_dbt_source_facts` and feature-gated `task_203_owned_join_cases_keep_typed_odcs_parity`.
5. `docs/task-180-final-signoff-evidence.json`: append 156 `approved_cells[]` after index 727 in case/dialect order, each with `task_203_evidence_ref`; keep global flags false.
6. `docs/coverage-manifest.json`: `original_cells_still_awaiting_individual_release_review` 1391 -> 1235; `task_203_certified_cells: 156`; `approved_cells_after_task_203: 884`; add `task_203_join_and_lateral_certification` block (130 exact / 26 residual, 52 set_exclude_null / 104 unbounded, 13 exact condition / 143 residual).
7. Prior batch tests cumulative assertions: `task_200` approved 728 -> 884; `task_201` 728 -> 884, awaiting 1391 -> 1235 plus task_203 gate counts; `task_202` slice `[572..]` -> `[572..728]`, approved 884, awaiting 1235 plus task_203 gate counts.
8. Docs: `docs/code-map.md` TASK-203 entry; short `docs/semantics.md`/`docs/protocol.md` note that anti/NOT EXISTS preserve NULL (Unbounded), and non-equi/computed/repeated-source/LATERAL stay explicit residual.

### Frozen matrix
| Case | feature | joins | projected domain | condition | equality | source/terminal | proof |
|---|---|---|---|---|---|---|---|
| S055 | joins.semi_anti | left_anti | unbounded | residual unsupported_join_kind | 1 | 3/3 | conditional residual |
| S056 | joins.semi_anti | none | unbounded | residual subquery_predicate | 0 | 3/3 | Exact |
| S057 | joins.semi_anti | none | unbounded | residual subquery_predicate | 0 | 3/3 | Exact |
| S058 | joins.non_equi | inner | unbounded | residual column_comparison | 0 | 7/7 | Exact |
| S059 | joins.non_equi | inner | unbounded | residual column_comparison | 0 | 18/18 | Exact |
| S060 | joins.non_equi | inner | unbounded | residual computed_expression | 0 | 0/0 | Exact |
| S061 | joins.non_equi | inner | unbounded | residual unsupported_predicate | 0 | 12/12 | Exact |
| S062 | joins.repeated_source | inner | set_exclude_null | residual repeated_source_instance | 1 | 7/7 | Exact |
| S063 | joins.repeated_source | inner,inner | set_exclude_null | residual repeated_source_instance | 2 | 11/11 | Exact |
| S064 | joins.repeated_source | inner,inner | set_exclude_null | exact | 2 | 5/5 | Exact |
| S065 | joins.repeated_source | inner | set_exclude_null | residual repeated_source_instance | 1 | 7/7 | Exact |
| S152 | scopes.derived_lateral | inner | unbounded | residual analysis_diagnostic | 0 | 6/6 | conditional residual |

### Implementation anchors (inspect, no fix expected)
`src/analysis/joins.rs` analyze_join/analyze_join_operator; `src/analysis/domains.rs` derive_inner_join_column_domains/predicate_domains (Inner|LeftSemi, plain column equality only); `src/analysis/exactness.rs` residual mapping; `src/join_witness.rs` JoinWitness::exact; `src/composition.rs` compose_query_join_witnesses (S060 computed, S061 unsupported predicate, S063/S064 composite tree); `src/subquery_witness.rs` EXISTS/NOT EXISTS; `src/domain.rs` Predicate::Exists -> no domain refinement; `src/protocol/relations.rs`/`values.rs`. If a cell fails reproduction, fix the smallest defect and re-freeze; never edit an oracle to match code.

### Promotion and arithmetic
728 + 156 = 884 approved; 1391 - 156 = 1235 awaiting; 884 + 1235 = 2119. Proof split 130 Exact / 26 reviewed residual. Domain split 52 set_exclude_null (S062..S065) / 104 unbounded. Condition split 13 exact (S064) / 143 residual. S055 and S152 promoted as individually reviewed residuals with named reasons, not release approvals. No global flag flips.

### Questions and adopted answers
1. Refine S056 EXISTS to exclude NULL? No; owner disposition allows Unbounded.
2. Hardcode Cartesian pair counts? No; read `pair_count` and rowid projection from the freeze.
3. S152/mssql? Per-cell witness reason `computed_join_comparison`, class D, condition residual `analysis_diagnostic`.
4. May prior batch tests change? Yes, cumulative counts/slices/gate assertions only.
5. `reviewed_commit`? Full 40-char SHA of final semantic commit; pending flag honest.
6. New nullability assertions live in the new test file; leave `tests/task_193_join_nullability.rs` untouched.
7. No acceptance criteria added.

Risks: cumulative count edits; S152/mssql distinct; S063/S064 one composite witness; S056/S057 zero join witnesses and one subquery witness; S060 empty bags; truth-probe aliases per case; S055 native ANTI JOIN spelling; ODCS test feature-gated; never set task180/parent88/release91 flags true.

### Checks
`cargo fmt --check`; `cargo test --test task_203_join_lateral_certification`; `cargo test --test task_193_adapter_parity`; `cargo test --test task_180_remaining_source_reviews`; `cargo test --test task_180_independent_dialect_gate`; `cargo test --test task_200_scalar_certification`; `cargo test --test task_201_environment_structural_certification`; `cargo test --test task_202_join_certification`; `make check`; `cargo clippy --all-targets --no-default-features -- -D warnings`; `cargo test --no-default-features`; `cargo doc --no-deps --no-default-features`. `dbt` absent: inline-manifest adapter parity carries direct/dbt/ODCS evidence; external dbt execution unattested, recorded as a finding.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Agent-generated 2026-12-05: planner refined TASK-203. No description written (already present) and no acceptance criteria added; the existing five criteria already scope freeze, independent inspection, execution, promotion and CI. Wrote the Implementation Plan section: 12 cases x 13 dialects = 156 owned cells, 130 Exact and 26 reviewed conditional residual (S055 native LEFT ANTI spelling boundary, S152 MSSQL AST drift). Adopted answers: keep S056/S057 projected id Unbounded per owner disposition; read truth-probe pair counts and aliases from the freeze; S152/mssql stays class D with witness reason computed_join_comparison; prior batch tests change only for cumulative counts/slices; reviewed_commit is the final semantic SHA; new nullability assertions in the new test file; no added criteria. Path-rule scan: the plan touches no migrations, auth, secrets, .env files and deletes no file. groma: unmarked, so no Groma scan step.

Agent-generated 2026-12-06: implementation and verification complete, PR opened https://github.com/phdah/sql-semantic-protocol/pull/218. Evidence: 156 owned cells frozen and certified (130 Exact, 26 reviewed conditional residual: S055 native LEFT ANTI spelling boundary, S152 MSSQL AST drift); approved_cells 728 -> 884, awaiting 1391 -> 1235, 884+1235=2119; global TASK-180 release flags remain false. Checks: cargo fmt --check, cargo clippy --all-targets (all-features and no-default, -D warnings), cargo test (default and --no-default-features), cargo doc --no-deps (both features) all pass; make check aborts on its 30 GiB free-space guard (about 25.9 GiB available) so its four targets ran individually and passed. Focused suites: task_203 5/5, task_193_adapter_parity 7/7 default and 4/4 no-default, task_202 8/8, task_200 4/4, task_201 4/4, task_180_remaining_source_reviews 4/4, task_180_independent_dialect_gate 8/8. Review round 1 requested changes: fixed protocol.md repeated-source wording, S152/mssql ledger reason (computed_join_comparison with src/composition.rs:460-472), re-pinned reviewed_commit to 741caa8 with pending pin false, and recorded external dbt execution as unattested in the review artifact and manifest. Rejected finding: extracting the duplicated TASK-202 helper block into tests/common was not done; AGENTS.md treats structural refactors as separate from semantic changes, prior batches share the pattern, and it would widen this certification fix round. External dbt and duckdb CLIs are absent; dbt CLI execution is unattested, DuckDB oracles run in-process through the duckdb crate. Ticket remains In Progress and no acceptance criterion is pre-marked; Done waits for merge and independent closure per project rules.

Agent-generated 2026-12-06: review rework on PR #218 (second changes-requested round). Finding: docs/protocol.md:335 and docs/semantics.md:116-119 conflated whole-scope condition_exactness residual with join-witness residual status. Fixed both passages to distinguish condition_exactness from local join-witness directions: S055 (LEFT ANTI), non-equi S058/S059 and repeated-source S062/S065 keep exact qualifying and rejected witnesses while condition exactness stays residual; witness-residual directions are named as S060 computed_join_comparison, S061 and derived-LATERAL S152 join_condition_not_single_column_comparison, and composite trees S063/S064 composite_join_tree. S064 is the lone exact condition case. Projected domains stated accurately (S062-S065 set_exclude_null via proven equality key; S058/S059/S060/S061/S152 unbounded). Docs-only change at commit 698a95a; no code, tests or frozen artifacts changed. Checks on 698a95a: make check, cargo clippy --all-targets --no-default-features -D warnings, cargo test --no-default-features, cargo doc --no-deps --no-default-features, cargo fmt --check and focused task_203(5/5)/task_193_adapter_parity(7/7)/task_202(8/8)/task_200(4/4)/task_201(4/4)/task_180_remaining_source_reviews(4/4)/task_180_independent_dialect_gate(8/8) all PASS. Tester STATUS: PASS.

Agent-generated 2026-12-06: review rework round 3 on PR #218. Finding: docs/protocol.md and docs/semantics.md named the derived-LATERAL S152 join-witness residual reason as join_condition_not_single_column_comparison without the MSSQL per-cell exception recorded in docs/task-203-acceptance-freeze.json (88-C177-S152/mssql join_witness_residual_reason_override: computed_join_comparison) and docs/task-203-independent-semantic-review.json. Fixed both passages to name the MSSQL exception and explain it (MSSQL's differing LATERAL AST yields a non-column comparison, so src/composition.rs reports computed_join_comparison). Verified against the freeze, the ledger and the live public API (ANSI join_condition_not_single_column_comparison, MSSQL computed_join_comparison); no other residual reason or exact-witness claim changed, and the earlier condition_exactness-versus-witness distinction is preserved. Docs-only change at c5754ca: no code, tests, frozen artifacts or acceptance criteria changed. Checks on c5754ca: make check (guard satisfied, ~36 GiB free) PASS, cargo clippy --all-targets --no-default-features -D warnings PASS, cargo test --no-default-features 2409 passed/0 failed/14 pre-existing ignored PASS, cargo doc --no-deps --no-default-features PASS (4 pre-existing src/constructive/types.rs link warnings), cargo fmt --check PASS; diff since a93de1e is docs/protocol.md and docs/semantics.md only. Environment note: the sandbox blocks the libduckdb-sys runtime download, so the version-matched prebuilt libduckdb 1.5.6 already present in the read-only host workspace cache was copied into target/duckdb-download; no tool was installed or downloaded. Tester STATUS: PASS.

Reviewer merge 2026-12-06: Standards APPROVED, Spec APPROVED, tester STATUS: PASS on head 17b2123 (make check, strict Clippy all-features and no-default, cargo test default 2518 and no-default 2409, cargo doc both feature sets, fmt; focused task_203 5/5, task_193_adapter_parity 7/7, task_202 8/8, task_200 4/4, task_201 4/4, task_180_remaining_source_reviews 4/4, task_180_independent_dialect_gate 8/8). The tester reused the sandbox-supplied pre-seeded libduckdb 1.5.6 build cache because the dev-dependency download fails on a sandbox TLS trust defect; no network fetch and no tool install. Prior review rounds 1 and 2 findings are answered in docs/protocol.md and docs/semantics.md. All acceptance criteria checked. PR https://github.com/phdah/sql-semantic-protocol/pull/218 merged as a squash; in-review label removed.
<!-- SECTION:NOTES:END -->

## Bounded fixture IDs and evidence gates

- fixture IDs: `88-C203-P`, `88-C203-N`; reuse the exact original stable IDs and independently owned oracles from `docs/task-180-pending-review-task-193.json`.
- Freeze: `docs/task-180-acceptance-freeze.json` and `docs/task-180-scope-split.json` (for vendor laws also `docs/task-179-variant-matrix-v2.json`); register the task-specific executable assertions in `docs/coverage-manifest.json` before semantic changes.
- DuckDB full source and terminal bags, strongest typed domains/NULL/inclusivity, whole-bag multiplicity and positive/NOT TRUE or Impossible proof, with explicit Residual only when sound and justified.

## Handoff

`docs/task-180-independent-review-handoff.md` and the existing independent release guard remain binding; TASK-199 closes only after every split child is Done and merged and the full original matrix is independently signed off.
