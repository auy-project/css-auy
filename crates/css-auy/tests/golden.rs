#![allow(
    clippy::panic,
    clippy::disallowed_macros,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::match_wild_err_arm,
    clippy::option_if_let_else,
    clippy::manual_let_else,
    reason = "testes de golden: falha é panic e helpers usam expect"
)]

//! Golden byte a byte: a saída do builder é o contrato público do emissor.

use css_auy::{
    Class, Color, Decl, Duration, Element, Initial, LayerId, Ratio, Selector, State, StyleSheet,
    Syntax, TextPair, Token, TokenName, TypeScale, Var, Weight,
};

fn token(name: &'static str, syntax: Syntax, inherits: bool, initial: Initial) -> Token {
    let Ok(name) = TokenName::new(name) else {
        panic!("nome de token válido")
    };
    Token::new(name, syntax, inherits, initial)
}

fn pair() -> TextPair {
    let Ok(pair) = TextPair::new(Color::grey(16), Color::grey(250)) else {
        panic!("par com contraste provado")
    };
    pair
}

fn class(name: &'static str) -> Class {
    match Class::new(name) {
        Ok(class) => class,
        Err(_) => panic!("classe válida"),
    }
}

fn var(name: &'static str) -> Var {
    match TokenName::new(name) {
        Ok(name) => Var::new(name),
        Err(_) => panic!("token válido"),
    }
}

fn portal() -> StyleSheet {
    let base = StyleSheet::new()
        .palette([
            token("ink", Syntax::Color, true, Initial::color(Color::grey(16))),
            token(
                "surface",
                Syntax::Color,
                true,
                Initial::color(Color::grey(250)),
            ),
            token(
                "brand",
                Syntax::Color,
                true,
                Initial::color(Color::new(85, 90, 200)),
            ),
        ])
        .rule(
            LayerId::BASE,
            Selector::element(Element::Body),
            [
                Decl::color(pair(), var("ink")),
                Decl::font_size(TypeScale::Body),
                Decl::line_height(Ratio::hundredths(150)),
            ],
        )
        .expect("regra base válida");
    let card = Selector::class(class("card"));
    let hover = match card.state(State::Hover) {
        Some(selector) => selector,
        None => panic!("classe aceita estado"),
    };
    base.rule(
        LayerId::COMPONENTS,
        card,
        [
            Decl::background(var("surface")),
            Decl::border_color(var("brand")),
            Decl::padding_inline(css_auy::Len::rem(100)),
        ],
    )
    .expect("regra de componente válida")
    .rule(LayerId::STATE, hover, [Decl::border_color(var("brand"))])
    .expect("regra de estado válida")
}

fn docs() -> StyleSheet {
    StyleSheet::new()
        .token(token(
            "ink",
            Syntax::Color,
            true,
            Initial::color(Color::grey(16)),
        ))
        .rule(
            LayerId::BASE,
            Selector::element(Element::Pre),
            [Decl::white_space(css_auy::WhiteSpace::PreWrap)],
        )
        .expect("reset válido")
        .rule(
            LayerId::BASE,
            Selector::element(Element::Article),
            [
                Decl::font_size(TypeScale::Lg),
                Decl::font_weight(Weight::Normal),
                Decl::max_inline_size(css_auy::Len::rem(700)),
            ],
        )
        .expect("base válida")
}

fn form() -> StyleSheet {
    StyleSheet::new()
        .token(token(
            "brand",
            Syntax::Color,
            true,
            Initial::color(Color::new(85, 90, 200)),
        ))
        .rule(
            LayerId::BASE,
            Selector::element(Element::Input),
            [
                Decl::border_width(css_auy::Len::rem(5)),
                Decl::min_block_size(css_auy::Len::rem(240)),
                Decl::transition_duration(Duration::millis(150)),
            ],
        )
        .expect("base válida")
        .rule(
            LayerId::COMPONENTS,
            Selector::class(class("field")),
            [Decl::border_color(var("brand"))],
        )
        .expect("componente válido")
}

#[test]
fn portal_is_byte_exact() {
    let css = match portal().render() {
        Ok(css) => css,
        Err(_) => panic!("render do portal"),
    };
    assert_eq!(css.as_str(), include_str!("fixtures/portal.css"));
}

#[test]
fn documentation_is_byte_exact() {
    let css = match docs().render() {
        Ok(css) => css,
        Err(_) => panic!("render da documentação"),
    };
    assert_eq!(css.as_str(), include_str!("fixtures/documentation.css"));
}

#[test]
fn form_is_byte_exact() {
    let css = match form().render() {
        Ok(css) => css,
        Err(_) => panic!("render do formulário"),
    };
    assert_eq!(css.as_str(), include_str!("fixtures/form.css"));
}

#[test]
fn manifest_can_be_omitted_without_changing_rules() {
    let full = match portal().render() {
        Ok(css) => css,
        Err(_) => panic!("render"),
    };
    let rules = match portal().render_without_layer_declaration() {
        Ok(css) => css,
        Err(_) => panic!("render sem manifesto"),
    };
    let manifest = "@layer tokens, reset, base, components, state, utilities, a11y, print;\n";
    assert_eq!(
        rules.as_str(),
        full.as_str()
            .strip_prefix(manifest)
            .expect("manifesto no início")
    );
}

#[test]
fn print_rules_are_wrapped_and_indented() {
    let sheet = match StyleSheet::new().rule(
        LayerId::PRINT,
        Selector::element(Element::Body),
        [Decl::font_size(TypeScale::Sm)],
    ) {
        Ok(sheet) => sheet,
        Err(error) => panic!("regra de impressão válida: {error}"),
    };
    let css = match sheet.render() {
        Ok(css) => css,
        Err(error) => panic!("render: {error}"),
    };
    assert!(
        css.as_str()
            .contains("@media print {\n  body {\n    font-size: var(--auy-font-sm);\n  }\n}\n")
    );
}

#[test]
fn token_registration_order_does_not_change_bytes() {
    let alpha = || {
        token(
            "alpha",
            Syntax::Color,
            true,
            Initial::color(Color::grey(10)),
        )
    };
    let zebra = || {
        token(
            "zebra",
            Syntax::Color,
            false,
            Initial::color(Color::grey(90)),
        )
    };
    let first = match StyleSheet::new()
        .palette([alpha(), zebra()])
        .palette_all()
        .render()
    {
        Ok(css) => css,
        Err(error) => panic!("render: {error}"),
    };
    let second = match StyleSheet::new()
        .palette([zebra(), alpha()])
        .palette_all()
        .render()
    {
        Ok(css) => css,
        Err(error) => panic!("render: {error}"),
    };
    assert_eq!(first.as_str(), second.as_str());
    let alpha = first.as_str().find("@property --auy-alpha").unwrap_or(0);
    let zebra = first.as_str().find("@property --auy-zebra").unwrap_or(0);
    assert!(alpha < zebra);
}
