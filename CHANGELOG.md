# Changelog

All notable changes to this project are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.1.0] - 2026-12-27

### Added
- `tpt-mathlib-core`: IR (`Theorem`, `Definition`, `Contract`, `Expr`, `Prop`),
  versioned JSON schema v1, and a validating parser that returns errors rather
  than panicking. Limits on identifier length, expression depth, duplicates,
  and unbound definition variables.
- `tpt-mathlib-smt`: contract proving through an in-crate exact entailment
  solver, Farkas certificates, an independent certificate checker, size
  guards, and `verify_with_certificates` for externally supplied witnesses.
- `tpt-mathlib-ffi`: stub and contract-checked wrapper generation, with
  `DebugAssert` and `FailClosed` check modes. Only `VerifiedTheorem` values are
  accepted.
- `tpt-mathlib-tools`: TF-IDF theorem search, parallel checking (rayon),
  dependency-graph analysis (cycles, reachability, build order, DOT, JSON),
  and the `tpt-mathlib` CLI.
- `tpt-mathlib-agent`: LaTeX and docstring parsers, an `LlmProvider` trait,
  a mock provider, a Claude adapter behind the `claude-http` feature, and
  `LlmAgent`, which accepts model output only through the solver gate.
- `lean/`: spine theorem and `tpt-export`, pinned to Lean v4.36.0.
- Benchmark example (`cargo run --release -p tpt-mathlib-tools --example bench`).
- CI workflow: fmt, clippy, tests, cargo-deny.
- `tpt-mathlib-graph`: integer shortest paths (Dijkstra over `i64` weights with
  checked arithmetic) for contract-checked graph code.
- `tpt-mathlib-build`: a `build.rs` helper that proves an export's theorems and
  generates their checked Rust stubs at `cargo build` time.
- `tpt-mathlib-wasm` and `playground/`: the pipeline compiled to WebAssembly,
  with a browser page. Nothing is sent to a server.
- `templates/verified-crate/`: a cargo-generate template for a crate whose
  contracts are proven at build time.
- `action.yml`: a composite GitHub Action that checks an export and writes SARIF.
- `tpt-mathlib-ffi`: `emit_exact_checked_wrapper` for the `tpt-math-exact`
  target, and `emit_f64_checked_wrapper` for `f64` targets (inputs checked
  exactly, non-finite inputs rejected, result error measured by tests).
- `tpt-mathlib-tools`: proof caching, counterexamples, and plain-language proof
  explanations (`explain`).
- `tpt-mathlib-agent`: a total provider-call budget for LLM batches
  (`LlmAgent::with_call_budget`, `AgentError::BudgetExceeded`), and connect and
  request timeouts on the Claude client.
- Integer constant scaling (`factor * term`) in the IR, solver, code generator
  and both parsers (LaTeX and docstring), and in the Lean export (`scale` node).

### Added (editor and install)
- `editors/vscode/`: VS Code extension that shows unproven theorems as inline
  diagnostics after each save (runs `check --format json`).
- README: CLI install path (a sibling tpt-telos checkout was needed until the solver moved in-crate).

### Changed
- `tpt-mathlib-smt`: semantics are over the rationals (QF_LRA). Strict
  inequalities are no longer tightened over the integers, so `0 < x` does not
  entail `1 <= x`. Certificate format is now 2; format 1 is rejected.
- `tpt-mathlib-smt`: the tpt-telos path dependency is removed. Entailment is
  decided in-crate (`decide.rs`) by exact rational simplex (`lp.rs`). The
  workspace no longer needs a `tpt-telos` checkout, and CI and the composite
  action no longer check it out.
- `tpt-mathlib-smt`: certificate search falls back to an exact rational LP
  (`lp.rs`, Phase I simplex) when enumeration over multipliers ±4 finds
  nothing. Goals such as `5x <= 25` from `x <= 5` are now proven. Witnesses are
  still re-checked by `check_certificate`.

### Release
- 0.1.0: the eight library crates are published to crates.io (see `PUBLISH.md`). No git tag yet: tagging `v0.1.0` needs approval.
