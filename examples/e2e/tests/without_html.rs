//! Cenário sem `html-auy`: macros, builder, `StaticSheet`, auditoria de arquivo e álgebra.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "testes de aceitação: falha é panic e os construtores tipados são literais validados"
)]

use css_auy::{AuditPolicy, ClassToken, Expr, Len, TokenName, TwClass, Var, audit};
use e2e::fixture::{self, Var as PaletteVar};

/// Mesma folha escrita com o builder, sem passar pela macro `css!`.
fn builder_sheet() -> css_auy::StyleSheet {
    use css_auy::{
        Class, Decl, Element, LayerId, LayerOrder, Selector, State, StyleSheet, TextPair, TypeScale,
    };

    let order = LayerOrder::new([
        LayerId::TOKENS,
        LayerId::BASE,
        LayerId::COMPONENTS,
        LayerId::STATE,
        LayerId::UTILITIES,
        LayerId::new("tailwind").expect("nome de camada válido"),
        LayerId::A11Y,
        LayerId::PRINT,
    ])
    .expect("ordem com tailwind antes de a11y");
    let pair = TextPair::new(PaletteVar::Ink.color(), PaletteVar::Canvas.color())
        .expect("par do fixture passa no contraste");
    let css_var = |raw: &'static str| Var::new(TokenName::new(raw).expect("nome de token válido"));
    let class = |raw: &'static str| Class::new(raw).expect("nome de classe válido");

    StyleSheet::with_order(order)
        .palette(PaletteVar::TOKENS)
        .palette_all()
        .rule(
            LayerId::BASE,
            Selector::element(Element::Body),
            [
                Decl::color(pair, css_var("ink")),
                Decl::font_size(TypeScale::Body),
            ],
        )
        .expect("regra base válida")
        .rule(
            LayerId::BASE,
            Selector::Class(class("card")),
            [
                Decl::background(css_var("canvas")),
                Decl::padding_inline(Len::new(100)),
            ],
        )
        .expect("regra card válida")
        .rule(
            LayerId::BASE,
            Selector::Class(class("button")),
            [
                Decl::background(css_var("aura")),
                Decl::padding_inline(Len::new(200)),
                Decl::min_inline_size(Len::new(200)),
            ],
        )
        .expect("regra button válida")
        .rule(
            LayerId::STATE,
            Selector::ClassState(class("card"), State::Hover),
            [Decl::background(css_var("canvas"))],
        )
        .expect("regra hover válida")
        .rule(
            LayerId::STATE,
            Selector::ClassState(class("button"), State::FocusVisible),
            [Decl::background(css_var("canvas"))],
        )
        .expect("regra focus-visible válida")
}

#[test]
fn macro_builder_and_compiled_artifact_are_the_same_bytes() {
    let from_macro = fixture::sheet()
        .expect("css! válida")
        .render()
        .expect("folha renderiza");
    let from_builder = builder_sheet().render().expect("builder renderiza");
    assert_eq!(from_macro.as_str(), from_builder.as_str());
    assert_eq!(fixture::static_sheet().as_str(), from_macro.as_str());
}

// `audit::file` é o gate do CSS do consumidor (aqui o único artefato CSS arbitrário,
// `tw.css`); o CSS tipado tem emissor canônico próprio e é verificado por
// `StyleSheet::audit()` e pela equivalência de bytes acima. Não auditoriar o CSS tipado
// com `audit::file` não é omissão: as regras nuas depois do manifesto `@layer` são
// intencionais e estáveis, e o auditor de arquivo exigiria blocos `@layer` que o
// emissor não escreve.
#[test]
fn consumer_css_and_typed_sheet_pass_their_respective_gates() {
    let sheet = fixture::sheet().expect("css! válida");
    let findings = sheet.audit();
    assert!(findings.is_empty(), "{findings:?}");

    let tw = audit::file(fixture::TW_CSS, &AuditPolicy::default()).expect("tw.css auditável");
    let tw_findings = tw.findings();
    assert!(tw_findings.is_empty(), "{tw_findings:?}");
    assert!(
        !fixture::TW_CSS.contains("@layer tokens"),
        "tw.css não deve repetir o manifesto de camadas"
    );
}

#[test]
fn generated_tokens_keep_their_canonical_names() {
    assert_eq!(
        <fixture::Class as ClassToken>::as_str(fixture::Class::Card),
        "card"
    );
    assert_eq!(
        <fixture::Class as ClassToken>::as_str(fixture::Class::Button),
        "button"
    );
    assert_eq!(
        <TwClass as ClassToken>::as_str(fixture::LAYOUT),
        "inline-flex items-center gap-2 rounded-sm px-4 py-2.5 text-sm transition-colors"
    );
    assert_eq!(
        <TwClass as ClassToken>::as_str(fixture::HOVER),
        "hover:bg-zinc-800"
    );
    assert_eq!(PaletteVar::Gap.token().name().as_str(), "gap");
    assert_eq!(PaletteVar::Canvas.token().name().as_str(), "canvas");
}

#[test]
fn compiled_artifact_is_byte_stable_and_keeps_length_syntax_unescaped() {
    let artifact = fixture::static_sheet();
    assert_eq!(artifact.as_str(), artifact.to_string());
    assert!(artifact.as_str().starts_with(
        "@layer tokens, base, components, state, utilities, tailwind, a11y, print;\n"
    ));
    assert!(artifact.as_str().contains(
        "@property --auy-gap {\n  syntax: \"<length>\";\n  inherits: false;\n  initial-value: 1rem;\n}\n"
    ));
    assert!(artifact.as_str().ends_with('\n'));
}

#[test]
fn expr_composes_a_canonical_calc_without_free_form_text() {
    let gap = Var::new(TokenName::new("gap").expect("token do fixture"));
    let composed: Expr<Len> = Expr::add(Expr::value(Len::new(25)), Expr::var(gap));
    assert_eq!(composed.render(), "calc(0.25rem + var(--auy-gap))");
    assert_eq!(composed.clone().normalize().render(), composed.render());

    let reordered: Expr<Len> = Expr::min([Expr::var(gap), Expr::value(Len::new(200))]);
    assert_eq!(reordered.render(), "min(2rem, var(--auy-gap))");

    let constant: Expr<Len> = Expr::add(Expr::value(Len::new(25)), Expr::value(Len::new(50)));
    assert_eq!(constant.render(), "0.75rem");
}
