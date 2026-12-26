# Changelog

All notable changes to `tpt-mathlib-graph` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- `WeightedGraph`: a directed graph with `i64` edge weights, and
  `add_edge`, `node_count`, `distances`, `shortest_path` and `is_feasible`.
- Checked arithmetic: overflow is reported as `PathError::Overflow`.
- Negative weights and out-of-range nodes are refused with `PathError`.
- The shortest-path contract (`contracts/shortest_path.json`), proven by the
  solver and checked against the routine's output in `tests/contract.rs`.

### Notes
- Not yet published. `publish = false` in `Cargo.toml`. See [PUBLISH.md](../../PUBLISH.md).
