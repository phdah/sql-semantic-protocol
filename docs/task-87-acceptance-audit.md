# TASK-87 adapter and metadata parity parent acceptance audit

Scope: independently reconcile the six original TASK-87 acceptance criteria with the merged TASK-173..176 metadata ownership, dbt materialization, qualified/FK identity and paired adapter work. This is parent closure evidence, not a TASK-91 release approval and not an independent reviewer identity. Child freezes stay authoritative and are not reclassified.

## Merged prerequisites

All four children are Done and merged on `main`. Their freeze shapes and executable evidence are reconciled by `tests/task_87_parent_acceptance.rs`; parent facts and materialization oracles are separate.

| Child | Freeze | Cases | Parser cells | Adapter cells | Executable evidence |
| --- | --- | --- | --- | --- | --- |
| TASK-173 | `docs/task-173-acceptance-freeze.json` v2 | 8 | 104 | 24 | `tests/task_173_metadata_authority.rs` |
| TASK-174 | `docs/task-174-acceptance-freeze.json` v1 | 7 | 65 | 20 | `tests/task_174_materializations.rs` |
| TASK-175 | `docs/task-175-acceptance-freeze.json` v2 | 8 | 78 | 19 | `tests/task_175_adapter_boundaries.rs` |
| TASK-176 | `docs/task-176-acceptance-freeze.json` v2 | 8 | 65 | 15 | `tests/task_176_adapter_write_parity.rs` |
| **Total** | | **31** | **312** | **78** | |

Child implementation CI and code heads are recorded in `docs/coverage-manifest.json`. The recorded review evidence is a same-account, owner-directed review exception for each child, not independent second-human review.

## Original acceptance criterion crosswalk

| Parent AC | Independent reconciliation |
| --- | --- |
| #1 Map source of truth per fact | TASK-173 owns compiled model SQL, dependency graph, declared constraints/tests, catalog warehouse datatypes and ODCS/direct-DDL schema facts. Parent `87-PARENT-FACTS-P` proves catalog BIGINT wins over the manifest INTEGER, compiled SQL wins over contradicting raw SQL, one dependency edge, and dbt constraint/test provenance with unknown enforcement. Parent `87-PARENT-FK-P` adds the foreign-key and referenced primary-key metadata ownership. |
| #2 Same canonical typed evidence across adapters, no guessed contracts | TASK-173..176 own the adapter mapping. Parent `87-PARENT-EQUIV-P` proves direct SQL, dbt manifest/catalog and ODCS emit the same `SignedInteger{bits: Some(32)}`, `[1, +inf)` non-null domain and complete `[1,1]` read bag; only provenance differs. `87-PARENT-FK-P`, `87-PARENT-QUOTED-P` and `87-PARENT-ABSENT-N` keep representable parity and explicit inability diagnostics separate. |
| #3 dbt materialization evidence without executed-write claims | TASK-174 and TASK-176 own materialization and write evidence. Parent `87-PARENT-TABLE-P`, `87-PARENT-VIEW-P`, `87-PARENT-EPHEMERAL-P` and `87-PARENT-INCR-R` prove table/view/ephemeral/incremental declarations preserve the same read facts while `ProducerExecution` stays `unattested`; incremental has no append or conditional mutation and only a SELECT read surrogate. |
| #4 Qualified identities, quoted names, tests, FK-only sources and source/target types | TASK-175 owns qualified and FK-only resolution. Parent `87-PARENT-QUOTED-P` keeps `"Analytics"."Orders"` distinct from an unquoted alias on postgresql and duckdb; `87-PARENT-FK-P` proves local and referenced types plus FK/key metadata parity; `87-PARENT-ABSENT-N` proves missing FK-only types and unresolved targets fail closed with named diagnostics. |
| #5 Paired SQL/dbt/ODCS equivalence and adapter inability/residual tests | TASK-173..176 own the adapter pairs. Parent `87-PARENT-EQUIV-P` is the paired equivalence fixture; `87-PARENT-INCR-R`, `87-PARENT-QUOTED-P`, `87-PARENT-ABSENT-N` and `87-PARENT-DUP-R` are the explicit residual, boundary and inability fixtures. TASK-197 remains the cross-family exhaustive parity evidence. |
| #6 Unit, cross-dialect and differential tests, with feasible/impossible/NULL/duplicate/residual cases | The parent inventory freezes 10 fixtures, 130 parent parser cells (10 fixtures times 13 canonical dialects), 31 adapter cells and the active schema golden. The named child-owned AC #6 variant `87-PARENT-IMPOSSIBLE-CHILD` cites TASK-176 `tests/task_176_adapter_write_parity.rs::impossible_transition_and_unattested_session_law_remain_distinct`, which asserts `PhysicalTransactionScriptProof::Impossible` for COMMIT without BEGIN and also executes DuckDB; it is child-owned executable evidence, not a reclassified parent fixture (`parent_reowned: false`). `tests/task_87_parent_facts.rs` executes every parser cell; `tests/task_87_parent_materializations.rs` executes the full DuckDB source/terminal and duplicate/NULL partitions; `tests/task_87_parent_acceptance.rs` reconciles the child matrices, registers the child-owned Impossible variant, and refuses premature parent signoff. |

## Parent-owned frozen fixtures

`docs/task-87-acceptance-freeze.json` v1 was frozen before the parent fact and materialization tests. It records 10 fixtures with 7 Exact, 2 Residual and 1 Diagnostic outcomes, 130 parser cells and 31 adapter cells. The AC #6 impossible case is the separately named child-owned variant `87-PARENT-IMPOSSIBLE-CHILD`, not an eleventh parent fixture and not a reclassification of the 10 parent fixtures. FK-P and QUOTED-P have no `dbt_catalog` adapter cell because those fixtures carry no catalog input; their manifest and relationship/ODCS evidence is the executable path.

- `87-PARENT-FACTS-P`: dbt catalog BIGINT, manifest INTEGER, compiled SQL over contradicting raw SQL, one dependency edge, a merged unique key carrying both `dbt_constraint` and `dbt_test` evidence with unknown enforcement, ODCS `external_metadata`, direct DDL `sql_ddl`, output domain `[1, +inf)` without NULL and an exact `[1,1]` read bag. The exact read is proved through a query-only bundle over the same typed source catalog; the constraint-bearing bundle keeps unknown enforcement and never promotes it to Exact.
- `87-PARENT-EQUIV-P`: direct SQL, dbt manifest/catalog and ODCS produce one identity, column, `SignedInteger{bits: Some(32)}`, domain and complete read bag; only source authority differs. Source ordinals are TRUE `[0,1]`, FALSE `[3]` and UNKNOWN `[2]`.
- `87-PARENT-TABLE-P`: dbt table model declares `physical_table` at `analytics.filtered`, `create_table` intent and `unattested` execution; read facts equal direct SQL.
- `87-PARENT-VIEW-P`: dbt view model declares `logical_view`, `create_view` intent and `unattested` execution; read facts equal direct SQL.
- `87-PARENT-EPHEMERAL-P`: dbt ephemeral model is `inline` with no relation and no CREATE statement; read facts equal direct SQL and no materialized write is claimed.
- `87-PARENT-INCR-R`: dbt incremental model keeps a named relation and `unattested` execution with no append or conditional mutation. The native DuckDB SELECT read surrogate is diagnostic only; no executed target state is claimed.
- `87-PARENT-FK-P`: direct DDL, a dbt relationships test plus parent declared primary key, and an ODCS relationship plus parent `primaryKey` agree on `(raw.orders.parent_id) -> (raw.parents.id)`, the referenced `(id)` key, local/referenced `SignedInteger{bits: Some(32)}` types and unknown enforcement. No numeric join cardinality is represented or claimed.
- `87-PARENT-QUOTED-P`: direct SQL and dbt preserve `"Analytics"."Orders"` on postgresql and duckdb and do not collapse it onto an unquoted alias. ODCS records an explicit quoting boundary: an explicitly quoted `physicalName` string is preserved exactly, an unquoted spelling folds differently, and no guessed equivalence is admitted.
- `87-PARENT-ABSENT-N`: missing declared column types, missing FK-only target types and an unresolved relationship target fail closed with named diagnostics, and absent ODCS types emit the `odcs_unresolved_data_type` and `odcs_incomplete_source_schema` diagnostics, with no fabricated type, key or schema; an ODCS datatype conflict returns `OdcsError::DatatypeConflict`.
- `87-PARENT-DUP-R`: a duplicate `k = 1` under a declared unique dbt test with unknown enforcement stays `Residual { gap: UnprovedConstraint }`, not Exact; FALSE ordinal 3 and UNKNOWN ordinal 2 remain explicit and no enforcement is fabricated.

## Child inventory reconciliation

The parent normalizes each child's immutable shape without rewriting it:

| Child | Case field | Parser-cell field | Adapter-cell field | Cases | Parser cells | Adapter cells |
| --- | --- | --- | --- | --- | --- | --- |
| TASK-173 | `cases` | `dialect_cells` | `adapter_cells` | 8 | 104 | 24 |
| TASK-174 | `variants` | `parser_equivalence_cells` | `adapter_cells` | 7 | 65 | 20 |
| TASK-175 | `cases` | `dialect_cells` | `adapter_cells` | 8 | 78 | 19 |
| TASK-176 | `cases` | `parser_cells` | `adapter_cells` | 8 | 65 | 15 |

`tests/task_87_parent_acceptance.rs` reads each child freeze directly, verifies the recorded field names, fixture ids, dialect list, counts and unique ids, and sums the preserved cells to 31 cases, 312 parser cells and 78 adapter cells. It also derives the AC-to-child map from each child's own parent-AC field (`original_parent_ac`, `parent_ac_mapping` or `parent_ac`, with TASK-176 recorded in the coverage manifest) and derives the AC-to-fixture map from the parent cases. No child classification, outcome or disposition is rewritten.

## Conditional boundaries and disclosed child process exceptions

- Incremental execution remains unattested. `87-PARENT-INCR-R` keeps the target state, strategy, append and conditional mutation unproven; only a DuckDB SELECT read surrogate is diagnostic.
- FK and key metadata are Exact; enforcement and numeric join cardinality are not. The protocol has no numeric join-cardinality representation, so the parent records `not_represented` and leaves numeric join cardinality to the existing TASK-85/TASK-88 scope.
- ODCS has no portable identifier-quoting declaration. An explicitly quoted `physicalName` string is preserved exactly, but an unquoted spelling is dialect-folded; the parent adapter cell records `not_representable` for portable quoted-identity equivalence and the test asserts no guessed equality.
- Unavailable warehouse introspection, missing declared types, missing FK-only types and unresolved targets fail closed with named diagnostics; they never become guessed contracts.
- Duplicate rows under a declared unique test with unknown enforcement stay Residual; the parent does not fabricate enforcement.
- Only DuckDB native source and terminal bags are executed. Parser equivalence across the 13 canonical dialects is not vendor runtime proof; TASK-91 retains the vendor/session release decision.
- Disclosed child process exceptions are preserved, not repaired: all four child manifest entries record an owner-directed same-account review exception; TASK-176 additionally records the original v1 write-oracle process deviation. These are not independent second-human reviews.

## Plan corrections and observed classifications

- The plan anticipated explicit parser-rejected cells for the quoted fixture. All 13 canonical dialects accept `SELECT k FROM "Analytics"."Orders" WHERE k >= 1` with the quoted catalog; the freeze records the observed 13 accepted cells, not invented rejections.
- The plan described ODCS as recording `not_representable`. The observed adapter preserves an explicitly quoted `physicalName` string exactly, so the parent distinguishes two facts: exact quoted-string preservation is representable, while a portable cross-dialect quoted-identity equivalence is not. The adapter cell keeps `not_representable` for the portable equivalence and the test proves an unquoted spelling is not guessed equal.
- The plan expected an exact `[1,1]` bag for `87-PARENT-FACTS-P` alongside unknown dbt constraint/test enforcement. The parent proves the read bag through a query-only bundle over the same typed source catalog and asserts the constraint-bearing bundle separately as unknown enforcement; it does not treat a declared unique test as an executed constraint.
- The plan inventory did not register an Impossible parent fixture. AC #6's impossible case is covered by the named child-owned TASK-176 variant `87-PARENT-IMPOSSIBLE-CHILD` (`PhysicalTransactionScriptProof::Impossible` for COMMIT without BEGIN, executed on DuckDB). It is recorded with `parent_reowned: false` and is not an eleventh parent fixture.
- The plan table's stale AC columns are superseded by the frozen maps: `87-PARENT-FACTS-P` is `[1,2,4,6]` and `87-PARENT-TABLE-P` is `[3,6]`. The freeze is authoritative.
- The plan listed four adapter cells for FK-P and QUOTED-P. Both claimed a `dbt_catalog` cell even though their fixtures parse manifests/relationships/ODCS and carry no catalog input; those two cells are removed. FK-P and QUOTED-P now have 3 cells each and the parent total is 31.
- The untyped direct-SQL parser cells do not produce a dbt diagnostic: `analyze_inputs` on the portable filter emits no source schema, no residual condition and the exact `[1, +inf)` non-null range for every canonical dialect. The freeze records `expected_domain: "ranges"`, an empty `expected_residual_reasons`, and `expected_source_schemas: 0`. `MissingDeclaredColumnTypes` remains a dbt-artifact diagnostic on the `87-PARENT-ABSENT-N` dbt evidence path, not a direct-SQL parser outcome.

## Protocol shape and gates

No production behavior, adapter outcome or emitted protocol wire shape changes. The active root and `schema/protocol.schema.json` stay at version `2.0.3`; the recorded schema digest is FNV-1a64 `c8e2cec50ba37cea` and is checked by `tests/task_87_parent_acceptance.rs`. The coverage manifest adds one flat entry, `task_87_parent_metadata_parity_acceptance`, with `parent_verification_complete: true`, `parent_signed_off: false`, `release_approved: false`, `release_gate: "TASK-91"` and a non-empty remaining gate. TASK-91 remains the independent release decision.
