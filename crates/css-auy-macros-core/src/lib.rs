//! Parser, validação e codegen das macros do `css-auy`. Sem `proc_macro`: é testável
//! isoladamente e não depende da toolchain de macro.

#![forbid(unsafe_code)]
#![deny(missing_docs, unreachable_pub)]
#![cfg_attr(docsrs, feature(doc_cfg))]

#[rustfmt::skip]
mod table;

pub use table::{
    A11Y_RULES, A11yRule, AA_BP, AAA_BP, AESTHETIC_LAYERS, ALLOWED_UNITS, BOLD_WEIGHT,
    DEFAULT_LAYERS, ELEMENTS, ElementSpec, FONT_WEIGHTS, LARGE_BOLD_CENTIPX, LARGE_BP,
    LARGE_NORMAL_CENTIPX, MEDIA_LAYERS, NAMESPACE, PRINT_ONLY_UNITS, PROPERTIES, PropertySpec,
    REQUIRED_LAYERS, TOKENS, TYPE_SCALES, TokenSpec,
};

#[rustfmt::skip]
mod tw_tables;
pub mod color;
pub mod tw;
pub use color::{contrast_bp, oklch_to_srgb, parse_millionths, parse_oklch};
pub mod classes;
pub mod palette;
pub mod parser;
pub use classes::{ClassDecl, parse as parse_classes, parse_visibility};
pub use palette::{
    PaletteDecl, PaletteEntry, PaletteValue, expand as expand_palette, parse as parse_palette,
};
pub mod css;
pub use css::{
    CssDecl, DeclSpec, RuleDecl, SelectorDecl, ValueSpec, expand as expand_css, parse as parse_css,
    render_static,
};

pub use tw::{TwDiagnostic, expand};

use proc_macro2::{Ident, TokenStream};
use quote::quote;

/// Causa da rejeição de um identificador vindo de um `proc_macro2::Ident`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// Identificador vazio.
    Empty,
    /// Não começa por letra ou `_`.
    InvalidStart,
    /// `--` é reservado para custom properties.
    ReservedPrefix,
    /// Caractere inválido depois do primeiro.
    InvalidChar,
}

impl ParseError {
    /// Código observável do erro, estável entre compilações.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Empty => "css_auy_macros.ident.empty",
            Self::InvalidStart => "css_auy_macros.ident.invalid_start",
            Self::ReservedPrefix => "css_auy_macros.ident.reserved_prefix",
            Self::InvalidChar => "css_auy_macros.ident.invalid_char",
        }
    }

    /// Mensagem legível, sem repetir o identificador recebido.
    pub const fn message(self) -> &'static str {
        match self {
            Self::Empty => "identificador CSS vazio",
            Self::InvalidStart => "identificador CSS deve começar com letra ou `_`",
            Self::ReservedPrefix => "`--` é reservado para custom properties",
            Self::InvalidChar => "identificador CSS aceita apenas `[-_a-zA-Z0-9]`",
        }
    }

    /// Comando que reproduz a falha; existe no workspace.
    pub const fn reproduce(self) -> &'static str {
        "cargo test -p css-auy-macros-core --locked"
    }

    /// Próximo passo, sem repetir valor sensível.
    pub const fn hint(self) -> &'static str {
        "Use `CssIdent::new` com letra ou `_` inicial e apenas `[-_a-zA-Z0-9]`."
    }

    /// Falha de sintaxe não é repetível sem edição.
    pub const fn retryable(self) -> bool {
        false
    }
}

fn valid_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

fn valid_rest(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
}

/// Valida um nome contra a gramática de `CssIdent` (D26).
pub fn validate_name(raw: &str) -> Result<(), ParseError> {
    let mut bytes = raw.bytes();
    let Some(first) = bytes.next() else {
        return Err(ParseError::Empty);
    };
    if first == b'-' {
        return Err(ParseError::ReservedPrefix);
    }
    if !valid_start(first) {
        return Err(ParseError::InvalidStart);
    }
    if bytes.any(|byte| !valid_rest(byte)) {
        return Err(ParseError::InvalidChar);
    }
    Ok(())
}

/// Valida um `Ident` contra a gramática de `CssIdent` (D26).
pub fn validate_ident(ident: &Ident) -> Result<(), ParseError> {
    validate_name(&ident.to_string())
}

/// Emite o nome validado como literal, para composição com `quote!`.
pub fn emit_ident(ident: &Ident) -> Result<TokenStream, ParseError> {
    validate_ident(ident)?;
    let name = ident.to_string();
    Ok(quote! { #name })
}

#[cfg(test)]
mod tests {
    extern crate std;

    use proc_macro2::Ident;

    use super::{
        ELEMENTS, PROPERTIES, ParseError, TOKENS, emit_ident, validate_ident, validate_name,
    };

    fn ident(raw: &str) -> Ident {
        Ident::new(raw, proc_macro2::Span::call_site())
    }

    #[test]
    fn generated_tables_have_expected_rows() {
        assert!(!ELEMENTS.is_empty());
        assert!(!PROPERTIES.is_empty());
        assert!(
            TOKENS
                .iter()
                .all(|token| token.var_name.starts_with("--auy-"))
        );
    }

    #[test]
    fn validates_macro_idents() {
        assert!(validate_ident(&ident("card_2")).is_ok());
        assert_eq!(validate_name("r#type"), Err(ParseError::InvalidChar));
        assert_eq!(validate_name("--evil"), Err(ParseError::ReservedPrefix));
        assert_eq!(validate_name("1bad"), Err(ParseError::InvalidStart));
        let emitted = emit_ident(&ident("tokens"));
        assert!(emitted.is_ok());
    }

    #[test]
    fn structured_error_contract_is_actionable_and_silent() {
        let error = ParseError::InvalidChar;
        assert_ne!(error.code(), "");
        assert!(!error.message().contains('@'));
        assert!(error.reproduce().starts_with("cargo test"));
        assert_ne!(error.hint(), "");
        assert!(!error.retryable());
    }
}
