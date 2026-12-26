# Changelog

All notable changes to `tpt-mathlib-agent` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.1.0] - 2026-12-27

### Added
- `StaticAgent` (`parse_latex`, `parse_docstring`, `to_export`): deterministic
  parsers for a LaTeX subset and a Python docstring subset. No model is used.
- A parser for proposition syntax (`syntax::parse_prop`), with operator
  precedence and rejection of malformed input without panicking.
- `LlmProvider`, a trait with a single `complete(prompt)` method, and
  `MockProvider` for tests and CI. The mock replays scripted replies and
  records prompts.
- `LlmAgent`, which accepts model output only after the solver gate verifies
  its certificates. It retries up to 3 times by default (`with_max_attempts`),
  feeding each rejection back into the next prompt.
- `parse_reply`, which tolerates prose around the JSON reply.
- `LlmAgent::with_call_budget`: caps the total number of provider calls across
  a batch. Exceeding it returns `AgentError::BudgetExceeded`.
- Connect (10 s) and request (120 s) timeouts on the Claude HTTP client.
- `AgentError` and `ProviderError`.
- The Claude adapter, `provider::claude::ClaudeProvider`, behind the
  `claude-http` feature, which is off by default. It reads `ANTHROPIC_API_KEY`.
- The evaluation set in `eval/cases.json`, checked by `tests/eval.rs`.

### Notes
- Published to crates.io as 0.1.0.
- The `claude-http` feature has an open licensing question. See
  `docs/licensing.md`.
