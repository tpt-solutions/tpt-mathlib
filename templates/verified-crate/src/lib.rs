//! Functions whose contracts are proven at build time.
//!
//! Each theorem in `contracts/export.json` becomes a module here. The generated
//! code is in `OUT_DIR` and is written only if every theorem is proven.

/// The generated `add_le_add` contract check.
pub mod add_le_add {
    include!(concat!(env!("OUT_DIR"), "/add_le_add.rs"));
}

#[cfg(test)]
mod tests {
    use super::add_le_add::add_le_add;

    #[test]
    fn contract_holds_when_requirements_hold() {
        assert!(add_le_add(1, 2, 3, 4).is_ok());
    }

    #[test]
    fn requirement_violation_is_reported_not_panicked() {
        // a <= c is violated, so the call must fail closed.
        assert!(add_le_add(5, 0, 3, 4).is_err());
    }
}
