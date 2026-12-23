# Integration fixtures

* `fixtures/spine.json`: hand-written spine export, the reference input.
* `fixtures/spine_lean_export.json`: the same theorem exported from Lean by
  `lake exe tpt-export`.
* `fixtures/invalid/`: inputs that must be rejected by the parser.
* `fixtures/failing/`: well-formed inputs that must fail verification.

These are read by `crates/tpt-mathlib-core/tests`,
`crates/tpt-mathlib-smt/tests` and `crates/tpt-mathlib-tools/tests/pipeline.rs`.
