# Changelog

All notable changes to `tpt-mathlib-ml` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- `tptc::parse`, which reads `.tptc` contract files from tpt-ml-proven.
- `lower_clause`, which maps clause text onto core IR propositions and records
  what cannot be mapped as `Unmapped`: uninterpreted calls, non-linear products,
  division by a variable, rational coefficients, and decimal constants.
- Integer coefficients are limited to `MAX_COEFFICIENT` (16).
- `verify::analyse`, which proves mapped `ensures` from mapped `requires` with
  the solver, and checks linkage. Each clause gets a `Verdict`.
- `report::render`, which writes the markdown mapping report.
- The `mapping_report` example, which regenerates
  `docs/ml-mapping-report.md`.
- Tests for lowering, the real contracts, the solver gate, and runtime bounds.

### Notes
- Not yet published. `publish = false` in `Cargo.toml`.
- Only linear integer arithmetic is in scope. Gradient descent and SGD
  convergence cannot be stated in the IR, so those contracts are reported as
  unmapped.
- Tests need the `tpt-ml-proven` checkout next to this repository.
