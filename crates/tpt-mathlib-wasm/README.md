# tpt-mathlib-wasm

The formalise-and-check pipeline compiled to WebAssembly, for the browser
playground in [playground/](../../playground/README.md). The checker runs in the
page. Nothing is sent to a server.

This crate is not published (`publish = false`). It is a build target for the
playground, not a library for other Rust code.

## Build

```sh
rustup target add wasm32-unknown-unknown
cargo build -p tpt-mathlib-wasm --target wasm32-unknown-unknown --release
```

The output is `target/wasm32-unknown-unknown/release/tpt_mathlib_wasm.wasm`.
The playground README has the steps to copy it and serve the page.

## Input and output

`run(kind, ptr, len)` formalises and checks the text it is given:

| `kind` | Input |
| --- | --- |
| `0` | LaTeX theorem blocks (`\assume`, `\show`) |
| `1` | A docstring with `name:`, `requires:` and `ensures:` lines |

The result is a JSON document:

```json
{
  "ok": true,
  "error": null,
  "export": { "...": "the formalised export, or null" },
  "report": [
    { "name": "add_le_add", "ok": true, "certificates": 1, "error": null, "counterexample": null }
  ]
}
```

`report` has the same shape as `tpt-mathlib check --format json`. For a theorem
that is not proven, `counterexample` holds a bounded counterexample from
`tpt-mathlib-tools`, or `null` when the search finds none. Finding none does not
prove the goal.

## ABI

The ABI is plain C, with no `wasm-bindgen` and no JavaScript glue generator:

| Export | Purpose |
| --- | --- |
| `alloc(len) -> ptr` | Reserves `len` bytes the host writes its input into |
| `dealloc(ptr, len)` | Frees memory from `alloc`, or a result of `run` |
| `run(kind, ptr, len) -> packed` | Runs the pipeline. `packed` is `ptr << 32 \| len` for the JSON result |

The host reads the result from `packed`, then calls `dealloc` on it. The
JavaScript wrapper is [`playground/wasm-api.mjs`](../../playground/wasm-api.mjs).

Invalid UTF-8 and unknown `kind` values are reported as JSON errors, not panics.

## Dependencies

* `tpt-mathlib-core`, `tpt-mathlib-agent`, `tpt-mathlib-smt` and
  `tpt-mathlib-tools`.
* `serde_json`.

## Testing

The playground test runs the real module under Node, not a stub:

```sh
node playground/test.mjs
```

CI builds the module and runs that test on Linux.

## Changes

See [CHANGELOG.md](CHANGELOG.md).

## Licence

Dual-licensed under [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE), at your option.
