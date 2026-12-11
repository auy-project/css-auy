//! Cor em inteiros. A luminância vem de uma LUT gerada da spec e o contraste é calculado em
//! pontos base (1:1 = 100). Nenhum `float` atravessa esta API (D19).

use core::fmt;

use crate::spec::{
    AA_BP, AAA_BP, BOLD_WEIGHT, LARGE_BOLD_CENTIPX, LARGE_BP, LARGE_NORMAL_CENTIPX, linear,
};

/// Cor RGB opaca. Não é valor de regra: a regra referencia um token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Color {
    r: u8,
    g: u8,
    b: u8,
}

impl Color {
    /// Constrói uma cor a partir dos três canais sRGB.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Cinza de canal único; usado pelos vetores de contraste.
    pub const fn grey(value: u8) -> Self {
        Self::new(value, value, value)
    }

    /// Canais sRGB.
    pub const fn channels(&self) -> (u8, u8, u8) {
        (self.r, self.g, self.b)
    }

    /// Luminância relativa WCAG em milionésimos (`1.0` = `1_000_000`).
    #[expect(
        clippy::as_conversions,
        reason = "u32 -> u64 é ampliação exata; o resultado é limitado a 1_000_000"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a soma é no máximo 1_000_000, sempre representável em u32"
    )]
    pub const fn luminance(&self) -> u32 {
        let red = (linear(self.r) as u64).saturating_mul(2126);
        let green = (linear(self.g) as u64).saturating_mul(7152);
        let blue = (linear(self.b) as u64).saturating_mul(722);
        (red.saturating_add(green).saturating_add(blue) / 10_000) as u32
    }

    /// Contraste entre duas cores, em pontos base (`7:1` = `700`).
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "denominador é luminância + 50_000, nunca zero; saturating_div é total"
    )]
    pub const fn contrast_bp(self, other: Self) -> u32 {
        let high = if self.luminance() >= other.luminance() {
            self.luminance()
        } else {
            other.luminance()
        };
        let low = if self.luminance() <= other.luminance() {
            self.luminance()
        } else {
            other.luminance()
        };
        let denominator = low.saturating_add(50_000);
        high.saturating_add(50_000)
            .saturating_mul(100)
            .saturating_div(denominator)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (r, g, b) = self.channels();
        write!(f, "#{r:02x}{g:02x}{b:02x}")
    }
}

/// Peso da fonte. WCAG considera "negrito" a partir de 700.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weight {
    /// 100.
    Thin,
    /// 200.
    ExtraLight,
    /// 300.
    Light,
    /// 400.
    Normal,
    /// 500.
    Medium,
    /// 600.
    SemiBold,
    /// 700.
    Bold,
    /// 800.
    ExtraBold,
    /// 900.
    Black,
}

impl Weight {
    /// Valor numérico CSS do peso.
    pub const fn value(self) -> u32 {
        match self {
            Self::Thin => 100,
            Self::ExtraLight => 200,
            Self::Light => 300,
            Self::Normal => 400,
            Self::Medium => 500,
            Self::SemiBold => 600,
            Self::Bold => 700,
            Self::ExtraBold => 800,
            Self::Black => 900,
        }
    }
}

/// Tamanho de fonte em centésimos de pixel. Inteiro: `2400` = `24px`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FontSize(u32);

impl FontSize {
    /// Constrói a partir de centésimos de pixel.
    pub const fn centipx(value: u32) -> Self {
        Self(value)
    }

    /// Verdadeiro quando o tamanho satisfaz a pré-condição WCAG de texto grande:
    /// `>= 24px` normal ou `>= 18,66px` com peso `>= 700`.
    pub const fn is_large(self, weight: Weight) -> bool {
        let floor = if weight.value() >= BOLD_WEIGHT {
            LARGE_BOLD_CENTIPX
        } else {
            LARGE_NORMAL_CENTIPX
        };
        self.0 >= floor
    }
}

/// Por que um par de texto não foi aceito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContrastError {
    /// Abaixo de 7:1 no construtor padrão.
    BelowAaa(u32),
    /// Abaixo de 4,5:1 em `aa`.
    BelowAa(u32),
    /// Abaixo de 3:1 em `large`.
    BelowLarge(u32),
    /// Tamanho/peso não satisfazem a pré-condição de texto grande.
    NotLarge,
}

impl fmt::Display for ContrastError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BelowAaa(bp) => write!(f, "contraste {bp} bp abaixo de AAA ({AAA_BP} bp)"),
            Self::BelowAa(bp) => write!(f, "contraste {bp} bp abaixo de AA ({AA_BP} bp)"),
            Self::BelowLarge(bp) => {
                write!(
                    f,
                    "contraste {bp} bp abaixo de texto grande ({LARGE_BP} bp)"
                )
            }
            Self::NotLarge => f.write_str("tamanho/peso não satisfazem texto grande"),
        }
    }
}

impl core::error::Error for ContrastError {}

/// Par texto/fundo com contraste provado. O fundo é opaco por tipo (D21).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextPair {
    fg: Color,
    bg: Color,
}

impl TextPair {
    /// Exige AAA (7:1).
    pub const fn new(fg: Color, bg: Color) -> Result<Self, ContrastError> {
        let bp = fg.contrast_bp(bg);
        if bp < AAA_BP {
            return Err(ContrastError::BelowAaa(bp));
        }
        Ok(Self { fg, bg })
    }

    /// Desce explicitamente para AA (4,5:1).
    pub const fn aa(fg: Color, bg: Color) -> Result<Self, ContrastError> {
        let bp = fg.contrast_bp(bg);
        if bp < AA_BP {
            return Err(ContrastError::BelowAa(bp));
        }
        Ok(Self { fg, bg })
    }

    /// Usa 3:1 e exige tamanho/peso de texto grande.
    pub const fn large(
        fg: Color,
        bg: Color,
        size: FontSize,
        weight: Weight,
    ) -> Result<Self, ContrastError> {
        if !size.is_large(weight) {
            return Err(ContrastError::NotLarge);
        }
        let bp = fg.contrast_bp(bg);
        if bp < LARGE_BP {
            return Err(ContrastError::BelowLarge(bp));
        }
        Ok(Self { fg, bg })
    }

    /// Primeiro plano do par.
    pub const fn foreground(&self) -> Color {
        self.fg
    }

    /// Fundo opaco do par.
    pub const fn background(&self) -> Color {
        self.bg
    }

    /// Contraste provado, em pontos base.
    pub fn contrast_bp(&self) -> u32 {
        self.fg.contrast_bp(self.bg)
    }

    /// Verdadeiro se o par foi construído com AAA.
    pub fn is_aaa(&self) -> bool {
        self.contrast_bp() >= AAA_BP
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::{Color, ContrastError, FontSize, TextPair, Weight};
    use crate::spec::GREY_CONTRAST;

    #[test]
    fn every_grey_pair_matches_generated_reference() {
        for first in 0_u16..256 {
            for second in 0_u16..256 {
                let index = usize::from(first)
                    .saturating_mul(256)
                    .saturating_add(usize::from(second));
                let expected = u32::from(GREY_CONTRAST[index]);
                let got = Color::grey(u8::try_from(first).unwrap_or(0))
                    .contrast_bp(Color::grey(u8::try_from(second).unwrap_or(0)));
                assert_eq!(got, expected, "cinzas {first}/{second}");
            }
        }
    }

    #[test]
    fn contrast_extremes_are_exact() {
        assert_eq!(Color::grey(0).contrast_bp(Color::grey(0)), 100);
        assert_eq!(Color::grey(255).contrast_bp(Color::grey(0)), 2100);
        assert_eq!(Color::grey(0).luminance(), 0);
        assert_eq!(Color::grey(255).luminance(), 1_000_000);
    }

    #[test]
    fn text_pair_levels_are_explicit() {
        let black = Color::grey(0);
        let white = Color::grey(255);
        let Ok(pair) = TextPair::new(black, white) else {
            panic!("preto sobre branco é AAA")
        };
        assert!(pair.is_aaa());
        assert_eq!(pair.contrast_bp(), 2100);
        assert!(matches!(
            TextPair::large(black, white, FontSize::centipx(1600), Weight::Normal),
            Err(ContrastError::NotLarge)
        ));
        assert!(TextPair::large(black, white, FontSize::centipx(1866), Weight::Bold).is_ok());
        assert!(TextPair::large(black, white, FontSize::centipx(2400), Weight::Normal).is_ok());
    }
}
