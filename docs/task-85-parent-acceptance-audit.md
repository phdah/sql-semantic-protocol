# TASK-85 independent parent acceptance audit

Scope: independently reconcile the six original TASK-85 acceptance criteria with the merged TASK-165..168 terminal cardinality and distribution work. This is a parent closure verification, not a TASK-91 release approval and not an independent reviewer identity.

## Merged prerequisites

| Child | Merged implementation | Acceptance freeze | Executable evidence |
| --- | --- | --- | --- |
| TASK-165 | [#182](https://github.com/phdah/sql-semantic-protocol/pull/182) | `docs/task-165-acceptance-freeze.json` v3 (8 cases) | `tests/task_165_standalone_goals.rs`, `tests/task_165_acceptance_inventory.rs`, `tests/task_165_dialect_matrix.rs`, `tests/task_165_adapter_parity.rs` |
| TASK-166 | [#183](https://github.com/phdah/sql-semantic-protocol/pull/183) | `docs/task-166-acceptance-freeze.json` v2 (6 cases) | `tests/task_166_shared_goals.rs`, `tests/task_166_acceptance_inventory.rs`, `tests/task_166_adapter_parity.rs` |
| TASK-167 | [#184](https://github.com/phdah/sql-semantic-protocol/pull/184) | `docs/task-167-acceptance-freeze.json` v2 (6 cases) | `tests/task_167_joint_terminals.rs`, `tests/task_167_acceptance_inventory.rs`, `tests/task_167_adapter_parity.rs` |
| TASK-168 | [#185](https://github.com/phdah/sql-semantic-protocol/pull/185) | `docs/task-168-acceptance-freeze.json` v2 (7 cases) | `tests/task_168_tuple_fanout.rs`, `tests/task_168_frozen_acceptance.rs`, `tests/task_167_adapter_parity.rs` |

All four children are Done and merged on `main`. Their 27 frozen cases retain their own classifications, review histories, dialect and adapter boundaries. Inventory counts are not evidence of execution.

## Original acceptance criterion crosswalk

| Parent AC | Independent reconciliation |
| --- | --- |
| #1 Requested rows/groups/distincts, histograms, NULL rates, duplicate frequencies and multi-column correlations across connected terminals | TASK-165 owns standalone typed histograms, groups, DISTINCT and duplicates; TASK-166 owns a shared source and both filtered terminals; TASK-167 owns grouped JOIN and window/set terminals; TASK-168 owns correlated tuples. The parent `85-PARENT-SHARED-P` derives its source histogram from the analyzer's feasible `SourceRows` witness and asserts typed values, NULL membership and inclusive non-NULL bounds; `85-PARENT-JOIN-P`, `85-PARENT-SET-P`, `85-PARENT-SET-D`, `85-PARENT-TUPLE-P` and `85-PARENT-LIMIT-P` re-derive exact bags and assert typed `ValueDomain` values plus NULL membership at the public API. Their finite set domains carry the member values themselves; no separate bound object is asserted. |
| #2 Combine join multiplicity, WHERE/QUALIFY, aggregates/HAVING, set ALL/DISTINCT, windows/frames, LIMIT/OFFSET and schema constraints into a whole physical witness | TASK-167 and TASK-168 own the cross-operator composition. Parent `85-PARENT-JOIN-P` shares a complete two-source assignment between JOIN/GROUP/HAVING and a window terminal; `85-PARENT-SET-P` shares it with UNION ALL; `85-PARENT-SET-D` shares it with UNION DISTINCT, which deduplicates the same two source bags to one row per value; `85-PARENT-LIMIT-P` proves ordered LIMIT/OFFSET pages and rejected source rows; `85-PARENT-SCHEMA-P` adds an enforced NOT NULL to a joined source, keeps the conforming snapshot Exact and rejects a violating snapshot as Impossible with `enforced NOT NULL violated`; `85-PARENT-FANOUT-R` keeps the unsupported QUALIFY ranking function typed Residual. |
| #3 Prove feasible, impossible and residual separately; distinguish output cardinality from source rows and expose stable offending constraints | TASK-165, TASK-166 and TASK-168 keep the three outcomes distinct. Parent `85-PARENT-SHARED-N` has an Impossible filtered histogram and an Unsatisfiable `DISTINCT` goal with the stable TASK-165 reason; `85-PARENT-JOIN-N` and `85-PARENT-TUPLE-N` are Impossible with their stable TASK-167 and TASK-168 reason strings respectively; `85-PARENT-LIMIT-P` rejects a wrong page tuple; `85-PARENT-SCHEMA-P` rejects the constraint-violating snapshot with the stable `enforced NOT NULL violated` reason; `85-PARENT-FANOUT-R` is Residual with no fabricated terminal bag. |
| #4 Allow shared source assignments and multiple compatible terminal goals with global feasibility rather than independent recipes | TASK-166, TASK-167 and TASK-168 prove one closed assignment across terminals. Parent `85-PARENT-SHARED-P` reverses the terminal-goal order; `85-PARENT-JOIN-P` reverses the two-source assignment; `85-PARENT-SET-P`, `85-PARENT-SET-D` and `85-PARENT-TUPLE-P` reverse the same assignment for the set-tree and correlated-tuple terminals. None of them multiply independent terminal witnesses. `85-PARENT-SHARED-R` shows an opaque shared terminal fails closed rather than inventing a second source. |
| #5 Execute full output histograms and counts across a cross-operator suite, including impossible and shared-source conflict fixtures | Parent terminal tests replay complete native DuckDB source and terminal bags for the shared source, join/group/window, UNION ALL, UNION DISTINCT, LIMIT/OFFSET and the QUALIFY diagnostic. Impossible count and tuple goals are parent-owned; shared-source conflict is parent-owned. |
| #6 Unit, cross-dialect and differential tests proportional to the feature, plus API, schema, docs and adapters | Child matrices retain 13 canonical parser dialects and their own required or verified SQL/dbt/ODCS adapter records. Parent shared and terminal fixtures loop the same 13 canonical dialects (`postgres` is only an alias of `postgresql`, not a fourteenth dialect). Parent acceptance reconciles all 27 child cases and 351 parser cells without reclassification, and derives the manifest `child_adapter_dialect_oracles_verified` flag from each child freeze's adapter records (TASK-165 `source_adapters`, TASK-166 `cases[].adapter_evidence`, TASK-167 `adapter_policy`, TASK-168 `matrix[].adapter_cells`) instead of asserting a constant. The parent adds no new adapter suite and claims no parent-authored adapter evidence. No production behavior, emitted root or active schema shape changes. |

## Parent-owned frozen fixtures

`docs/task-85-parent-acceptance-freeze.json` v1 and the parent tests were authored together in this change. The freeze records twelve fixed fixtures with 7 Exact, 3 Impossible and 2 Residual outcomes and 156 parent parser-dialect cells (twelve fixtures times thirteen canonical dialects).

- `85-PARENT-SHARED-P`: one `t(k INTEGER)` source bag `[1,1,2,NULL]` supplies a whole terminal of four rows with histogram `{1:2,2:1,NULL:1}` and a filtered terminal of two rows `{1:2}`. Duplicate rows are 1, the NULL fraction is exactly 1/4, and the non-NULL domain is 1..2 inclusive with NULL admitted. Native DuckDB returns `[1,1,2,NULL]` and `[1,1]`.
- `85-PARENT-SHARED-N`: the same source cannot support a filtered `{2:2}` histogram under `WHERE k = 1`. A separate `SELECT DISTINCT k` request of two rows with `{1:2}` is `Unsatisfiable` with the stable TASK-165 reason `DISTINCT permits at most one row per value, including NULL`.
- `85-PARENT-SHARED-R`: `WHERE opaque(k)` is a typed Residual with reason `non_invertible_transformation`; no source or terminal bag is fabricated.
- `85-PARENT-JOIN-P`: `l(id,k,v)` rows `(l0,1,10),(l1,1,20),(l2,2,30),(l3,NULL,40)` and `r(id,k,v)` rows `(r0,1,10),(r1,1,20)` yield one group `(1,4)` over 4 selected of 8 pairs. The window terminal is `[(1,2),(1,2),(2,1),(NULL,1)]`; domains are `k {1,2,NULL}`, `n {4}` and `copies {1,2}`, all exact finite member sets with their NULL membership. Reversing the snapshot list proves the same result.
- `85-PARENT-JOIN-N`: a requested join `n {5:1}` contradicts the complete shared bags with the stable TASK-167 reason; no terminal bag is emitted.
- `85-PARENT-SET-P`: JOIN `HAVING COUNT(*) = 4` shares the same two sources with `SELECT v FROM l UNION ALL SELECT v FROM r`, a six-row set `{10:2,20:2,30:1,40:1}` and domain 10..40. The source assignment is reversed and the proof is unchanged.
- `85-PARENT-SET-D`: the same JOIN and sources with `SELECT v FROM l UNION SELECT v FROM r`. The UNION DISTINCT bag is one row per value, `{10:1,20:1,30:1,40:1}`, four rows over the same two complete source bags, and the domain is 10..40 without NULL. The source assignment is reversed and the proof is unchanged.
- `85-PARENT-SCHEMA-P`: the same JOIN/window witness plus an enforced NOT NULL on `l.v` supplied through the public constraint enrichment API. The conforming snapshot stays Exact with the same grouped terminal and four-row window; a snapshot with `l3.v = NULL` is Impossible with the stable reason `enforced NOT NULL violated`. This proves one schema-constraint family at the composed seam, not every constraint family (see conditional boundaries).
- `85-PARENT-TUPLE-P`: window tuples `{(1,2):2,(2,1):1,(NULL,1):1}` match the closed window bag; per-column marginals alone are not the proof. The exact `k` and `copies` domains are asserted, and reversing the source assignment leaves the proof unchanged.
- `85-PARENT-TUPLE-N`: a different pairing with identical `k` and `copies` marginals is Impossible with the stable TASK-168 correlated-tuple reason.
- `85-PARENT-LIMIT-P`: `ORDER BY v LIMIT 3` yields `(1,10),(1,20),(2,30)` with selected `l#0..l#2` and rejected `l#3`; `LIMIT 2 OFFSET 1` yields `(1,20),(2,30)` with selected `l#1,l#2` and rejected `l#0,l#3`. Both pages assert their typed `k` and `v` domains; a wrong tuple is Impossible with the stable page reason.
- `85-PARENT-FANOUT-R`: `QUALIFY ROW_NUMBER() OVER (PARTITION BY k ORDER BY v) = 1` stays Residual through the unsupported-ranking path. Native DuckDB output is diagnostic only; it is not promoted to a portable order law.

Every parent `Impossible` classification is snapshot-relative: it contradicts the supplied complete physical assignment, not an assertion that no other unspecified source could meet the goals (see `docs/protocol.md`).

## Child inventory reconciliation

The parent freeze indexes **27** child cases and **351** parser cells with no reclassification:

| Child | Freeze shape | Requirement split | Exact / Impossible / Residual | Parser cells |
| --- | --- | --- | --- | --- |
| TASK-165 | `.cases` + `.expected.classification` + `.requirement` | 7 mandatory / 1 conditional | 3 / 4 / 1 | 104 |
| TASK-166 | `.cases` + `.expected.classification` + `.requirement` | 4 mandatory / 2 conditional | 2 / 2 / 2 | 78 |
| TASK-167 | `.matrix` + `.expected` + `.requirement` | 5 mandatory / 1 conditional | 2 / 3 / 1 | 78 |
| TASK-168 | `.matrix` + `.expectation` + `.required` | 6 required / 1 conditional | 3 / 2 / 2 | 91 |

`tests/task_85_parent_acceptance.rs` compares each child's own immutable freeze, including its distinct classification field, fixture roots, 13-dialect list and pinned parser cells. Child classifications are never rewritten by the parent.

## Conditional boundaries and child process exceptions

- Opaque shared-source predicates remain Residual under TASK-166; the parent fixture cites the same `non_invertible_transformation` gap.
- QUALIFY ranking predicates without a supported ranking function remain Residual under TASK-168. The parent query fails closed with `rank query has no supported ranking function`; the native DuckDB bag is diagnostic only.
- Enforced NOT NULL is the only schema-constraint family exercised by the parent composed witness (`85-PARENT-SCHEMA-P`). CHECK, UNIQUE and FOREIGN KEY families on a multi-source whole-source witness are not exercised here; they keep the physical-realization constraint owner and the TASK-91 release disposition, and the parent makes no claim about them.
- Native engine behavior outside DuckDB is not certified by parser acceptance. TASK-91 retains the vendor/session release disposition.
- Disclosed child process exceptions are preserved, not reclassified: TASK-165's historical freeze-timing waiver, TASK-166's owner review waiver, TASK-167's task-specific independent-review waiver and historical v1 exception, and TASK-168's AC1 timing and AC5 independence waivers. Their manifests remain authoritative.

## Plan corrections

- `85-PARENT-TUPLE-N`: the plan's wrong-pair list `{(1,1):2,(2,2):1,(NULL,1):1}` does not preserve the `copies` marginal. It was corrected to `{(1,1):1,(1,2):1,(2,2):1,(NULL,1):1}`, which keeps both `k` and `copies` marginals identical to the true bag while changing the row pairs. The frozen reason string is unchanged.
- `85-PARENT-FANOUT-R`: the plan described implicit NULL ordering as the Residual cause. The public proof fails closed earlier with `rank query has no supported ranking function` for this QUALIFY shape. The fixture remains a typed Residual and the native DuckDB bag remains diagnostic only; the freeze records the actual reason string.
- `85-PARENT-JOIN-P`: the window `copies` histogram is recorded as `{1:2,2:2}` from the actual closed bag; the plan named only the 1..2 inclusive domain.

## Protocol shape and gates

No production behavior, analyzer or physical-proof outcome, adapter outcome or emitted protocol wire shape is changed by this parent verification. The parent APIs are the existing documented additive Rust surfaces; the active emitted root and `schema/protocol.schema.json` are unchanged. The schema golden digest is FNV-1a64 `bf72ccc77023590e` for protocol version `2.0.3`, checked by the acceptance test.

The parent freeze, shared-source and cross-operator tests, child-inventory reconciliation and this audit are recorded in the working tree. `parent_signed_off` and `release_approved` remain false until fresh PR-head CI and the independent parent review pass; TASK-91 retains independent release approval.
