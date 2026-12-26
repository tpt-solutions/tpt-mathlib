//! Errors for the agent crate.

use crate::provider::ProviderError;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentError {
    /// The input is not well formed for the expected syntax.
    Parse { message: String },
    /// The input is well formed but uses something outside the supported subset.
    Unsupported { detail: String },
    /// The LLM provider failed.
    Provider(ProviderError),
    /// The LLM's reply could not be turned into certificates.
    BadReply { message: String },
    /// Every attempt was rejected by the solver gate.
    Exhausted { attempts: usize, last_error: String },
    /// The agent's total provider-call budget is spent.
    BudgetExceeded { budget: usize },
}

impl fmt::Display for AgentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgentError::Parse { message } => write!(f, "parse error: {message}"),
            AgentError::Unsupported { detail } => write!(f, "unsupported input: {detail}"),
            AgentError::Provider(e) => write!(f, "provider error: {e}"),
            AgentError::BadReply { message } => write!(f, "bad reply: {message}"),
            AgentError::Exhausted {
                attempts,
                last_error,
            } => write!(
                f,
                "rejected after {attempts} attempt(s); last error: {last_error}"
            ),
            AgentError::BudgetExceeded { budget } => {
                write!(f, "provider-call budget of {budget} is spent")
            }
        }
    }
}

impl std::error::Error for AgentError {}
