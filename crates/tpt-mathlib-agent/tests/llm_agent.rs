//! The LLM agent with a scripted mock provider. No network.

use tpt_mathlib_agent::provider::claude;
use tpt_mathlib_agent::{AgentError, LlmAgent, MockProvider};
use tpt_mathlib_core::{Contract, Expr, Prop, Rel, Theorem};

fn spine() -> Theorem {
    let v = Expr::var;
    Theorem::new(
        "add_le_add",
        Contract {
            requires: vec![
                Prop::new(v("a"), Rel::Le, v("c")),
                Prop::new(v("b"), Rel::Le, v("d")),
            ],
            ensures: vec![Prop::new(
                Expr::add(v("a"), v("b")),
                Rel::Le,
                Expr::add(v("c"), v("d")),
            )],
        },
    )
}

/// Witness for the spine: hypotheses c-a, d-b, then the negated goal.
const GOOD: &str = r#"{"multipliers": [[1, 1, 1]]}"#;
/// Wrong: the negated goal's multiplier is missing, so variables remain.
const BAD_SHAPE: &str = r#"{"multipliers": [[1, 1, 0]]}"#;
/// Well-formed JSON, but the arrays have the wrong length for this goal.
const BAD_LENGTH: &str = r#"{"multipliers": [[1, 1]]}"#;

#[test]
fn accepts_a_correct_witness_from_the_model() {
    let agent = LlmAgent::new(MockProvider::new([GOOD]));
    let verified = agent
        .prove(&spine())
        .expect("solver gate accepts the witness");
    assert_eq!(verified.certificates().len(), 1);
}

#[test]
fn accepts_a_witness_wrapped_in_prose() {
    let reply = format!("Sure! Here is the witness:\n{GOOD}\nLet me know if you need more.");
    let agent = LlmAgent::new(MockProvider::new([reply]));
    assert!(agent.prove(&spine()).is_ok());
}

#[test]
fn retries_with_feedback_after_a_rejected_reply() {
    let provider = MockProvider::new([BAD_SHAPE, GOOD]);
    let agent = LlmAgent::new(provider).with_max_attempts(3);
    let verified = agent.prove(&spine()).expect("second attempt succeeds");
    assert_eq!(verified.certificates().len(), 1);
}

#[test]
fn feedback_from_the_gate_is_shown_to_the_model() {
    let provider = MockProvider::new([BAD_SHAPE, GOOD]);
    let agent = LlmAgent::new(provider);
    let _ = agent.prove(&spine());
    let prompts = agent.into_provider().prompts();
    assert_eq!(prompts.len(), 2);
    assert!(prompts[1].contains("previous reply was rejected"));
}

#[test]
fn gives_up_after_max_attempts() {
    let agent =
        LlmAgent::new(MockProvider::new([BAD_SHAPE, BAD_LENGTH, BAD_SHAPE])).with_max_attempts(3);
    match agent.prove(&spine()) {
        Err(AgentError::Exhausted { attempts, .. }) => assert_eq!(attempts, 3),
        other => panic!("expected Exhausted, got {other:?}"),
    }
}

#[test]
fn a_model_cannot_prove_a_false_goal() {
    // a + b <= c is not implied by a <= c and b <= d. Any witness is a forgery,
    // and the solver gate must reject it however it is phrased.
    let v = Expr::var;
    let mut false_goal = spine();
    false_goal.contract.ensures = vec![Prop::new(Expr::add(v("a"), v("b")), Rel::Le, v("c"))];
    let forged = r#"{"multipliers": [[1, 1, 1]]}"#;
    let agent = LlmAgent::new(MockProvider::new([forged, forged])).with_max_attempts(2);
    assert!(agent.prove(&false_goal).is_err());
}

#[test]
fn provider_failure_is_reported() {
    let agent = LlmAgent::new(MockProvider::new(Vec::<String>::new()));
    assert!(matches!(
        agent.prove(&spine()),
        Err(AgentError::Provider(_))
    ));
}

#[test]
fn claude_request_body_has_the_messages_shape() {
    let body = claude::request_body("claude-sonnet-5-6", "hi", 100);
    assert_eq!(body["model"], "claude-sonnet-5-6");
    assert_eq!(body["max_tokens"], 100);
    assert_eq!(body["messages"][0]["role"], "user");
    assert_eq!(body["messages"][0]["content"], "hi");
}

#[test]
fn claude_extract_text_joins_text_blocks_only() {
    let resp = r#"{"content":[{"type":"text","text":"{\"multipliers\""},{"type":"tool_use","id":"x"},{"type":"text","text":": []}"}]}"#;
    assert_eq!(
        claude::extract_text(resp).unwrap(),
        r#"{"multipliers": []}"#
    );
}

#[test]
fn claude_extract_text_reports_api_errors() {
    let resp = r#"{"error":{"type":"invalid_request_error","message":"bad"}}"#;
    assert!(claude::extract_text(resp).is_err());
    assert!(claude::extract_text("not json").is_err());
    assert!(claude::extract_text(r#"{"content":[]}"#).is_err());
}

#[test]
fn call_budget_caps_total_spend_across_theorems() {
    // Every reply is wrong, so each theorem would use all three attempts.
    // A budget of 4 must stop the agent after four calls in total.
    let agent = LlmAgent::new(MockProvider::new([
        BAD_SHAPE, BAD_SHAPE, BAD_SHAPE, BAD_SHAPE,
    ]))
    .with_call_budget(4);
    let first = agent.prove(&spine());
    assert!(
        matches!(first, Err(AgentError::Exhausted { .. })),
        "first: {first:?}"
    );
    assert_eq!(agent.calls_made(), 3);
    let second = agent.prove(&spine());
    assert!(
        matches!(second, Err(AgentError::BudgetExceeded { budget: 4 })),
        "second: {second:?}"
    );
    assert_eq!(agent.calls_made(), 4);
}
