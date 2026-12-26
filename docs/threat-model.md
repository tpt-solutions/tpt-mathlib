# Threat model

Scope: the tpt-mathlib toolchain (parsers, solver gate, code generator,
agent). The generated code's threat surface belongs to its host.

## Assets

* Correctness of accepted theorems and of the generated checks.
* Integrity of the build (supply chain).
* API keys for the Claude adapter.

## Threats and mitigations

### Malicious or malformed export input

*Threat:* a crafted JSON file causes a panic, a stack overflow, or excessive
memory use.

*Mitigations:* the parser returns `ParseError` and never panics. Depth is
capped at 64, identifiers at 128 characters, and the FM solver is size-guarded.
Property tests feed arbitrary text and JSON shapes to the parser. Expression
depth is checked before recursion in the lowering and checking code.

*Not yet done:* coverage-guided fuzzing (`cargo fuzz`). It needs a nightly
toolchain and a libFuzzer setup, so it is deferred.

### Forged proof witnesses

*Threat:* a caller or a model supplies a certificate for a false goal.

*Mitigations:* `check_certificate` re-verifies the Farkas identity from the
core IR. `verify_with_certificates` also requires solver agreement. Tests
cover forged witnesses and huge multipliers (`checker_rejects_*`,
`verify_with_certificates_rejects_a_forged_witness`).

### Unsound generated code

*Threat:* generated code contains `unsafe` or an overflow that hides a
violation.

*Mitigations:* the generator emits no `unsafe` (tested). Checks use `i128`.
Identifiers are validated as Rust identifiers.

*Residual:* `DebugAssert` mode does not check in release builds. This is
documented and chosen explicitly through `ContractChecks`.

### Supply chain and licence

*Threat:* a dependency with an Apache-2.0-only licence, a yanked version, or
an unexpected source.

*Mitigations:* `cargo deny check` runs in CI with `deny.toml` (advisories,
licences, bans, sources). Unknown registries and git sources are denied.
Current state: advisories, bans, licences and sources all pass.

*Residual:* the optional `claude-http` feature pulls in `reqwest` with
`rustls`. Its TLS stack may bring in an Apache-2.0-only licence, which
`deny.toml` would reject if the feature were enabled in the checked graph. See
`licensing.md`.

### LLM output and prompt injection

*Threat:* a model reply, or text inside a theorem, steers the agent.

*Mitigations:* the model is never trusted. Replies are accepted only through
the solver gate. The API key is read from `ANTHROPIC_API_KEY` and is never
stored in source. The `claude-http` feature is off by default, so CI makes no
network calls.

### Sibling-repo drift

*Threat:* a sibling-repository dependency changes under us. The solver no longer has one (it is in-crate); `tpt-ml-proven` is still a path dependency for the ML crate.

*Mitigations:* CI checks out the default branch of `tpt-ml-proven` (no pin yet). Entailment behaviour is covered by the soundness property test (`proved_goals_hold_on_a_grid`) and the decision tests in `decide.rs`.

## Out of scope

* Side channels, denial of service by very large but valid inputs (bounded by
  the size guards, not by time budgets), and the hosting environment.
