//! Custom properties registradas e referenciadas por tipo. `@property` tem `initial-value`
//! obrigatório, `inherits` explícito e ordem canônica por nome (D27, D34).

use crate::alloc::{format, string::String, string::ToString};
use crate::color::Color;
use crate::ident::TokenName;
use crate::length::Len;
use crate::spec::{self, TokenSpec};
use crate::value::Duration;

/// `syntax` de uma custom property. Somente os três tipos usados pela baseline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Syntax {
    /// `<color>`.
    Color,
    /// `<length>`.
    Length,
    /// `<time>`.
    Time,
}

impl Syntax {
    /// Texto CSS da syntax.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Color => "<color>",
            Self::Length => "<length>",
            Self::Time => "<time>",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[expect(
    variant_size_differences,
    reason = "o literal da spec é estático e validado pelo gerador"
)]
enum InitialValue {
    Color(Color),
    Length(Len),
    Duration(Duration),
    Spec(&'static str),
}

/// Valor inicial de uma custom property. Não aceita `var()` (D27).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Initial(InitialValue);

impl Initial {
    /// Cor inicial.
    pub const fn color(value: Color) -> Self {
        Self(InitialValue::Color(value))
    }

    /// Comprimento inicial.
    pub const fn length(value: Len) -> Self {
        Self(InitialValue::Length(value))
    }

    /// Duração inicial.
    pub const fn duration(value: Duration) -> Self {
        Self(InitialValue::Duration(value))
    }

    /// Literal da spec gerada: conteúdo validado por `tools/validate_css_spec.py`.
    pub(crate) const fn spec(value: &'static str) -> Self {
        Self(InitialValue::Spec(value))
    }

    /// Serialização canônica do `initial-value`.
    pub fn render(&self) -> String {
        match self.0 {
            InitialValue::Color(value) => value.to_string(),
            InitialValue::Length(value) => crate::value::render_length(value, true),
            InitialValue::Duration(value) => crate::value::render_duration(value),
            InitialValue::Spec(value) => String::from(value),
        }
    }
}

/// Falha ao converter uma linha da tabela gerada em token tipado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenError {
    /// `syntax` desconhecida.
    UnknownSyntax(&'static str),
    /// Nome que viola a gramática de `CssIdent`.
    InvalidName(&'static str),
}

/// Custom property registrada, com `syntax`, `inherits` e `initial-value`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Token {
    name: TokenName,
    syntax: Syntax,
    inherits: bool,
    initial: Initial,
}

impl Token {
    /// Registra uma custom property do consumidor.
    pub const fn new(name: TokenName, syntax: Syntax, inherits: bool, initial: Initial) -> Self {
        Self {
            name,
            syntax,
            inherits,
            initial,
        }
    }

    /// Converte uma entrada da tabela gerada da spec.
    pub fn from_spec(row: &'static TokenSpec) -> Result<Self, TokenError> {
        let syntax = match row.syntax {
            "<color>" => Syntax::Color,
            "<length>" => Syntax::Length,
            "<time>" => Syntax::Time,
            other => return Err(TokenError::UnknownSyntax(other)),
        };
        Ok(Self {
            name: TokenName::new(row.name).map_err(|_| TokenError::InvalidName(row.name))?,
            syntax,
            inherits: row.inherits,
            initial: Initial::spec(row.initial),
        })
    }

    /// Cor inicial, quando a `syntax` é `<color>`. Usado pela auditoria de documento para
    /// comparar o fundo opaco de um `TextPair` com a referência declarada no ancestral.
    pub const fn initial_color(&self) -> Option<Color> {
        match self.initial.0 {
            InitialValue::Color(color) => Some(color),
            _ => None,
        }
    }
    /// `syntax` registrada da custom property.
    pub const fn syntax(&self) -> Syntax {
        self.syntax
    }
    /// Nome validado, sem o prefixo.
    pub const fn name(&self) -> TokenName {
        self.name
    }

    /// Nome CSS completo, com namespace reservado.
    pub fn css_name(&self) -> String {
        format!("--{}-{}", spec::NAMESPACE, self.name.as_str())
    }

    /// Bloco `@property` canônico.
    pub fn render(&self) -> String {
        format!(
            "@property {} {{\n  syntax: \"{}\";\n  inherits: {};\n  initial-value: {};\n}}\n",
            self.css_name(),
            self.syntax.as_str(),
            if self.inherits { "true" } else { "false" },
            self.initial.render()
        )
    }
}

/// Referência a uma custom property registrada. Não contém CSS cru.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Var(TokenName);

impl Var {
    /// Referencia o token pelo nome validado.
    pub const fn new(name: TokenName) -> Self {
        Self(name)
    }

    /// Nome validado, sem o prefixo.
    pub const fn name(&self) -> TokenName {
        self.0
    }

    /// Expressão CSS `var(--auy-…)`.
    pub fn render(&self) -> String {
        format!("var(--{}-{})", spec::NAMESPACE, self.0.as_str())
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::{Initial, Syntax, Token, TokenError, Var};
    use crate::color::Color;
    use crate::ident::TokenName;
    use crate::length::Len;
    use crate::spec;

    #[test]
    fn spec_tokens_render_in_canonical_form() {
        let Ok(token) = Token::from_spec(&spec::TOKENS[0]) else {
            panic!("token da spec deve ser válido")
        };
        assert_eq!(token.css_name(), "--auy-focus-ring");
        assert_eq!(
            token.render(),
            "@property --auy-focus-ring {\n  syntax: \"<color>\";\n  inherits: true;\n  initial-value: #1b1b1b;\n}\n"
        );
        assert!(spec::TOKENS.iter().all(|row| Token::from_spec(row).is_ok()));
    }

    #[test]
    fn consumer_tokens_are_typed() {
        let Ok(name) = TokenName::new("brand") else {
            panic!("nome válido")
        };
        let token = Token::new(
            name,
            Syntax::Color,
            true,
            Initial::color(Color::new(85, 90, 200)),
        );
        assert!(token.render().contains("initial-value: #555ac8"));
        assert_eq!(Var::new(name).render(), "var(--auy-brand)");
        let length = Token::new(name, Syntax::Length, false, Initial::length(Len::rem(125)));
        assert!(length.render().contains("inherits: false"));
        assert!(matches!(
            Token::from_spec(&spec::TokenSpec {
                name: "x",
                var_name: "--auy-x",
                syntax: "<unknown>",
                inherits: true,
                initial: "0",
            }),
            Err(TokenError::UnknownSyntax("<unknown>"))
        ));
    }

    #[test]
    fn invalid_spec_name_has_its_own_error() {
        assert!(matches!(
            Token::from_spec(&spec::TokenSpec {
                name: "1bad",
                var_name: "--auy-1bad",
                syntax: "<color>",
                inherits: true,
                initial: "#000000",
            }),
            Err(TokenError::InvalidName("1bad"))
        ));
    }
}
