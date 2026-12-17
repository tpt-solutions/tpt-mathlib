# tpt-mathlib: Todo

Licence: MIT OR Apache-2.0 (TPT Solutions)
Rules: dual MIT/Apache deps allowed (elected under MIT); Apache-only deps banned; Rust only (no Go).

## Phase 0: Repo & Governance

- [ ] Run `git init` in `tpt-mathlib`
- [ ] Create GitHub remote `tpt-solutions/tpt-mathlib` (push only after approval)
- [ ] Add `LICENSE-MIT` and `LICENSE-APACHE`
- [ ] Add `README.md` with the project summary and dual-licence statement
- [ ] Add `.gitignore` (Rust, `target/`, Lean build output)
- [ ] Create workspace `Cargo.toml` (`resolver = "2"`) with the six member crates
- [ ] Pin the Rust toolchain (`rust-toolchain.toml`)
- [ ] Add `deny.toml` (`cargo-deny`): ban Apache-only licences, allow MIT/BSD/Zlib and dual MIT/Apache
- [ ] Add CI: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `cargo deny check`
- [ ] Add `CONTRIBUTING.md` and `CHANGELOG.md`
- [ ] Decide and record the pinned Lean/Mathlib version (open question)

## Phase 1: End-to-End Spine (1–2 weeks)

### 1A. Core IR (`tpt-mathlib-core`)
- [ ] Create crate skeleton with `serde` and `serde_json` (MIT/Apache, dual)
- [ ] Define `Theorem`, `Definition`, `Contract { requires, ensures }` structs
- [ ] Add serde derive and round-trip tests for each struct
- [ ] Define a stable, language-agnostic AST for expressions (linear arithmetic: `+`, `-`, `≤`, `<`, `=`, constants, variables)
- [ ] Define a versioned JSON schema for the IR

### 1B. Minimal Parser
- [ ] Hand-write a JSON fixture for `a + b ≤ c + d` given `a ≤ c` and `b ≤ d`
- [ ] Implement a parser from the JSON export into the core IR
- [ ] Reject malformed input with clear error types (no panics)
- [ ] Unit tests for valid and invalid fixtures

### 1C. Lean Export Script
- [ ] Create `lean/` folder with a Lean 4 project pinned to the chosen Mathlib version
- [ ] Write an export tool that emits theorem and definition JSON for a named declaration
- [ ] Document how to run the export
- [ ] Generate one real export and check it parses (after the fixture works)

### 1D. Solver Round-Trip (`tpt-mathlib-smt`)
- [ ] Add a path dependency on `tpt-telos` (Fourier-Motzkin solver lives there)
- [ ] Map `requires`/`ensures` from core IR into solver constraints (QF_LRA)
- [ ] Generate a proof certificate for the spine example
- [ ] Assert the certificate is produced and verifies (test)
- [ ] Add a negative test (a non-implied goal yields no certificate)

### 1E. Code Generation (`tpt-mathlib-ffi`)
- [ ] Create crate skeleton with `quote` and `syn` (dual MIT/Apache)
- [ ] Emit a basic Rust function stub from a verified theorem
- [ ] Emit `debug_assert!` checks for `requires` and `ensures`
- [ ] Compile and run the generated stub in a test crate
- [ ] Snapshot-test the generated output

### 1F. Phase 1 Exit
- [ ] Run the full pipeline end to end: JSON fixture → core IR → solver → generated Rust
- [ ] Add integration test under `tests/integration/`
- [ ] Write a short demo note in `README.md`
- [ ] Tag `v0.1.0-spine`

## Phase 2: Tooling (`tpt-mathlib-tools`)

- [ ] Create crate skeleton with `rayon` and `petgraph` (dual MIT/Apache)
- [ ] Build a theorem index (name, statement, tags) from core IR
- [ ] Implement semantic search over theorem statements (token/TF-IDF first, no heavy ML deps)
- [ ] Implement a parallel proof-checking orchestrator (rayon)
- [ ] Implement a dependency-graph analyser (petgraph): cycles, reachability, topological order
- [ ] Add a dep-graph export (DOT or JSON) for visualisation
- [ ] Benchmark search and checking on a generated theorem set
- [ ] Add a CLI entry point for search, check and graph commands

## Phase 3: Solver Expansion (`tpt-mathlib-smt`)

- [ ] Support multiple hypotheses and goal combinations
- [ ] Handle `num-rational` exact arithmetic (dual MIT/Apache)
- [ ] Add proof-certificate serialisation (JSON)
- [ ] Add an independent certificate checker
- [ ] Add property-based tests (`proptest` or equivalent, dual-licence check first)
- [ ] Document solver limits (Fourier-Motzkin blow-up) and add a size guard

## Phase 4: FFI Bridges (`tpt-mathlib-ffi`)

- [ ] Define the target interface for `tpt-math` (first target)
- [ ] Generate safe Rust wrappers with matching `requires`/`ensures` annotations
- [ ] Generate contract-check wrappers that fail closed in release builds (configurable)
- [ ] Add a generated-code test suite against `tpt-math` APIs
- [ ] Add a `tpt-rust6` target when that repo's API is confirmed
- [ ] Document the trust boundary (what is verified vs. what is assumed)

## Phase 5: Auto-Formalisation Agent (`tpt-mathlib-agent`)

- [ ] Create crate skeleton with `tpt-telos` path dependency
- [ ] Implement `StaticAgent`: parse a limited LaTeX subset into core IR
- [ ] Implement `StaticAgent`: parse a limited Python docstring subset into core IR
- [ ] Add a provider-agnostic `LlmProvider` trait
- [ ] Implement one HTTP adapter for the Claude API behind a cargo feature (off by default, `reqwest` optional)
- [ ] Implement `LlmAgent` to fill tactic/implementation gaps, then hand off to the solver
- [ ] Ensure every LLM output is checked by the solver before it is accepted
- [ ] Add a mock provider for tests (no network in CI)
- [ ] Add an evaluation set of informal specs with expected IR

## Phase 6: ML Verification Mappings (`tpt-mathlib-ml`)

- [ ] Confirm the location and API of `tpt-ml-proven` (open question)
- [ ] Create crate skeleton with `tpt-mathlib-core` and `tpt-ml-proven` path dependencies
- [ ] Map gradient descent convergence theorem to a core IR contract
- [ ] Map SGD convergence theorem to a core IR contract
- [ ] Verify the Rust implementation respects the formal bounds (test)
- [ ] Write a mapping report for each ML primitive

## Phase 7: Hardening & Release

- [ ] Full `cargo-deny` pass with zero Apache-only dependencies
- [ ] Audit the dependency tree for licences (`cargo tree`, `cargo deny`)
- [ ] Fuzz the JSON parser and the IR deserialiser
- [ ] Review generated code for unsafe patterns
- [ ] Write the threat model (supply chain, export tool trust, LLM output trust)
- [ ] Publish crates to crates.io in dependency order (core → smt → tools → ffi → agent → ml)
- [ ] Tag `v0.1.0` and write release notes

## Phase 8: Ecosystem Integration

- [ ] Integrate verified wrappers into `tpt-math`
- [ ] Integrate ML mappings into `tpt-ml-proven`
- [ ] Integrate tooling into `tpt-rust6` for scientific workloads
- [ ] Write cross-repo docs showing the full pipeline

## Open Questions

- [ ] Which Lean/Mathlib version to pin (Phase 0 / 1C)
- [ ] Location and status of `tpt-ml-proven` (Phase 6)
- [ ] Location and API of `tpt-rust6` (Phase 4 / 8)
