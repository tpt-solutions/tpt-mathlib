//! `tpt-mathlib-core`: the canonical IR shared by every other crate.
//!
//! * [`ir`] defines `Expr`, `Prop`, `Contract`, `Theorem`, `Definition` and
//!   the top-level [`Export`] document.
//! * [`json`] reads and writes the versioned JSON form, with validation.
//!
//! The JSON schema is documented in `docs/ir-schema-v1.md`.

pub mod ir;
pub mod json;

pub use ir::{Contract, Definition, Export, Expr, Prop, Rel, Theorem, SCHEMA_VERSION};
pub use json::{is_identifier, parse_export, to_json_pretty, ParseError};
