//! `tpt-mathlib-agent`: auto-formalisation.
//!
//! * [`static_agent`]: deterministic parsing of a LaTeX subset and a Python
//!   docstring subset into the core IR.
//! * [`provider`]: the [`LlmProvider`](provider::LlmProvider) trait, a mock
//!   for CI, and the Claude adapter behind the `claude-http` feature.
//! * [`llm_agent`]: [`LlmAgent`](llm_agent::LlmAgent), which accepts model
//!   output only after the solver gate verifies it.

pub mod error;
pub mod llm_agent;
pub mod provider;
pub mod static_agent;
pub mod syntax;

pub use error::AgentError;
pub use llm_agent::LlmAgent;
pub use provider::{LlmProvider, MockProvider, ProviderError};
pub use static_agent::{parse_docstring, parse_latex};
