# Examples

Six small, runnable examples. Each shows one thing the checker does. Every
example is also a test in `crates/tpt-mathlib-tools/tests/examples.rs`, so
these stay correct as the code changes.

None of them needs the Lean toolchain. You do need the `tpt-telos` checkout
next to this repository, because the solver is a path dependency.

## Run them

From the repository root:

```sh
cargo build -p tpt-mathlib-tools
TPT=target/debug/tpt-mathlib

$TPT formalize examples/01-spine-latex/spine.tex -o examples/01-spine-latex/export.json
$TPT check examples/01-spine-latex/export.json
```

Or check an existing export directly:

```sh
$TPT check examples/02-budget-docstring/export.json --format json
```

## The examples

| Example | Input | Shows | Expected |
| --- | --- | --- | --- |
| [01-spine-latex](01-spine-latex/) | LaTeX | Sum of two inequalities; the repo's spine theorem | proven |
| [02-budget-docstring](02-budget-docstring/) | docstring | Bounds on two quantities imply a bound on their sum | proven |
| [03-transitivity-latex](03-transitivity-latex/) | LaTeX | Chaining two inequalities | proven |
| [04-not-implied-latex](04-not-implied-latex/) | LaTeX | A false claim is rejected, with the goal that failed | **rejected** (exit 1) |
| [05-scaled-bound-latex](05-scaled-bound-latex/) | LaTeX | A constant multiple of a bound (`4x ≤ 20` from `x ≤ 5`) | proven |
| [06-learning-rate-docstring](06-learning-rate-docstring/) | docstring | A bounded rate keeps twice the rate bounded, with a `#` comment | proven |

## Writing your own

A LaTeX theorem uses `\assume{...}` for each hypothesis and one `\show{...}`
for the goal. Only linear integer arithmetic is supported: `+`, `-`, `\le`,
`<`, `=`, integer constants, and an integer constant times a term (`2a`,
`2*a`, `2 \cdot a`).

A docstring theorem uses `name:`, `requires:` and `ensures:` lines. A line
starting with `#` is a comment:

```
"""
name: my_bound
requires: x <= 10
ensures: x + 1 <= 11
"""
```

`formalize` picks the syntax from the file extension (`.tex` is LaTeX, anything
else is docstring-style). Pass `--kind latex` or `--kind docstring` to override.
