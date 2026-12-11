//! Composição de folhas com uma única declaração global de camadas (M5).
//!
//! Cada folha é emitida com [`crate::sheet::StyleSheet::render_without_layer_declaration`], na ordem
//! de inserção. A ordem resolvida é derivada das camadas usadas pelas folhas (a ordem padrão mais
//! camadas customizadas, sempre antes de `a11y`) ou informada explicitamente em
//! [`Composition::with_order`]. A declaração `@layer` aparece uma única vez, no início.
//! Nenhuma saída depende de ambiente, relógio ou ordem de hash.

use core::fmt;

use crate::alloc::{string::String, vec::Vec};
use crate::layer::{LayerId, LayerOrder};
use crate::sheet::{Css, RenderError, StyleSheet};

/// Causa da rejeição de uma composição.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompositionError {
    /// Nenhuma folha foi informada.
    Empty,
    /// A ordem resolvida não contém a camada obrigatória `a11y`.
    MissingA11y,
    /// Uma folha usa camada ausente da ordem informada.
    ConflictingOrder,
    /// Camada estética declarada depois de `a11y`.
    A11yNotLast(LayerId),
    /// Falha do emissor canônico de uma folha.
    Render(RenderError),
}

impl fmt::Display for CompositionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("composição sem folhas"),
            Self::MissingA11y => f.write_str("ordem sem a camada obrigatória a11y"),
            Self::ConflictingOrder => f.write_str("folha usa camada fora da ordem informada"),
            Self::A11yNotLast(layer) => {
                write!(f, "camada estética {} depois de a11y", layer.as_str())
            }
            Self::Render(error) => write!(f, "emissão da folha falhou: {error}"),
        }
    }
}

impl core::error::Error for CompositionError {}

/// Folhas emitidas sob uma única ordem de camadas.
#[derive(Debug, Clone)]
pub struct Composition {
    sheets: Vec<StyleSheet>,
    order: LayerOrder,
    error: Option<CompositionError>,
}

impl Composition {
    /// Compõe folhas, resolvendo a ordem a partir das camadas que elas usam.
    ///
    /// Erros são guardados e devolvidos por [`Composition::render`], para que a construção
    /// continue infallible como pedido pelo contrato da API.
    #[must_use]
    pub fn new(sheets: impl IntoIterator<Item = StyleSheet>) -> Self {
        let sheets: Vec<StyleSheet> = sheets.into_iter().collect();
        if sheets.is_empty() {
            return Self {
                sheets,
                order: LayerOrder::default(),
                error: Some(CompositionError::Empty),
            };
        }
        let mut layers: Vec<LayerId> = LayerOrder::default().layers().to_vec();
        for sheet in &sheets {
            for (layer, _) in sheet.rule_heads() {
                if !layers.contains(&layer) {
                    let a11y = layers
                        .iter()
                        .position(|id| *id == LayerId::A11Y)
                        .unwrap_or(layers.len());
                    layers.insert(a11y, layer);
                }
            }
        }
        let order = LayerOrder::new(layers).unwrap_or_default();
        let error = validate(&order, &sheets);
        Self {
            sheets,
            order,
            error,
        }
    }

    /// Compõe folhas sob uma ordem explícita, rejeitando conflito antes de emitir.
    pub fn with_order(
        order: LayerOrder,
        sheets: impl IntoIterator<Item = StyleSheet>,
    ) -> Result<Self, CompositionError> {
        let sheets: Vec<StyleSheet> = sheets.into_iter().collect();
        let error = validate(&order, &sheets);
        if let Some(error) = error {
            return Err(error);
        }
        Ok(Self {
            sheets,
            order,
            error: None,
        })
    }

    /// Emite a declaração global de camadas uma vez, seguida das folhas na ordem de inserção.
    pub fn render(&self) -> Result<Css, CompositionError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let mut out = String::from(self.order.manifest().as_str());
        for sheet in &self.sheets {
            let css = sheet
                .render_without_layer_declaration()
                .map_err(CompositionError::Render)?;
            out.push_str(css.as_str());
        }
        Ok(Css::from_canonical(out))
    }
}

/// Valida a ordem contra as folhas; devolve o primeiro erro, na ordem fixa abaixo.
fn validate(order: &LayerOrder, sheets: &[StyleSheet]) -> Option<CompositionError> {
    if sheets.is_empty() {
        return Some(CompositionError::Empty);
    }
    if !order.contains(LayerId::A11Y) {
        return Some(CompositionError::MissingA11y);
    }
    let a11y = order.index_of(LayerId::A11Y).unwrap_or(usize::MAX);
    for layer in order.layers().iter().skip(a11y.saturating_add(1)) {
        if *layer != LayerId::PRINT {
            return Some(CompositionError::A11yNotLast(*layer));
        }
    }
    for sheet in sheets {
        for (layer, _) in sheet.rule_heads() {
            if !order.contains(layer) {
                return Some(CompositionError::ConflictingOrder);
            }
        }
    }
    None
}
