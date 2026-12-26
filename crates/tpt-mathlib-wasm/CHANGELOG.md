# Changelog

All notable changes to `tpt-mathlib-wasm` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- A WebAssembly build of the formalise-and-check pipeline, with a plain C ABI
  (`alloc`, `dealloc`, `run`). No `wasm-bindgen`.
- `run_text`: the pipeline on UTF-8 text, for LaTeX (`kind` 0) and docstring
  (`kind` 1) input.
- Per-theorem results in the same shape as `check --format json`, including
  counterexamples for unproven goals.
- The browser playground in `playground/`, tested under Node against the real
  module.

### Notes
- Not yet published. `publish = false` is intentional: this crate is a build
  target for the playground. See [PUBLISH.md](../../PUBLISH.md).
