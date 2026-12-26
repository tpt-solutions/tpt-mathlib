# Changelog

All notable changes to `tpt-mathlib-build` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.1.0] - 2026-12-27

### Added
- `generate`: a build-script entry point that proves every theorem in an
  export and writes a fail-closed Rust stub per theorem to `OUT_DIR`.
- `generate_into`, with an explicit output directory and check mode.
- `BuildError`, which lists every unproven theorem rather than stopping at the
  first.
- `cargo:rerun-if-changed` for the export.
- A nothing-written-on-failure guarantee: all theorems are proven before any
  file is written.

### Notes
- Published to crates.io as 0.1.0. See [PUBLISH.md](../../PUBLISH.md).
