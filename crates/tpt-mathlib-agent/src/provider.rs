//! Provider-agnostic LLM interface.
//!
//! [`LlmProvider`] is the only thing the agent needs from a model: a
//! prompt in, text out. [`MockProvider`] is for tests and CI, and needs no
//! network. [`claude`] is the HTTP adapter for the Claude Messages API. It
//! sits behind the `claude-http` feature, which is off by default.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderError {
    /// Network or transport failure.
    Transport(String),
    /// The provider answered, but not in a form we understand.
    Protocol(String),
    /// No replies left (mock provider only).
    Exhausted,
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProviderError::Transport(m) => write!(f, "transport: {m}"),
            ProviderError::Protocol(m) => write!(f, "protocol: {m}"),
            ProviderError::Exhausted => write!(f, "no scripted replies left"),
        }
    }
}

impl std::error::Error for ProviderError {}

/// Anything that can complete a prompt.
pub trait LlmProvider {
    fn complete(&self, prompt: &str) -> Result<String, ProviderError>;
}

/// Replays scripted replies in order and records every prompt it receives.
#[derive(Debug, Default)]
pub struct MockProvider {
    replies: RefCell<VecDeque<String>>,
    prompts: RefCell<Vec<String>>,
}

impl MockProvider {
    pub fn new(replies: impl IntoIterator<Item = impl Into<String>>) -> Self {
        MockProvider {
            replies: RefCell::new(replies.into_iter().map(Into::into).collect()),
            prompts: RefCell::new(Vec::new()),
        }
    }

    pub fn prompts(&self) -> Vec<String> {
        self.prompts.borrow().clone()
    }
}

impl LlmProvider for MockProvider {
    fn complete(&self, prompt: &str) -> Result<String, ProviderError> {
        self.prompts.borrow_mut().push(prompt.to_string());
        self.replies
            .borrow_mut()
            .pop_front()
            .ok_or(ProviderError::Exhausted)
    }
}

/// Pure helpers for the Claude Messages API. These compile without the
/// feature so their behaviour is tested in CI, where no network is used.
pub mod claude {
    use super::ProviderError;
    use serde_json::{json, Value};

    /// Default model. Override it with [`super::claude::ClaudeProvider::with_model`].
    pub const DEFAULT_MODEL: &str = "claude-sonnet-5-6";
    pub const ENDPOINT: &str = "https://api.anthropic.com/v1/messages";
    pub const API_VERSION: &str = "2023-06-01";
    pub const API_KEY_ENV: &str = "ANTHROPIC_API_KEY";

    /// Request body for one user message.
    pub fn request_body(model: &str, prompt: &str, max_tokens: u32) -> Value {
        json!({
            "model": model,
            "max_tokens": max_tokens,
            "messages": [{ "role": "user", "content": prompt }],
        })
    }

    /// Concatenate the text blocks of a Messages API response.
    pub fn extract_text(response: &str) -> Result<String, ProviderError> {
        let v: Value = serde_json::from_str(response)
            .map_err(|e| ProviderError::Protocol(format!("response is not JSON: {e}")))?;
        if let Some(err) = v.get("error") {
            return Err(ProviderError::Protocol(format!("API error: {err}")));
        }
        let blocks = v
            .get("content")
            .and_then(Value::as_array)
            .ok_or_else(|| ProviderError::Protocol("no content array".into()))?;
        let text: String = blocks
            .iter()
            .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|b| b.get("text").and_then(Value::as_str))
            .collect();
        if text.is_empty() {
            Err(ProviderError::Protocol("no text block in response".into()))
        } else {
            Ok(text)
        }
    }

    #[cfg(feature = "claude-http")]
    pub use http::ClaudeProvider;

    #[cfg(feature = "claude-http")]
    mod http {
        use super::*;
        use crate::provider::LlmProvider;

        /// Blocking HTTP adapter. The API key comes from `ANTHROPIC_API_KEY`
        /// and is never stored in source.
        pub struct ClaudeProvider {
            api_key: String,
            model: String,
            max_tokens: u32,
            client: reqwest::blocking::Client,
        }

        /// Upper bound on connecting to the API.
        pub const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);
        /// Upper bound on a whole request, including the model's reply. Without
        /// it a stalled connection would block the agent indefinitely.
        pub const REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);

        impl ClaudeProvider {
            pub fn from_env() -> Result<Self, ProviderError> {
                let api_key = std::env::var(API_KEY_ENV)
                    .map_err(|_| ProviderError::Transport(format!("{API_KEY_ENV} is not set")))?;
                let client = reqwest::blocking::Client::builder()
                    .connect_timeout(CONNECT_TIMEOUT)
                    .timeout(REQUEST_TIMEOUT)
                    .build()
                    .map_err(|e| ProviderError::Transport(e.to_string()))?;
                Ok(ClaudeProvider {
                    api_key,
                    model: DEFAULT_MODEL.to_string(),
                    max_tokens: 2048,
                    client,
                })
            }

            pub fn with_model(mut self, model: impl Into<String>) -> Self {
                self.model = model.into();
                self
            }
        }

        impl LlmProvider for ClaudeProvider {
            fn complete(&self, prompt: &str) -> Result<String, ProviderError> {
                let body = request_body(&self.model, prompt, self.max_tokens);
                let resp = self
                    .client
                    .post(ENDPOINT)
                    .header("x-api-key", &self.api_key)
                    .header("anthropic-version", API_VERSION)
                    .json(&body)
                    .send()
                    .map_err(|e| ProviderError::Transport(e.to_string()))?;
                let status = resp.status();
                let text = resp
                    .text()
                    .map_err(|e| ProviderError::Transport(e.to_string()))?;
                if !status.is_success() {
                    return Err(ProviderError::Protocol(format!("HTTP {status}: {text}")));
                }
                extract_text(&text)
            }
        }
    }
}
