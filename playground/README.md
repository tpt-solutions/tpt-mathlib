# Playground

A browser page that formalises and checks a theorem, using the same solver as
the command line. The checker runs as WebAssembly in the page. Nothing is sent
to a server.

## Build and run

```sh
rustup target add wasm32-unknown-unknown
cargo build -p tpt-mathlib-wasm --target wasm32-unknown-unknown --release
cp target/wasm32-unknown-unknown/release/tpt_mathlib_wasm.wasm playground/
cd playground && python -m http.server 8000
```

Then open http://localhost:8000. A page opened straight from disk cannot load
the `.wasm` file, so serve the folder.

## Test without a browser

```sh
node playground/test.mjs
```

This loads the compiled module under Node and checks the answers. It is run
against a real build, not a stub.

## Files

* `index.html`: the page.
* `wasm-api.mjs`: the JavaScript wrapper. It allocates memory in the module,
  calls `run`, and frees the result.
* `test.mjs`: the Node test.
