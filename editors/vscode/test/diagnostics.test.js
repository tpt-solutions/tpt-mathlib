const test = require("node:test");
const assert = require("node:assert/strict");
const {
  locateTheorem,
  diagnosticsFromReport,
  diagnosticForFailure,
} = require("../src/diagnostics");

// Export text with two theorems; `not_implied` is on line 4 (0-based).
const EXPORT = [
  "{",
  '  "schema_version": 1,',
  '  "theorems": [',
  '    { "name": "add_le_add" },',
  '    { "name": "not_implied" }',
  "  ]",
  "}",
].join("\n");

// Real output of `tpt-mathlib check failing/non_implied.json --format json`.
const FAILING_REPORT =
  '{"checked":1,"failed":1,"theorems":[{"certificates":0,"counterexample":"a = -4, b = 1, c = -4, d = 1 violates (a + b) ≤ c","error":"goal `(a + b) ≤ c` is not entailed","name":"not_implied","ok":false}]}';

// Real output of `tpt-mathlib check spine.json --format json`.
const PASSING_REPORT =
  '{"checked":1,"failed":0,"theorems":[{"certificates":1,"error":null,"name":"add_le_add","ok":true}]}';

test("locateTheorem finds the line of a theorem's name", () => {
  assert.equal(locateTheorem(EXPORT, "not_implied"), 4);
  assert.equal(locateTheorem(EXPORT, "add_le_add"), 3);
});

test("locateTheorem falls back to the first line for an unknown name", () => {
  assert.equal(locateTheorem(EXPORT, "missing"), 0);
});

test("locateTheorem escapes regex characters in names", () => {
  assert.equal(locateTheorem('{ "name": "a.b" }', "a.b"), 0);
  assert.equal(locateTheorem('x\n{ "name": "a+b" }', "a+b"), 1);
});

test("a failing theorem becomes a diagnostic with its counterexample", () => {
  const diags = diagnosticsFromReport(JSON.parse(FAILING_REPORT), EXPORT);
  assert.equal(diags.length, 1);
  assert.equal(diags[0].theorem, "not_implied");
  assert.equal(diags[0].line, 4);
  assert.match(diags[0].message, /is not entailed/);
  assert.match(diags[0].message, /counterexample: a = -4/);
});

test("a passing report produces no diagnostics", () => {
  assert.deepEqual(diagnosticsFromReport(JSON.parse(PASSING_REPORT), EXPORT), []);
});

test("a report without a theorems array is rejected", () => {
  assert.throws(() => diagnosticsFromReport({}, EXPORT), TypeError);
  assert.throws(() => diagnosticsFromReport(null, EXPORT), TypeError);
});

test("a run with no report becomes a line-0 diagnostic from stderr", () => {
  const d = diagnosticForFailure("  export.json: unexpected end of input\n");
  assert.deepEqual(d, {
    line: 0,
    theorem: null,
    message: "export.json: unexpected end of input",
  });
});
