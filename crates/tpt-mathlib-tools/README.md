# tpt-mathlib-tools

Developer tooling for theorem libraries: a TF-IDF theorem index, a parallel
proof checker, dependency-graph analysis, and the `tpt-mathlib` command-line
tool.

## Command-line interface

```text
tpt-mathlib search    <export.json> <query words...> [--limit N]
tpt-mathlib formalize <file.tex|file.py> [--kind latex|docstring] [-o export.json]
tpt-mathlib explain   <export.json> <theorem>
tpt-mathlib check     <export.json> [--threads N] [--sequential] [--cache DIR] [--format text|json|sarif]
tpt-mathlib graph     <export.json> (--dot | --json | --order | --cycles | --deps NAME | --dependents NAME)
tpt-mathlib codegen   <export.json> <theorem> [--fail-closed] [--wrapper PATH[:RET] | --wrapper PATH --returns TYPE]
```

| Command | What it does |
| --- | --- |
| `search` | Ranks theorems by TF-IDF over their names, statements and tags |
| `formalize` | Turns a LaTeX theorem block or a Python docstring into an export, using the [static agent](../tpt-mathlib-agent/README.md). No model is involved |
| `explain` | Prints a plain-language derivation of a proof: the hypotheses, weighted, plus the negated goal, sum to a contradiction |
| `check` | Proves every theorem in parallel (rayon), or one at a time with `--sequential`, and reports certificate counts. `--cache DIR` reuses stored certificates; `--format sarif` writes SARIF for code scanning. Failed unproven goals include a bounded counterexample when one is found |
| `graph` | Prints the dependency graph as DOT or JSON, the build order, the cycles, or the dependencies or dependents of one theorem |
| `codegen` | Emits Rust for a theorem that proves, as a stub or as a checked wrapper around a target function |

Exit status is `0` on success, `1` when a check or command fails, and `2` for
usage errors.

### Examples

```sh
cargo run -p tpt-mathlib-tools -- search tests/integration/fixtures/spine.json add le
cargo run -p tpt-mathlib-tools -- check tests/integration/fixtures/spine.json --format json
cargo run -p tpt-mathlib-tools -- graph tests/integration/fixtures/spine.json --order
```

## Library

The binary is a thin wrapper over the library, which is also usable directly.

```rust
use tpt_mathlib_core::parse_export;
use tpt_mathlib_tools::{check_all, DepGraph, TheoremIndex};

let export = parse_export(&std::fs::read_to_string("spine.json")?)?;

// Search
let index = TheoremIndex::build(&export);
for hit in index.search("le sum", 5) {
    println!("{:.3} {}", hit.score, hit.name);
}

// Parallel check on four threads
let reports = check_all(&export, 4)?;

// Dependency order
let order = DepGraph::build(&export)?.build_order()?;
```

| Module | Main items |
| --- | --- |
| `index` | `TheoremIndex::build`, `search`, `Hit`, `tokenize` |
| `check` | `check_all`, `check_all_sequential`, `check_theorem`, `CheckReport` |
| `graph` | `DepGraph::build`, `cycles`, `dependencies_of`, `dependents_of`, `build_order`, `to_dot`, `to_json`, `GraphError` |
| `cache` | `ProofCache`, `check_cached`: a content-addressed certificate cache for `check --cache` |
| `explain` | Plain-language derivations of proofs, rendered from the rows the checker uses |
| `counterexample` | A bounded search for an integer assignment that breaks an unproven goal. A debugging aid, not a decision: "none found" does not mean the goal holds |
| `synth` | `spine_chain(n)`: synthetic theorem sets for benchmarks and scale tests |

### Proof cache

`check --cache DIR` stores the certificates of proven theorems, keyed by the
theorem's canonical JSON. A cache hit is never trusted on its own: each stored
certificate must match the theorem's premises and split goals, and pass the
independent checker. A corrupt or hand-edited entry costs a re-proof. Failed
proofs are not cached, so a fixed solver is never masked by an old answer.

### Search

`tokenize` lower-cases text and splits on non-word characters. It also maps
symbols to words, so a query for `le` matches `≤`, and names are split on `_`,
so `add_le_add` matches `add`. Ranking is TF-IDF, with no external
dependencies, as the phase plan requires.

## Dependencies

* `tpt-mathlib-core`, `tpt-mathlib-smt`, `tpt-mathlib-ffi` and
  `tpt-mathlib-agent` (for the CLI's commands).
* `rayon` for the parallel checker, and `petgraph` for the dependency graph.
* `serde_json` for JSON output.

There are no feature flags. Enabling the `claude-http` feature of the agent is
not needed for any of these commands.

## Benchmark

```sh
cargo run --release -p tpt-mathlib-tools --example bench
```

Results and method are described in [docs/benchmarks.md](../../docs/benchmarks.md).

## Testing

```sh
cargo test -p tpt-mathlib-tools
```

* `tests/pipeline.rs` runs the end-to-end path: JSON fixture, IR, solver,
  generated Rust. It also covers the Lean export, the invalid-input corpus and
  the CLI exit codes.
* `tests/examples.rs` checks that the cookbook examples in the repository's
  `examples/` parse and give their documented verdicts.
* Unit tests in `main.rs` cover argument handling and JSON output.

## Changes

See [CHANGELOG.md](CHANGELOG.md).

## Licence

Dual-licensed under [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE), at your option.
