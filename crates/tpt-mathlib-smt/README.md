# tpt-mathlib-smt

The constraint bridge between the [core IR](../tpt-mathlib-core/README.md)
and an in-crate entailment decision. This crate decides whether a contract
holds, and it produces a **certificate** for every success that an independent
checker can re-verify without the decision.

The decided fragment is quantifier-free linear real arithmetic (QF_LRA): variables
range over the rationals, and constants are integers. Strict inequalities are not
tightened. Coefficients are bounded (see `limits`) and all arithmetic is exact.

## How a proof works

1. **Lower.** Each `Prop` is turned into linear constraint rows (`rows`). Each
   `ensures` goal is split into its conjuncts (`split_goal`).
2. **Decide.** `decide::entails` checks whether the `requires` clauses entail
   each conjunct. Entailment is checked by refutation: the negated goal is added
   to the premises, and the system is infeasible over the rationals exactly
   when a Farkas witness exists (`lp.rs`).
3. **Certify.** A refutation is a set of non-negative multipliers over the
   rows whose weighted sum is a contradiction, a Farkas witness. The multipliers
   are stored in a `Certificate`.
4. **Re-check.** `check_certificate` recomputes the weighted sum from the
   premise rows. It does not call the solver, so a bug in the solver cannot
   silently pass a bad certificate.

Only a `VerifiedTheorem`, which exists only after the steps above succeed, can
be passed to `tpt-mathlib-ffi`.

## Modules and exports

| Item | Purpose |
| --- | --- |
| `prove_goal(premises, goal)` | Proves one goal and returns its certificates |
| `verify_theorem(&Theorem)` | Proves every `ensures` of a theorem, returning a `VerifiedTheorem` |
| `verify_with_certificates(&Theorem, &[Certificate])` | Verifies a theorem against externally supplied witnesses |
| `check_certificate(&Certificate)` | Independent check that does not use the solver |
| `entails` | Decides whether premises entail a goal, over exact rationals (module `decide`) |
| `find_certificate` | Lower-level certificate search, exported from `prove` |
| `VerifiedTheorem` | Proof that every goal of a theorem is certified; the only input the code generator accepts |
| `entails` (module `decide`) | The entailment decision over exact rationals |
| `Certificate`, `CERT_FORMAT_VERSION`, `check_certificate` | Witness type, its JSON format version (`2`; version 1 assumed integer tightening and is rejected), and the independent checker |
| `ProveError`, `CheckError` | Failure reasons |
| `limits` | Size guards (below) |

## Example

```rust
use tpt_mathlib_core::parse_export;
use tpt_mathlib_smt::verify_theorem;

let src = std::fs::read_to_string("tests/integration/fixtures/spine.json")?;
let export = parse_export(&src)?;

// a ≤ c and b ≤ d together entail a + b ≤ c + d.
let verified = verify_theorem(&export.theorems[0])?;
assert!(!verified.certificates().is_empty());
```

A statement that is not implied, such as `a + b ≤ c` from the same
hypotheses, produces no certificate. `verify_theorem` returns an error.

## Size guards

The solver can grow its constraint set very quickly, so inputs past these
bounds are refused before any work is done (see
[docs/solver-limits.md](../../docs/solver-limits.md)):

| Constant | Value | Meaning |
| --- | --- | --- |
| `MAX_PREMISES` | 12 | Hypotheses per proof obligation |
| `MAX_VARIABLES` | 16 | Distinct variables per obligation |
| `MAX_CONSTANT` | 2^40 | Largest absolute integer constant |
| `MAX_MULTIPLIER` | 4 | Largest multiplier the enumerative search tries; larger weights come from the exact LP fallback (`lp.rs`) |
| `MAX_SEARCH_STEPS` | 2,000,000 | Candidate multiplier vectors the enumeration may try per goal; a larger space goes straight to the LP |

## Dependencies

* `tpt-mathlib-core`.
* `serde` and `serde_json`, for the certificate format.
* `proptest` (dev only). Its soundness properties check that accepted
  certificates are never wrong.

There are no feature flags, and no sibling checkout is needed.

## Testing

```sh
cargo test -p tpt-mathlib-smt
```

`tests/prove.rs` covers proving, certificate checking, and the property tests.
It reads the shared spine fixture from `tests/integration/fixtures/`.

## Related docs

* [Trust boundary](../../docs/trust-boundary.md): what the checker does and
  does not guarantee.
* [Threat model](../../docs/threat-model.md).

## Changes

See [CHANGELOG.md](CHANGELOG.md).

## Licence

Dual-licensed under [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE), at your option.
