//! Portal de exemplo: a folha é construída só com as macros M4.

pub mod app {
    use css_auy::{classes, css, css_static, palette};

    palette! {
        namespace = "auy";
        pub enum Var {
            Ink = oklch(0.24 0.02 250),
            Surface = oklch(0.98 0.01 250),
            Md = 1rem,
        }
    }

    classes! {
        pub enum Class {
            Card,
            Button,
        }
    }

    /// Folha tipada equivalente, usada pelo teste de bytes e pela auditoria.
    pub fn sheet() -> Result<css_auy::StyleSheet, css_auy::RenderError> {
        css! {
            palette Var { ink = oklch(0.24 0.02 250), surface = oklch(0.98 0.01 250), md = 1rem }
            base { body { text: (ink, surface); font-size: body; } }
            components {
                Card => { background: surface; padding: md; }
                Button => { background: surface; padding: md; }
                Card:hover => { background: surface; }
            }
        }
    }

    /// Artefato CSS emitido em compilação.
    pub fn static_sheet() -> css_auy::StaticSheet {
        css_static! {
            palette Var { ink = oklch(0.24 0.02 250), surface = oklch(0.98 0.01 250), md = 1rem }
            base { body { text: (ink, surface); font-size: body; } }
            components {
                Card => { background: surface; padding: md; }
                Button => { background: surface; padding: md; }
                Card:hover => { background: surface; }
            }
        }
    }

    /// Equivalente escrito à mão: a macro precisa produzir os mesmos bytes.
    pub fn builder_sheet() -> css_auy::StyleSheet {
        use css_auy::{
            Class, Color, Decl, Element, Initial, LayerId, Len, Selector, State, StyleSheet,
            Syntax, TextPair, Token, TokenName, TypeScale, Var,
        };
        let name = |raw: &'static str| TokenName::new(raw).unwrap_or_else(|_| unreachable!());
        let color = |raw: &'static str, r, g, b| {
            Token::new(
                name(raw),
                Syntax::Color,
                true,
                Initial::color(Color::new(r, g, b)),
            )
        };
        let pair = TextPair::new(Color::new(24, 32, 41), Color::new(244, 249, 255))
            .unwrap_or_else(|_| unreachable!());
        let class = |raw: &'static str| Class::new(raw).unwrap_or_else(|_| unreachable!());
        StyleSheet::new()
            .palette([
                color("ink", 24, 32, 41),
                color("surface", 244, 249, 255),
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
                    Decl::color(pair, Var::new(name("ink"))),
                    Decl::font_size(TypeScale::Body),
                ],
            )
            .unwrap_or_else(|_| unreachable!())
            .rule(
                LayerId::COMPONENTS,
                Selector::Class(class("card")),
                [
                    Decl::background(Var::new(name("surface"))),
                    Decl::padding_inline(Len::new(100)),
                ],
            )
            .unwrap_or_else(|_| unreachable!())
            .rule(
                LayerId::COMPONENTS,
                Selector::Class(class("button")),
                [
                    Decl::background(Var::new(name("surface"))),
                    Decl::padding_inline(Len::new(100)),
                ],
            )
            .unwrap_or_else(|_| unreachable!())
            .rule(
                LayerId::STATE,
                Selector::ClassState(class("card"), State::Hover),
                [Decl::background(Var::new(name("surface")))],
            )
            .unwrap_or_else(|_| unreachable!())
    }
}

pub mod markup {
    use css_auy::tw;
    use html_auy::{Class, Markup, Text, html};

    use crate::app::Class as SemanticClass;

    /// Utilitários curados: a string é literal e validada por `tw!`.
    pub fn fragment() -> Markup {
        html! {
            section {
                div class=(Class::of(&[SemanticClass::Card]).extend(Class::of(&[tw!("inline-flex items-center gap-2 rounded-sm px-4 py-2.5 text-sm transition-colors")]))) {
                    h1 { Text::new("Portal") }
                }
                p class=(Class::of(&[SemanticClass::Button]).extend(Class::of(&[tw!("hover:bg-zinc-800")]))) {
                    Text::new("Entrar")
                }
            }
        }
    }
}
