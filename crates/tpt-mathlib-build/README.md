# tpt-mathlib-build

A `build.rs` helper. At `cargo build` time it proves every theorem in a
tpt-mathlib export and writes a contract-checked Rust stub for each one. If any
theorem is not proven, the build fails and lists every failure.

It uses the same solver and checker as `tpt-mathlib check`, so a theorem that
passes here passes on the command line.

## Usage

```rust
// build.rs
fn main() {
    tpt_mathlib_build::generate("contracts/export.json").unwrap();
}
```

Then include the generated file from the crate:

```rust
// src/lib.rs
include!(concat!(env!("OUT_DIR"), "/add_le_add.rs"));
```

`generate` reads `OUT_DIR` and emits `cargo:rerun-if-changed` for the export, so
the stubs are regenerated when the export changes. It must be called from a
build script. Outside one, it returns `BuildError::NoOutDir`.

The template `templates/verified-crate/` is a complete project that uses this
crate.

## What it writes

For each theorem, `<theorem>.rs` in `OUT_DIR`, from `emit_stub` in
[`tpt-mathlib-ffi`](../tpt-mathlib-ffi/README.md) with `ContractChecks::FailClosed`.
The checks return `Err(ContractViolation)` on failure and are present in every
build profile, so they do not fail open in release builds.

Nothing is written unless every theorem is proven, so a failed build leaves no
partial output behind.

## API

| Item | Purpose |
| --- | --- |
| `generate(export_path)` | Build-script entry point. Uses `OUT_DIR` and fail-closed checks |
| `generate_into(export_path, out_dir, checks)` | The same, with an explicit output directory and check mode. Useful for tests |
| `Generated` | One output file: the theorem name and its path |
| `BuildError` | `Read`, `Parse`, `NotProven` (lists every failure), `Output`, `NoOutDir` |

## Dependencies

* `tpt-mathlib-core`, `tpt-mathlib-smt` and `tpt-mathlib-ffi`.

There are no feature flags.

## Testing

```sh
cargo test -p tpt-mathlib-build
```

The tests are unit tests in `src/lib.rs`. They use scratch directories under the
system temp directory.

## Changes

See [CHANGELOG.md](CHANGELOG.md).

## Licence

Dual-licensed under [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE), at your option.
