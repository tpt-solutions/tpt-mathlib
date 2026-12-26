# tpt-mathlib: Todo

Licence: MIT OR Apache-2.0 (TPT Solutions)
Rules: dual MIT/Apache deps allowed (elected under MIT); Apache-only deps banned; Rust only (no Go).

## Phase 0: Repo & Governance

- [x] Run `git init` in `tpt-mathlib`
- [ ] Create GitHub remote `tpt-solutions/tpt-mathlib` (push only after approval)
- [x] Add `LICENSE-MIT` and `LICENSE-APACHE`
- [x] Add `README.md` with the project summary and dual-licence statement
- [x] Add `.gitignore` (Rust, `target/`, Lean build output)
- [x] Create workspace `Cargo.toml` (`resolver = "2"`) with the six member crates
- [x] Pin the Rust toolchain (`rust-toolchain.toml`)
- [x] Add `deny.toml` (`cargo-deny`): ban Apache-only licences, allow MIT/BSD/Zlib and dual MIT/Apache
- [x] Add CI: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `cargo deny check`
- [x] Add `CONTRIBUTING.md` and `CHANGELOG.md`
- [ ] Decide and record the pinned Lean/Mathlib version (open question)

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
- [ ] Tag `v0.1.0-spine`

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
- [ ] Handle `num-rational` exact arithmetic (dual MIT/Apache)
- [x] Add proof-certificate serialisation (JSON)
- [x] Add an independent certificate checker
- [x] Add property-based tests (`proptest` or equivalent, dual-licence check first)
- [x] Document solver limits (Fourier-Motzkin blow-up) and add a size guard

## Phase 4: FFI Bridges (`tpt-mathlib-ffi`)

- [x] Define the target interface for `tpt-math` (first target)
- [x] Generate safe Rust wrappers with matching `requires`/`ensures` annotations
- [x] Generate contract-check wrappers that fail closed in release builds (configurable)
- [ ] Add a generated-code test suite against `tpt-math` APIs
- [ ] Add a `tpt-rust6` target when that repo's API is confirmed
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
- [ ] Fuzz the JSON parser and the IR deserialiser (see Phase 9D for a stable-Rust route)
- [x] Review generated code for unsafe patterns
- [x] Write the threat model (supply chain, export tool trust, LLM output trust)
- [ ] Publish crates to crates.io in dependency order (core → smt → tools → ffi → agent → ml)
- [ ] Tag `v0.1.0` and write release notes

## Phase 8: Ecosystem Integration

- [ ] Integrate verified wrappers into `tpt-math`
- [ ] Integrate ML mappings into `tpt-ml-proven`
- [ ] Integrate tooling into `tpt-rust6` for scientific workloads
- [ ] Write cross-repo docs showing the full pipeline

## Phase 9: Review Follow-ups

Found in the platform review. Bugs and doc fixes first, then usability,
features, innovation, and adoption.

### 9A. Bugs and hardening
- [x] Fix `codegen --wrapper` so `::` paths parse; add `--returns TYPE` and unit tests
- [x] Check out `tpt-ml-proven` in CI (`tpt-mathlib-ml` dev-dependencies need it)
- [x] Add connect and request timeouts to the Claude HTTP client
- [x] Correct stale README and `phase-status.md` claims (ML status, tag status)
- [ ] Confirm the CI workflow passes on GitHub (the new checkout cannot be run locally)
- [x] Align the MSRV: `rust-version` is now 1.100.1, matching the pinned toolchain CI tests
- [x] CI format check covers only this repo's crates; `cargo fmt --all` was also formatting the sibling `tpt-telos` checkout
- [ ] Tell the `tpt-telos` owner: 9 files are not rustfmt-clean at HEAD, and `tpt-telos-ir/src/extract.rs:832` has an unreachable pattern warning
- [ ] Cap LLM spend: a per-run token or request budget on `LlmAgent`

### 9B. Decisions
- [ ] Decide the Lean/Mathlib pin, or reword "Mathlib" in the README if no Mathlib integration is planned

### 9C. Usability and automation
- [x] CLI: `formalize` command for LaTeX and docstring inputs (exposes `StaticAgent`)
- [x] CLI: `check --format json` for CI annotations (`graph --json` already existed; SARIF still open)
- [x] CI: add a Windows job (the project develops on Windows and `deny.toml` targets it)
- [x] CI: install `cargo-deny` from a prebuilt action (`taiki-e/install-action`) instead of compiling it on every run
- [ ] CLI: SARIF output for `check`, for GitHub code-scanning
- [ ] Cache proof results by content hash so repeat `check` runs skip unchanged theorems

### 9D. Missing features
- [ ] IR: constant scalar multiplication (for example `2a ≤ b`), which keeps the arithmetic linear
- [ ] Counterexample search for goals that are not implied (bounded integer search)
- [ ] Proptest-driven fuzz target on stable Rust, replacing the deferred cargo-fuzz item

### 9E. Innovative directions
- [ ] `build.rs` helper crate: check contracts at `cargo build` time
- [ ] WASM playground (`wasm32-unknown-unknown` is already a `deny.toml` target)
- [ ] Editor support: a language server or VS Code extension with inline diagnostics
- [ ] Render Farkas certificates as human-readable derivations
- [ ] GitHub Action that runs `check` on pull requests

### 9F. Adoption: examples and templates
- [ ] Standalone quickstart that works without the `tpt-telos` checkout or Lean
- [ ] `examples/` cookbook: four of five or six done (`examples/`, each a test in `tests/examples.rs`); add more ML-bound and chained examples
- [ ] `cargo generate` template for a verified crate with `build.rs` and a contract file
- [ ] "How to write a contract" guide, from a plain-language statement to IR JSON
- [ ] Publish the crates, or document an install path (`cargo install --git`)

## Open Questions

- [ ] Which Lean/Mathlib version to pin (Phase 0 / 1C)
- [ ] Location and status of `tpt-ml-proven` (Phase 6)
- [ ] Location and API of `tpt-rust6` (Phase 4 / 8)
