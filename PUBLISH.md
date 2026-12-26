# Publishing to crates.io

Release order and checklist for the tpt-mathlib crates. Eight crates have
`publish = true`. `tpt-mathlib-wasm` stays `publish = false`. Nothing has been
published yet: the publish itself is an outward-facing step and needs the
owner's approval (see `todo.md`, Phase 7).

## Release order

A crate can only be published after the internal crates it depends on are on
crates.io, because the registry must resolve those dependencies. The order
below comes from the `[dependencies]` tables (dev-only path dependencies on
sibling checkouts are stripped on publish and do not constrain the order).

| Step | Crate | Internal dependencies | Dry run |
| --- | --- | --- | --- |
| 1 | `tpt-mathlib-core` | none | passes |
| 2 | `tpt-mathlib-smt` | core | blocked until step 1 is on crates.io |
| 3 | `tpt-mathlib-agent` | core, smt | blocked until steps 1–2 |
| 4 | `tpt-mathlib-ffi` | core, smt | blocked until steps 1–2 |
| 5 | `tpt-mathlib-build` | core, smt, ffi | blocked until steps 1–2 and 4 |
| 6 | `tpt-mathlib-graph` | core, smt (dev-only) | blocked until steps 1–2 |
| 7 | `tpt-mathlib-ml` | core, smt | blocked until steps 1–2 |
| 8 | `tpt-mathlib-tools` | core, smt, ffi, agent | blocked until steps 1–4 |

Steps 3, 4, 6 and 7 can go in any order once step 2 is published. Step 8
(`tpt-mathlib-tools`) must be last among the library crates, because it
depends on `agent` and `ffi`.

Not published: `tpt-mathlib-wasm` (a browser build for the playground, with
`publish = false` kept on purpose). The `lean/` project and `templates/` are
not crates.

## Manifest state

Done:

1. `publish = true` in `core`, `smt`, `agent`, `ffi`, `build`, `graph`, `ml`
   and `tools`.
2. Internal workspace dependencies in the root `Cargo.toml` have
   `version = "0.1.0"`, so the registry can resolve them.
3. `cargo metadata` parses the workspace.

Still to check before publishing:

* **Sibling path dev-dependencies.** `tpt-mathlib-ffi` (dev) points at
  `../../../tpt-math`, and `tpt-mathlib-ml` (dev) points at
  `../../../tpt-ml-proven`. Path-only dev-dependencies are stripped on publish.
  This was confirmed on a scratch copy with those lines removed. It has not been
  confirmed on the real tree, because dependents cannot be packaged until
  their dependencies are on crates.io.
* **Licences.** `deny.toml` must still pass.
* **Changelogs.** Each crate's `CHANGELOG.md` should move its `[Unreleased]`
  section under `[0.1.0]` with the release date.

## Dry run

```sh
cargo publish --dry-run --allow-dirty -p tpt-mathlib-core
```

Result on the real tree: `tpt-mathlib-core` builds and verifies, and the upload
is aborted as expected for a dry run. `--allow-dirty` is needed only while the
changes are uncommitted.

The other seven crates fail with `no matching package named tpt-mathlib-core
found in crates.io index`. That is expected: their dependencies are not on
crates.io yet. Repeat the dry run for each crate after its dependencies are
published, in the order above.

## Per-crate checklist

For each crate, in order:

1. `cargo test -p <crate>` and `cargo clippy -p <crate> -- -D warnings` pass.
2. `cargo publish --dry-run -p <crate>` passes (after its dependencies are on
   crates.io).
3. The crate's `README.md` and `CHANGELOG.md` describe the release.
4. Publish: `cargo publish -p <crate>`. Wait for the index to show the new
   version before publishing the next crate that depends on it.

After step 8, tag `v0.1.0` and write release notes (todo.md, Phase 7). Both
need approval.
