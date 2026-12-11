//! Erros normativos das macros M4, com snapshots do rustc 1.100 (D35).

#![cfg(feature = "macros")]

#[test]
fn macro_diagnostics_are_stable() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/macro_fail/*.rs");
}
