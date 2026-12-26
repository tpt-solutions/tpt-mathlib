# Changelog

All notable changes to `tpt-mathlib-smt` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.1.0] - 2026-12-27

### Changed
- Semantics are now over the rationals (QF_LRA). Strict inequalities are no
  longer tightened by one over the integers, so `0 < x` does not entail `1 <= x`.
  Witnesses may refute a system with a zero constant when a strict row has a
  positive weight. `CERT_FORMAT_VERSION` is now `2`; version 1 certificates are
  rejected.

### Added
- Contract proving: `prove_goal`, `verify_theorem`, and `entails`
  (`decide.rs`), an in-crate entailment decision over exact rationals.
- Farkas `Certificate`s with a JSON format (`CERT_FORMAT_VERSION` 1), and
  `check_certificate`, an independent checker that does not call the solver.
- `verify_with_certificates` for externally supplied witnesses.
- `VerifiedTheorem`, the only input the code generator accepts.
- Multiple hypotheses and goals. Each `ensures` goal is split into conjuncts.
- Size guards in `limits`: `MAX_PREMISES`, `MAX_VARIABLES`, `MAX_CONSTANT`,
  `MAX_MULTIPLIER`, and `MAX_SEARCH_STEPS`, documented in
  `docs/solver-limits.md`.
- Soundness property tests in `tests/prove.rs`.
- An exact rational LP (Phase I simplex, `lp.rs`) as a certificate-search
  fallback. It runs when enumeration over multipliers up to `MAX_MULTIPLIER`
  finds nothing, so goals such as `5x <= 25` from `x <= 5` are proven. Every
  witness is still re-checked by `check_certificate`.
- `limits::MAX_SEARCH_STEPS`: a larger enumeration goes straight to the LP.

### Notes
- Published to crates.io as 0.1.0. See `docs/phase-status.md`.
- The tpt-telos dependency was replaced by the in-crate decision (`decide.rs`,
  `lp.rs`). Exact arithmetic uses `i128` rationals. `num-rational` is not used.
- `lower.rs` (the tpt-telos lowering) was removed with the dependency.
