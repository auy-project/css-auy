//! Consumidor de compilação: prova que a árvore normal do `css-auy` é `no_std + alloc` e que
//! os tipos básicos são usáveis sem `std` (critério numérico do M0).

#![no_std]
#![forbid(unsafe_code)]

#[cfg(test)]
extern crate std;

use css_auy::{Class, Color, CssIdent, FontSize, LayerId, LayerOrder, TextPair, Weight};

/// Identificador válido em contexto `no_std`.
pub fn valid_class() -> bool {
    Class::new("card").is_ok()
}

/// Ordem padrão contém a baseline de acessibilidade.
pub fn has_a11y_layer() -> bool {
    LayerOrder::default().contains(LayerId::A11Y)
}

/// `TextPair` resolve em `const` sem `std`.
pub const CONTRAST_PROVEN: bool = TextPair::new(Color::grey(0), Color::grey(255)).is_ok();

/// Texto grande depende de tamanho e peso, não de "root >= 16px".
pub const LARGE_PROVEN: bool = FontSize::centipx(1866).is_large(Weight::Bold);

/// Nenhum nome cru entra na folha.
pub fn ident_text() -> &'static str {
    CssIdent::new("tokens").map_or("", |id| id.as_str())
}
