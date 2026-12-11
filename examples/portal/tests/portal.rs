//! Aceitação do portal: bytes, auditoria do Tailwind e auditoria do documento.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "testes de aceitação: falha é panic"
)]

use css_auy::audit::{self, AuditPolicy, DocumentContext};

use portal::{app, markup};
const TW_CSS: &str = include_str!("../tw.css");

#[test]
fn macro_output_matches_builder_and_static_sheet() {
    let from_macro = app::sheet().expect("css! válida").render().expect("render");
    let from_builder = app::builder_sheet().render().expect("render");
    assert_eq!(from_macro.as_str(), from_builder.as_str());
    assert_eq!(app::static_sheet().as_str(), from_macro.as_str());
}

#[test]
fn compiled_tailwind_has_no_audit_findings() {
    assert!(
        !TW_CSS.contains("@layer tokens"),
        "tw.css não declara o manifesto global"
    );
    let report = audit::file(TW_CSS, &AuditPolicy::default()).expect("tw.css auditável");
    assert!(report.findings().is_empty(), "{:?}", report.findings());
}

#[test]
fn clean_portal_has_no_document_findings() {
    let sheet = app::sheet().expect("css! válida");
    let markup = markup::fragment();
    let context = DocumentContext::new(markup.as_str()).tailwind(TW_CSS);
    let report = audit::document(&sheet, &context);
    assert!(report.errors().is_empty(), "{:?}", report.errors());
    assert!(report.findings().is_empty(), "{:?}", report.findings());
}
