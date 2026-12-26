// Runs the compiled WebAssembly module under Node and checks its answers.
// Usage: node playground/test.mjs [path/to/tpt_mathlib_wasm.wasm]
import { readFileSync } from "node:fs";
import { load } from "./wasm-api.mjs";

const wasmPath =
  process.argv[2] ?? "target/wasm32-unknown-unknown/release/tpt_mathlib_wasm.wasm";
const { check } = await load(readFileSync(wasmPath));

let failures = 0;
function expect(label, condition, detail = "") {
  if (condition) {
    console.log(`ok    ${label}`);
  } else {
    failures += 1;
    console.log(`FAIL  ${label} ${detail}`);
  }
}

const spine = `\\begin{theorem}[add_le_add]
  \\assume{a \\le c}
  \\assume{b \\le d}
  \\show{a + b \\le c + d}
\\end{theorem}`;
const r1 = check("latex", spine);
expect("spine is proven", r1.ok === true && r1.report.theorems[0].certificates === 1, JSON.stringify(r1));

const gap = `\\begin{theorem}[gap]
  \\assume{a \\le c}
  \\show{a + b \\le c}
\\end{theorem}`;
const r2 = check("latex", gap);
expect("false claim fails", r2.ok === false);
expect("false claim has a counterexample", typeof r2.report.theorems[0].counterexample === "string", JSON.stringify(r2));

const scaled = `\\begin{theorem}[scaled]
  \\assume{a \\le c}
  \\show{2a \\le 2c}
\\end{theorem}`;
const r3 = check("latex", scaled);
expect("scaled goal (2a <= 2c) is proven", r3.ok === true, JSON.stringify(r3));

const doc = `"""
name: budget_total
requires: x <= 10
requires: y <= 20
ensures: x + y <= 30
"""`;
const r4 = check("docstring", doc);
expect("docstring input is proven", r4.ok === true && r4.report.theorems[0].name === "budget_total", JSON.stringify(r4));

const broken = check("latex", "\\begin{theorem}\n\\show{a \\le}\n\\end{theorem}");
expect("syntax error comes back as data", broken.ok === false && typeof broken.error === "string", JSON.stringify(broken));

const unicode = check("latex", "\\begin{theorem}\n\\show{x \\le 1}\n\\end{theorem} café");
expect("non-ASCII outside the theorem does not crash", typeof unicode === "object", JSON.stringify(unicode));

// Repeated calls exercise the allocator; results must stay stable.
let stable = true;
for (let i = 0; i < 200; i += 1) {
  const r = check("latex", spine);
  if (r.ok !== true) stable = false;
}
expect("200 repeated calls stay correct", stable);

console.log(failures === 0 ? "\nall playground checks passed" : `\n${failures} check(s) failed`);
process.exit(failures === 0 ? 0 : 1);
