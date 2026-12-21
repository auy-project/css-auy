//! Superfície de proc-macros do `css-auy`. O parser e o codegen vivem em
//! `css-auy-macros-core`; aqui só existe a ponte com `proc_macro`.
//!
//! Cada macro é explicitamente ativada pela feature de mesmo nome no crate
//! público (`macros`, `tailwind`), preservando a árvore normal sem dependências.

#![forbid(unsafe_code)]
#![deny(missing_docs, unreachable_pub)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate proc_macro;

use css_auy_macros_core::classes;
use css_auy_macros_core::parser::Parser;
use css_auy_macros_core::{
    expand as expand_tw, expand_css, expand_palette, parse_classes, parse_css, parse_palette,
    render_static,
};
use quote::quote;

/// Valida um literal de classes Tailwind em compilação e produz `TwClass`.
#[proc_macro]
pub fn tw(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    expand_tw(input.into()).into()
}

fn compile_error(message: &str) -> proc_macro::TokenStream {
    let message = proc_macro2::Literal::string(message);
    quote! { ::core::compile_error!(#message) }.into()
}

/// Gera um enum de tokens tipados a partir de cores OKLCH e comprimentos `rem`.
///
/// ```ignore
/// palette! {
///     namespace = "auy";
///     pub enum Var {
///         Ink = oklch(0.24 0.02 250),
///         Md = 1rem,
///     }
/// }
/// ```
///
/// Cada variante expõe `as_str()`, `color()` (para entradas `<color>`),
/// `token()`, e os arrays `ALL` e `TOKENS`. Nomes são validados como `CssIdent`.
#[proc_macro]
pub fn palette(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let mut parser = Parser::new(input.into());
    match parse_palette(&mut parser) {
        Ok(decl) => expand_palette(&decl).into(),
        Err(message) => compile_error(&message),
    }
}

/// Gera um enum de classes com `as_str()`, `ALL` e `ClassToken` em ambos os lados.
///
/// A implementação de `html_auy::ClassToken` só existe quando o consumidor
/// habilita a feature `document`; não há impl blanket.
#[proc_macro]
pub fn classes(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let mut parser = Parser::new(input.into());
    match parse_classes(&mut parser, true) {
        Ok(decl) => classes::expand(&decl).into(),
        Err(message) => compile_error(&message),
    }
}

/// Constrói uma folha tipada. A expansão é uma expressão do tipo
/// `Result<StyleSheet, RenderError>`; o consumidor decide como propagar o erro.
///
/// Subconjunto aceito: `layers [...]`, `classes Nome { ... }`,
/// `palette Nome { ... }`, blocos de camada com seletores de elemento ou
/// `Variante => { ... }`, propriedades da spec e os aliases `text`, `padding`,
/// `radius`. Valores nus resolvem contra a paleta, escalas tipográficas e
/// números canônicos; comprimentos de paleta usam apenas `rem`. `calc`, CSS
/// arbitrário e seletores compostos não existem neste subconjunto.
#[proc_macro]
pub fn css(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    match parse_css(input.into()) {
        Ok(decl) => expand_css(&decl).into(),
        Err(message) => compile_error(&message),
    }
}

/// Emite a mesma folha de `css!` como `StaticSheet`, sem alocação em runtime.
///
/// Aceita exatamente o subconjunto de [`css`], com as mesmas validações; a
/// serialização é o mesmo AST canônico, incluindo `a11y`, `@property` ordenado
/// por nome e regras na ordem de registro.
#[proc_macro]
pub fn css_static(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    match parse_css(input.into()) {
        Ok(decl) => {
            let literal = proc_macro2::Literal::string(&render_static(&decl));
            quote! { ::css_auy::StaticSheet::new(#literal) }.into()
        }
        Err(message) => compile_error(&message),
    }
}
