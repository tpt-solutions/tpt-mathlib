# Lean export

Pinned toolchain: Lean v4.36.0 (`lean-toolchain`). No Mathlib dependency yet.

## Run

```sh
cd lean
lake build
lake exe tpt-export Spine add_le_add > ../tests/integration/fixtures/spine_lean_export.json
```

`tpt-export MODULE DECL` imports `MODULE`, reads the type of `DECL`, and prints
the JSON export. Hypotheses that are propositions become `requires`. The
conclusion becomes `ensures`. Variables must have type `Int`.

## Fail-closed

Anything outside linear integer arithmetic is an error and produces no
output: other types, function application, `∧`, and a product of two non-constant
terms. A numeral times a term (`2 * a`) exports as a `scale` node.

`≥` and `>` are rewritten to `≤` and `<` with the sides swapped.

`NonLinear.lean` is outside the fragment on purpose. `lake exe tpt-export NonLinear product_le`
must fail, and it does.

## Files

* `Spine.lean`: the spine theorem.
* `Scaled.lean`: `2 * a ≤ 2 * c` from `a ≤ c`, exporting a `scale` node.
* `NonLinear.lean`: a product of two variables, which must not export.
* `ExportMain.lean`: the exporter.
* `lakefile.lean`: build configuration.
