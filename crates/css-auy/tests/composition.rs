//! `Composition`: uma declaração global de camadas, ordem customizada e conflito rejeitado.

#![cfg(feature = "document")]
#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "testes: falha é panic e helpers usam unwrap"
)]
#![allow(
    missing_docs,
    reason = "arquivo de teste é compilado vazio sem a feature document"
)]

use css_auy::composition::{Composition, CompositionError};
use css_auy::{Class, Decl, Display, LayerId, LayerOrder, Selector, StyleSheet};

fn sheet(class: &'static str, layer: LayerId) -> StyleSheet {
    StyleSheet::new()
        .rule(
            layer,
            Selector::class(Class::new(class).unwrap()),
            [Decl::display(Display::Block)],
        )
        .unwrap()
}

#[test]
fn two_sheets_emit_one_manifest_and_each_baseline() {
    let composition = Composition::new([
        sheet("one", LayerId::BASE),
        sheet("two", LayerId::COMPONENTS),
    ]);
    let css = composition.render().unwrap();
    let css = css.as_str();
    assert_eq!(css.matches("@layer ").count(), 1);
    assert!(
        css.starts_with("@layer tokens, reset, base, components, state, utilities, a11y, print;\n")
    );
    let first = css.find(".one {").unwrap();
    let second = css.find(".two {").unwrap();
    let focus = css.find(":focus-visible").unwrap();
    assert!(first < focus && focus < second, "{css}");
    assert_eq!(css.matches(":focus-visible").count(), 6);
}

#[test]
fn custom_layer_is_inserted_before_a11y() {
    let order = LayerOrder::new([
        LayerId::TOKENS,
        LayerId::RESET,
        LayerId::BASE,
        LayerId::COMPONENTS,
        LayerId::STATE,
        LayerId::UTILITIES,
        LayerId::new("tailwind").unwrap(),
        LayerId::A11Y,
        LayerId::PRINT,
    ])
    .unwrap();
    let composition = Composition::with_order(order, [sheet("card", LayerId::BASE)]).unwrap();
    let css = composition.render().unwrap();
    assert!(css.as_str().starts_with(
        "@layer tokens, reset, base, components, state, utilities, tailwind, a11y, print;\n"
    ));
}

#[test]
fn conflicting_order_is_rejected() {
    let order = LayerOrder::new([
        LayerId::TOKENS,
        LayerId::RESET,
        LayerId::BASE,
        LayerId::STATE,
        LayerId::UTILITIES,
        LayerId::A11Y,
        LayerId::PRINT,
    ])
    .unwrap();
    assert_eq!(
        Composition::with_order(order, [sheet("card", LayerId::COMPONENTS)]).err(),
        Some(CompositionError::ConflictingOrder)
    );
    let empty = Composition::new([]);
    assert_eq!(empty.render().err(), Some(CompositionError::Empty));
}
