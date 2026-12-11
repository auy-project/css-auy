//! Erros de construção. Nenhum deles é `panic`: a API propaga `Result`.

use core::fmt;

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
