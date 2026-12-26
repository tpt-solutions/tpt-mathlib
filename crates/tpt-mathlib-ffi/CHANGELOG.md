# Changelog

All notable changes to `tpt-mathlib-ffi` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- `emit_stub`: a `pub fn` with the contract checks around an empty body.
- `emit_checked_wrapper`: a `checked_NAME` function that checks `requires`,
  calls a target function, and checks `ensures`. It returns
  `Result<R, ContractViolation>`.
- `ContractChecks`: `DebugAssert` (the default, which fails open in release
  builds) and `FailClosed` (present in every build profile).
- `WrapperTarget` and `EmitError`. Invalid target paths, return types, and
  theorem variables are rejected rather than emitted.
- Check arithmetic is done in `i128`, so `i64` inputs cannot overflow it.
- `emit_exact_checked_wrapper`: the target receives each variable as an exact
  `tpt_math_exact::BigRational`, for the `tpt-math-exact` target.
- `emit_f64_checked_wrapper`: an `f64` target. Inputs are checked exactly,
  non-finite inputs are rejected, and the result is not checked. Requires
  `FailClosed`. The result error is measured by `tests/f64_error.rs`, not proven.
- Generated code contains no `unsafe`, enforced by a test.
- Snapshot tests in `tests/snapshots/` (regenerate with `UPDATE_SNAPSHOTS=1`),
  and a compile-and-run test against a local stand-in target.

### Notes
- Not yet published. `publish = false` in `Cargo.toml`.
- Wrappers against `tpt-math`'s `f64` APIs are not proven end to end: the IR
  has no result term, so the result error is measured, not checked. See
  `docs/ffi-target-tpt-math.md`.
