# tpt-mathlib-agent

Auto-formalisation: turning informal mathematical text into the
[core IR](../tpt-mathlib-core/README.md), with every result checked by the
[solver](../tpt-mathlib-smt/README.md) before it is accepted.

The crate has two routes:

| Route | Input | Model involved | Output accepted when |
| --- | --- | --- | --- |
| `StaticAgent` | A subset of LaTeX or Python docstrings | No. It is deterministic | It parses |
| `LlmAgent` | Any theorem, through a language model | Yes, through the `LlmProvider` trait | The solver proves its certificates |

Model output is never trusted. `LlmAgent` accepts a reply only after the
solver gate verifies it.

## Static agent

`parse_latex` reads `\begin{theorem}[name] … \end{theorem}` blocks.
`\assume{…}` lines become `requires` and `\show{…}` lines become `ensures`.
Other text in the block is ignored as prose.

```latex
\begin{theorem}[add_le_add]
  \assume{a \le c}
  \assume{b \le d}
  \show{a + b \le c + d}
\end{theorem}
```

`parse_docstring` reads `name:`, `requires:` and `ensures:` lines inside any
text, such as a Python docstring. A `def NAME(` in the text supplies the name
when no `name:` line is given. Other lines are prose.

```rust
use tpt_mathlib_agent::{parse_latex, static_agent::to_export};

let theorems = parse_latex(&std::fs::read_to_string("spine.tex")?)?;
let export = to_export(theorems);
```

The same subset is available from the CLI:

```sh
cargo run -p tpt-mathlib-tools -- formalize spine.tex -o spine.json
```

Without a name, a theorem is given `DEFAULT_NAME` (`unnamed`).

## LLM agent

`LlmProvider` is the only thing the agent needs from a model: a prompt goes in
and text comes out.

```rust
pub trait LlmProvider {
    fn complete(&self, prompt: &str) -> Result<String, ProviderError>;
}
```

`LlmAgent::prove` builds a prompt for a theorem and asks the provider for a
reply. The reply must be a JSON object with a `multipliers` array holding one
array of integer multipliers per conjunct of each `ensures` goal, in order.
`parse_reply` reads it into certificates, which then go through the solver
gate. If a reply is rejected, the reason is added to the next prompt. `LlmAgent`
makes up to 3 attempts by default, which `with_max_attempts` changes. Prose
around the JSON object is tolerated.

```rust
use tpt_mathlib_agent::{LlmAgent, MockProvider};

// A scripted provider stands in for a model in tests and CI. This reply is
// one multiplier vector for a single-conjunct goal.
let provider = MockProvider::new(["{\"multipliers\": [[1, 1, 1]]}"]);
let agent = LlmAgent::new(provider).with_max_attempts(2);
let result = agent.prove(&theorem);
```

`MockProvider` replays its replies in order and records every prompt it was
sent, which lets tests check the prompts.

`with_call_budget(calls)` caps the total number of provider calls across a
batch. A call that would exceed the budget returns `AgentError::BudgetExceeded`
instead of calling the provider.

### Providers

| Provider | Where | Notes |
| --- | --- | --- |
| `MockProvider` | Always available | For tests and CI. No network |
| `provider::claude::ClaudeProvider` | Feature `claude-http` | Blocking HTTP client for the Claude Messages API |

`ClaudeProvider::from_env()` reads the key from `ANTHROPIC_API_KEY`.
`with_model` selects a model. The connect timeout is 10 seconds and the whole
request has a 120-second timeout.

The `claude-http` feature is **off by default**, so CI never makes network
calls. Before enabling it, read [docs/licensing.md](../../docs/licensing.md).

## Dependencies

* `tpt-mathlib-core` and `tpt-mathlib-smt`.
* `serde` and `serde_json`.
* `reqwest` (blocking, JSON, rustls), only with `claude-http`.

## Features

| Feature | Default | Adds |
| --- | --- | --- |
| `claude-http` | off | `ClaudeProvider` and an HTTP client |

## Evaluation set

`eval/cases.json` holds informal specifications, in LaTeX or docstring form,
each with the IR it must parse to. `tests/eval.rs` checks that every case
parses to exactly its expected theorem, and that every rejected case is
rejected.

## Testing

```sh
cargo test -p tpt-mathlib-agent
cargo test -p tpt-mathlib-agent --features claude-http   # compiles the adapter; makes no network calls in tests
```

* `tests/static_agent.rs` covers both static parsers, including relations,
  operator precedence, and rejection of malformed input without panicking.
* `tests/llm_agent.rs` runs the LLM agent against a scripted `MockProvider`.
  No network is used.
* `tests/eval.rs` runs the evaluation set.
* `tests/scaling.rs` covers constant multiplication in the LaTeX and docstring
  front ends.

## Changes

See [CHANGELOG.md](CHANGELOG.md).

## Licence

Dual-licensed under [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE), at your option.
