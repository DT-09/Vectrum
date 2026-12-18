# VECTRUM

**Compatibility intelligence for evolving software contracts.**

[![CI](https://github.com/DT-09/Vectrum/actions/workflows/ci.yml/badge.svg)](https://github.com/DT-09/Vectrum/actions/workflows/ci.yml)

VECTRUM compares machine-readable contract snapshots, classifies structural changes, traces consumers through a declared dependency graph, and emits machine-readable evidence. It is designed to answer a narrow question:

> What changed, what can the current rules justify, and which declared consumers may be affected?

It does not claim to prove runtime compatibility.

## Quick start

Requirements: stable Rust toolchain.

```bash
git clone https://github.com/DT-09/Vectrum.git
cd Vectrum
cargo test --all-targets
cargo run -- info
```

Compare two contract snapshots:

```bash
cargo run -- compare \
  --baseline examples/baseline.json \
  --candidate examples/candidate.json \
  --graph examples/dependencies.json
```

Fail a CI job when a breaking change is detected:

```bash
cargo run -- compare \
  --baseline old.json \
  --candidate new.json \
  --fail-on-breaking
```

Write a machine-readable report:

```bash
cargo run -- compare \
  --baseline old.json \
  --candidate new.json \
  --output vectrum-report.json
```

## Compatibility policy

| Observed change | Current classification | Reason |
|---|---|---|
| New contract element | Compatible | Existing elements are unchanged |
| Removed contract element | Breaking | A previously present element is absent |
| Declared type changed | Breaking | The accepted/produced type contract changed |
| Existing enum values removed | Breaking | Previously allowed values are no longer present |
| New required field | Breaking | A previously optional or absent field becomes mandatory |
| Newly deprecated element | Review required | Consumer migration policy is needed |
| Other modification | Review required | No implemented rule establishes compatibility |

Unknown modifications are not silently treated as safe. A `compatible` result means only that no implemented breaking rule was triggered. It is not a proof of substitutability.

## Dependency impact

Dependency edges point from **consumer to dependency**. When a contract changes, VECTRUM traverses the reverse graph to find direct and transitive consumers.

```text
web-app ──depends on──> checkout ──depends on──> pricing
                                              ^
                                         changed contract

Affected consumers: checkout, web-app
```

The graph is supplied by the caller. VECTRUM does not discover imports, service calls, runtime bindings or undocumented dependencies. An incomplete graph produces an incomplete impact report.

## Report contents

The JSON report includes:
- Schema and engine versions.
- Baseline and candidate identifiers.
- Overall compatibility classification and change summary.
- Per-change path, kind, classification, explanation and before/after values.
- Affected-consumer lists with the graph-traversal basis.
- Explicit limitations attached to the result.

Reports are evidence records for review and CI gates, not migration plans or runtime guarantees.

## Supported inputs

- JSON documents.
- JSON Schema-like JSON.
- OpenAPI documents represented as JSON.

The current implementation does not parse YAML, Protobuf or SQL DDL; resolve all external schema references; inspect source code to discover dependencies; execute services; or generate migrations.

## Development

```bash
cargo fmt --all -- --check
cargo test --all-targets
cargo build --release
```

The compatibility-policy regression tests cover type changes, enum narrowing, required fields, deprecation, unknown modifications, additions and removals. CI also runs a CLI smoke test.

See [docs/SCOPE.md](docs/SCOPE.md) for the formal scope and [tests/compatibility_rules.rs](tests/compatibility_rules.rs) for executable policy examples.

## License

Apache-2.0.
