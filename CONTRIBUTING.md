# Contributing to tpt-mathlib

Contributions are accepted through issues only. Please open an issue to report
a bug, propose a change, or suggest a theorem or fixture. Pull requests are not
accepted.

## Before you start

* Read `docs/trust-boundary.md`. Code that bypasses `verify_theorem` or
  `verify_with_certificates` weakens every guarantee this project makes.
* Keep dependencies within the licence policy in `deny.toml`.
* Rust only. Do not add Python or Go runtime dependencies (`spec.txt` §4).

## Checks

Maintainers run these before merging any change. CI runs the same commands.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
```

Snapshot tests for generated code are rewritten with
`UPDATE_SNAPSHOTS=1 cargo test -p tpt-mathlib-ffi --test snapshots`. Review the
diff before committing it.

The solver is in-crate, so no sibling checkout is needed for `tpt-mathlib-smt`.
`tpt-mathlib-ml` still needs `tpt-ml-proven` checked out at `../tpt-ml-proven`.

## Adding a theorem or fixture

* Valid exports go in `tests/integration/fixtures/`.
* Inputs that must be rejected go in `tests/integration/fixtures/invalid/`.
* Inputs that are well-formed but must fail verification go in
  `tests/integration/fixtures/failing/`.

## Commit messages

Use short imperative subjects. Explain why the change is needed in the body.
