//! Valores escalares e enums fechados. Nenhum `float` e nenhuma string livre aparece aqui.

use crate::alloc::{format, string::String};
use crate::length::{Length, Unit};

/// Número sem unidade em centésimos: `150` = `1.5`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ratio(u32);

impl Ratio {
    /// Constrói a partir de centésimos.
    pub const fn hundredths(value: u32) -> Self {
        Self(value)
    }

    /// Valor em centésimos.
    pub const fn hundredths_value(&self) -> u32 {
        self.0
    }
}

/// Duração em milissegundos; a saída é sempre em segundos (`150` = `0.15s`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Duration(u32);

impl Duration {
    /// Constrói a partir de milissegundos.
    pub const fn millis(value: u32) -> Self {
        Self(value)
    }

    /// Milissegundos.
    pub const fn millis_value(&self) -> u32 {
        self.0
    }
}

/// Escalar adimensional em centésimos, usado por `Expr::Mul`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Scalar(i32);

impl Scalar {
    /// Constrói a partir de centésimos: `150` = `1.5`.
    pub const fn hundredths(value: i32) -> Self {
        Self(value)
    }

    /// Valor em centésimos.
    pub const fn hundredths_value(&self) -> i32 {
        self.0
    }
}

/// Serialização inteira de um número em centésimos, sem notação científica.
pub(crate) fn render_hundredths(value: i32, suffix: &str, zero_unit: bool) -> String {
    if value == 0 {
        return if zero_unit {
            String::from("0")
        } else {
            format!("0{suffix}")
        };
    }
    let negative = value < 0;
    let magnitude = value.unsigned_abs();
    let whole = magnitude / 100;
    let fraction = magnitude % 100;
    let sign = if negative { "-" } else { "" };
    if fraction == 0 {
        format!("{sign}{whole}{suffix}")
    } else if fraction.is_multiple_of(10) {
        format!("{sign}{whole}.{}{suffix}", fraction / 10)
    } else {
        format!("{sign}{whole}.{fraction:02}{suffix}")
    }
}

/// Serialização de duração em segundos, sem `float`.
pub(crate) fn render_duration(duration: Duration) -> String {
    let millis = duration.millis_value();
    if millis == 0 {
        return String::from("0s");
    }
    let whole = millis / 1000;
    let rest = millis % 1000;
    if rest == 0 {
        format!("{whole}s")
    } else if rest.is_multiple_of(100) {
        format!("{whole}.{}s", rest / 100)
    } else if rest.is_multiple_of(10) {
        format!("{whole}.{:02}s", rest / 10)
    } else {
        format!("{whole}.{rest:03}s")
    }
}

/// Serialização de comprimento na forma canônica. Fora de `calc`, zero não tem unidade.
pub(crate) fn render_length<U: Unit>(length: Length<U>, in_calc: bool) -> String {
    render_hundredths(length.hundredths(), U::SUFFIX, !in_calc)
}

/// Escala tipográfica: nomes gerados da spec, valores são tokens reservados `--auy-font-*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TypeScale {
    /// `--auy-font-xs`.
    Xs,
    /// `--auy-font-sm`.
    Sm,
    /// `--auy-font-body`.
    Body,
    /// `--auy-font-lg`.
    Lg,
    /// `--auy-font-xl`.
    Xl,
    /// `--auy-font-2xl`.
    X2l,
    /// `--auy-font-3xl`.
    X3l,
}

impl TypeScale {
    /// Nome do token de fonte.
    pub const fn token_name(self) -> &'static str {
        match self {
            Self::Xs => "font-xs",
            Self::Sm => "font-sm",
            Self::Body => "font-body",
            Self::Lg => "font-lg",
            Self::Xl => "font-xl",
            Self::X2l => "font-2xl",
            Self::X3l => "font-3xl",
        }
    }
}

/// Estado de componente. Não existe estado composto nem seletor descendente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum State {
    /// `:hover`.
    Hover,
    /// `:focus-visible`.
    FocusVisible,
    /// `:active`.
    Active,
    /// `:disabled`.
    Disabled,
    /// `:checked`.
    Checked,
}

impl State {
    /// Sufixo CSS do estado.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hover => ":hover",
            Self::FocusVisible => ":focus-visible",
            Self::Active => ":active",
            Self::Disabled => ":disabled",
            Self::Checked => ":checked",
        }
    }
}

/// Valores de `display`. `contents` não existe: remove a caixa de foco (D2, D20).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Display {
    /// `block`.
    Block,
    /// `inline`.
    Inline,
    /// `inline-block`.
    InlineBlock,
    /// `flex`.
    Flex,
    /// `inline-flex`.
    InlineFlex,
    /// `grid`.
    Grid,
    /// `none`.
    None,
}

impl Display {
    /// Valor CSS.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Block => "block",
            Self::Inline => "inline",
            Self::InlineBlock => "inline-block",
            Self::Flex => "flex",
            Self::InlineFlex => "inline-flex",
            Self::Grid => "grid",
            Self::None => "none",
        }
    }
}

/// Alinhamento lógico do texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TextAlign {
    /// `start`.
    Start,
    /// `end`.
    End,
    /// `center`.
    Center,
}

impl TextAlign {
    /// Valor CSS.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
            Self::Center => "center",
        }
    }
}

/// Alinhamento de itens em flex/grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AlignItems {
    /// `start`.
    Start,
    /// `center`.
    Center,
    /// `stretch`.
    Stretch,
    /// `baseline`.
    Baseline,
}

impl AlignItems {
    /// Valor CSS.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::Stretch => "stretch",
            Self::Baseline => "baseline",
        }
    }
}

/// Distribuição de conteúdo em flex/grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum JustifyContent {
    /// `start`.
    Start,
    /// `end`.
    End,
    /// `center`.
    Center,
    /// `space-between`.
    SpaceBetween,
    /// `space-around`.
    SpaceAround,
}

impl JustifyContent {
    /// Valor CSS.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
            Self::Center => "center",
            Self::SpaceBetween => "space-between",
            Self::SpaceAround => "space-around",
        }
    }
}

/// Quebra de linha em flex. A ordem visual invertida não existe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FlexWrap {
    /// `nowrap`.
    NoWrap,
    /// `wrap`.
    Wrap,
}

impl FlexWrap {
    /// Valor CSS.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NoWrap => "nowrap",
            Self::Wrap => "wrap",
        }
    }
}

/// Tratamento de espaço em branco.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WhiteSpace {
    /// `normal`.
    Normal,
    /// `nowrap`.
    NoWrap,
    /// `pre-wrap`.
    PreWrap,
    /// `pre-line`.
    PreLine,
}

impl WhiteSpace {
    /// Valor CSS.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::NoWrap => "nowrap",
            Self::PreWrap => "pre-wrap",
            Self::PreLine => "pre-line",
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::{Duration, Ratio, render_duration, render_hundredths};

    #[test]
    fn numbers_are_canonical() {
        assert_eq!(render_hundredths(0, "rem", true), "0");
        assert_eq!(render_hundredths(0, "rem", false), "0rem");
        assert_eq!(render_hundredths(125, "rem", true), "1.25rem");
        assert_eq!(render_hundredths(120, "rem", true), "1.2rem");
        assert_eq!(render_hundredths(-125, "%", true), "-1.25%");
        assert_eq!(render_hundredths(150, "", true), "1.5");
        assert_eq!(render_duration(Duration::millis(0)), "0s");
        assert_eq!(render_duration(Duration::millis(150)), "0.15s");
        assert_eq!(render_duration(Duration::millis(2000)), "2s");
        assert_eq!(Ratio::hundredths(85).hundredths_value(), 85);
    }
}
