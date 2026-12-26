# The full pipeline, across repositories

This describes how the tpt-solutions repositories fit together, and what each
step does today. Each step says whether it is done, blocked, or needs a
decision.

```
 informal spec ──▶ formalize ──▶ export.json ──▶ check ──▶ generated Rust
 (LaTeX, docstring,   (tpt-mathlib-     (IR, schema v1)   (tpt-mathlib-  (tpt-mathlib-ffi,
  or Lean theorem)     agent, or Lean)                      smt, solver    tpt-mathlib-build)
                                                           gated)
                          ▲
                          │ contracts (.tptc) from tpt-ml-proven map onto the IR
                    tpt-ml-proven (ML estimators and their contracts)
```

## Steps

| Step | Where | Status |
| --- | --- | --- |
| Formalise a LaTeX or docstring spec | `tpt-mathlib formalize` (tpt-mathlib-agent) | Done for the linear subset |
| Formalise with an LLM | `LlmAgent`, behind the `claude-http` feature | Done; its output is accepted only through the solver gate. Not run against the live API here |
| Export a Lean theorem | `lean/` (`tpt-export`) | Done for linear integer arithmetic, pinned to Lean v4.36.0. No Mathlib dependency |
| Check an export | `tpt-mathlib check` | Done. Text, JSON and SARIF output, a proof cache, counterexamples |
| Explain a proof | `tpt-mathlib explain` | Done |
| Generate Rust | `tpt-mathlib codegen`, `tpt-mathlib-build` | Done |
| Map ML contracts | `tpt-mathlib-ml` | Done for the linear clauses (4 proven, 32 unmapped with reasons). Gradient descent and SGD convergence are not mappable |
| Integrate with tpt-math | `tpt-math` | **Blocked.** tpt-math uses `f64`, which rounds; the IR is over the rationals (see `ffi-target-tpt-math.md`) |
| Integrate with tpt-rust6 | `tpt-rust6` | **Blocked.** Its location and API are not confirmed |
| Publish the crates | crates.io | **Needs approval.** Every crate is `publish = false` |

## Repositories and what they provide

* **tpt-telos.** No longer a dependency. The entailment decision is in-crate
  (`tpt-mathlib-smt::decide`), so the solver needs no sibling checkout.
* **tpt-ml-proven.** Machine-learning estimators and 22 contract files
  (`docs/contracts/*.tptc`). tpt-mathlib-ml reads these, and its tests check the
  real estimators against the mapped bounds. Its sibling checkout is still
  required to build the workspace.
* **tpt-mathlib.** This repository: IR, solver gate, code generation, the agent,
  the CLI, the build helper, and the Lean export.
* **tpt-math.** Target for generated wrappers. Blocked on the `f64` rounding gap.
* **tpt-rust6.** Intended target for scientific workloads. Present at
  `../tpt-rust6`; its target API has not been confirmed yet.

## Trust boundary

Only the checker decides what is accepted. The solver proposes and the
independent certificate checker (`tpt-mathlib-smt::check_certificate`) confirms.
LLM output and cached proofs are treated as untrusted: each is re-checked before
it is used. See `trust-boundary.md` and `threat-model.md`.

## Running the whole thing locally

```sh
# Sibling checkout next to this repository: tpt-ml-proven.
cargo test --workspace
cargo run -p tpt-mathlib-tools -- formalize examples/01-spine-latex/spine.tex -o spine.json
cargo run -p tpt-mathlib-tools -- check spine.json
cargo run -p tpt-mathlib-tools -- codegen spine.json add_le_add --fail-closed
```
