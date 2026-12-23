# Licensing notes

Project licence: MIT OR Apache-2.0. Policy (from `spec.txt` §4): no
Apache-2.0-only dependencies. `deny.toml` enforces it by allowing MIT, BSD, ISC,
Zlib, Unicode and CC0 only. A dual `MIT OR Apache-2.0` crate passes because its
MIT alternative is allowed.

## Checked

`cargo deny check` passes on the default feature set: advisories, bans,
licences and sources.

## Known exception to watch

The `claude-http` feature (off by default) enables `reqwest` with
`rustls-tls`. The `ring` crate is typically licensed `Apache-2.0 AND ISC`,
which the policy rejects. The feature is therefore not part of the default
dependency graph, and enabling it needs a decision: either a TLS stack with a
permissive licence, or an explicit policy exception. This is an open question
for the maintainers.

## Other crates

`proptest`, `serde`, `serde_json`, `rayon`, `petgraph`, `quote`, `syn`,
`proc-macro2` and `prettyplease` are dual MIT/Apache-2.0 and allowed.
