# Target interface: tpt-math (Phase 4)

## What the generator provides

`tpt-mathlib-ffi` can emit a checked wrapper:

```rust
pub fn checked_NAME(vars: i64, ...) -> Result<R, ContractViolation>
```

It checks `requires`, calls the target with **all theorem variables in sorted
order**, checks `ensures` over the inputs, and returns the target's result.

## The gap

tpt-math's public APIs are `f64` numerics, for example
`jacobian(x: &[f64], f)`, `value_and_gradient(inputs: &[f64], f)`,
`certified_solve(a: &[f64], b: &[f64])` and graph routines over generic weights.

The IR, the solver, and the generator use **integers** (`i64`, linear integer
arithmetic over ℤ). A contract proved over ℤ says nothing about `f64`
arithmetic, which has rounding and overflow behaviour that ℤ does not.

So a wrapper around a tpt-math `f64` function would be unsound today: the
verified contract and the checked values do not describe the same arithmetic.

## What would close the gap

1. A real-valued IR (QF_LRA over ℚ, not ℤ), with the strict-inequality
   tightening removed. This changes the solver mapping in
   `tpt-mathlib-smt::lower` and the rows module.
2. A numeric policy for generated checks: exact rationals, or a stated error
   bound on `f64` evaluation.
3. A target that uses integer or exact types. `tpt-math-exact` (rational
   interval arithmetic) is the most plausible first candidate, though it is
   not yet mapped.

## Status

Phase 4 items 2–3 (wrappers and fail-closed configuration) are implemented generically.
Item 4 (generated-code tests against tpt-math) is **blocked** on the gap above.
The wrapper generator is tested against a local stand-in target (`crates/tpt-mathlib-ffi/tests/compile_run.rs`). The trust
boundary for this is in `trust-boundary.md`.

