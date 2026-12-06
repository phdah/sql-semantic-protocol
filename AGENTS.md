# sql-semantic-protocol Agent Instructions

See [README.md](README.md) for the project overview: take a SQL string in any [sqlparser](https://docs.rs/sqlparser/latest/sqlparser/) dialect and
emit an opinionated, human/AI readable protocol describing the query's output (column
intervals, surviving columns, upstream dependencies). This file holds principles only.

## Guiding Principles

**Never over-claim** The protocol is only useful if it can be trusted. When the analysis
cannot determine something (an unsupported statement, an opaque function, a construct not
yet handled), represent it explicitly as unknown or unsupported in the output, or return
an error. Never silently drop it, and never guess. A conservative answer (e.g. "interval
unbounded") is always preferable to a wrong precise one.

**Outcome-first definition of done** This project exists to derive trustworthy outcome
constraints, especially allowed value domains and their lower/upper interval bounds. This
project-wide Definition of Done applies to every existing and future backlog task; task-specific
acceptance criteria are additive to it. Any task that adds or changes supported SQL semantics is
not done when parsing, normalization, dependency discovery, or lineage alone works. The strongest
safely provable outcome value domain must also be represented in the protocol and preserved through
composition. If a precise domain cannot be proven, emit an explicit unbounded, unknown, or
unsupported outcome rather than omitting the outcome or guessing. Tests for semantic features must
assert the resulting outcome domains, including bounds and inclusivity where applicable, in
addition to any parser, graph, or lineage assertions. Infrastructure-only tasks must preserve the
existing outcome-domain contract and its tests. When creating future tasks, treat this rule as an
inherited Definition of Done rather than copying the same checklist into every task.

**Separation of concerns** Keep three layers apart: parsing (sqlparser produces the AST),
analysis (walks the AST and builds the semantic model), and emission (serializes the model
into the protocol format). The CLI in `main.rs` only reads input, calls the library, and
writes output. It holds no analysis logic.

**Focused modules and canonical ownership** Prefer small, cohesive files organized by semantic responsibility. When a file grows to span multiple distinct responsibilities, extract focused modules while preserving the canonical owner of each fact, public APIs, serialized protocol contract, and behavior. Avoid arbitrary size limits, fragmentation, and duplicated abstractions. Treat structural refactors separately from semantic changes and verify unchanged outcomes.


**Code navigation** Before editing a semantic feature, consult [the code map](docs/code-map.md) to locate its canonical owner and focused tests; expand into related modules only when needed. Keep the map up to date when responsibilities move.

**Canonical semantic graph**
The protocol is an application-independent semantic representation,
not an implementation tailored to any particular consumer.

Model relational operations, expressions, and dependencies as a
canonical, reference-based graph with stable identities. Each
semantic fact should have one authoritative representation, with
explicit references connecting producers, consumers, and outcomes.

Prefer symbolic composition over duplicating or expanding transitive
semantics. Preserve provenance, constraints, uncertainty, and proof
strength throughout the graph.

Independent consumers must be able to reason about transformations,
their outcomes, and their dependencies using only the protocol,
without reparsing SQL or reconstructing missing semantics.

Keep consumer-specific concerns such as data generation,
optimization objectives, and SQL rendering outside the canonical
semantic model.

**Protocol-owned conformance suite** The protocol repository owns canonical SQL/dbt conformance
fixtures, expected semantic outcomes and sound physical-proof classifications. Consumers
(including sql-tdg) may pin a protocol commit or release and reuse the suite, but this
repository must not depend on a consumer's Git SHA or treat a consumer's test corpus as
authoritative. A parsing success is not by itself a source-level constructive proof;
consumer-specific generation, scheduling and rendering oracles remain downstream.

**Adapter parity for canonical semantics** Canonical protocol semantics are source-independent.
Whenever a protocol capability is added or changed, evaluate every currently supported evidence
source and adapter that can provide the same fact. If a source can provide equivalent evidence, the
change is not complete until that adapter translates the evidence into the same canonical protocol
representation and tests cover that path. Do not make one adapter the de facto owner of canonical
semantics or leave representable adapter parity as a follow-up. When a source cannot provide or
safely prove equivalent evidence, preserve that limitation explicitly instead of inventing or
silently omitting semantics.

For dbt specifically, use the authoritative artifact for each fact rather than approximating it
from another artifact: for example manifest.json owns model SQL, identity, dependencies, declared
constraints, and data tests, while catalog.json owns warehouse-introspected columns and datatypes.

**Library first, thin binary** Core logic lives in a library crate (`src/lib.rs`) with a
small public API, e.g. a function taking SQL text plus a dialect and returning
`Result<Protocol, Error>`. The binary is a thin wrapper around it. This keeps the analysis
reusable and testable without spawning a process.

**Contain the sqlparser dependency** sqlparser AST types are an input format, not part of
our domain. They may appear in the analysis layer, but never in the public protocol types.
Conversion from AST to domain model happens at one explicit boundary, so a sqlparser
upgrade only touches that boundary.

**Dialect is injected, never hardcoded** The dialect is chosen by the caller and passed
in. Analysis code must not assume a specific dialect. Every semantic feature is implemented
for every dialect exposed through sqlparser whenever that dialect parses the construct into a
supported AST shape. Never gate core semantic behavior on a dialect name. Dialect-specific
behavior is acceptable only when sqlparser exposes materially different AST semantics that
cannot be handled generically; isolate and name that behavior explicitly. Tests for new semantic
features must exercise every dialect name exposed by the project for shared syntax and for
relevant syntax variants. Runtime dialect support must delegate to
`sqlparser::dialect::dialect_from_str`; do not maintain a production dialect whitelist. If
sqlparser accepts a variant for a dialect, semantic behavior must be identical at the protocol
level unless the dialect genuinely changes its meaning. If sqlparser
rejects that syntax for a dialect, tests should make that parser-boundary limitation explicit
rather than silently omitting the dialect. Add focused dialect-specific fixtures only for deeper
coverage of materially different syntax or AST variants.

**Single source of truth (DRY)** Before introducing a constant, mapping, collection,
fixture, configuration value, helper, or piece of logic, check whether the same concept already
exists elsewhere in the repository. Reuse it directly when ownership is already clear; otherwise
extract the concept to the narrowest shared module that naturally owns it and have all callers
depend on that definition. Do not maintain copied representations that must be kept synchronized
by hand. Duplication is acceptable only when the values or behavior are intentionally independent;
make that distinction explicit in naming or structure so future changes do not accidentally couple
them.

**Strict types** Model the domain with types, not strings. Use enums for any fixed set of
values (comparison operators, clause kinds, bound inclusivity), newtypes for identifiers
that must not be mixed up (e.g. `ColumnName` vs `TableName`), and structs with named
fields over tuples. Prefer exhaustive `match`; avoid `_ =>` catch-alls on domain enums so
that adding a variant forces every call site to be revisited. When matching on large
sqlparser enums, a catch-all is acceptable only if it maps to an explicit
unsupported/unknown result, never to a silent no-op.

**Make invalid states unrepresentable** Parse, don't validate. Construct domain values
through constructors that enforce their invariants (e.g. an interval whose lower bound
does not exceed its upper bound), and keep fields private when an invariant must hold.
Once a value exists, it is valid.

**Immutability and ownership** Bindings are immutable by default; reach for `mut` only
when needed and keep its scope small. Borrow (`&str`, `&[T]`, `&T`) in function arguments;
return owned values. Clone deliberately, not to appease the borrow checker; if cloning
feels forced, revisit the design.

**Error handling** Library code returns `Result` with a domain-specific error type whose
variants name the failure (e.g. `ParseError`, `UnsupportedStatement`), and implements
`std::error::Error` and `Display`. No `unwrap()`, `expect()`, `panic!`, or indexing that
can panic in library code, except for true internal invariants, which use
`expect("reason the invariant holds")`. Use `?` for propagation. `Box<dyn Error>` is fine
in `main.rs` only.

**Deterministic output** The same input must always produce byte-identical output. Use
`BTreeMap`/`BTreeSet` (or explicitly sorted `Vec`s) for anything that is serialized; never
let `HashMap` iteration order leak into the protocol.

**The protocol format is a public contract** Changes to the emitted format are breaking
changes for consumers. Make them deliberately, cover them with tests that assert the full
output for representative queries, and update the active schema and [protocol contract](docs/protocol.md)
when the documented shape changes. Update the public README only when the overview or
getting-started workflow changes.

**Public documentation hierarchy** Keep `README.md` short, approachable, and focused on
purpose, installation, quickstart, and links. Put detailed CLI instructions in `docs/cli.md`,
semantic behavior in `docs/semantics.md`, adapters in `docs/adapters.md`, and release guidance
in `docs/releasing.md`. Maintain `docs/README.md` as the documentation index and
`docs/protocol.md` as the authoritative active contract. Do not duplicate long reference sections
in the root README.

**One application/protocol version** The application/crate version and emitted protocol version are one shared version identity. Every supported invocation and public emission path emits that version and the same root document shape. `PROTOCOL_VERSION` must derive from the Cargo package version rather than being independently hard-coded. Historical schemas and documentation may remain in the repository, but current runtime code must not emit historical versions. When a new version becomes active, migrate all active protocol artifacts together.

**Small, pure functions** Analysis functions take inputs and return values, with no I/O,
global state, or environment reads. If something is hard to test, the design is wrong.

**Composition over inheritance** Use traits to define contracts, not to share
implementation. Prefer plain functions and structs; introduce a trait only when there are,
or will concretely be, multiple implementations. Avoid generics and trait objects that
exist only for hypothetical flexibility.

**Readability over cleverness** Favor clear, explicit code over dense iterator chains or
macro tricks. Name things for what they do. Write `///` doc comments on every public item
explaining what it represents and any invariants; use comments in code to explain *why*,
not *what*.

**Module navigation** `src/lib.rs` is the index. Its `//!` module docs list the public
entry points with a one-line description each, and each submodule's `//!` docs describe
its responsibility. When adding, renaming, or removing public items, keep these docs and
the `pub use` re-exports in sync.

**No `unsafe`**
This crate has no reason to use `unsafe`. Do not introduce it.

**Minimize dependency footprint** Add a crate only when the benefit clearly outweighs the
coupling, and confirm with the user before adding one. The standard library, sqlparser,
and serde should cover most needs. Enable only the crate features actually used.

**Tooling** Use `cargo` for everything. Read `Cargo.toml` before writing code; it is the
authoritative source for edition, dependencies, and profiles. Code is formatted with
`rustfmt` defaults and must pass `clippy` with no warnings.

Don't add `#[allow(...)]` attributes or lint ignores without confirmation from the user.
Fix the underlying warning, or consult the user for explicit guidance.

**Semantic versioning and releases**
The Cargo package version, emitted `protocol_version`, active protocol contract, Git tag, and GitHub release represent the same application version. A breaking change to the emitted protocol contract requires a major SemVer bump. Other externally breaking public API changes also follow normal SemVer and require a major bump. Backward-compatible protocol or application features use a minor bump; backward-compatible fixes and internal changes use a patch bump. An application-only change does not become breaking merely because it creates a release, but the emitted protocol version advances with the application release because they share one version identity. Release Please is the intended release mechanism after the 1.0.0 bootstrap and Conventional Commits are the source for release classification.

**Conventional commits**
Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/): `<type>(<optional scope>): <description>`, with the description in imperative mood and lowercase, e.g. `feat(analysis): derive intervals from BETWEEN`. Common types: `feat`, `fix`, `refactor`, `test`, `docs`, `chore`, `build`, `ci`, `perf`. Mark breaking changes (public API or protocol format) with `!` after the type/scope, e.g. `feat(protocol)!: rename interval bounds`, and explain them in a `BREAKING CHANGE:` footer.

## Verification

Run checks proportional to the change. Before considering a change done:

```console
cargo fmt
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Use `cargo doc --no-deps` when public docs change, to catch broken intra-doc links.

## Test conventions

**Unit tests live next to the code** Put unit tests in a `#[cfg(test)] mod tests` block at
the bottom of the module they test. They may exercise private functions.

**Integration tests use the public API only** Put end-to-end tests in `tests/`. They call
the library's public entry point with SQL text and assert on the resulting protocol,
exactly as a consumer would.

**One behavior per test, SQL as the fixture** Each test states its input SQL inline (or
loads it from a fixture file for longer queries) and asserts one semantic property: an
interval, the set of surviving columns, or the set of dependencies. Name tests for the
behavior, e.g. `between_produces_closed_interval`.

**Cover the unsupported path** For every construct the analysis does not handle, add a
test asserting it is reported as unsupported/unknown rather than silently ignored.

**Shared helpers over repetition** When several tests build the same input or expected
values, extract a helper (in the test module, or `tests/common/mod.rs` for integration
tests) instead of copy-pasting setup.

## Task tracking

Todos, planned work, and decisions for this project are tracked in a local
[Backlog.md](https://github.com/MrLesk/Backlog.md) board stored in `.backlog/`. Use the
`backlog_*` MCP tools or the `backlog` CLI when available; otherwise edit the Markdown
files under `.backlog/` directly, following the format of existing files. The board is
versioned with the repo, so commit task changes alongside the work they describe.

**Task completion vs merge:** Mark a child task `Done` in its implementation PR
once its acceptance criteria, independent review, and required implementation CI
are verified. The merged branch must contain the completed task state, not a stale
`In Progress` marker requiring a follow-up commit. GitHub PR merge is a separate
integration gate: a completed but unmerged child **does not** unblock the next
child, which still requires `Done` **and merged on `main`**. Keep parents open
until their independent closure requirements are verified.

When a still-open parent task defines a dependency-ordered child execution
queue, select the **first unfinished child with satisfied dependencies**
before unrelated backlog work when asked for the "next task". Do not select the
parent itself for new implementation work or mark it Done until the child
closure checks and original acceptance criteria are verified. The parent
task file owns the concrete queue; keep general routing guidance here.

When splitting an existing Backlog task, do not change the parent to `Draft` if
children reference its ID through `parentTaskId`. Draft conversion assigns a
`DRAFT-*` identity and breaks those references. Keep the existing parent task
active and its ID stable while recording the split and creating children.
Every original parent acceptance criterion must also be operationalized by
bounded acceptance criteria on its owning children. A coverage table alone is
not ownership: explicit freeze, execution, parity, promotion, review, and CI
obligations must have named child owners where they apply. An identity/oracle
inventory is not certification evidence.

**Multiple parent queues (2026-10-17):** `docs/backlog-child-queue-plan.json`
owns the forward TASK-71..90 execution plan (excluding completed TASK-79).
When more than one queue has a ready child, choose the ready child belonging
to the **lowest-numbered unfinished parent**; within that queue use the
lowest-numbered unfinished child. A child is ready only when all its declared
dependencies are Done **and merged on `main`**. The parent has child dependencies
only for closure; children do not depend on their parent. Do not skip or work on
the next sibling while its predecessor is merely In Progress or has an unmerged
PR. TASK-91 is a release gate, not a generic next implementation task;
TASK-92 is post-v3. Parent original criteria are never auto-checked from
child CI alone.

**A queue plan is not an implementation acceptance freeze.** Fixed fixture IDs,
named families and example expected outputs are the preimplementation scope
boundary; before writing semantics, each child must freeze its own complete
typed domain/SQL/dialect/adapter/oracle matrix with exact expected results,
as required below. No missing mandatory matrix cell is a permissible Residual.


### Bounded acceptance before implementation

An acceptance criterion is **not** bounded merely because it references the
project-wide Definition of Done, the TASK-66 inventory, or another task's
acceptance matrix. Before beginning a backlog implementation task, freeze **that
task's own** finite, versioned acceptance inventory: stable fixture/variant IDs,
mandatory exact outcomes, conditional parser/session boundaries, applicable
dialects/adapters, typed expected domains and positive/NOT TRUE proofs, source
and terminal execution oracles, seed/data boundaries, and explicit CI signoff.
Map every original AC to the inventory, with no implicit "where supported"
exclusions. See `docs/backlog-acceptance-contracts.md` and the TASK-107 example
`docs/task-107-acceptance-freeze.json`.

An unverified required cell **blocks Done** even when the current test suite is
green. Conditional cells need a justified boundary, named owner and reviewed
release disposition; a missing mandatory implementation is never an approved
residual. New variants discovered after freezing are separate backlog scope
unless they invalidate a currently claimed semantic outcome; do not silently
expand or weaken the frozen acceptance contract. Review any changes to the
frozen task-specific matrix explicitly. Parent signoff and release gates retain
their own independent acceptance requirements.

## Agent skills

### Issue tracker

Issues, specs, and tickets live on the local Backlog.md board in `.backlog/`, via the
`backlog_*` MCP tools when available or by editing the task files directly otherwise. See
`docs/agents/issue-tracker.md`.

### Triage labels

Default five-role vocabulary, applied as Backlog.md task labels. See
`docs/agents/triage-labels.md`.

### Domain docs

Single-context: root `GLOSSARY.md`, `docs/adr/`, and existing `.backlog/decisions/`. See
`docs/agents/domain.md`.

<!-- ralph:start -->
## Ralph

This repository is driven by a Ralph loop. Host-side agents run
`ralph agent-instructions` before setup or a loop job and read the guide it
names. `ralph init` sets up the repository and host, and `ralph doctor` is the
read-only diagnostic.

The `ralph` binary is installed on the host only and is not available inside a
lane sandbox. Sandbox lane agents never run `ralph`; they follow the kit
`AGENTS.md` lane-safety rules, and this file's project rules win for code style,
commands and domain rules.
<!-- ralph:end -->

<!-- ralph-project:start -->
## Project

Project name: sql-semantic-protocol
Primary language: Rust (`rust`)

This file is the target repository's project `AGENTS.md`. The project rules here win for code style, commands and domain rules. Inside a Ralph lane sandbox, the kit `AGENTS.md` lane-safety rules still apply.

### Rust conventions and checks

Use `cargo fmt` for formatting and `cargo clippy` for lints, and keep tests beside the module or under `tests/`.

Run the repository's checks before opening a pull request:

```text
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

### Project skills

Project-local OpenCode skills live under `.opencode/skills/`: `backlog`, `tdd`, `code-review`, `commit`, `pr`.
<!-- ralph-project:end -->

<!-- groma:start -->
## Groma

This project uses Groma. Before you scan, inspect, or curate architecture, or change files for a Backlog task, run `groma agent-instructions` and read the guide it names for that job. When it reports a first scan, ask the user whether they want you to curate the architecture. Do not edit Groma-owned architecture files directly.
<!-- groma:end -->
