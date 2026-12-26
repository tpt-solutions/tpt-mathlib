# Target assessment: tpt-rust6 (Phase 4 / Phase 8)

Status: assessed, not integrated. Checked against `../tpt-rust6` at HEAD
`3510ba4`.

## What tpt-rust6 is

A 12-crate scientific toolkit (`tpt-omni`, `tpt-io`, `tpt-grad`, `tpt-stat`,
`tpt-sym`, and others). Its numeric APIs are `f64`:

* `tpt-sym`: `Expr::constant(v: f64)`, `Expr::eval(&self, env) -> f64`,
  `compile(&self) -> impl Fn(f64) -> f64`.
* `tpt-stat`: distributions such as `NormalDist::try_new(mu: f64, sigma: f64)`.

Its spec (`spec.txt`) has no verification or proof role. Its "compile-time
checking" refers to shapes and citations, not contracts.

## What this means for tpt-mathlib

The gap that blocks tpt-math (`docs/ffi-target-tpt-math.md`) applies here too.
A `requires`/`ensures` contract proved over the rationals says nothing about an
`f64` function, because `f64` rounds. A checked wrapper around a tpt-rust6 function would claim more
than the proof covers, so it is not yet sound to generate one.

Options, the same as for tpt-math:

1. An integer-only entry point in tpt-rust6 (a change to that repo).
2. A real-valued IR. Done for the IR (it is now over the rationals), but it still
   does not model rounding, so this option alone does not make the `f64` API
   sound.
3. An explicit boundary: the wrapper checks inputs and reports that it makes
   no claim about floating-point results.

Until one is chosen, the Phase 4 item "Add a `tpt-rust6` target" stays open.
The Phase 8 item "integrate tooling into tpt-rust6" needs approval, because it
changes another repository.
