// tpt-mathlib VS Code extension: runs `tpt-mathlib check --format json` on
// save and shows each unproven theorem as an inline diagnostic.

const vscode = require("vscode");
const { execFile } = require("child_process");
const path = require("path");
const { diagnosticsFromReport, diagnosticForFailure } = require("./diagnostics");

const COLLECTION_NAME = "tpt-mathlib";

function isExport(document) {
  return (
    document.languageId === "json" &&
    document.uri.scheme === "file" &&
    document.getText().includes('"theorems"')
  );
}

function runCheck(document, collection) {
  const exe = vscode.workspace
    .getConfiguration("tptMathlib")
    .get("executable", "tpt-mathlib");
  const file = document.uri.fsPath;
  const cwd = path.dirname(file);
  const text = document.getText();

  execFile(
    exe,
    ["check", file, "--format", "json"],
    { cwd, maxBuffer: 16 * 1024 * 1024 },
    (error, stdout, stderr) => {
      let diagnostics;
      try {
        // A failing check exits non-zero but still prints its report.
        diagnostics = diagnosticsFromReport(JSON.parse(stdout), text);
      } catch {
        diagnostics = [diagnosticForFailure(stderr || (error && error.message))];
      }
      const items = diagnostics.map((d) => {
        const range = new vscode.Range(d.line, 0, d.line, Number.MAX_SAFE_INTEGER);
        const diagnostic = new vscode.Diagnostic(
          range,
          d.message,
          vscode.DiagnosticSeverity.Error
        );
        diagnostic.source = "tpt-mathlib";
        return diagnostic;
      });
      collection.set(document.uri, items);
    }
  );
}

function activate(context) {
  const collection = vscode.languages.createDiagnosticCollection(COLLECTION_NAME);
  context.subscriptions.push(collection);

  context.subscriptions.push(
    vscode.workspace.onDidSaveTextDocument((doc) => {
      if (isExport(doc)) {
        runCheck(doc, collection);
      }
    }),
    vscode.workspace.onDidCloseTextDocument((doc) => collection.delete(doc.uri)),
    vscode.commands.registerCommand("tptMathlib.check", () => {
      const editor = vscode.window.activeTextEditor;
      if (!editor || !isExport(editor.document)) {
        vscode.window.showWarningMessage(
          "tpt-mathlib: open an export JSON file (one with a \"theorems\" array) first."
        );
        return;
      }
      runCheck(editor.document, collection);
    })
  );
}

function deactivate() {}

module.exports = { activate, deactivate };
