# Phase status

Source of truth: `todo.md`. This page records what was done, what is
blocked, and why.

## Phase 0: Repo and governance

Done: `.gitignore` (kept), workspace `Cargo.toml`, `rust-toolchain.toml`,
`deny.toml`, CI workflow, `CONTRIBUTING.md`, `CHANGELOG.md`, `LICENSE-MIT`,
`LICENSE-APACHE`, `README.md`. The repository was already a git repository
(`git init` not needed).

Not done, needs your approval:
* **GitHub remote `tpt-solutions/tpt-mathlib`.** Creating it and pushing are
  outward-facing actions, so I did not do them.
* **Tag `v0.1.0-spine`.** The repository now has commits, so the tag can be
  created. Creating it still needs your go-ahead.

Open question: the Mathlib pin. The Lean project pins Lean v4.36.0 and has no
Mathlib dependency yet.

## Phase 1: Spine

Done: IR, JSON parser with validation, hand-written and Lean-exported fixtures,
the Lean export tool, solver round trip, certificates, code generation, and the
end-to-end pipeline test. The snapshot and compile-and-run tests for generated
code pass.

Not done: the `v0.1.0-spine` tag (see above).

## Phase 2: Tooling

Done: TF-IDF search, parallel checker (rayon), dependency graph (cycles,
reachability, topological order, DOT and JSON export), CLI, benchmark.

## Phase 3: Solver expansion

Done: multiple hypotheses and goals, JSON certificates, independent checker,
proptest soundness properties, solver limits documented and enforced.

Done: exact arithmetic is in-crate. Entailment and certificate search use
rational simplex over `i128` (`lp.rs`), with no `num-rational` dependency and
no tpt-telos `i64` limit. The real-valued question for tpt-math is still
open; see `ffi-target-tpt-math.md`.

## Phase 4: FFI bridges

Done: the target-interface analysis, contract-check wrappers with configurable
`ContractChecks`, and the generated-code test suite (against a local stand-in).

Blocked: generating wrappers and tests against tpt-math. The IR is integer
arithmetic and tpt-math is `f64`. See `ffi-target-tpt-math.md`. `tpt-rust6` is
not present locally, so it is also blocked, on its API location.

## Phase 5: Auto-formalisation

Done: `StaticAgent` (LaTeX and docstring subsets), `LlmProvider` trait, mock
provider, Claude adapter behind `claude-http` (default off), `LlmAgent` gated
by the solver, and the evaluation set with expected IR.

Note: the `claude-http` feature has a licensing question (`licensing.md`).
The adapter has not been run against the live API in this environment.

## Phase 6: ML verification mappings

Done for the linear clauses. `tpt-ml-proven` is checked out at `../tpt-ml-proven`
and its 22 contract files were read. The mapper (`tpt-mathlib-ml`) lowers each clause,
proves mapped `ensures` from mapped `requires` with the solver, and checks linkage to
the runtime check. Result: 81 clauses; 4 proven with checked certificates; 32 unmapped
with reasons; 0 not proven; every clause has its runtime check. The full table is in
`ml-mapping-report.md`.

Not mappable:
* **Gradient descent and SGD convergence.** Gradient descent has no contract. The nearest
  clauses are `stationary` in `logistic` and `multiclass-logistic`, which use the uninterpreted
  `gradient_norm(...)`. No SGD contract exists in tpt-ml-proven. The clauses are not linear, so
  the IR cannot state them. They stay runtime-checked.

Runtime bounds: the tests in `crates/tpt-mathlib-ml/tests/runtime_bounds.rs` check that
the real estimators reject out-of-bound parameters that the mapped `requires` exclude, and
accept in-bound ones.

Open question resolved: `tpt-ml-proven` is at `../tpt-ml-proven`. Its verifier uses a
different solver (`tpt-solver`), so the two pipelines are parallel, not shared.

## Phase 7: Hardening

Done: cargo-deny pass with zero Apache-only dependencies, licence and
dependency audit (`cargo deny check`), property-based parser tests, the
threat model, and a check that generated code has no `unsafe`.

Not done:
* Coverage-guided fuzzing. Deferred because it needs nightly and libFuzzer.
* Publishing to crates.io. Outward-facing, needs your approval.
* Tagging `v0.1.0`. Needs a commit and your approval.

## Phase 8: Ecosystem integration

Blocked. Integrating into tpt-math is blocked on the numeric gap. `tpt-rust6`
is not present locally. Writing cross-repo docs is possible once the above
lands.

## Open questions (from todo.md)

1. Mathlib version to pin: not decided. Lean v4.36.0 is pinned for the export.
2. Location of `tpt-ml-proven`: resolved, at `../tpt-ml-proven`. Its verifier uses `tpt-solver`, not tpt-telos.
3. Location and API of `tpt-rust6`: not found next to this repository.
