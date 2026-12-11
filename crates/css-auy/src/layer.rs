//! A ordem de `@layer` é semântica e declarada uma vez. `a11y` vem depois de toda camada
//! estética; `print` é camada de mídia e pode vir antes ou depois dela (D15, D30, D34).

use crate::alloc::{string::String, vec::Vec};

use crate::{CssIdent, LayerOrderError};

/// Camada: identificador estático validado, não enum fechado — o consumidor pode adicionar
/// camadas próprias e a do Tailwind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LayerId(CssIdent<'static>);

impl LayerId {
    /// Camada de tokens e `@property`.
    pub const TOKENS: Self = Self(CssIdent::unchecked("tokens"));
    /// Reset mínimo do consumidor.
    pub const RESET: Self = Self(CssIdent::unchecked("reset"));
    /// Defaults de design.
    pub const BASE: Self = Self(CssIdent::unchecked("base"));
    /// Componentes semânticos.
    pub const COMPONENTS: Self = Self(CssIdent::unchecked("components"));
    /// Estados de componente.
    pub const STATE: Self = Self(CssIdent::unchecked("state"));
    /// Utilitários do consumidor.
    pub const UTILITIES: Self = Self(CssIdent::unchecked("utilities"));
    /// Baseline de acessibilidade: obrigatória e a última camada estética.
    pub const A11Y: Self = Self(CssIdent::unchecked("a11y"));
    /// Regras de impressão, envolvidas em `@media print` pelo emissor.
    pub const PRINT: Self = Self(CssIdent::unchecked("print"));

    /// Valida e constrói uma camada do consumidor.
    pub const fn new(name: &'static str) -> Result<Self, crate::IdentError> {
        match CssIdent::new(name) {
            Ok(id) => Ok(Self(id)),
            Err(err) => Err(err),
        }
    }

    /// Nome validado da camada.
    pub const fn as_str(&self) -> &'static str {
        self.0.as_str()
    }
}

impl core::fmt::Display for LayerId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Ordem global de camadas, validada na construção.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerOrder {
    layers: Vec<LayerId>,
}

impl LayerOrder {
    /// Valida uma ordem explícita. Rejeita vazia, duplicata, sem `a11y` e com camada estética
    /// depois de `a11y`.
    pub fn new(layers: impl IntoIterator<Item = LayerId>) -> Result<Self, LayerOrderError> {
        let layers: Vec<LayerId> = layers.into_iter().collect();
        let a11y = layers.iter().position(|id| *id == LayerId::A11Y);
        let Some(a11y_index) = a11y else {
            return if layers.is_empty() {
                Err(LayerOrderError::Empty)
            } else {
                Err(LayerOrderError::MissingRequired(LayerId::A11Y))
            };
        };

        let mut seen: Vec<LayerId> = Vec::with_capacity(layers.len());
        for id in &layers {
            if seen.contains(id) {
                return Err(LayerOrderError::Duplicate(*id));
            }
            seen.push(*id);
        }

        for id in layers.iter().skip(a11y_index.saturating_add(1)) {
            if *id != LayerId::PRINT {
                return Err(LayerOrderError::A11yNotLast(*id));
            }
        }

        Ok(Self { layers })
    }

    /// Insere uma camada antes de `a11y` (ou antes de `print`, se este existir sem `a11y`)
    /// e revalida a ordem. Duplicatas e a própria `a11y` continuam sendo rejeitadas.
    pub fn with_layer(self, layer: LayerId) -> Result<Self, LayerOrderError> {
        let mut layers = self.layers;
        let index = layers
            .iter()
            .position(|id| *id == LayerId::A11Y)
            .or_else(|| layers.iter().position(|id| *id == LayerId::PRINT))
            .unwrap_or(layers.len());
        layers.insert(index, layer);
        Self::new(layers)
    }

    /// Camadas na ordem em que serão emitidas.
    pub fn layers(&self) -> &[LayerId] {
        &self.layers
    }

    /// Verdadeiro se a camada pertence à ordem.
    pub fn contains(&self, layer: LayerId) -> bool {
        self.layers.contains(&layer)
    }

    /// Posição da camada na ordem, se presente.
    pub fn index_of(&self, layer: LayerId) -> Option<usize> {
        self.layers.iter().position(|id| *id == layer)
    }

    /// Declaração global `@layer`, terminada por newline.
    pub fn manifest(&self) -> String {
        let mut out = String::from("@layer ");
        for (index, id) in self.layers.iter().enumerate() {
            if index > 0 {
                out.push_str(", ");
            }
            out.push_str(id.as_str());
        }
        out.push_str(";\n");
        out
    }
}

impl Default for LayerOrder {
    fn default() -> Self {
        let layers = [
            LayerId::TOKENS,
            LayerId::RESET,
            LayerId::BASE,
            LayerId::COMPONENTS,
            LayerId::STATE,
            LayerId::UTILITIES,
            LayerId::A11Y,
            LayerId::PRINT,
        ];
        Self {
            layers: layers.to_vec(),
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::{LayerId, LayerOrder};
    use crate::LayerOrderError;

    #[test]
    fn default_is_canonical() {
        let order = LayerOrder::default();
        assert_eq!(
            order.manifest(),
            "@layer tokens, reset, base, components, state, utilities, a11y, print;\n"
        );
        assert!(order.contains(LayerId::A11Y));
        assert_eq!(order.index_of(LayerId::UTILITIES), Some(5));
    }

    #[test]
    fn rejects_invalid_orders() {
        assert_eq!(LayerOrder::new([]), Err(LayerOrderError::Empty));
        assert_eq!(
            LayerOrder::new([LayerId::BASE, LayerId::COMPONENTS]),
            Err(LayerOrderError::MissingRequired(LayerId::A11Y))
        );
        assert_eq!(
            LayerOrder::new([LayerId::A11Y, LayerId::BASE]),
            Err(LayerOrderError::A11yNotLast(LayerId::BASE))
        );
        assert_eq!(
            LayerOrder::new([LayerId::BASE, LayerId::A11Y, LayerId::BASE]),
            Err(LayerOrderError::Duplicate(LayerId::BASE))
        );
    }

    #[test]
    fn consumer_layer_must_precede_a11y() {
        let Ok(custom) = LayerId::new("tailwind") else {
            panic!("literal válido");
        };
        let Ok(order) = LayerOrder::new([
            LayerId::TOKENS,
            LayerId::BASE,
            custom,
            LayerId::A11Y,
            LayerId::PRINT,
        ]) else {
            panic!("ordem válida");
        };
        assert_eq!(
            order.manifest(),
            "@layer tokens, base, tailwind, a11y, print;\n"
        );
        assert!(LayerOrder::new([LayerId::A11Y, custom]).is_err());
    }

    #[test]
    fn layer_names_are_validated() {
        assert!(LayerId::new("my-layer").is_ok());
        assert!(LayerId::new("1bad").is_err());
        assert!(LayerId::new("bad;").is_err());
    }

    #[test]
    fn with_layer_inserts_before_a11y() {
        let Ok(custom) = LayerId::new("tailwind") else {
            panic!("literal válido");
        };
        let Ok(order) = LayerOrder::default().with_layer(custom) else {
            panic!("camada válida");
        };
        assert_eq!(
            order.manifest(),
            "@layer tokens, reset, base, components, state, utilities, tailwind, a11y, print;\n"
        );
        assert_eq!(order.index_of(custom), Some(6));
        assert_eq!(order.index_of(LayerId::A11Y), Some(7));
    }

    #[test]
    fn with_layer_rejects_duplicates_and_a11y() {
        let Ok(custom) = LayerId::new("tailwind") else {
            panic!("literal válido");
        };
        let Ok(order) = LayerOrder::default().with_layer(custom) else {
            panic!("camada válida");
        };
        assert_eq!(
            order.with_layer(custom),
            Err(LayerOrderError::Duplicate(custom))
        );
        assert_eq!(
            LayerOrder::default().with_layer(LayerId::A11Y),
            Err(LayerOrderError::Duplicate(LayerId::A11Y))
        );
    }
}
