---
id: TASK-200
title: Certify remaining scalar comparison and arithmetic cells
status: Done
assignee: []
created_date: '2026-12-03'
updated_date: '2026-12-05 20:01'
labels: []
milestone: m-3
dependencies:
  - TASK-180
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
Independently certify and, where required, implement the outstanding original mandatory semantic cells allocated from TASK-180. This is a TASK-88 release-blocking child, not a new SQL inventory. No parent-child dependency cycle. Exact scope: `88-C177-S020`, `88-C177-S021`, `88-C177-S022`, `88-C177-S023`, `88-C177-S024`, `88-C177-S025`, `88-C177-S026`, `88-C177-S033`, `88-C177-S034`, `88-C177-S035`, `88-C177-S036` × 13 dialects = **143 cells**.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Freeze the exact 143 owned identities and fixture/oracle mappings; no additions or omissions relative to the scope registry.
- [x] #2 Independently inspect actual operator implementation, typed domain and physical proof for every owned cell; fix missing mandatory semantics and demonstrate strongest sound outcomes. Do not treat candidate status, parser success, copied oracle refs or lack of implementation as proof.
- [x] #3 Execute public API and independent DuckDB source/terminal and rejected/Impossible controls where executable; include NULL/duplicate/counterexample and explicit boundary tests as relevant.
- [x] #4 Reconcile all 13 dialects, authoritative SQL/dbt/ODCS parity where representable and named vendor/session or parser exceptions. Promote only individually verified owned cells into approved_cells[] in docs/task-180-final-signoff-evidence.json; update actual manifest counts. Preserve prior approvals and reject cross-case substitutions.
- [x] #5 Obtain independent review and passing exact-head implementation CI (fmt, strict Clippy, Rust default/no-default tests/docs, dbt E2E, relevant schema/golden and pinned consumer checks where applicable). Record per-cell evidence and unresolved mandatory blockers; mark Done only if all owned obligations pass. Leave the historical TASK-180 global release flags false until TASK-199 closes.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## Agent plan (2026-12-05)

Scope decision: no ticket split. The 11 cases share six canonical owners and all source/terminal oracles already exist. One bounded PR: freeze, per-cell evidence ledger, certification test, adapter-test extension, 143 ledger promotions.

### 0. Banner
No Groma steps: the ticket is unmarked.

### 1. Freeze the exact 143 identities
Create `docs/task-200-acceptance-freeze.json`, mirroring `docs/task-180-acceptance-freeze.json` and the batch shape of `docs/task-180-scope-split.json:15-31`.
- Fields: `schema_version`, `task_id: "TASK-200"`, `parent: "TASK-88"`, `scope_source: "docs/task-180-scope-split.json"`, `task_180_freeze`, `positive_fixture_id: "88-C200-P"`, `negative_fixture_id: "88-C200-N"`.
- 13 dialects in canonical order: ansi, bigquery, clickhouse, databricks, duckdb, generic, hive, mssql, mysql, postgresql, redshift, snowflake, sqlite.
- Exactly 11 cases: `88-C177-S020`..`S026`, `S033`..`S036`.
- Per case: `id`, `original_sql`, `feature_id`, `owner: "TASK-192"`, `owner_review_ref`, `adapter_review_ref`, `original_canonical_class: "C"`, `typed_outcome_policy`, `condition_exactness`, `residual_reason`, `native_oracle`, and 13 `cells` each with `id: "<case>/<dialect>"` and `dialect`.
- Test must prove set equality against both the scope registry batch and the TASK-180 freeze cell identities. No addition or omission.

### 2. Inspect the actual implementation for every family
Record `file:line` inspection in the review ledger (not prose only). Expected strongest sound outcomes:
| Cases | Construct | Owner to inspect | Expected outcome |
|---|---|---|---|
| S020, S022, S025 | safe LIKE prefix / escaped underscore | `src/analysis/predicates.rs:89-140,520-614`, `src/analysis/exactness.rs:762` | `LikePrefix`; typed TRUE/NOT TRUE only with declared `BinaryCollation` + `NoCharPadding`; projected `id` Unbounded |
| S021 | ILIKE | `src/analysis/predicates.rs:447` -> `src/analysis/expressions.rs:407`, `src/analysis/exactness.rs:827` | explicit unsupported/BooleanExpression predicate; Residual `computed_expression`; `id` Unbounded |
| S023 | SIMILAR TO | same catch-all | same |
| S024 | POSIX `~` | same catch-all | same |
| S026 | COLLATE | same catch-all | same |
| S033 | signed integer overflow | `src/analysis/functions.rs:457-492`, `src/analysis/output.rs:1495-1560`, `src/analysis/arithmetic_domains.rs:107,224,658,708,825`, `src/boolean_witness/numeric.rs:244-261` | condition exact; output `ValueDomain::Unknown`; no successful finite value; native DuckDB evaluation error |
| S034 | TIMESTAMP + INTERVAL | `src/analysis/expressions.rs:328-334` | explicit unsupported interval law; Residual `computed_expression`; `id` Unbounded |
| S035 | AT TIME ZONE | `src/analysis/expressions.rs:321-327` | explicit unsupported timezone law; Residual `computed_expression`; `id` Unbounded |
| S036 | CAST(created_at AS DATE) | `src/analysis/expressions.rs:375-404`, `src/analysis/temporal_literals.rs:75-101` | explicit unsupported non-identity temporal cast; Residual `computed_expression`; `id` Unbounded |
Each case must still be a `ProtocolStatement::Query` with one explicit output domain, never whole-statement `UnsupportedStatement` or parser error. If that fails, fix only the canonical owner; do not rewrite the public protocol.

### 3. First failing test
New `tests/task_200_scalar_certification.rs`, red first: `frozen_143_owned_cells_match_scope_registry_and_task_180_freeze` (uses `include_str!("../docs/task-200-acceptance-freeze.json")`).

### 4. Public-API outcome test
`public_api_emits_strongest_sound_scalar_outcome_for_every_owned_cell`: for all 143 cells execute `analyze_sql` with the public dialect parser; assert Query, one output column with explicit domain; S020/S022/S025 with `VARCHAR` catalog + both laws -> typed witness, without a law -> no exact witness, `id` Unbounded (mirror `tests/task_192_string_witness.rs:60-104`); S021/S023/S024/S026/S034/S035/S036 -> residual/computed_expression + `id` Unbounded; S033 -> condition exact + `ValueDomain::Unknown`, no finite set/range.

### 5. Independent DuckDB test
`independent_duckdb_source_terminal_and_negative_bags_match_frozen_oracles`: inline DuckDB as in `tests/task_192_native_partitions.rs:192` and `tests/task_180_scalar_native.rs:163`. S020/S021/S022/S025: 7-row `customers` setup from `docs/task-192-acceptance-freeze.json` string-pattern oracles; assert exact selected/false/unknown ids incl. duplicate `A_foo` (ids 3,7) and NULL name (id 6). S023/S024/S026: 10-row setup from `docs/task-192-native-partitions.json`; assert expected TRUE/FALSE/UNKNOWN/NOT TRUE rowids. S034/S035/S036: temporal setup, same four partitions incl. NULL timestamp and midnight boundary. S033: DuckDB prepare/query error matching `evaluation_error`. Assert public domain over-approximates every emitted native row (`tests/task_192_typed_soundness.rs:126`).

### 6. Adapter parity
Extend `tests/task_192_adapter_parity.rs` with `task_200_owned_scalar_cases_compare_direct_dbt_and_odcs`, reusing `direct_catalog`, `dbt_source_bundle`, `compiled_dbt_domains`, `odcs_catalog` (`:226`, `:280`). Compare canonical output domain and exactness across direct SQL, dbt manifest and ODCS where representable for S020-S026 and S034-S036. S033: explicit `unrepresentable_source_free_scalar`.

### 7. Independent review ledger
Create `docs/task-200-independent-semantic-review.json`: 143 records (one per cell) with `id`, `dialect`, `reviewed_implementation_refs`, `public_api_outcome`, `native_evidence_ref`, `negative_control`, `adapter_classification`, `proof_status: "reviewed_conditional_residual"`, `evidence_refs`, `reviewed_commit`, `reviewer`, `native_execution_attested: false`; plus case-level objects (SQL, feature, owner refs). Test asserts exactly 143 unique ids mapping 1:1 to frozen cells.

### 8. Promote into the TASK-180 signoff ledger
Append 143 entries to `docs/task-180-final-signoff-evidence.json` `approved_cells` after the existing 338, preserving prior entries byte-for-byte. Required fields per `tests/task_180_independent_dialect_gate.rs:719-764,1094-1100`: `id`, `source_case_id`, `dialect`, `original_sql`, `feature_id`, `semantic_owner`, `owner_review_ref`, `adapter_review_ref`, `original_canonical_class`, `reviewer`, `reviewed_commit`, `native_source_and_terminal_oracle`, `typed_domain_and_null_bounds`, `negative_or_impossible_direction`, `sql_dbt_odcs_evidence`, `vendor_session_disposition`, `proof_status`, `native_execution_attested`, `native_execution_evidence`, `scope`, plus binding `source_review_cell` (`docs/task-180-pending-review-task-192.json#<cell>`) and `task_200_evidence_ref`. All 143 use `proof_status: "reviewed_conditional_residual"`, `native_execution_attested: false`. S033 domain text: native evaluation error; public domain Unknown; no successful finite value. Do not edit the pending-review dispositions.

### 9. Live manifest counts
`docs/coverage-manifest.json`: `original_cells_still_awaiting_individual_release_review` 1781 -> 1638; add `task_200_certified_cells: 143`, `approved_cells_after_task_200: 481`, and a `task_200_scalar_certification` entry (owner, parent, status, freeze, independent review, 11 cases, 143 cells, evidence/adapter tests, native engine DuckDB, `external_vendor_native_execution_attested: false`, `parent_task88_signed_off: false`, `release_approved: false`). Required by `tests/task_180_independent_dialect_gate.rs:1126`.

### 10. Code map and gates
Add a short TASK-200 line to `docs/code-map.md`. Run: `cargo fmt --check`; `cargo clippy --all-targets --all-features -- -D warnings`; `cargo test`; `cargo clippy --all-targets --no-default-features -- -D warnings`; `cargo test --no-default-features`; `cargo doc --no-deps`; `cargo doc --no-deps --no-default-features`; `make check`. Leave `task180_signed_off`, `parent88_signed_off`, `release91_approved` false.

### Risks
Count drift (1781 -> 1638); provenance substitution; candidate-ledger churn; S033 over-claim; invented id bounds; string/temporal law leakage; adapter scope for S033; global flags must stay false.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Agent-generated 2026-12-05: planner refined the plan. No acceptance criteria were added; the existing five criteria are unchanged and no description was written (already present). Implementation Plan appended under '## Agent plan (2026-12-05)' with the 143-cell freeze, per-cell evidence format, promotion fields, manifest counts and check list. Questions, assumptions and adopted answers recorded below.

Agent-generated 2026-12-05: planner questions, assumptions and adopted answers (autonomous mode; every recommendation adopted). Q1 S034/S035 exactness: retain explicit Residual with named calendar/DST/session laws, do not implement a portable interval/timezone model (no over-claim). Q2 S033 ledger status: promote as reviewed_conditional_residual, while the task-owned review records the exact condition plus ValueDomain::Unknown. Q3 pending-review dispositions docs/task-180-pending-review-task-192.json: keep them as candidate records; put independent inspection in the new TASK-200 ledger, edit only if executable evidence contradicts a candidate. Q4 adapter test location: extend tests/task_192_adapter_parity.rs and reuse its direct/dbt/ODCS helpers (DRY). Q5 ticket split: no split, one bounded PR, because all 11 cases share the freeze, oracle sources, promotion ledger and adapter test. Q6 fixtures 88-C200-P/88-C200-N: batch-level identities mapping to the 10 successful-terminal cases and the 1 native evaluation-error control, never new SQL variants. Cross-cutting assumptions: contractible-only fixes stay inside the existing canonical owners; no public protocol shape change; all 143 cells remain source-bounded reviewed_conditional_residual with native_execution_attested false; task180_signed_off, parent88_signed_off and release91_approved stay false for TASK-199.

Agent-generated 2026-12-05: PR opened https://github.com/phdah/sql-semantic-protocol/pull/215 (branch ralph/TASK-200-scalar-comparison-arithmetic-cells, head 1c61dba). Checks at head: cargo fmt --check exit 0; cargo clippy --all-targets --all-features -- -D warnings exit 0; cargo test 2495 passed / 0 failed / 14 pre-existing ignored; cargo clippy --all-targets --no-default-features -- -D warnings exit 0; cargo test --no-default-features 2388 passed / 0 failed / 14 ignored; cargo doc --no-deps and --no-default-features exit 0 (4 pre-existing intra-doc warnings in src/constructive/types.rs); make check exit 0. Focused: task_200_scalar_certification 4 passed, task_192_adapter_parity 6 passed, task_180_independent_dialect_gate 8 passed, task_180_remaining_source_reviews 4 passed. Standards review APPROVED; Spec review CHANGES_REQUESTED (wrong reviewed_commit, wrong implementation refs, self-asserted reviewer identity) fixed in 1c61dba (evidence commit a55dc6c pinned, refs corrected and resolved by test, reviewer identity recorded). AC#1-#4 met with tests; AC#5 exact-head GitHub CI remains the merge gate. TASK-180/88/91 flags remain false.

2026-12-05 reviewer: merged PR https://github.com/phdah/sql-semantic-protocol/pull/215. Standards APPROVED, Spec APPROVED, checks PASS at head b141350 (all local checks and exact-head GitHub CI run 47557716514 green). No path-rule matches; no Groma label. Acceptance criteria #1-#5 verified met.

Agent-generated 2026-12-05 (TASK-201 fix round): checkpoint the five verified acceptance criteria on this Done task. Its certified evidence (docs/task-200-acceptance-freeze.json, docs/task-200-independent-semantic-review.json, tests/task_200_scalar_certification.rs, 91 promoted signoff records, manifest counts) and merged PR #215 satisfy them; tests/backlog_queue_contracts.rs requires Done children to carry no unchecked criterion.
<!-- SECTION:NOTES:END -->

## Bounded fixture IDs and evidence gates

- fixture IDs: `88-C200-P`, `88-C200-N`; reuse the exact original stable IDs and independently owned oracles from `docs/task-180-pending-review-task-192.json`.
- Freeze: `docs/task-180-acceptance-freeze.json` and `docs/task-180-scope-split.json` (for vendor laws also `docs/task-179-variant-matrix-v2.json`); register the task-specific executable assertions in `docs/coverage-manifest.json` before semantic changes.
- DuckDB full source and terminal bags, strongest typed domains/NULL/inclusivity, whole-bag multiplicity and positive/NOT TRUE or Impossible proof, with explicit Residual only when sound and justified.

## Handoff

`docs/task-180-independent-review-handoff.md` and the existing independent release guard remain binding; TASK-199 closes only after every split child is Done and merged and the full original matrix is independently signed off.
