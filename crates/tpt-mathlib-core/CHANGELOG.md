# Changelog

All notable changes to `tpt-mathlib-core` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.1.0] - 2026-12-27

### Added
- The IR: `Expr` (`Var`, `Int`, `Add`, `Sub`, `Neg`, `Scale`), `Prop`, `Rel`
  (`Le`, `Lt`, `Eq`), `Contract`, `Theorem`, `Definition`, and the top-level
  `Export`.
- Versioned JSON form, schema version 1 (`SCHEMA_VERSION`), documented in
  `docs/ir-schema-v1.md`.
- `parse_export`, which validates its input and returns `ParseError` rather than
  panicking. It reports malformed JSON with line and column, unsupported schema
  versions, invalid and over-long identifiers, duplicate names, over-deep
  expressions, and unbound definition variables.
- `to_json_pretty` and `is_identifier`.
- Round-trip tests in `tests/ir_roundtrip.rs`, and proptest-based tests.

### Notes
- Published to crates.io as 0.1.0. See `docs/phase-status.md`.
