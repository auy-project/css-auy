//! Validação de classes Tailwind (M3). Implementada sob a feature `tailwind`.
//!
//! As tabelas são derivadas de `spec/tailwind.toml`. Este módulo não emite CSS
//! e não acrescenta nada a [`crate::StyleSheet`]: a classe pertence ao consumidor.

#[rustfmt::skip]
mod allowlist;
#[rustfmt::skip]
mod policy;

pub use allowlist::{
    UTILITIES, VARIANTS, is_allowed, is_variant, nearest, nearest_utility, nearest_variant,
};
pub use policy::{
    BASE_FOR_VARIANTS, FOCUS_VARIANT, FOCUS_VISIBLE_VARIANT, LIST_NONE, NO_ARBITRARY, NO_IMPORTANT,
    NO_LIST_NONE, NO_TRANSITION_ALL, NO_USER_SELECT_NONE, OUTLINE_NONE,
    OUTLINE_NONE_REQUIRES_FOCUS_VISIBLE, OUTLINE_PREFIX, PREFER_FOCUS_VISIBLE, SPEC_SHA256,
    TRANSITION_ALL, USER_SELECT_NONE,
};

/// Reexportação da macro para uso como `css_auy::tw::tw!`.
pub use css_auy_macros::tw;

/// Classe Tailwind validada em compilação: a própria string literal, sem alocação.
///
/// O construtor é privado; a única via é a expansão de [`tw`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TwClass(&'static str);

impl TwClass {
    /// Texto da classe, exatamente como escrito no literal.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl ClassToken for TwClass {
    fn as_str(self) -> &'static str {
        self.0
    }
}

/// A trait também é visível por este caminho por compatibilidade com M3.
pub use crate::ClassToken;

/// Ponte `const` usada apenas pela expansão de [`tw`]; não é API pública.
#[doc(hidden)]
pub const fn __tw_class_from_literal(raw: &'static str) -> TwClass {
    TwClass(raw)
}
