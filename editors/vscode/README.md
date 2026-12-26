# tpt-mathlib for VS Code

Inline diagnostics for tpt-mathlib exports. On save, the extension runs
`tpt-mathlib check <file> --format json` on any open JSON file that has a
`"theorems"` array. Each theorem that is not proven gets an error on the line
where it is named, with the solver's reason and any counterexample.

## Setup

1. Install the CLI (see the repository README, "Install the CLI").
2. If `tpt-mathlib` is not on your `PATH`, set `tptMathlib.executable` to its
   full path.
3. Save an export, or run **tpt-mathlib: Check theorems in this export** from
   the command palette.

## Scope

* Diagnostics are per theorem. Each is placed on the line with the theorem's
  `"name"`. An export that fails to parse shows its error on line 1.
* The extension has no dependencies at run time and does not use a language
  server. It re-runs the CLI on each save.

## Tests

```sh
npm test
```

The tests cover the report parsing, using output captured from the CLI. They
run under plain Node. The extension itself has not been run inside VS Code yet.
