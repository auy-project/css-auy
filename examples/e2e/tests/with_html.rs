//! Cenário `document`: markup real, composição de classes e auditoria folha × documento.

#![cfg(feature = "document")]
#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "testes de aceitação: falha é panic"
)]

use css_auy::audit::{DocumentRuleId, document};
use e2e::fixture::{self, Class as SemanticClass};
use html_auy::{Class, Markup, Render, Text, html};

fn clean_fragment() -> Markup {
    html! {
        div {
            section class=(fixture::with_layout(SemanticClass::Card)) {
                h1 { Text::new("Painel") }
            }
            button type="button" class=(fixture::with_hover(SemanticClass::Button)) {
                Text::new("Entrar")
            }
        }
    }
}

#[test]
fn real_markup_with_typed_and_tailwind_classes_is_clean() {
    let markup = clean_fragment().render();
    assert!(markup.as_str().contains("card"));
    assert!(markup.as_str().contains("hover:bg-zinc-800"));

    let sheet = fixture::sheet().expect("css! válida");
    let report = document(&sheet, &fixture::context(markup.as_str()));
    let errors = report.errors();
    let findings = report.findings();
    assert!(errors.is_empty(), "{errors:?}");
    assert!(findings.is_empty(), "{findings:?}");
}

#[test]
fn tampered_markup_produces_specific_findings() {
    // A classe inventada não tem regra, e o botão passa a usar `card`, que não declara
    // indicador de foco. `button` tipado permanece no documento para isolar os dois defeitos.
    let fragment = html! {
        div {
            section class=(fixture::with_layout(SemanticClass::Card)) {
                h1 { Text::new("Painel") }
            }
            button type="button" class=(fixture::with_hover(SemanticClass::Card).extend(Class::new("ghost-utility"))) {
                Text::new("Entrar")
            }
            span class=(Class::of(&[SemanticClass::Button])) { Text::new("Etiqueta") }
        }
    };
    let markup = fragment.render();

    let sheet = fixture::sheet().expect("css! válida");
    let report = document(&sheet, &fixture::context(markup.as_str()));
    let findings = report.findings();
    let rules: Vec<&'static str> = findings
        .iter()
        .map(|finding| finding.rule.as_str())
        .collect();
    assert_eq!(
        rules,
        ["class_without_rule", "focusable_without_indicator"],
        "{findings:?}"
    );

    let unknown = findings
        .iter()
        .find(|finding| finding.rule == DocumentRuleId::ClassWithoutRule)
        .expect("classe sem regra");
    assert!(unknown.message.contains("ghost-utility"));
    let token_at = markup
        .as_str()
        .find("ghost-utility")
        .expect("classe injetada");
    let column = u32::try_from(token_at)
        .expect("coluna representável")
        .saturating_add(1);
    assert_eq!((unknown.line, unknown.column), (1, column));
}
