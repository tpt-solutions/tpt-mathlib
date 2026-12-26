# IR schema, version 1

An export is a JSON object:

```json
{
  "schema_version": 1,
  "theorems": [ Theorem, ... ],
  "definitions": [ Definition, ... ]
}
```

Any other `schema_version` is rejected with `UnsupportedVersion`.

## Expressions

Linear arithmetic only, with integer constants. Variables range over the
rationals. The only multiplication is by an integer constant (`scale`), so every
expression is linear by construction.

| `kind` | Fields | Meaning |
| --- | --- | --- |
| `var` | `name` | variable |
| `int` | `value` (i64) | integer constant |
| `add` | `lhs`, `rhs` | `lhs + rhs` |
| `sub` | `lhs`, `rhs` | `lhs - rhs` |
| `neg` | `arg` | `-arg` |
| `scale` | `factor` (i64), `arg` | `factor * arg`. Only a constant may multiply. |

`scale` was added to schema version 1 after the first release. Readers that
predate it reject exports that use it, with an unknown-kind error.

## Propositions

`{ "lhs": Expr, "rel": "le" | "lt" | "eq", "rhs": Expr }`, meaning
`lhs ≤ rhs`, `lhs < rhs`, or `lhs = rhs`. Greater-than forms are rewritten
by the producer (the Lean exporter flips `≥` and `>`).

## Theorem

| Field | Required | Notes |
| --- | --- | --- |
| `name` | yes | identifier: ASCII letter or `_`, then letters, digits, `_` or `'`; at most 128 characters |
| `statement` | no | human-readable text, used for search |
| `tags` | no | list of strings |
| `depends_on` | no | names of other theorems (dependency-graph edges) |
| `contract.requires` | no | conjunction of propositions |
| `contract.ensures` | no | conjunction of propositions |

## Definition

`{ "name", "params": [names], "body": Expr }`. Every variable in `body` must
be one of `params`.

## Validation

`parse_export` rejects:

* malformed JSON (with line and column),
* unsupported `schema_version`,
* invalid names,
* duplicate theorem or definition names,
* expressions nested deeper than 64,
* definitions whose body uses an unbound variable.

Parsing never panics. Tests in `crates/tpt-mathlib-core/tests/ir_roundtrip.rs`
include property tests over arbitrary input.

## Example

See `tests/integration/fixtures/spine.json`.
