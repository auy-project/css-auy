//! Consumidor e2e: um único fixture compartilhado por todos os cenários.
//!
//! Os quatro testes usam os mesmos enums, a mesma folha, o mesmo `StaticSheet`, as mesmas
//! classes `tw!` e o mesmo `tw.css`. Nenhum cenário reescreve tokens ou regras: o que eles provam
//! é a interoperabilidade entre as macro, a auditoria e os templates.

/// Fixture único: enums, folha, artefato e utilitários compartilhados por todos os cenários.
#[allow(
    missing_docs,
    reason = "enums gerados por palette!/classes! e constantes tw! não aceitam doc por variante"
)]
pub mod fixture {
    use css_auy::{TwClass, classes, css, css_static, palette, tw};

    palette! {
        namespace = "auy";
        pub enum Var {
            Ink = oklch(0.22 0.03 270),
            Canvas = oklch(0.98 0.01 210),
            Aura = oklch(0.58 0.14 320),
            Gap = 1rem,
            Inset = 2rem,
        }
    }

    classes! {
        pub enum Class {
            Card,
            Button,
        }
    }

    /// Utilitários de layout validados em compilação pela macro `tw!`.
    pub const LAYOUT: TwClass =
        tw!("inline-flex items-center gap-2 rounded-sm px-4 py-2.5 text-sm transition-colors");
    /// Variante de hover validada em compilação pela macro `tw!`.
    pub const HOVER: TwClass = tw!("hover:bg-zinc-800");

    /// Único `tw.css` do consumidor: só utilitários, sem manifesto de camadas duplicado.
    pub const TW_CSS: &str = include_str!("../tw.css");

    /// Prefixo reservado para utilitários gerados fora do artefato compilado.
    pub const TW_PREFIX: &str = "e2e-";

    /// Mesma folha tipada dos quatro cenários. `tailwind` é declarada antes de `a11y`
    /// explicitamente na ordem global, via `layers` (a macro usa `LayerOrder::new`).
    pub fn sheet() -> Result<css_auy::StyleSheet, css_auy::RenderError> {
        css! {
            layers [tokens, base, components, state, utilities, tailwind, a11y, print];
            palette Var { ink = oklch(0.22 0.03 270), canvas = oklch(0.98 0.01 210), aura = oklch(0.58 0.14 320), gap = 1rem, inset = 2rem }
            base {
                body { text: (ink, canvas); font-size: body; }
                Card => { background: canvas; padding: gap; }
                Button => { background: aura; padding: inset; min-inline-size: 2rem; }
            }
            components {
                Card:hover => { background: canvas; }
                Button:focus-visible => { background: canvas; }
            }
        }
    }

    /// Artefato canônico emitido em compilação, serializado pela mesma AST de `sheet()`.
    pub fn static_sheet() -> css_auy::StaticSheet {
        css_static! {
            layers [tokens, base, components, state, utilities, tailwind, a11y, print];
            palette Var { ink = oklch(0.22 0.03 270), canvas = oklch(0.98 0.01 210), aura = oklch(0.58 0.14 320), gap = 1rem, inset = 2rem }
            base {
                body { text: (ink, canvas); font-size: body; }
                Card => { background: canvas; padding: gap; }
                Button => { background: aura; padding: inset; min-inline-size: 2rem; }
            }
            components {
                Card:hover => { background: canvas; }
                Button:focus-visible => { background: canvas; }
            }
        }
    }

    /// Contexto de auditoria sempre apontado para o `tw.css` e o prefixo do fixture.
    #[cfg(feature = "document")]
    pub fn context(markup: &str) -> css_auy::DocumentContext {
        css_auy::DocumentContext::new(markup)
            .tailwind(TW_CSS)
            .tailwind_prefix(TW_PREFIX)
    }

    /// Classes semânticas e utilitárias na ordem canônica do `html-auy`.
    #[cfg(feature = "document")]
    pub fn with_layout(variant: Class) -> html_auy::Class {
        html_auy::Class::of(&[variant]).extend(html_auy::Class::of(&[LAYOUT]))
    }

    /// Mesma composição, com a variante de hover do `tw.css`.
    #[cfg(feature = "document")]
    pub fn with_hover(variant: Class) -> html_auy::Class {
        html_auy::Class::of(&[variant]).extend(html_auy::Class::of(&[HOVER]))
    }

    /// Texto de uma classe do vocabulário tipado, para o template Askama.
    pub fn token(variant: Class) -> &'static str {
        Class::as_str(variant)
    }
}

/// Renderiza um template Askama do consumidor; mantém a dependência ligada à feature.
#[cfg(feature = "askama")]
pub fn render_template(page: &impl askama::Template) -> Result<String, askama::Error> {
    page.render()
}

/// `Safe` é aplicado no Rust, não no template: o valor vem do `StaticSheet` canônico,
/// já verificado por `audit::file` no artefato do consumidor. O template não usa `|safe`.
#[cfg(feature = "askama")]
pub fn safe_css(css: &'static str) -> askama::filters::Safe<&'static str> {
    askama::filters::Safe(css)
}
