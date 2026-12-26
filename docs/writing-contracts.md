# Writing contracts

A contract says what a function may assume (`requires`) and what it guarantees
(`ensures`). tpt-mathlib proves the guarantees from the assumptions, then emits
Rust that checks them at run time. This guide goes from a plain statement to a
theorem the checker accepts.

## 1. Say it in linear arithmetic

The checker handles linear arithmetic over named variables. Constants are
integers, and variables range over the rationals. So `0 < x` proves `0 <= x`,
but it does not prove `1 <= x`; state `1 <= x` as a requirement if you need it:

| Allowed | Example |
| --- | --- |
| variables | `a`, `total`, `x_1` |
| integer constants | `3`, `-10` |
| `+`, `-`, unary `-` | `a + b - c` |
| a constant times a term | `2a`, `2*a`, `3 (x - y)`, `a * 3` |
| relations | `≤`, `<`, `=`, `≥`, `>` (the last two are flipped for you) |

Not allowed, and rejected with an error: a variable times a variable (`a * b`),
division, functions (`f(x)`), `∧`, `∨`, `¬`. Break the statement into several
requirements, or state it over linear quantities.

## 2. Pick a source format

**LaTeX.** One `\begin{theorem}` block per theorem. Each `\assume` is a
requirement and `\show` is the guarantee:

```latex
\begin{theorem}[add_le_add]
  \assume{a \le c}
  \assume{b \le d}
  \show{a + b \le c + d}
\end{theorem}
```

**Docstring.** Plain lines, which suit a comment in a file:

```
"""
name: budget_total
requires: x <= 10
requires: y <= 20
ensures: x + y <= 30
"""
```

**JSON.** The export itself. See `docs/ir-schema-v1.md`. Editors that support
JSON Schema validate it against `schemas/export-v1.schema.json`. The repository
includes a `.vscode/settings.json` that sets this up.

Turn a source into an export with:

```sh
tpt-mathlib formalize spec.tex -o contracts/export.json
```

## 3. Check it

```sh
tpt-mathlib check contracts/export.json
```

A theorem that holds is printed with its number of certificates. A theorem that
does not hold is printed with the goal that failed and, where the search finds
one, a counterexample:

```
FAIL  not_implied: goal `(a + b) ≤ c` is not entailed
      counterexample: a = -4, b = 1, c = -4 violates (a + b) ≤ c
```

The counterexample is a concrete assignment that satisfies every requirement
and breaks the guarantee. It is searched for in a small box (values from -4 to
4, at most four variables), so a missing counterexample does not mean the
statement is true.

For a theorem that holds, see why it holds:

```sh
tpt-mathlib explain contracts/export.json add_le_add
```

## 4. Common shapes

| Statement | Form |
| --- | --- |
| Monotone sum | requires `a <= c`, `b <= d`; ensures `a + b <= c + d` |
| Transitivity | requires `a <= b`, `b <= c`; ensures `a <= c` |
| Scaled bound | requires `x <= 5`; ensures `4x <= 20` |
| Budget | requires `x <= 10`, `y <= 20`; ensures `x + y <= 30` |
| Non-negativity | requires `0 <= x`; ensures `0 <= 2x` |

## 5. Limits you may hit

* **Certificate multiplier.** Witnesses with weights in `-4..=4` are found by
  enumeration. Larger weights, such as the `5` in `5x <= 25` from `x <= 5`, are
  found by an exact LP. A statement is reported as `NoCertificate` only if
  neither stage finds a witness, which is rare, and the solver still agrees it
  holds. `docs/solver-limits.md` has the full bounds.
* **Size.** At most 12 requirements, 16 variables, and constants up to 2^40 in
  magnitude (coefficients are bounded the same way after scaling).
* **Equality goals** are proven as two inequalities.

## 6. Use the result

* `tpt-mathlib codegen` writes one stub per theorem, with checks that fail
  closed (`--fail-closed`) or panic in debug builds.
* In a Cargo project, `tpt-mathlib-build` proves the export from `build.rs`. If a
  theorem fails, the build stops. See the `templates/verified-crate` template.
