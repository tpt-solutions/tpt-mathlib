# tpt-mathlib-ml

Maps the linear contracts of [tpt-ml-proven](../../../tpt-ml-proven) onto the
[core IR](../tpt-mathlib-core/README.md), proves the mapped clauses with the
[solver](../tpt-mathlib-smt/README.md), and reports every clause that could not
be mapped. Only linear integer arithmetic is in scope. A non-linear clause is
reported, not guessed at.

## Pipeline

1. **Read.** `tptc::parse(file, src)` reads a `.tptc` contract file. It returns
   a `Contract` of clauses, or a `TptcError`.
2. **Lower.** `lower_clause(text)` turns one clause into a core IR `Prop` and
   lists anything it could not map as `Unmapped`.
3. **Verify.** `verify::analyse(&contract, root)` proves each mapped `ensures`
   from the mapped `requires`, and checks that the clauses link to the
   estimators they name.
4. **Report.** `report::render(&reports)` produces the markdown report.

Each clause gets a `Verdict`:

| Verdict | Meaning |
| --- | --- |
| `Hypothesis` | A `requires` clause, used as a premise |
| `Proven { certificates }` | Every mapped conjunct was proved, with the number of checked Farkas witnesses |
| `NotProven { reason }` | At least one mapped conjunct was not proved |
| `Unmapped` | Nothing in the clause has an IR form |

## What cannot be mapped

`Unmapped` explains why a clause, or part of one, is outside the IR:

| Case | Example |
| --- | --- |
| Uninterpreted call | `decode_mismatch(X, Z, categories) == 0` |
| Non-linear product | `x * y` with both non-constant |
| Division by a variable | `a / b` |
| Rational coefficient | division by a constant, which leaves the integer IR |
| Decimal constant | `0.5`, `1e-6` |

Integer coefficients are limited to `MAX_COEFFICIENT` (16) in magnitude.

The IR cannot state gradient descent or SGD convergence, so those contracts
are reported as unmapped. See the phase status in
[docs/phase-status.md](../../docs/phase-status.md).

## Mapping report

The current mapping is recorded in
[docs/ml-mapping-report.md](../../docs/ml-mapping-report.md). Regenerate it with:

```sh
cargo run -p tpt-mathlib-ml --example mapping_report
```

The file is generated. Do not edit it by hand.

## Dependencies

* `tpt-mathlib-core` and `tpt-mathlib-smt`.

Development-only dependencies, used by the tests, are path dependencies on the
sibling checkout of `tpt-ml-proven`:

* `tpt-ml-proven-core`, `-linear`, `-clustering`, `-decomposition` and `-trees`.

The checkouts must sit next to this repository, so the layout is:

```text
Open Source/
├── tpt-mathlib/
└── tpt-ml-proven/
```

The library itself does not need `tpt-ml-proven` to build. Only the tests and
the example need it.

## Testing

```sh
cargo test -p tpt-mathlib-ml
```

* `tests/lowering.rs` checks what maps, what is refused, and whether the
  mapped propositions agree with the source clause.
* `tests/contracts.rs` runs the mapper over the real tpt-ml-proven contracts.
* `tests/solver_gate.rs` checks that the mapper does not claim a proof it
  cannot make: a false `ensures` is reported as not proven, and dropped
  hypotheses cannot create a proof.
* `tests/runtime_bounds.rs` checks that the tpt-ml-proven estimators reject
  inputs outside the bounds the mapped `requires` clauses state, and accept
  inputs inside them.

## Changes

See [CHANGELOG.md](CHANGELOG.md).

## Licence

Dual-licensed under [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE), at your option.
