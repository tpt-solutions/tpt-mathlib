# Changelog

All notable changes to `tpt-mathlib-tools` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.1.0] - 2026-12-27

### Added
- `TheoremIndex`: TF-IDF search over theorem names, statements, and tags, with
  symbol-to-word mapping (`≤` to `le`) and `_`-splitting of names.
- Parallel checking with rayon (`check_all`), a sequential checker
  (`check_all_sequential`), and `check_theorem`, which return `CheckReport`s.
- `DepGraph`: cycle detection, reachability (`dependencies_of`,
  `dependents_of`), build order, and DOT and JSON export.
- `spine_chain(n)`, a synthetic theorem set for benchmarks and scale tests.
- The `tpt-mathlib` CLI with the `search`, `formalize`, `explain`, `check`,
  `graph`, and `codegen` commands.
- `explain`: plain-language proof derivations, rendered from the same rows and
  multipliers the independent checker uses.
- `check --cache DIR`: a content-addressed proof-certificate cache. Hits are
  re-checked before use; failed proofs are not cached (`ProofCache`,
  `check_cached`).
- `check --format sarif`: SARIF output for code scanning, used by the composite
  GitHub Action.
- Bounded counterexample search (`counterexample`) for unproven goals.
- Exit status is 0 on success, 1 on a failed check, and 2 on a usage error.
- `formalize` reads LaTeX and Python docstrings through the static agent.
- JSON output for `check` (`--format json`) and `graph` (`--json`).
- The benchmark example (`cargo run --release -p tpt-mathlib-tools --example bench`).
- End-to-end pipeline tests, cookbook example checks, and CLI tests.

### Notes
- Published to crates.io as 0.1.0.
