# Changelog

All notable changes to this project are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- `tpt-mathlib-core`: IR (`Theorem`, `Definition`, `Contract`, `Expr`, `Prop`),
  versioned JSON schema v1, and a validating parser that returns errors rather
  than panicking. Limits on identifier length, expression depth, duplicates,
  and unbound definition variables.
- `tpt-mathlib-smt`: contract proving through the tpt-telos Fourier-Motzkin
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

### Not yet released
- No tags or crates.io publication. See `docs/phase-status.md`.
