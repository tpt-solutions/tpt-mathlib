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

## The `f64` policy

`emit_f64_checked_wrapper` takes `f64` arguments and applies this policy:

1. **Inputs are checked exactly.** Each `f64` is converted to its exact rational
   value with `BigRational::from_float`, which is lossless because every finite
   `f64` is dyadic. The `requires` and `ensures` clauses are evaluated over those
   rationals, so the ℚ proof applies to the values the target receives.
2. **Non-finite inputs fail closed.** NaN and infinities have no rational value,
   so the wrapper returns `ContractViolation` before calling the target. The
   clause is `input is not finite: NAME`.
3. **The result is not checked.** The `ensures` clauses range over inputs only,
   so the wrapper says nothing about the target's `f64` output. Rounding in the
   target's own arithmetic is outside the contract.
4. **The wrapper requires `ContractChecks::FailClosed`.** Otherwise it returns
   `EmitError::RequiresFailClosed`.

## Measuring the result error (tested, not proven)

The IR has no name for the result, so a proven bound on the target's rounding
cannot be stated yet. Instead, `crates/tpt-mathlib-ffi/tests/f64_error.rs`
measures the error on sampled inputs. It compares the target's `f64` result
with the exact rational result, computed with `BigRational`, and reports the
error in ulps at the result.

The harness is checked against two targets with known behaviour:

* correctly rounded `f64` addition and multiplication stay within half an ulp;
* a sum computed in `f32` shows an error far above that (over 10⁶ ulps).

To measure a target, pass its `f64` function and the exact expression it should
compute to the harness. The result is a **tested** bound over the sampled inputs.
It is not a proof, and it says nothing about inputs the sampler does not reach.

The tpt-math `f64` test suite stays blocked until that is decided. The
`tpt-rust6` target has the same gap and is assessed separately in
`docs/ffi-target-tpt-rust6.md`.

## Status

- Phase 4 items 2–3 (wrappers and fail-closed configuration): implemented generically.
- Generated-code tests against `tpt-math-exact`: implemented
  (`crates/tpt-mathlib-ffi/tests/compile_run.rs`).
- Generated-code tests against tpt-math's `f64` APIs: **blocked** on the gap above.
- Trust boundary: see `trust-boundary.md`.
