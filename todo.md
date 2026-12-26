# tpt-mathlib: Todo

Licence: MIT OR Apache-2.0 (TPT Solutions)
Rules: dual MIT/Apache deps allowed (elected under MIT); Apache-only deps banned; Rust only (no Go).

## Phase 0: Repo & Governance

- [x] Run `git init` in `tpt-mathlib`
- [ ] Create GitHub remote `tpt-solutions/tpt-mathlib` (push only after approval) — **needs your approval**; the GitHub Action and the template's git dependency both depend on it
- [x] Add `LICENSE-MIT` and `LICENSE-APACHE`
- [x] Add `README.md` with the project summary and dual-licence statement
- [x] Add `.gitignore` (Rust, `target/`, Lean build output)
- [x] Create workspace `Cargo.toml` (`resolver = "2"`) with the six member crates
- [x] Pin the Rust toolchain (`rust-toolchain.toml`)
- [x] Add `deny.toml` (`cargo-deny`): ban Apache-only licences, allow MIT/BSD/Zlib and dual MIT/Apache
- [x] Add CI: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `cargo deny check`
- [x] Add `CONTRIBUTING.md` and `CHANGELOG.md`
- [x] Decide and record the pinned Lean/Mathlib version — decided: no Mathlib pin; README reworded and the Lean project has no Mathlib dependency

## Phase 1: End-to-End Spine (1–2 weeks)

### 1A. Core IR (`tpt-mathlib-core`)
- [x] Create crate skeleton with `serde` and `serde_json` (MIT/Apache, dual)
- [x] Define `Theorem`, `Definition`, `Contract { requires, ensures }` structs
- [x] Add serde derive and round-trip tests for each struct
- [x] Define a stable, language-agnostic AST for expressions (linear arithmetic: `+`, `-`, `≤`, `<`, `=`, constants, variables)
- [x] Define a versioned JSON schema for the IR

### 1B. Minimal Parser
- [x] Hand-write a JSON fixture for `a + b ≤ c + d` given `a ≤ c` and `b ≤ d`
- [x] Implement a parser from the JSON export into the core IR
- [x] Reject malformed input with clear error types (no panics)
- [x] Unit tests for valid and invalid fixtures

### 1C. Lean Export Script
- [x] Create `lean/` folder with a Lean 4 project pinned to the chosen Mathlib version
- [x] Write an export tool that emits theorem and definition JSON for a named declaration
- [x] Document how to run the export
- [x] Generate one real export and check it parses (after the fixture works)

### 1D. Solver Round-Trip (`tpt-mathlib-smt`)
- [x] Add a path dependency on `tpt-telos` (Fourier-Motzkin solver lives there)
- [x] Map `requires`/`ensures` from core IR into solver constraints (QF_LRA)
- [x] Generate a proof certificate for the spine example
- [x] Assert the certificate is produced and verifies (test)
- [x] Add a negative test (a non-implied goal yields no certificate)

### 1E. Code Generation (`tpt-mathlib-ffi`)
- [x] Create crate skeleton with `quote` and `syn` (dual MIT/Apache)
- [x] Emit a basic Rust function stub from a verified theorem
- [x] Emit `debug_assert!` checks for `requires` and `ensures`
- [x] Compile and run the generated stub in a test crate
- [x] Snapshot-test the generated output

### 1F. Phase 1 Exit
- [x] Run the full pipeline end to end: JSON fixture → core IR → solver → generated Rust
- [x] Add integration test under `tests/integration/`
- [x] Write a short demo note in `README.md`
- [ ] Tag `v0.1.0-spine` — **needs your approval** (the repository now has commits)

## Phase 2: Tooling (`tpt-mathlib-tools`)

- [x] Create crate skeleton with `rayon` and `petgraph` (dual MIT/Apache)
- [x] Build a theorem index (name, statement, tags) from core IR
- [x] Implement semantic search over theorem statements (token/TF-IDF first, no heavy ML deps)
- [x] Implement a parallel proof-checking orchestrator (rayon)
- [x] Implement a dependency-graph analyser (petgraph): cycles, reachability, topological order
- [x] Add a dep-graph export (DOT or JSON) for visualisation
- [x] Benchmark search and checking on a generated theorem set
- [x] Add a CLI entry point for search, check and graph commands

## Phase 3: Solver Expansion (`tpt-mathlib-smt`)

- [x] Support multiple hypotheses and goal combinations
- [x] Handle `num-rational` exact arithmetic (dual MIT/Apache) — done without the crate: the solver is now in-crate and uses exact `i128` rationals (`lp.rs`, `decide.rs`)
- [x] Add proof-certificate serialisation (JSON)
- [x] Add an independent certificate checker
- [x] Add property-based tests (`proptest` or equivalent, dual-licence check first)
- [x] Document solver limits (Fourier-Motzkin blow-up) and add a size guard

## Phase 4: FFI Bridges (`tpt-mathlib-ffi`)

- [x] Define the target interface for `tpt-math` (first target)
- [x] Real-valued IR: the solver and the certificate checker work over the rationals (QF_LRA). Strict inequalities are no longer tightened; certificate format 2 adds the zero-sum strict refutation and rejects format 1
- [x] Generate safe Rust wrappers with matching `requires`/`ensures` annotations
- [x] Generate contract-check wrappers that fail closed in release builds (configurable)
- [x] Add a generated-code test suite against the exact `tpt-math-exact` target (`emit_exact_checked_wrapper`; tests in `crates/tpt-mathlib-ffi/tests/compile_run.rs`, CI checks out `tpt-math`)
- [ ] Add a generated-code test suite against tpt-math's `f64` APIs. The `f64` policy is in place (`emit_f64_checked_wrapper`: inputs checked exactly, non-finite inputs rejected, result not checked). The result term is skipped, so the result error is measured with `tests/f64_error.rs`, not proven (see `docs/ffi-target-tpt-math.md`)
- [ ] Add a `tpt-rust6` target when that repo's API is confirmed — assessed in `docs/ffi-target-tpt-rust6.md`: `f64` throughout, with no exact counterpart. No target is planned
- [x] Document the trust boundary (what is verified vs. what is assumed)

## Phase 5: Auto-Formalisation Agent (`tpt-mathlib-agent`)

- [x] Create crate skeleton with `tpt-telos` path dependency
- [x] Implement `StaticAgent`: parse a limited LaTeX subset into core IR
- [x] Implement `StaticAgent`: parse a limited Python docstring subset into core IR
- [x] Add a provider-agnostic `LlmProvider` trait
- [x] Implement one HTTP adapter for the Claude API behind a cargo feature (off by default, `reqwest` optional)
- [x] Implement `LlmAgent` to fill tactic/implementation gaps, then hand off to the solver
- [x] Ensure every LLM output is checked by the solver before it is accepted
- [x] Add a mock provider for tests (no network in CI)
- [x] Add an evaluation set of informal specs with expected IR

## Phase 6: ML Verification Mappings (`tpt-mathlib-ml`)

- [x] Confirm the location and API of `tpt-ml-proven` (found at `../tpt-ml-proven`; contracts in `docs/contracts/*.tptc`)
- [x] Create crate skeleton with `tpt-mathlib-core` and `tpt-ml-proven` path dependencies
- [ ] Map gradient descent convergence theorem to a core IR contract — not mappable: the nearest clauses are non-linear and uninterpreted (see docs/ml-mapping-report.md)
- [ ] Map SGD convergence theorem to a core IR contract — not mappable: tpt-ml-proven has no SGD contract
- [x] Verify the Rust implementation respects the formal bounds (test) — for the linear clauses, against the real estimators
- [x] Write a mapping report for each ML primitive

## Phase 7: Hardening & Release

- [x] Full `cargo-deny` pass with zero Apache-only dependencies
- [x] Audit the dependency tree for licences (`cargo tree`, `cargo deny`)
- [x] Fuzz the JSON parser and the IR deserialiser (proptest on stable Rust, `crates/tpt-mathlib-core/tests/fuzz_parser.rs`; see Phase 9D)
- [x] Review generated code for unsafe patterns
- [x] Write the threat model (supply chain, export tool trust, LLM output trust)
- [ ] Publish crates to crates.io in dependency order (core → smt → tools → ffi → agent → ml) — **needs your approval**; every crate is `publish = false`
- [ ] Tag `v0.1.0` and write release notes — **needs your approval**

## Phase 8: Ecosystem Integration

Skipped for now (decided by the owner). The items below stay open and are not planned.

- [ ] Integrate verified wrappers into `tpt-math` — **blocked** (see Phase 4); also changes another repository, so it needs your approval
- [ ] Integrate ML mappings into `tpt-ml-proven` — **needs your approval**: it changes another repository. The mappings are in `tpt-mathlib-ml`
- [ ] Integrate tooling into `tpt-rust6` for scientific workloads — **needs your approval** (changes another repo) and the integer/float decision in `docs/ffi-target-tpt-rust6.md`
- [x] Write cross-repo docs showing the full pipeline (`docs/pipeline.md`, with each step's status)

## Phase 9: Review Follow-ups

Found in the platform review. Bugs and doc fixes first, then usability,
features, innovation, and adoption.

### 9A. Bugs and hardening
- [x] Fix `codegen --wrapper` so `::` paths parse; add `--returns TYPE` and unit tests
- [x] Check out `tpt-ml-proven` in CI (`tpt-mathlib-ml` dev-dependencies need it)
- [x] Add connect and request timeouts to the Claude HTTP client
- [x] Correct stale README and `phase-status.md` claims (ML status, tag status)
- [x] Confirm the CI workflow passes on GitHub — run 51998535409 (`master`, 8e47f25): `check (ubuntu-latest)` and `check (windows-latest)` both succeeded; the Windows job skipped the steps gated to Ubuntu (VS Code tests, playground, template, cargo-deny, licence policy)
- [x] Align the MSRV: `rust-version` is now 1.100.1, matching the pinned toolchain CI tests
- [x] CI format check covers only this repo's crates; `cargo fmt --all` was also formatting the sibling `tpt-telos` checkout
- [x] Tell the `tpt-telos` owner: 9 files are not rustfmt-clean at HEAD, and `tpt-telos-ir/src/extract.rs:832` has an unreachable pattern warning — no longer applicable: tpt-mathlib no longer depends on tpt-telos, and tpt-telos passed `cargo fmt --check` when re-checked
- [x] Cap LLM spend: `LlmAgent::with_call_budget` caps total provider calls across a batch (`AgentError::BudgetExceeded`)

### 9B. Decisions
- [x] `f64` error: the IR gets no result term. The result error is measured by tests (`tests/f64_error.rs`), not proven
- [x] Decide the Lean/Mathlib pin, or reword "Mathlib" in the README if no Mathlib integration is planned — decided: reworded the README; no pin

### 9C. Usability and automation
- [x] CLI: `formalize` command for LaTeX and docstring inputs (exposes `StaticAgent`)
- [x] CLI: `check --format json` for CI annotations
- [x] CI: add a Windows job (the project develops on Windows and `deny.toml` targets it)
- [x] CI: install `cargo-deny` from a prebuilt action (`taiki-e/install-action`) instead of compiling it on every run
- [x] CLI: SARIF output for `check` (`--format sarif`), for GitHub code-scanning
- [x] Cache proof results by content hash so repeat `check` runs skip unchanged theorems (`check --cache DIR`). A hit is re-checked by the independent checker, so a bad entry costs a re-proof, never a wrong verdict

### 9D. Missing features
- [x] IR: constant scalar multiplication (`scale`, for example `2a ≤ b`). Schema version stays 1; the change is additive. Also in the LaTeX/docstring parsers and the Lean exporter
- [x] Certificate search beyond multiplier ±4. A goal that needs a larger weight, such as `5x ≤ 25` from `x ≤ 5`, is reported as `NoCertificate` although the solver proves it. An LP-based search would close this (done: exact rational Phase I simplex in `crates/tpt-mathlib-smt/src/lp.rs`, used when enumeration misses)
- [x] Counterexample search for goals that are not implied (bounded integer search, shown in text, JSON and SARIF)
- [x] Proptest-driven fuzz target on stable Rust, replacing the deferred cargo-fuzz item

### 9E. Innovative directions
- [x] `build.rs` helper crate: check contracts at `cargo build` time (`tpt-mathlib-build`; a false contract fails the build)
- [x] WASM playground (`tpt-mathlib-wasm`, `playground/`). Tested by running the compiled module under Node in CI. Not yet opened in a browser
- [x] Editor support, part 1: JSON Schema for exports (`schemas/export-v1.schema.json`), wired up in `.vscode/settings.json`
- [x] Editor support, part 2: a language server or VS Code extension with inline diagnostics (`editors/vscode/`: a VS Code extension that runs `check --format json` on save. Parsing is tested under Node; not yet run inside VS Code)
- [x] Render Farkas certificates as human-readable derivations (`tpt-mathlib explain`)
- [x] GitHub Action that runs `check` and writes SARIF (`action.yml`). **Not run on GitHub yet**: it needs the repository to exist (see Phase 0)

### 9F. Adoption: examples and templates
- [x] Standalone quickstart that works without the `tpt-telos` checkout or Lean — the solver is in-crate now (`decide.rs`); `cargo install --path crates/tpt-mathlib-tools` was verified with no sibling checkout. `cargo test --workspace` still needs `tpt-ml-proven` next to the repo (ML crate)
- [x] `examples/` cookbook: six runnable examples, each a test in `tests/examples.rs`
- [x] `cargo generate` template for a verified crate with `build.rs` and a contract file (`templates/verified-crate`). It is tested by building a copy; its git dependency needs the repository to be public
- [x] "How to write a contract" guide, from a plain-language statement to IR JSON (`docs/writing-contracts.md`). Every example statement in it is proven by the checker
- [x] Publish the crates, or document an install path (`cargo install --git`) — documented the sibling-checkout install (`cargo install --path crates/tpt-mathlib-tools`, tested). `cargo install --git` does not work yet because of the `../tpt-telos` path dependency. Publishing itself still needs your approval

### 9G. Follow-ups from this work
- [ ] Open the WASM playground in a real browser; it is only tested under Node
- [ ] Run the composite action and the Windows CI job on GitHub once the repository exists
- [x] CI step that builds the `verified-crate` template against this checkout. Run locally; first run on GitHub still to confirm
- [ ] Review `explain` wording with a reader who has not seen Farkas certificates
- [x] The README's "Mathlib" claim is removed; there is no Mathlib integration

### 9H. Graph and error measurement
- [x] `tpt-mathlib-graph`: integer shortest paths (Dijkstra over `i64`, checked arithmetic, refuses negative weights), with a solver-proven contract and an agreement test against Bellman-Ford
- [x] `f64` wrapper (`emit_f64_checked_wrapper`): inputs checked exactly, NaN and infinities rejected, result not checked
- [x] Fix: `DebugAssert` wrappers now emit `ContractViolation`, so they compile
- [x] Error harness for `f64` results (`tests/f64_error.rs`), validated on correctly rounded `+` and `×` (≤ 0.5 ulp) and an `f32` target (> 10⁶ ulps). A tested bound, not a proof
- [x] Lean: `lake build` passes, and the spine and scaled exports pass `check`; the non-linear export is still refused

## Open Questions

- [x] Which Lean/Mathlib version to pin (Phase 0 / 1C) — no pin; decision recorded in Phase 0
- [ ] Location and status of `tpt-ml-proven` (Phase 6)
- [ ] Location and API of `tpt-rust6` (Phase 4 / 8)
