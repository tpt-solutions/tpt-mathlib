// Pure helpers for the tpt-mathlib VS Code extension. No `vscode` import here,
// so these run under plain Node and can be unit-tested.

/**
 * Line index (0-based) of the `"name": "<name>"` entry for a theorem in the
 * export text. Falls back to 0 when the name is not found.
 */
function locateTheorem(text, name) {
  const escaped = name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const pattern = new RegExp(`"name"\\s*:\\s*"${escaped}"`);
  const lines = text.split(/\r?\n/);
  const index = lines.findIndex((line) => pattern.test(line));
  return index === -1 ? 0 : index;
}

/**
 * Turn the JSON printed by `tpt-mathlib check --format json` into diagnostics.
 * Only failing theorems produce a diagnostic. Each has a 0-based `line`, a
 * `theorem` name and a `message`.
 */
function diagnosticsFromReport(report, text) {
  if (!report || !Array.isArray(report.theorems)) {
    throw new TypeError("not a tpt-mathlib check report");
  }
  return report.theorems
    .filter((t) => t.ok === false)
    .map((t) => {
      let message = t.error || "theorem is not proven";
      if (t.counterexample) {
        message += `; counterexample: ${t.counterexample}`;
      }
      return {
        line: locateTheorem(text, t.name),
        theorem: t.name,
        message,
      };
    });
}

/**
 * A diagnostic for a run that produced no report, such as an export that does
 * not parse. It is shown on the first line.
 */
function diagnosticForFailure(stderr) {
  const message = String(stderr || "tpt-mathlib failed").trim();
  return { line: 0, theorem: null, message };
}

module.exports = { locateTheorem, diagnosticsFromReport, diagnosticForFailure };
