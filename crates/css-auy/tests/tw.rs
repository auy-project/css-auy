//! Testes de integração de `tw!`.

#![cfg(feature = "tailwind")]

use css_auy::tw::{ClassToken, is_allowed, is_variant, nearest_utility, tw};

#[test]
fn curated_literal_is_preserved_without_allocation() {
    const CLASSES: &str = "inline-flex items-center gap-2 rounded-sm px-4 py-2.5 text-sm transition-colors hover:bg-zinc-800";
    let class = tw!(
        "inline-flex items-center gap-2 rounded-sm px-4 py-2.5 text-sm transition-colors hover:bg-zinc-800"
    );
    assert_eq!(class.as_str(), CLASSES);
    assert_eq!(ClassToken::as_str(class), CLASSES);
}

#[test]
fn generated_tables_answer_membership_and_nearest() {
    assert!(is_allowed("py-2.5"));
    assert!(is_allowed("bg-zinc-800"));
    assert!(is_variant("focus-visible"));
    assert!(!is_allowed("py-2.5x"));
    assert_eq!(nearest_utility("py-2.5x"), Some("py-2.5"));
}

#[test]
fn trybuild_rejects_unknown_and_forbidden_classes() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/tw_fail/*.rs");
}
