//! M4: saída da macro byte a byte igual ao builder e paridade com `css_static!`.

#![cfg(feature = "macros")]
#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::items_after_statements,
    clippy::or_fun_call,
    clippy::unwrap_used,
    reason = "testes de macro: falha é panic e constantes são literais validados"
)]
#![allow(missing_docs, reason = "arquivo de teste")]

use css_auy::{
    Class as SpecClass, Color, Decl, Element, Initial, LayerId, Len, Ratio, Selector, State,
    StyleSheet, Syntax, TextPair, Token, TokenName, TypeScale, Var as SpecVar,
};
use css_auy::{ClassToken, classes, css, css_static, palette};

const INK: (u8, u8, u8) = (24, 32, 41);
const SURFACE: (u8, u8, u8) = (244, 249, 255);

palette! {
    namespace = "auy";
    pub enum Var {
        Ink = oklch(0.24 0.02 250),
        Surface = oklch(0.98 0.01 250),
        Md = 1rem,
    }
}

palette! {
    namespace = "auy";
    pub enum Spacing {
        Md = 1.25rem,
        Sm = 0.5rem,
    }
}

classes! {
    pub enum Class {
        Card,
        Button,
    }
}

fn name(raw: &'static str) -> TokenName {
    TokenName::new(raw).unwrap()
}

fn color_token(raw: &'static str, channels: (u8, u8, u8)) -> Token {
    Token::new(
        name(raw),
        Syntax::Color,
        true,
        Initial::color(Color::new(channels.0, channels.1, channels.2)),
    )
}

fn pair() -> TextPair {
    TextPair::new(
        Color::new(INK.0, INK.1, INK.2),
        Color::new(SURFACE.0, SURFACE.1, SURFACE.2),
    )
    .unwrap()
}

fn builder() -> StyleSheet {
    StyleSheet::new()
        .palette([
            color_token("ink", INK),
            color_token("surface", SURFACE),
            Token::new(
                name("md"),
                Syntax::Length,
                false,
                Initial::length(Len::new(100)),
            ),
        ])
        .palette_all()
        .rule(
            LayerId::BASE,
            Selector::element(Element::Body),
            [
                Decl::color(pair(), SpecVar::new(name("ink"))),
                Decl::font_size(TypeScale::Body),
                Decl::line_height(Ratio::hundredths(150)),
            ],
        )
        .unwrap()
        .rule(
            LayerId::COMPONENTS,
            Selector::Class(SpecClass::new("card").unwrap()),
            [
                Decl::background(SpecVar::new(name("surface"))),
                Decl::padding_inline(Len::new(100)),
                Decl::border_radius(Len::new(50)),
            ],
        )
        .unwrap()
        .rule(
            LayerId::COMPONENTS,
            Selector::Class(SpecClass::new("button").unwrap()),
            [Decl::background(SpecVar::new(name("surface")))],
        )
        .unwrap()
        .rule(
            LayerId::STATE,
            Selector::ClassState(SpecClass::new("card").unwrap(), State::Hover),
            [Decl::background(SpecVar::new(name("surface")))],
        )
        .unwrap()
}

#[test]
fn generated_palette_is_const_and_typed() {
    assert_eq!(Var::Ink.as_str(), "ink");
    assert_eq!(Var::Surface.color().channels(), SURFACE);
    assert_eq!(Var::ALL.len(), 3);
    assert_eq!(Var::TOKENS.len(), 3);
    assert!(Var::Md.token().render().contains("inherits: false"));
    const INK_COLOR: Color = Var::Ink.color();
    assert_eq!(INK_COLOR.channels(), INK);
}
#[test]
fn fractional_palette_lengths_keep_contract_precision() {
    assert_eq!(Spacing::ALL.len(), 2);
    assert_eq!(
        Spacing::Md.token().render(),
        Token::new(
            name("md"),
            Syntax::Length,
            false,
            Initial::length(Len::new(125)),
        )
        .render()
    );
    assert_eq!(
        Spacing::Sm.token().render(),
        Token::new(
            name("sm"),
            Syntax::Length,
            false,
            Initial::length(Len::new(50)),
        )
        .render()
    );
}

#[test]
fn generated_classes_are_tokens() {
    assert_eq!(Class::Card.as_str(), "card");
    assert_eq!(Class::ALL, [Class::Card, Class::Button]);
    assert_eq!(<Class as ClassToken>::as_str(Class::Button), "button");
    #[cfg(feature = "document")]
    assert_eq!(
        <Class as html_auy::ClassToken>::as_str(Class::Button),
        "button"
    );
}

#[test]
fn css_matches_builder_byte_for_byte() {
    let from_macro = css! {
        palette Var { ink = oklch(0.24 0.02 250), surface = oklch(0.98 0.01 250), md = 1rem }
        base { body { text: (ink, surface); font-size: body; line-height: 1.5; } }
        components {
            Card => { background: surface; padding: md; radius: sm; }
            Card:hover => { background: surface; }
            Button => { background: surface; }
        }
    }
    .unwrap();
    let from_builder = builder().render().unwrap();
    let left = from_macro.render().unwrap();
    let (a, b) = (left.as_str(), from_builder.as_str());
    let at = a
        .bytes()
        .zip(b.bytes())
        .position(|(x, y)| x != y)
        .unwrap_or(a.len().min(b.len()));
    assert_eq!(
        a,
        b,
        "primeira divergência em {at}: {:?} vs {:?}",
        a.get(at..at.saturating_add(48)),
        b.get(at..at.saturating_add(48))
    );
}

#[test]
fn css_static_matches_rendered_css() {
    let static_sheet = css_static! {
        palette Var { ink = oklch(0.24 0.02 250), surface = oklch(0.98 0.01 250), md = 1rem }
        base { body { text: (ink, surface); font-size: body; line-height: 1.5; } }
        components {
            Card => { background: surface; padding: md; radius: sm; }
            Card:hover => { background: surface; }
            Button => { background: surface; }
        }
    };
    let from_macro = css! {
        palette Var { ink = oklch(0.24 0.02 250), surface = oklch(0.98 0.01 250), md = 1rem }
        base { body { text: (ink, surface); font-size: body; line-height: 1.5; } }
        components {
            Card => { background: surface; padding: md; radius: sm; }
            Card:hover => { background: surface; }
            Button => { background: surface; }
        }
    }
    .unwrap();
    assert_eq!(static_sheet.as_str(), from_macro.render().unwrap().as_str());
}

#[test]
fn css_accepts_custom_layers_and_external_class_paths() {
    let sheet = css! {
        layers [tokens, base, "tailwind", components, state, a11y, print];
        palette Var { ink = oklch(0.24 0.02 250), surface = oklch(0.98 0.01 250) }
        base { body { text: (ink, surface); } }
        components { Class::Card => { background: surface; } }
    }
    .unwrap();
    let css = sheet.render().unwrap();
    assert!(
        css.as_str()
            .starts_with("@layer tokens, base, tailwind, components, state, a11y, print;\n")
    );
    assert!(css.as_str().contains(".card {"));
}
