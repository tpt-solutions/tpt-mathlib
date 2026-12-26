# tpt-mathlib-core

The canonical intermediate representation (IR) for formal linear-arithmetic
specifications. Every other crate in the [tpt-mathlib](../../README.md)
workspace reads and writes this IR.

This crate is deliberately small. It has no solver and no code generator. It
defines the data model, the versioned JSON format, and a parser that validates
what it reads.

## Contents

| Module | Provides |
| --- | --- |
| `ir` | `Expr`, `Prop`, `Rel`, `Contract`, `Theorem`, `Definition`, `Export`, `SCHEMA_VERSION` |
| `json` | `parse_export`, `to_json_pretty`, `is_identifier`, `ParseError` |

The crate root re-exports all of the above.

### Expressions

`Expr` is linear by construction:

* `Var { name }` and `Int { value }` (an `i64` constant).
* `Add`, `Sub` and `Neg`.
* `Scale { factor, arg }`. The `factor` is an integer constant, so a product
  of two non-constant terms cannot be represented. Such a product is rejected
  when clauses are lowered from source (see `tpt-mathlib-ml`).

### Propositions

A `Prop` is `lhs rel rhs`. `Rel` has three variants: `Le` (≤), `Lt` (<) and
`Eq` (=).

### Contracts, theorems and exports

* `Contract` holds `requires` (hypotheses) and `ensures` (goals), both lists
  of `Prop`.
* `Theorem` has a `name`, an optional human-readable `statement`, `tags`,
  `depends_on` (names of other theorems, used for dependency-graph edges), and
  a `contract`.
* `Definition` is a named expression over parameters.
* `Export` is the top-level document: `schema_version`, `theorems`, and
  `definitions`. Its schema version is `SCHEMA_VERSION` (currently `1`).

## Example

```rust
use tpt_mathlib_core::{parse_export, to_json_pretty};

let json = r#"{
  "schema_version": 1,
  "theorems": [{
    "name": "add_le_add",
    "contract": {
      "requires": [
        {"lhs": {"kind": "var", "name": "a"}, "rel": "le", "rhs": {"kind": "var", "name": "c"}}
      ],
      "ensures": []
    }
  }]
}"#;

let export = parse_export(json).expect("well-formed export");
assert_eq!(export.theorems[0].name, "add_le_add");
println!("{}", to_json_pretty(&export).expect("serialisable"));
```

## Validation

`parse_export` returns `Err(ParseError)` rather than panicking. It rejects:

* Malformed JSON, with the line and column of the error.
* A `schema_version` the parser does not support (`UnsupportedVersion`).
* Names that are not identifiers (`InvalidName`), and names longer than
  `MAX_NAME_LEN` (128 characters).
* Duplicate theorem or definition names (`DuplicateName`).
* Expressions nested deeper than `MAX_EXPR_DEPTH` (64).
* Definition bodies that use a variable not bound by the definition's
  parameters.

The JSON schema is documented in [docs/ir-schema-v1.md](../../docs/ir-schema-v1.md).

## Dependencies

* `serde` and `serde_json`, for the JSON form.
* `proptest` (dev only), for property tests.

There are no feature flags.

## Testing

```sh
cargo test -p tpt-mathlib-core
```

`tests/ir_roundtrip.rs` checks that exports survive a serialise and parse
round trip.

## Related crates

* `tpt-mathlib-smt` decides contracts written in this IR.
* `tpt-mathlib-tools` indexes, checks and graphs exports.
* `tpt-mathlib-ffi` generates Rust from verified theorems.
* `tpt-mathlib-agent` and `tpt-mathlib-ml` produce IR from text and from
  `tpt-ml-proven` contracts.

## Changes

See [CHANGELOG.md](CHANGELOG.md).

## Licence

Dual-licensed under [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE), at your option.
