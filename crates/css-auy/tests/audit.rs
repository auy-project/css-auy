#![allow(
    clippy::disallowed_macros,
    reason = "teste usa assert!/panic! para falha de fixture"
)]
//! `audit::file` sobre CSS de terceiros: uma rejeição e uma aceitação por regra,
//! limites sem `panic`, e estabilidade byte a byte dos serializadores.

#![cfg(feature = "audit")]
#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "testes: falha é panic e helpers usam expect"
)]
#![allow(
    missing_docs,
    reason = "arquivo de teste é compilado vazio sem a feature audit"
)]

use css_auy::audit::{self, AuditErrorKind, AuditPolicy, AuditReport, Span};

/// Um par (rejeição, aceitação) para cada id estável.
const CASES: &[(&str, &str, &str)] = &[
    (
        "no_important",
        "@layer a { button { color: red !important; } }",
        "@layer a { button { color: red; } }",
    ),
    (
        "no_import",
        "@import url(a.css);",
        "@layer a { button { color: red; } }",
    ),
    (
        "no_unlayered",
        "button { color: red; }",
        "@layer a { button { color: red; } }",
    ),
    (
        "no_reverse_order",
        "@layer a, b; @layer b, a;",
        "@layer a, b; @layer b;",
    ),
    (
        "no_list_style_none",
        "@layer base { ul { list-style: none; } }",
        "@layer base { ol { list-style: disc; } }",
    ),
    (
        "no_table_display_override",
        "@layer base { table { display: grid; } }",
        "@layer base { table { display: table; } }",
    ),
    (
        "no_outline_removal_without_focus_visible",
        "@layer a { button { outline: none; } }",
        "@layer a { button { outline: none; } button:focus-visible { outline: thin solid red; } }",
    ),
    (
        "no_transition_all",
        "@layer a { button { transition: all 1s; } }",
        "@layer a { button { transition: opacity 1s; } }",
    ),
    (
        "no_fixed_px_outside_print",
        "@layer a { button { padding: 1px; } }",
        "@media print { @layer print { button { padding: 1px; } } }",
    ),
    (
        "no_content_visibility_without_intrinsic_size",
        "@layer a { .card { content-visibility: auto; } }",
        "@layer a { .card { content-visibility: auto; contain-intrinsic-size: 1rem; } }",
    ),
];

fn report(css: &str) -> AuditReport {
    audit::file(css, &AuditPolicy::default())
        .unwrap_or_else(|error| panic!("audit falhou: {error}"))
}

fn ids(report: &AuditReport) -> Vec<&'static str> {
    report
        .findings()
        .iter()
        .map(|finding| finding.rule.as_str())
        .collect()
}

#[test]
fn every_rule_has_a_rejection_and_an_acceptance() {
    for &(id, bad, good) in CASES {
        assert_eq!(ids(&report(bad)), vec![id], "regra {id} deveria rejeitar");
        assert_eq!(report(good).findings(), [], "regra {id} deveria aceitar");
    }
}

#[test]
fn findings_are_in_source_and_rule_order() {
    let css = "@layer a { ul { list-style: none; color: red !important; } }";
    assert_eq!(
        ids(&report(css)),
        vec!["no_list_style_none", "no_important"]
    );
    let tied = "button { outline: none; }";
    assert_eq!(
        ids(&report(tied)),
        vec!["no_unlayered", "no_outline_removal_without_focus_visible"]
    );
}

#[test]
#[allow(
    clippy::needless_raw_string_hashes,
    reason = "CSS com aspas duplas no seletor"
)]
fn list_rule_on_descendant_is_not_a_semantics_violation() {
    let css = r#"@layer a { ul li { list-style: none; content: "ul"; } }"#;
    assert_eq!(report(css).findings(), []);
}

#[test]
fn px_in_non_print_media_condition_is_rejected() {
    let css = "@media screen and (min-width: 600px) { @layer a { .card { color: red; } } }";
    assert_eq!(ids(&report(css)), vec!["no_fixed_px_outside_print"]);
}

#[test]
fn clean_css_has_no_findings() {
    let css = include_str!("fixtures/audit_clean.css");
    assert_eq!(report(css).findings(), []);
}

#[test]
fn oversized_input_is_an_error_with_span() {
    let css = "x".repeat(1024 * 1024 + 1);
    let error = audit::file(&css, &AuditPolicy::default()).expect_err("entrada gigante");
    assert_eq!(error.kind, AuditErrorKind::InputTooLarge);
    assert_eq!(error.span, Span { line: 1, column: 1 });
}

#[test]
fn deeply_nested_input_is_an_error_without_panic() {
    let mut css = String::from("@layer a { ");
    for _ in 0..70 {
        css.push_str("@media screen { ");
    }
    css.push_str(".card { color: red; } ");
    for _ in 0..70 {
        css.push('}');
    }
    css.push('}');
    let error = audit::file(&css, &AuditPolicy::default()).expect_err("profundidade");
    assert_eq!(error.kind, AuditErrorKind::DepthLimit);
}

#[test]
fn token_limit_is_an_error_without_panic() {
    let policy = AuditPolicy {
        max_tokens: 5,
        ..AuditPolicy::default()
    };
    let error =
        audit::file("@layer a { button { color: red; } }", &policy).expect_err("limite de tokens");
    assert_eq!(error.kind, AuditErrorKind::TokenLimit);
}

#[test]
fn unsupported_constructs_are_parse_errors_with_span() {
    let error = audit::file(
        "@supports (display: grid) { .card { color: red; } }",
        &AuditPolicy::default(),
    )
    .expect_err("@supports não é suportado");
    assert_eq!(error.kind, AuditErrorKind::UnsupportedConstruct);
    assert_eq!(error.span, Span { line: 1, column: 1 });
}

#[test]
fn json_and_sarif_are_byte_stable() {
    let result = report("@import url(a.css);");
    let json = result.to_json();
    let sarif = result.to_sarif();
    assert_eq!(
        json,
        "{\"version\":1,\"findings\":[{\"rule\":\"no_import\",\"line\":1,\"column\":1,\"message\":\"@import is forbidden\"}]}"
    );
    assert_eq!(json, result.to_json());
    assert_eq!(sarif, result.to_sarif());
    assert!(sarif.contains("\"ruleId\":\"no_import\""));
}

#[test]
fn unknown_policy_version_is_rejected() {
    let policy = AuditPolicy {
        version: 99,
        ..AuditPolicy::default()
    };
    let error = audit::file("/* nada */", &policy).expect_err("versão desconhecida");
    assert_eq!(error.kind, AuditErrorKind::UnsupportedPolicyVersion);
}
