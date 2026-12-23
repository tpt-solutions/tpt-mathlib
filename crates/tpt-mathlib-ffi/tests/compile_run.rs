//! Compiles the generated snapshot files into this test crate and runs them.
//! This is the "compile and run the generated stub" check from todo.md.

/// Target the checked wrapper calls. It receives all theorem variables in
/// sorted order: a, b, c, d.
pub mod target {
    pub fn sum_ab(a: i64, b: i64, _c: i64, _d: i64) -> i64 {
        a + b
    }
}

#[rustfmt::skip]
#[path = "snapshots/add_le_add_stub_debug.rs"]
#[allow(dead_code)]
mod stub_debug;

#[rustfmt::skip]
#[path = "snapshots/add_le_add_stub_fail_closed.rs"]
#[allow(dead_code)]
mod stub_fail_closed;

#[rustfmt::skip]
#[path = "snapshots/add_le_add_checked.rs"]
#[allow(dead_code)]
mod checked;

#[test]
fn debug_stub_runs_on_valid_inputs() {
    stub_debug::add_le_add(1, 2, 3, 4);
}

#[test]
#[should_panic(expected = "requires: a ≤ c")]
fn debug_stub_panics_when_requires_fails() {
    stub_debug::add_le_add(5, 2, 3, 4);
}

#[test]
fn fail_closed_stub_accepts_valid_inputs() {
    assert_eq!(stub_fail_closed::add_le_add(-3, 0, -3, 10), Ok(()));
}

#[test]
fn fail_closed_stub_returns_err_on_violation() {
    let err = stub_fail_closed::add_le_add(5, 2, 3, 4).unwrap_err();
    assert_eq!(err.clause, "requires: a ≤ c");
}

#[test]
fn checked_wrapper_returns_target_result_when_contract_holds() {
    assert_eq!(checked::checked_add_le_add(1, 2, 3, 4), Ok(3));
}

#[test]
fn checked_wrapper_fails_closed_on_requires_violation() {
    let err = checked::checked_add_le_add(9, 2, 3, 4).unwrap_err();
    assert_eq!(err.clause, "requires: a ≤ c");
}

#[test]
fn checks_do_not_overflow_on_extreme_inputs() {
    // i128 arithmetic inside the checks: these must not panic.
    assert_eq!(
        stub_fail_closed::add_le_add(i64::MIN, i64::MIN, i64::MAX, i64::MAX),
        Ok(())
    );
}
