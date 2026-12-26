# tpt-mathlib-ffi

Rust code generation from verified theorems. It emits a Rust stub for a
theorem, or a contract-checked wrapper around an existing function.

The generators accept only a `VerifiedTheorem`, which the
[solver](../tpt-mathlib-smt/README.md) is the only source of. An unproven
theorem cannot reach the code generator. See
[docs/trust-boundary.md](../../docs/trust-boundary.md).

## Output shapes

| Function | Produces |
| --- | --- |
| `emit_stub(&VerifiedTheorem, ContractChecks)` | `pub fn NAME(vars...)` with the `requires` and `ensures` checks around an empty body, for you to fill in |
| `emit_checked_wrapper(&VerifiedTheorem, &WrapperTarget, ContractChecks)` | `pub fn checked_NAME(vars...) -> Result<R, ContractViolation>`. It checks `requires`, calls the target, then checks `ensures` |
| `emit_exact_checked_wrapper(&VerifiedTheorem, &WrapperTarget, ContractChecks)` | Same as above, but the target receives each variable as an exact `tpt_math_exact::BigRational`. Use this for `tpt-math-exact` |
| `emit_f64_checked_wrapper(&VerifiedTheorem, &WrapperTarget, ContractChecks)` | Same as above, for an `f64` target. Inputs are checked exactly, NaN and infinities are rejected, and the result is not checked. Requires `FailClosed`. See the `f64` policy in [docs/ffi-target-tpt-math.md](../../docs/ffi-target-tpt-math.md) |

Both return the generated source as a `String`, or an `EmitError`.

### Check modes

`ContractChecks` controls how each clause is checked:

* `DebugAssert` (the default) uses `debug_assert!`. The checks are removed in
  release builds, so they **fail open** there.
* `FailClosed` always checks and returns `Err(ContractViolation)`. It is present
  in every build profile.

All arithmetic in the generated checks is done in `i128`, so `i64` inputs
cannot overflow the check expressions. The generated code contains no `unsafe`,
and a test enforces this.

### The wrapper target

`WrapperTarget` names the function the checked wrapper calls:

```rust
use tpt_mathlib_ffi::WrapperTarget;

let target = WrapperTarget {
    path: "tpt_math::linear::add".to_string(), // the function to call
    return_type: Some("i64".to_string()),      // `None` means `()`
};
```

`path` must be a valid Rust path and `return_type` a valid Rust type. Otherwise
`emit_checked_wrapper` returns `EmitError`. A theorem variable that is not a
valid Rust identifier is also rejected.

## Example

```rust
use tpt_mathlib_ffi::{emit_stub, ContractChecks};
use tpt_mathlib_smt::verify_theorem;

let verified = verify_theorem(&theorem)?;
let source = emit_stub(&verified, ContractChecks::FailClosed)?;
std::fs::write("add_le_add.rs", source)?;
```

The command-line equivalent is:

```sh
cargo run -p tpt-mathlib-tools -- codegen tests/integration/fixtures/spine.json add_le_add --fail-closed
```

## Dependencies

* `tpt-mathlib-core` and `tpt-mathlib-smt`.
* `syn`, `quote`, `proc-macro2` and `prettyplease`. They validate paths and
  types and format the output.

There are no feature flags.

## Testing

```sh
cargo test -p tpt-mathlib-ffi
```

* `tests/snapshots.rs` compares the generated output with the files in
  `tests/snapshots/`.
* `tests/compile_run.rs` compiles the generated code in the test crate and runs
  it against a local stand-in target.

## Limits

The IR is linear arithmetic over the rationals with integer constants, and the
target interface in `tpt-math` uses `f64`. Generating wrappers against the `f64`
APIs is blocked on that mismatch (rounding). The exact target `tpt-math-exact`
is supported. See [docs/ffi-target-tpt-math.md](../../docs/ffi-target-tpt-math.md).

## Changes

See [CHANGELOG.md](CHANGELOG.md).

## Licence

Dual-licensed under [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE), at your option.
