//! Folha canônica emitida em compilação por `css_static!` (D22).
//!
//! `StaticSheet` não aceita CSS arbitrário: o único construtor é `#[doc(hidden)]`,
//! reservado à expansão da macro. O conteúdo já foi serializado pelo mesmo AST
//! que produz a folha tipada.

/// CSS canônico gerado em compilação, sem alocação em runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StaticSheet(&'static str);

impl StaticSheet {
    /// Construtor interno da macro: o literal é produzido pelo serializador canônico.
    #[doc(hidden)]
    #[must_use]
    pub const fn new(raw: &'static str) -> Self {
        Self(raw)
    }

    /// Bytes CSS canônicos, terminados por newline.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        self.0
    }
}

impl core::fmt::Display for StaticSheet {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::StaticSheet;

    #[test]
    fn exposed_value_is_the_canonical_literal() {
        const SHEET: StaticSheet = StaticSheet::new("@layer a11y;\n");
        assert_eq!(SHEET.as_str(), "@layer a11y;\n");
    }
}
