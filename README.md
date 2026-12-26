# tpt-mathlib

A pure-Rust toolkit that treats formal linear-arithmetic specifications as a
compilation source. It reads them from JSON (or from a Lean 4 export, or from
LaTeX and docstring inputs), proves their contracts with a self-contained
solver, and emits Rust that carries `requires`/`ensures` checks. There is no
Mathlib integration yet: the Lean export covers declarations in a plain Lean 4
project.

Licence: MIT OR Apache-2.0 (TPT Solutions). Dependencies must be MIT, BSD, ISC,
Zlib, Unicode, or dual MIT/Apache-2.0. Apache-2.0-only dependencies are banned
(`deny.toml`).

## Status

Phase 1 (end-to-end spine) works, and Phases 2–6 are implemented. Phase 6 is
partly done: the linear ML clauses are mapped and proven, while gradient
descent and SGD convergence cannot be stated in the IR. Some Phase 0 and 7
items need your approval.
The full breakdown is in [docs/phase-status.md](docs/phase-status.md).

## Layout

| Crate | Role |
| --- | --- |
| `tpt-mathlib-core` | IR (`Theorem`, `Definition`, `Contract`), versioned JSON, validation |
| `tpt-mathlib-smt` | Contract proving (in-crate exact entailment decision); independent certificate checker |
| `tpt-mathlib-tools` | Search index, parallel checker, dependency graph, `tpt-mathlib` CLI |
| `tpt-mathlib-ffi` | Rust code generation from verified theorems |
| `tpt-mathlib-agent` | LaTeX/docstring parsers, LLM provider trait, solver-gated LLM agent |
| `tpt-mathlib-ml` | Maps `tpt-ml-proven` linear contracts onto the IR and proves them (see [ML mapping report](docs/ml-mapping-report.md)) |
| `tpt-mathlib-build` | `build.rs` helper: proves an export's theorems and generates checked stubs at `cargo build` time |
| `tpt-mathlib-graph` | Integer shortest paths (Dijkstra, checked arithmetic) for contract-checked graph code |
| `tpt-mathlib-wasm` | WebAssembly build of the pipeline for the browser playground (not published) |
| `lean/` | Lean 4 spine theorem and the `tpt-export` JSON exporter |
| `editors/vscode/` | VS Code extension: inline diagnostics for unproven theorems |
| `templates/verified-crate/` | cargo-generate template for a crate whose contracts are proven at build time |
| `action.yml` | Composite GitHub Action that checks an export and writes SARIF |

## Requirements

* Rust 1.100.1 (pinned in `rust-toolchain.toml`).
* Lean v4.36.0 (pinned in `lean/lean-toolchain`), for the export only.
* The solver is built in. No `tpt-telos` checkout is needed.
* For `cargo test --workspace` only: a checkout of `tpt-ml-proven` next to this
  repository (`../tpt-ml-proven`), used by the ML crate's tests.

## Quick start

```sh
cargo test --workspace
cargo run -p tpt-mathlib-tools -- check tests/integration/fixtures/spine.json
cargo run -p tpt-mathlib-tools -- codegen tests/integration/fixtures/spine.json add_le_add --fail-closed
```

### Install the CLI

The CLI is published on crates.io:

```sh
cargo install tpt-mathlib-tools --locked
```

Or from a clone:

```sh
git clone https://github.com/tpt-solutions/tpt-mathlib
cargo install --path tpt-mathlib/crates/tpt-mathlib-tools --locked
```

## Demo: the spine example

The spine example proves `a + b ≤ c + d` from `a ≤ c` and `b ≤ d`.

1. **Input.** `tests/integration/fixtures/spine.json` is a hand-written JSON
   export. `lean/Spine.lean` proves the same statement in Lean with `omega`,
   and `tpt-export` produces `spine_lean_export.json` from it.
2. **Prove.** The built-in solver (`tpt-mathlib-smt`) decides entailment. A Farkas witness
   `(c−a) + (d−b) + (a+b−c−d−1) = −1 < 0` (multipliers 1, 1, 1) is found, then
   re-checked by an independent checker that does not call the solver.
3. **Generate.** `tpt-mathlib codegen … --fail-closed` emits a Rust function
   that checks both clauses and returns `Err(ContractViolation)` on failure.

A negative test shows the other direction: `a + b ≤ c` is not implied, so no
certificate exists and the solver reports it.

## Lean export

```sh
cd lean
lake build
lake exe tpt-export Spine add_le_add > ../tests/integration/fixtures/spine_lean_export.json
```

See [lean/README.md](lean/README.md).

## Documentation

* [IR schema v1](docs/ir-schema-v1.md)
* [Solver limits](docs/solver-limits.md)
* [Trust boundary](docs/trust-boundary.md)
* [Threat model](docs/threat-model.md)
* [Benchmarks](docs/benchmarks.md)
* [Licensing notes](docs/licensing.md)
* [tpt-math target interface](docs/ffi-target-tpt-math.md)
* [Phase status](docs/phase-status.md)
* [Publishing to crates.io](PUBLISH.md): release order and dry-run status

## Licence

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
