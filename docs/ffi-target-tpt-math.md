# Target interface: tpt-math (Phase 4)

## What the generator provides

`tpt-mathlib-ffi` can emit a checked wrapper:

```rust
pub fn checked_NAME(vars: i64, ...) -> Result<R, ContractViolation>
```

It checks `requires`, calls the target with **all theorem variables in sorted
order**, checks `ensures` over the inputs, and returns the target's result.

## The gap (for the `f64` API)

tpt-math's public APIs are `f64` numerics, for example
`jacobian(x: &[f64], f)`, `value_and_gradient(inputs: &[f64], f)`,
`certified_solve(a: &[f64], b: &[f64])` and graph routines over generic weights.

The IR, the solver, and the generator use **integer constants** (`i64`), with
variables over ℚ (linear arithmetic over the rationals). A contract proved over
ℚ says nothing about `f64` arithmetic, which rounds, and ℚ does not.

So a wrapper around a tpt-math `f64` function would be unsound today: the
verified contract and the checked values do not describe the same arithmetic.

## The exact target: `tpt-math-exact`

The gap is closed for exact arithmetic by targeting `tpt-math-exact`, a crate
in the sibling `tpt-math` checkout (`../tpt-math/crates/tpt-math-exact`,
version 0.2.0). It provides `BigRational` (arbitrary-precision rationals) and
`Interval`. Every `i64` converts to a `BigRational` without rounding, so a
contract proven over ℚ describes the same values the target computes on.

Use `emit_exact_checked_wrapper` instead of `emit_checked_wrapper`:

```rust
pub fn checked_NAME(a: i64, ...) -> Result<::tpt_math_exact::BigRational, ContractViolation>
```

Each argument is passed to the target as
`BigRational::from_integer(BigInt::from(x))`. The contract is still checked over
the `i64` inputs in `i128`.

`tpt-math` itself needs no changes. The generated code refers to
`tpt_math_exact` by path, and `tpt-mathlib-ffi` has `tpt-math-exact` as a
dev-dependency for its compile-and-run tests. CI checks out `tpt-solutions/tpt-math`
next to this repo for the same reason it checks out `tpt-ml-proven`.

The crate's own test suite passes (49 unit, 10 property, 8 doc tests).

## What is still open: the `f64` APIs

Wrapping tpt-math's `f64` functions (`jacobian`, `value_and_gradient`,
`certified_solve` over `&[f64]`, and so on) is still unsound. The IR is now over
ℚ (QF_LRA, with strict inequalities no longer tightened), but `f64` arithmetic
rounds and ℚ does not, so a proof over ℚ does not cover the computed `f64`
values. Closing that needs a numeric policy for `f64`: either a stated error
bound on evaluation, or a check that rejects values outside it. This is not
planned yet.

The `tpt-rust6` target has the same `f64` problem and is assessed separately in
`docs/ffi-target-tpt-rust6.md`.

## Status

- Phase 4 items 2–3 (wrappers and fail-closed configuration): implemented generically.
- Generated-code tests against `tpt-math-exact`: implemented
  (`crates/tpt-mathlib-ffi/tests/compile_run.rs`).
- Generated-code tests against tpt-math's `f64` APIs: **blocked** on the gap above.
- Trust boundary: see `trust-boundary.md`.
