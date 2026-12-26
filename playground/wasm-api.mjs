// Thin JavaScript wrapper over tpt_mathlib_wasm.wasm (see crates/tpt-mathlib-wasm).
// Works in browsers and in Node 18+.

const decoder = new TextDecoder();
const encoder = new TextEncoder();

/** Instantiate the module from bytes and return a `check(kind, text)` function. */
export async function load(bytes) {
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const { memory, alloc, dealloc, run } = instance.exports;

  /** kind: "latex" or "docstring". Returns the parsed JSON result object. */
  function check(kind, text) {
    const kindCode = kind === "docstring" ? 1 : 0;
    const input = encoder.encode(text);
    const inPtr = alloc(input.length);
    new Uint8Array(memory.buffer, inPtr, input.length).set(input);
    const packed = run(kindCode, inPtr, input.length);
    dealloc(inPtr, input.length);

    const outPtr = Number(packed >> 32n);
    const outLen = Number(packed & 0xffffffffn);
    const output = decoder.decode(new Uint8Array(memory.buffer, outPtr, outLen));
    dealloc(outPtr, outLen);
    return JSON.parse(output);
  }

  return { check };
}
