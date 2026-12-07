# Documentation

Start with the [project README](../README.md) for an overview and first commands.

| Document | Purpose |
| --- | --- |
| [CLI and workflows](cli.md) | Input options, SQL files/directories, analysis manifests, dialects, and output example |
| [Semantic model](semantics.md) | How the analyzer handles types, domains, constraints, and transformations |
| [Adapters](adapters.md) | dbt, ODCS, OpenLineage, and metadata authority |
| [Protocol contract](protocol.md) | Active JSON model and exact representation guarantees |
| [Protocol JSON Schema](../schema/protocol.schema.json) | Machine-readable active contract |
| [Analysis manifest v1](analysis-manifest-v1.md) | Declarative analysis input format (distinct from protocol version) |
| [Generator scope sign-off](coverage-signoff.md) | Four concrete maintainer decisions, with defaults and alternatives |
| [Generator release coverage](coverage.md) | 13-dialect feature and syntax-variant matrix, test evidence and downstream sign-off gate |
| [Machine-readable coverage manifest](coverage-manifest.json) | Release-scoped feature variants, per-dialect evidence and executable fixtures |
| [Bounded backlog acceptance contracts](backlog-acceptance-contracts.md) | Frozen verification floors and explicit sign-off boundaries for unfinished protocol tasks |
| [TASK-217 verification space recovery matrix](task-217-acceptance-freeze.json) | Exact scenarios and outcomes for low-space `make check` recovery |
| [Protocol conformance suite](conformance-suite.md) | Versioned fixtures, output oracles and consumer handoff |
| [TASK-68 physical-source sign-off](task-68-signoff.md) | Exact bounded JOIN/GROUP construction, joint terminal oracles, residual boundaries and independent release gate |
| [Versioning and releases](releasing.md) | Shared application/protocol version and release automation |

## Historical contracts

[Protocol v0.1](protocol-v0.md) and [protocol v0.2](protocol-v0.2.md) with their matching versioned schemas are retained as historical references and are **not** emitted by the current analyzer. For current behavior, use the [unversioned contract](protocol.md).
