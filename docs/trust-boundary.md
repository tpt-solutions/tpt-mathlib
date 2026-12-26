# Trust boundary

tpt-mathlib's guarantees hold only for code that goes through the checks below.
Anything else is outside them.

## Verified

Only these are verified:

1. **Contract proofs.** `verify_theorem` and `verify_with_certificates` run the
   in-crate entailment decision on every obligation. A solver "no" always stops the
   pipeline.
2. **Certificates.** Every certificate is re-checked by
   `check_certificate`, which uses only the core IR and does not call the
   solver. The two checks are independent. A proof therefore needs two
   independent agreements.
3. **Generated code.** Its contract checks are the verified clauses, written
   in `i128` so they cannot overflow.

## Assumed

* **The in-crate entailment decision is sound.** It finds a Farkas witness
  with exact rational LP arithmetic (`lp.rs`). If it wrongly reports
  entailment, the independent checker still rejects a bad witness, but a bug
  in the simplex that produces a valid-looking witness for a false goal is not
  caught. The checker exists to cut that risk down.
* **The Lean export is faithful.** `tpt-export` maps only the linear fragment
  and fails on anything else, but it trusts the Lean kernel's elaborated type.
* **The rational semantics match the target.** Variables range over ℚ and
  strict inequalities are not tightened. Integer inputs are exact in ℚ, so
  checks on `i64` values are exact. For `f64` targets, the wrapper converts each
  input to its exact rational value and rejects NaN and infinities. The
  contract is then checked over the values the target receives. The target's
  own `f64` rounding is not covered by the contract. Its error can be measured
  on sampled inputs with the harness in `tests/f64_error.rs`, but that is a
  test result, not a proof (see `ffi-target-tpt-math.md`).
* **The wrapped target function is correct.** Wrappers check that its
  *inputs* satisfy `requires` and that `ensures` hold over the inputs. They do
  **not** verify the target's output, so the postcondition is not checked
  against the result.
* **LLM output is untrusted.** `LlmAgent` accepts a model reply only after
  `verify_with_certificates` accepts it. A model can waste attempts but cannot
  get a false theorem accepted, as long as the solver and checker are sound.

## Modes

* `DebugAssert` contract checks are removed in release builds. They fail
  **open** there.
* `FailClosed` checks run in every build and return `Err`. Use it for
  anything that must not run on a violated contract.
