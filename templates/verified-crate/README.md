# {{project-name}}

A Rust crate whose contracts are proven at build time by
[tpt-mathlib](https://github.com/tpt-solutions/tpt-mathlib).

## What is here

* `contracts/export.json`: the theorems. Each has `requires` (assumptions) and
  `ensures` (what must follow). Edit this file, or generate it with
  `tpt-mathlib formalize`.
* `build.rs`: proves every theorem when you run `cargo build`. A theorem that
  is not proven fails the build and lists what failed.
* `src/lib.rs`: includes the generated, contract-checked functions.

## Run

```sh
cargo test
```

## Add a theorem

1. Add an entry to `contracts/export.json`, or write it in LaTeX or a
   docstring and run `tpt-mathlib formalize spec.tex -o contracts/export.json`.
2. Add a matching `pub mod` in `src/lib.rs` with an `include!` of
   `OUT_DIR/<name>.rs`.
3. `cargo build`. An unproven theorem stops the build.

See `docs/writing-contracts.md` in the tpt-mathlib repository for the syntax.
