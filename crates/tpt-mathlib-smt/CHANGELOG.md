# Changelog

All notable changes to `tpt-mathlib-smt` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- Contract proving through the tpt-telos Fourier-Motzkin solver: `prove_goal`,
  `verify_theorem`, and `solver_entails`.
- Farkas `Certificate`s with a JSON format (`CERT_FORMAT_VERSION` 1), and
  `check_certificate`, an independent checker that does not call the solver.
- `verify_with_certificates` for externally supplied witnesses.
- `VerifiedTheorem`, the only input the code generator accepts.
- Multiple hypotheses and goals. Each `ensures` goal is split into conjuncts.
- Size guards in `limits`: `MAX_PREMISES`, `MAX_VARIABLES`, `MAX_CONSTANT`,
  `MAX_MULTIPLIER`, and `MAX_SEARCH_STEPS`, documented in
  `docs/solver-limits.md`.
- Soundness property tests in `tests/prove.rs`.

### Notes
- Not yet published. `publish = false` in `Cargo.toml`. See `docs/phase-status.md`.
- Exact rational arithmetic (`num-rational`) is not implemented. The tpt-telos
  IR uses `i64` coefficients, so the change belongs in tpt-telos.
