# TASK-86 multi-outcome positive and negative parent acceptance audit

Scope: independently reconcile the nine original TASK-86 acceptance criteria over the merged TASK-169..172 per-terminal vector, constructive rejection, seeded reachability and project-snapshot work. This is parent closure evidence, not a TASK-91 release approval and not an independent reviewer identity. Child freezes stay authoritative and are not reclassified.

## Merged prerequisites

All four children are Done and merged on `main` at head `4837157`. Their frozen shapes and executable evidence are reconciled by `tests/task_86_parent_acceptance.rs`; the parent semantic oracles are separate targets.

| Child | Freeze | Cases | Parser cells | Adapter cells | Parent AC field |
| --- | --- | --- | --- | --- | --- |
| TASK-169 | `docs/task-169-acceptance-freeze.json` v1 | 5 | 65 | 15 (sum of per-case verified SQL/dbt/ODCS statuses) | `original_parent_ac` |
| TASK-170 | `docs/task-170-acceptance-freeze.json` v1 | 6 | 78 | 18 | `original_parent_ac` |
| TASK-171 | `docs/task-171-acceptance-freeze.json` v1 | 3 | 39 | 9 | `original_parent_ac` |
| TASK-172 | `docs/task-172-acceptance-freeze.json` v1 | 5 | 65 | 15 | `original_parent_ac` |
| **Total** | | **19** | **247** | **57** | |

TASK-169 has no `total_adapter_cells` field, so the parent derives its 15 adapter cells from each frozen case's adapter statuses (the three `verified_*` entries per case) and fails on any drift; TASK-170..172 use their declared `total_adapter_cells`. The parent records freeze digests and refuses a changed child freeze.

## Original acceptance criterion crosswalk

| Parent AC | Independent reconciliation |
| --- | --- |
| #1 Coordinate with sql-tdg TASK-35 | Child-owned by TASK-172. `docs/task-172-acceptance-freeze.json` `task_35_decision` cites `docs/coverage-signoff.md` section 1 with `already_approved_not_redecided`, and `tests/task_172_acceptance_inventory.rs::task_35_decision_is_cited_not_redecided` checks it. The parent variant `86-C172-T35-DECISION` records `parent_reowned: false`; no parent fixture re-decides the policy. |
| #2 Per-source-row membership, FALSE/UNKNOWN nonmembership, absence, shared lineage and counterfactual membership | `86-PARENT-MEMBERSHIP-P` re-executes TASK-169 over the frozen six-row source: OR present rows 4 with vectors `[true,true,false,unknown,true,true]`, AND proven absent with `no_source_row_satisfies_predicate` and vectors `[false,false,false,false,unknown,false]`, `t#3` UNKNOWN distinct from FALSE, duplicate `t#1`/`t#5` separate occurrence identities, and T_A/T_B referencing their own `t.a`/`t.b` over the same source. `86-PARENT-COUNTERFACTUAL-N` adds TASK-170 counterfactual samples and TASK-172 set zero-count tuples. `86-PARENT-PROJECT-P` adds project-terminal membership. |
| #3 Jointly feasible positive/negative rows for shared and disjoint sources, conflicting filters, grouping and row-shaping under enforced constraints | `86-PARENT-CONFLICT-P` uses one shared source for two incompatible terminal filters across seeds `0..=15`; `86-PARENT-PROJECT-P` composes four project sources with complementary row filters, grouped HAVING, a window terminal and a two-branch set terminal. An enforced NOT NULL on `t.b` preserves the source constraint and removes NULL samples. |
| #4 Per-terminal provenance, stable outcome identities, Impossible vs Residual | Every parent fixture asserts canonical layer identities. `86-PARENT-NEGATIVE-N` separates TASK-172 `Impossible {requested_rows_unreachable}` from TASK-172, TASK-170 and TASK-171 `Residual {terminal_boolean_witness_not_exact}`; no negative direction is promoted to an exact terminal. `tests/task_86_parent_vectors.rs` also re-executes TASK-169 `86-C169-N-impossible`, `86-C169-N-absence` and `86-C169-N-residual`, keeping the impossible, proven-absence and residual directions distinct. |
| #5 Executable full-project fixtures with exact presence/absence per terminal | `86-PARENT-PROJECT-P` re-executes the four positive TASK-172 cases: nine terminals, complete bags, grouped key-1 survivor plus zero-group absence, window selected `w#0,w#2,w#4` and NOT TRUE `w#1,w#3,w#5`, and set NULL-safe multiplicity. The TASK-172 DuckDB replay target is re-run on the parent head. dbt-core E2E remains the explicit `dbt_e2e_executable_absent` conditional boundary with release gate TASK-91. |
| #6 Unit, cross-dialect and differential evidence, API/schema/docs/adapter paths | The parent freeze records five fixtures, 65 parent parser cells (5 fixtures x 13 canonical dialects), zero new parent adapter cells, 57 reconciled child adapter cells, the root schema golden and this audit. `tests/task_86_parent_acceptance.rs` executes every parser cell across the 13 canonical dialects. No production, schema-wire or adapter outcome changed. |
| #7 All constructive per-terminal rejecting alternatives with typed identities, independent FALSE/UNKNOWN/absence proofs and provenance | `86-PARENT-COUNTERFACTUAL-N` re-executes all five TASK-170 exact cases and compares every alternative identity, goal, leaf path, column, outcome, typed condition, complete joint sample and sample truth against the child freeze. It asserts the typed two-valued impossible leaf and refuses the forbidden single-arm OR alternative. `86-PARENT-CONFLICT-P` adds seeded reachability of the same alternatives. |
| #8 Deterministic seeded selection reaching every feasible alternative, distinct rejected columns, shared constraints, impossible vs residual | `86-PARENT-CONFLICT-P` runs seeds `0..=15`, asserts sorted deterministic seeds, reached equals feasible for both terminals, T1 selections rejecting both `t.a` and `t.b`, the enforced NOT NULL preservation, and the incompatible fixture compatible exactly on `{0,7,12,13}` with conflicts on `t.a`. |
| #9 A OR B right-arm passing is membership, not rejection | `86-PARENT-MEMBERSHIP-P` asserts `t#1` is TRUE for the OR terminal and FALSE for the AND terminal; `86-PARENT-COUNTERFACTUAL-N` asserts the OR alternative set excludes `false/t.a=false;t.b=true`, and each OR alternative is a whole-tree FALSE/UNKNOWN rejection with the present UNKNOWN row distinguished from counterfactual samples. |

## Parent-owned frozen fixtures

`docs/task-86-acceptance-freeze.json` v1 was authored before the parent test targets. Two documented plan-level corrections were applied to v1 during implementation before the final commit, after the first parent test run exposed them. It records five fixtures with four Exact outcomes and one Mixed Impossible/Residual outcome, 65 parser cells and seven parent oracles. The parent cases re-execute the child public APIs only; no child fixture is copied or reclassified.

- `86-PARENT-MEMBERSHIP-P`: TASK-169 OR/AND vectors plus column terminals over the shared six-row source. OR is present with four TRUE occurrences, AND is proven absent with no TRUE occurrence, the right-arm pass is membership, UNKNOWN is distinct from FALSE, and duplicate occurrences remain separate.
- `86-PARENT-COUNTERFACTUAL-N`: TASK-170 exact alternatives over `AND`, `OR`, nested and two-valued predicates plus TASK-172 set zero-count tuples. Every alternative is emitted once with a complete joint sample whose whole canonical tree evaluates to its declared FALSE or UNKNOWN goal; the two-valued leaf keeps `two_valued_predicate_has_no_unknown`; the OR single-arm falsification is never an alternative; the set zero-count tuples `(NULL,7)` and `(2,6)` stay absent.
- `86-PARENT-CONFLICT-P`: TASK-171 seeded selections over `0..=15`. Seeds are deterministic and sorted; reached equals feasible for both terminals; T1 selections reject both `t.a` and `t.b`; an enforced NOT NULL on `t.b` removes NULL samples; the incompatible fixture is compatible exactly on `{0,7,12,13}` and conflicts on `t.a` otherwise with no fabricated combined row.
- `86-PARENT-PROJECT-P`: the four positive TASK-172 project cases and their nine exact terminals, with complete bags, output columns, typed output domains and shape-specific membership.
- `86-PARENT-NEGATIVE-N`: TASK-172 `86-C172-N-impossible` as `Impossible {requested_rows_unreachable}` with no fabricated sources or terminals; TASK-172 `86-C172-N-residual`, TASK-170 `86-C170-N-residual` and TASK-171 `86-C171-N-residual` as `terminal_boolean_witness_not_exact` with their optional terminal identities and no rows.

## Child inventory reconciliation

The parent normalizes each child freeze without rewriting it. All four use `.matrix` cases and per-case `.dialect_cells`; TASK-169 adapter cells are derived from each case's `verified_*` adapter statuses, while TASK-170..172 use their declared `total_adapter_cells`.

| Child | Cases | Parser cells | Adapter cells | Freeze digest (FNV-1a64) |
| --- | --- | --- | --- | --- |
| TASK-169 | 5 | 65 | 15 | `da01a208d7f9383d` |
| TASK-170 | 6 | 78 | 18 | `b292c5b5d05a2085` |
| TASK-171 | 3 | 39 | 9 | `b98980f2bcc0165e` |
| TASK-172 | 5 | 65 | 15 | `2f168fd34c2af885` |

`tests/task_86_parent_acceptance.rs` reads each child freeze directly, verifies the case and parser-cell identities, the 13-dialect matrix, the unique ids and the freeze digest, and derives the 19/247/57 totals. It derives the AC-to-child map from each child's `original_parent_ac` and the AC-to-fixture map from the parent cases plus the child-owned TASK-35 variant. No child classification, outcome or disposition is rewritten.

## Plan corrections and observed classifications

- The plan table's per-fixture `Parent AC` column is superseded by the later acceptance-criterion map in the same plan, which is authoritative. The freeze uses `#6` on all five parent fixtures, `#4` on the membership, conflict, project and negative fixtures, and `#8` only on the conflict fixture.
- The plan named an enforced NOT NULL on `t.a`. `t.a` is the `a IS NOT NULL` leaf, so forbidding NULL there removes the only FALSE region that can reject `t.a` and would make the distinct-rejected-column requirement unprovable. The parent uses an enforced NOT NULL on `t.b`, matching the merged TASK-171 child oracle, which removes NULL `b` samples while T1 still rejects both `t.a` and `t.b`.
- The plan stated that all OR counterfactual samples are absent from the physical source. The frozen OR source deliberately contains `(NULL,0)` as an existing whole-tree UNKNOWN rejection row. The parent freeze records that row as the present rejection sample and the other three OR samples as counterfactual; the parent test asserts the present row's frozen truth is `unknown` and the other three are absent. No child fixture was changed.
- The plan described a child-owned TASK-172 `86-C172-N-impossible` and `86-C172-N-residual` as separate nested oracles. The parent freeze records them as the two negative oracles and the parent reader resolves nested oracle ids without reclassifying the counted `86-C172-N` matrix row.
- The plan's parent parser cells are a parent-level 5 fixtures x 13 canonical dialects acceptance matrix. The child dialect matrices remain authoritative for full child SQL equivalence; the parent cells execute the frozen fixture SQL sets and assert one analyzed layer per statement across every dialect.

## Guard correction

`tests/backlog_queue_contracts.rs` previously searched the whole child ticket for the literal `- [ ] #`, including implementation notes. The merged TASK-172 notes quote that literal while explaining a TASK-171 bookkeeping repair, so the guard failed on a child whose acceptance section is complete. The guard now inspects only the `AC:BEGIN`/`AC:END` section, which is the acceptance it claims to check. This is a guard defect fix, not a TASK-86 semantic or board change.

## Protocol shape and gates

No production behavior, adapter outcome or emitted protocol wire shape changes. The active root and `schema/protocol.schema.json` stay at version `2.0.3`; the recorded schema digest is FNV-1a64 `c8e2cec50ba37cea` and is checked by `tests/task_86_parent_acceptance.rs`. The four sidecar schemas are parsed and their `kind` constants are checked. The coverage manifest adds one flat `task_86_parent_multioutcome_acceptance` entry with `parent_verification_complete: true`, `parent_signed_off: false`, `release_approved: false`, `release_gate: "TASK-91"` and a non-empty remaining gate. TASK-91 remains the independent release decision.
