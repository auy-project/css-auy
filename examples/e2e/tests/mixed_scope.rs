//! `tw!` e classes tipadas no mesmo escopo, com ordem global explícita de camadas.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "testes de aceitação: falha é panic"
)]

use css_auy::{ClassToken, LayerId, LayerOrder, TwClass};
use e2e::fixture::{self, Class as SemanticClass};

#[test]
fn explicit_layer_order_puts_tailwind_before_a11y() {
    let tailwind_layer = LayerId::new("tailwind").expect("camada válida");
    let order = LayerOrder::new([
        LayerId::TOKENS,
        LayerId::BASE,
        LayerId::COMPONENTS,
        LayerId::STATE,
        LayerId::UTILITIES,
        tailwind_layer,
        LayerId::A11Y,
        LayerId::PRINT,
    ])
    .expect("ordem válida");

    let tailwind = order.index_of(tailwind_layer);
    let a11y = order.index_of(LayerId::A11Y);
    let layers = order.layers();
    assert!(tailwind < a11y, "{layers:?}");
    let extended = LayerOrder::default()
        .with_layer(tailwind_layer)
        .expect("camada inserida antes de a11y");
    assert!(extended.contains(tailwind_layer));
    assert!(extended.index_of(tailwind_layer) < extended.index_of(LayerId::A11Y));

    let css = fixture::sheet()
        .expect("css! válida")
        .render()
        .expect("folha renderiza");
    assert_eq!(
        css.as_str().lines().next(),
        Some(order.manifest().trim_end())
    );
    assert_eq!(fixture::static_sheet().as_str(), css.as_str());
}

#[cfg(feature = "document")]
#[test]
fn calc_and_composition_keep_one_manifest_and_a11y_last() {
    use css_auy::{
        CalcProperty, Class as CssClass, Composition, Expr, Len, Selector, StyleSheet, TokenName,
        Var,
    };

    let tailwind_layer = LayerId::new("tailwind").expect("camada válida");
    let order = LayerOrder::default()
        .with_layer(tailwind_layer)
        .expect("tailwind antes de a11y");
    let gap = Var::new(TokenName::new("gap").expect("token do fixture"));
    let calc_sheet = StyleSheet::with_order(order.clone())
        .palette([fixture::Var::Gap.token()])
        .calc_rule(
            LayerId::COMPONENTS,
            Selector::class(CssClass::new("card").expect("classe do fixture")),
            CalcProperty::Gap,
            Expr::add(Expr::value(Len::new(50)), Expr::var(gap)),
        )
        .expect("calc com token de comprimento");

    let composed =
        Composition::with_order(order, [fixture::sheet().expect("css! válida"), calc_sheet])
            .expect("folhas compatíveis");
    let css = composed.render().expect("composição renderiza");
    assert_eq!(css.as_str().matches("@layer ").count(), 1);
    assert!(css.as_str().contains("calc("), "{}", css.as_str());
    assert!(css.as_str().contains("var(--auy-gap)"));
    let manifest = css.as_str().lines().next().expect("manifesto");
    let a11y = manifest.find("a11y").expect("a11y no manifesto");
    let print = manifest.find("print").expect("print no manifesto");
    assert!(a11y < print, "{manifest}");
}

#[test]
fn typed_classes_and_tw_tokens_share_one_canonical_vocabulary() {
    let mut names = [
        <SemanticClass as ClassToken>::as_str(SemanticClass::Card),
        <SemanticClass as ClassToken>::as_str(SemanticClass::Button),
        <TwClass as ClassToken>::as_str(fixture::LAYOUT),
        <TwClass as ClassToken>::as_str(fixture::HOVER),
    ];
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "button",
            "card",
            "hover:bg-zinc-800",
            "inline-flex items-center gap-2 rounded-sm px-4 py-2.5 text-sm transition-colors",
        ]
    );
}

#[cfg(feature = "document")]
#[test]
fn document_audit_understands_the_tailwind_layer_and_the_shared_classes() {
    use html_auy::{Class, Render, Text, html};

    let fragment = html! {
        div {
            section class=(Class::of(&[SemanticClass::Card]).extend(Class::of(&[fixture::LAYOUT]))) {
                h1 { Text::new("Painel") }
            }
            button type="button" class=(Class::of(&[SemanticClass::Button]).extend(Class::of(&[fixture::HOVER]))) {
                Text::new("Entrar")
            }
        }
    };
    let markup = fragment.render();

    let sheet = fixture::sheet().expect("css! válida");
    let report = css_auy::audit::document(&sheet, &fixture::context(markup.as_str()));
    let errors = report.errors();
    let findings = report.findings();
    assert!(errors.is_empty(), "{errors:?}");
    assert!(findings.is_empty(), "{findings:?}");
}
