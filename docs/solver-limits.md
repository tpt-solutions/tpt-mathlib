# Solver limits

The decision procedure is the tpt-telos Fourier-Motzkin (FM) solver. Its
behaviour sets the limits below. Each limit is enforced in
`crates/tpt-mathlib-smt/src/limits.rs` before work starts.

| Limit | Value | Why |
| --- | --- | --- |
| Hypotheses per obligation | 12 | FM elimination can blow up doubly exponentially in the number of variables. |
| Variables per obligation | 16 | Same reason. |
| Coefficient magnitude | 2^40 | Bounds every constant and every variable coefficient in the affine form. Sums add the bounds and scalar factors multiply them, so nested `scale` terms cannot overflow the telos solver's `i64`. |
| Certificate multiplier | ±4 | The Farkas search is complete only within this bound. A goal that needs a larger multiplier is reported as `NoCertificate`, even though the solver agrees it is entailed. |
| Certificate search steps | 2,000,000 | Brute force over multiplier vectors. Exceeding it returns `TooLarge`. |

## Semantics

* Variables range over the integers. Strict inequalities are tightened:
  `l < r` becomes `r − l − 1 ≥ 0`. This is sound for ℤ and not for ℚ.
* The solver fails closed. Constraints with monomials are refused, and the
  integer-only fragment is the only one that reaches it.

## What "no certificate" means

`ProveError::NoCertificate` means the goal is entailed by the solver but no
witness exists with multipliers in ±4. It does not mean the goal is false.
`ProveError::NotEntailed` means the solver found the goal is not entailed.
Both are reported and neither is silently accepted.

## Raising the limits

Raise a limit only with a test that shows the new bound works, and update this
file in the same change.
