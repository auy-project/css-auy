//! Erros de construção. Nenhum deles é `panic`: a API propaga `Result`.

use core::fmt::{self, Write};

use crate::LayerId;

/// Causa da rejeição de um identificador CSS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentError {
    /// Texto vazio.
    Empty,
    /// Primeiro byte não é letra nem `_`.
    InvalidStart,
    /// Nome reservado para custom properties (`--…`).
    ReservedPrefix,
    /// Byte inválido depois do primeiro.
    InvalidChar,
}

impl fmt::Display for IdentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("identificador CSS vazio"),
            Self::InvalidStart => f.write_str("identificador CSS deve começar com letra ou `_`"),
            Self::ReservedPrefix => f.write_str("`--` é reservado para custom properties"),
            Self::InvalidChar => f.write_str("identificador CSS aceita apenas `[-_a-zA-Z0-9]`"),
        }
    }
}

impl core::error::Error for IdentError {}

/// Causa da rejeição de uma ordem de camadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerOrderError {
    /// Nenhuma camada foi informada.
    Empty,
    /// A mesma camada aparece duas vezes.
    Duplicate(LayerId),
    /// Camada obrigatória (`a11y`) ausente.
    MissingRequired(LayerId),
    /// Uma camada estética foi declarada depois de `a11y`.
    A11yNotLast(LayerId),
}

impl fmt::Display for LayerOrderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("LayerOrder não pode ser vazia"),
            Self::Duplicate(id) => write!(f, "camada duplicada: {}", id.as_str()),
            Self::MissingRequired(id) => write!(f, "camada obrigatória ausente: {}", id.as_str()),
            Self::A11yNotLast(id) => {
                write!(
                    f,
                    "camada estética `{}` não pode vir depois de `a11y`",
                    id.as_str()
                )
            }
        }
    }
}

impl core::error::Error for LayerOrderError {}

/// Envelope de erro com as chaves exigidas pela tese AIOA.
///
/// É aditivo: nenhum erro existente muda de tipo nem de mensagem. `message` nunca
/// repete o valor que causou a falha; `reproduce` aponta um comando que existe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuredError {
    code: &'static str,
    message: alloc::string::String,
    reproduce: &'static str,
    hint: &'static str,
    retryable: bool,
}

impl StructuredError {
    /// Constrói o envelope. Use códigos do registro fechado do módulo.
    pub fn new(
        code: &'static str,
        message: impl Into<alloc::string::String>,
        reproduce: &'static str,
        hint: &'static str,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            reproduce,
            hint,
            retryable: false,
        }
    }

    /// Habilita repetição automática apenas quando o efeito é idempotente.
    pub fn with_retryable(mut self, retryable: bool) -> Self {
        self.retryable = retryable;
        self
    }

    /// Código observável do erro.
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Mensagem legível, sem valor sensível.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Comando que reproduz a falha.
    pub fn reproduce(&self) -> &'static str {
        self.reproduce
    }

    /// Próximo passo, sem repetir valores.
    pub fn hint(&self) -> &'static str {
        self.hint
    }

    /// Se o chamador pode repetir a operação sem mudar o contrato.
    pub fn retryable(&self) -> bool {
        self.retryable
    }

    /// Serialização determinística com cinco chaves em ordem fixa.
    pub fn to_json(&self) -> alloc::string::String {
        let mut out = alloc::string::String::from("{\"code\":\"");
        out.push_str(self.code);
        out.push_str("\",\"message\":\"");
        push_json_string(&mut out, &self.message);
        out.push_str("\",\"reproduce\":\"");
        out.push_str(self.reproduce);
        out.push_str("\",\"hint\":\"");
        out.push_str(self.hint);
        out.push_str("\",\"retryable\":");
        out.push_str(if self.retryable { "true" } else { "false" });
        out.push('}');
        out
    }
}

impl fmt::Display for StructuredError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl core::error::Error for StructuredError {}

impl From<IdentError> for StructuredError {
    fn from(error: IdentError) -> Self {
        let message = match error {
            IdentError::Empty => "identificador CSS vazio",
            IdentError::InvalidStart => "identificador CSS deve começar com letra ou `_`",
            IdentError::ReservedPrefix => "`--` é reservado para custom properties",
            IdentError::InvalidChar => "identificador CSS contém byte inválido",
        };
        Self::new(
            "css_auy.ident.invalid",
            message,
            "cargo test -p css-auy --locked",
            "Use `CssIdent::new` com letra ou `_` inicial e apenas `[-_a-zA-Z0-9]`.",
        )
    }
}

impl From<LayerOrderError> for StructuredError {
    fn from(error: LayerOrderError) -> Self {
        let message = match error {
            LayerOrderError::Empty => "LayerOrder não pode ser vazia",
            LayerOrderError::Duplicate(_) => "camada duplicada",
            LayerOrderError::MissingRequired(_) => "camada obrigatória ausente",
            LayerOrderError::A11yNotLast(_) => "camada estética depois de `a11y`",
        };
        Self::new(
            "css_auy.layer_order.invalid",
            message,
            "cargo test -p css-auy --locked",
            "Declare cada camada uma vez e mantenha `a11y` depois das camadas estéticas.",
        )
    }
}

fn push_json_string(out: &mut alloc::string::String, raw: &str) {
    for character in raw.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if other.is_control() => {
                write!(out, "\\u{:04x}", u32::from(other)).unwrap_or_default();
            }
            other => out.push(other),
        }
    }
}

#[cfg(test)]
mod structured_tests {
    use super::*;

    #[test]
    fn structured_error_has_a_reproducible_command_and_no_default_retry() {
        let error = StructuredError::new(
            "css_auy.contract.invalid",
            "declaração fora da spec",
            "cargo test -p css-auy --locked",
            "Consulte `docs/design/03-api.md`.",
        );
        let json = error.to_json();
        assert!(json.contains("\"code\":\"css_auy.contract.invalid\""));
        assert!(json.contains("cargo test"));
        assert!(!error.retryable());
    }

    #[test]
    fn converted_errors_do_not_echo_the_rejected_value() {
        let ident = StructuredError::from(IdentError::InvalidChar);
        assert!(!ident.message().contains('@'));
        let layer = StructuredError::from(LayerOrderError::Duplicate(LayerId::A11Y));
        assert!(!layer.message().contains("a11y"));
        assert!(!ident.retryable());
        assert!(
            StructuredError::from(IdentError::InvalidChar)
                .with_retryable(true)
                .retryable()
        );
    }

    #[test]
    fn existing_errors_convert_without_changing_their_message() {
        let error = StructuredError::from(IdentError::Empty);
        assert_eq!(error.message(), "identificador CSS vazio");
        assert_eq!(error.code(), "css_auy.ident.invalid");
    }
}
