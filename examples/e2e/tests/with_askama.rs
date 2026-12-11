//! Cenário `askama`: template real recebe o artefato canônico e tokens de `css-auy`.
#![cfg(feature = "askama")]
#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "testes de aceitação: falha é panic"
)]

use askama::Template;
use css_auy::{ClassToken, TwClass};
use e2e::fixture::{self, Class as SemanticClass};

#[derive(Template)]
#[template(path = "page.html")]
struct Page<'a> {
    css: askama::filters::Safe<&'a str>,
    classes: Vec<&'static str>,
    action: Vec<&'static str>,
}

#[test]
fn template_emits_canonical_css_without_escaping_and_auditable_markup() {
    let artifact = fixture::static_sheet();
    let page = Page {
        css: e2e::safe_css(artifact.as_str()),
        classes: vec![
            <SemanticClass as ClassToken>::as_str(SemanticClass::Card),
            <TwClass as ClassToken>::as_str(fixture::LAYOUT),
        ],
        action: vec![
            <SemanticClass as ClassToken>::as_str(SemanticClass::Button),
            <TwClass as ClassToken>::as_str(fixture::HOVER),
        ],
    };
    let html = e2e::render_template(&page).expect("template compila e renderiza");

    assert!(
        html.contains(artifact.as_str()),
        "CSS não pode sofrer escaping"
    );
    assert!(html.contains("syntax: \"<length>\""));
    assert!(!html.contains("&lt;length&gt;"));
    assert!(html.contains("class=\"card inline-flex items-center"));
    assert!(html.contains("class=\"button hover:bg-zinc-800\""));

    #[cfg(feature = "document")]
    {
        let sheet = fixture::sheet().expect("css! válida");
        let report = css_auy::audit::document(&sheet, &fixture::context(&html));
        let errors = report.errors();
        let findings = report.findings();
        assert!(errors.is_empty(), "{errors:?}");
        assert!(findings.is_empty(), "{findings:?}");
    }
}
