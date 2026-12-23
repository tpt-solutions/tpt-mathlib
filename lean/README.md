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
output: other types, function application, `∧`, multiplication, and so on.
`≥` and `>` are rewritten to `≤` and `<` with the sides swapped.

## Files

* `Spine.lean`: the spine theorem.
* `ExportMain.lean`: the exporter.
* `lakefile.lean`: build configuration.
