# Solver limits

The decision procedure is the in-crate entailment check (`crates/tpt-mathlib-smt/src/decide.rs`), which
solves exact rational systems with the simplex LP in `lp.rs`. Its
behaviour sets the limits below. Each limit is enforced in
`crates/tpt-mathlib-smt/src/limits.rs` before work starts.

| Limit | Value | Why |
| --- | --- | --- |
| Hypotheses per obligation | 12 | FM elimination can blow up doubly exponentially in the number of variables. |
| Variables per obligation | 16 | Same reason. |
| Coefficient magnitude | 2^40 | Bounds every constant and every variable coefficient in the affine form. Sums add the bounds and scalar factors multiply them, so nested `scale` terms cannot overflow the `i128` arithmetic of the decision and the certificate search. |
| Certificate multiplier (enumeration) | ±4 | The first certificate search tries every multiplier vector in this range. It finds the smallest witness it can. |
| Certificate search steps | 2,000,000 | Size of the enumeration. A larger space skips enumeration and goes straight to the exact LP fallback (`crates/tpt-mathlib-smt/src/lp.rs`). |

Multipliers outside ±4 are found by the LP fallback, which has no multiplier
bound of its own. Its witnesses are re-checked by `check_certificate`, and
the checker still rejects multipliers above 2^40. If the exact arithmetic would
overflow `i128` or `i64`, the LP gives up and the goal is reported as
`NoCertificate`.

## Semantics

* Variables range over the rationals (QF_LRA). Strict inequalities are not
  tightened, so `0 < x` does not entail `1 ≤ x`. Integer-only entailments that
  need tightening are answered "no".
* The decision fails closed. Any exact-arithmetic overflow, or a pivot-cap hit, is
  reported as "not entailed" and never as "entailed". Constraints with
  monomials are refused before they reach the decision.

## What "no certificate" means

`ProveError::NoCertificate` means the goal is entailed by the solver but the
search found no witness. The enumeration covers multipliers in ±4, and the LP
fallback covers larger ones. A `NoCertificate` after both stages, or after an
arithmetic overflow, does not mean the goal is false.
`ProveError::NotEntailed` means the solver found the goal is not entailed.
Both are reported and neither is silently accepted.

## Raising the limits

Raise a limit only with a test that shows the new bound works, and update this
file in the same change.
