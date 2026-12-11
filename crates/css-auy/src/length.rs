//! Comprimentos com a unidade no tipo: somar `rem` com `em` não compila (D18).
//! O valor interno é a centésima parte da unidade, em `i32`; toda aritmética é saturante.

use core::marker::PhantomData;

mod sealed {
    pub trait Sealed {}

    macro_rules! impl_sealed {
        ($($unit:ident),+ $(,)?) => { $(impl Sealed for super::$unit {}) + };
    }

    impl_sealed!(Rem, Em, Ch, Pct, Fr, Dvh);
}

/// Unidade de comprimento. Trait selada: a spec é a única fonte de unidades.
pub trait Unit: sealed::Sealed {
    /// Sufixo CSS da unidade; `%` para porcentagem.
    const SUFFIX: &'static str;
    /// `fr` não é comprimento em `calc` (D31).
    const IN_CALC: bool;
}

/// `rem`: unidade padrão do modelo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rem;
/// `em`: relativa ao tamanho da fonte local.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Em;
/// `ch`: largura do glifo `0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ch;
/// Porcentagem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pct;
/// Fração de espaço distribuído; proibida em `calc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fr;
/// Altura da viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Dvh;

impl Unit for Rem {
    const SUFFIX: &'static str = "rem";
    const IN_CALC: bool = true;
}
impl Unit for Em {
    const SUFFIX: &'static str = "em";
    const IN_CALC: bool = true;
}
impl Unit for Ch {
    const SUFFIX: &'static str = "ch";
    const IN_CALC: bool = true;
}
impl Unit for Pct {
    const SUFFIX: &'static str = "%";
    const IN_CALC: bool = true;
}
impl Unit for Fr {
    const SUFFIX: &'static str = "fr";
    const IN_CALC: bool = false;
}
impl Unit for Dvh {
    const SUFFIX: &'static str = "dvh";
    const IN_CALC: bool = true;
}

/// Comprimento em centésimos da unidade `U`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Length<U: Unit>(i32, PhantomData<U>);

/// Comprimento em `rem`.
pub type Len = Length<Rem>;

impl<U: Unit> Length<U> {
    /// Constrói a partir de centésimos da unidade: `125` = `1.25rem` quando `U = Rem`.
    pub const fn new(hundredths: i32) -> Self {
        Self(hundredths, PhantomData)
    }

    /// Valor em centésimos da unidade.
    pub const fn hundredths(&self) -> i32 {
        self.0
    }

    /// Soma saturante.
    pub const fn add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0), PhantomData)
    }

    /// Subtração saturante.
    pub const fn sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0), PhantomData)
    }

    /// Limita ao intervalo, com `min > max` resolvido como no CSS (D31).
    pub const fn clamp(self, min: Self, max: Self) -> Self {
        let lower = min.0;
        let upper = if lower > max.0 { lower } else { max.0 };
        if self.0 < lower {
            min
        } else if self.0 > upper {
            Self::new(upper)
        } else {
            self
        }
    }

    /// Mínimo de dois comprimentos.
    pub const fn min(self, other: Self) -> Self {
        if self.0 <= other.0 { self } else { other }
    }

    /// Máximo de dois comprimentos.
    pub const fn max(self, other: Self) -> Self {
        if self.0 >= other.0 { self } else { other }
    }
}

impl Len {
    /// Atalho para comprimentos em `rem`.
    pub const fn rem(hundredths: i32) -> Self {
        Self::new(hundredths)
    }
}

impl Length<Pct> {
    /// Atalho para porcentagens.
    pub const fn pct(hundredths: i32) -> Self {
        Self::new(hundredths)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::{Fr, Len, Length, Pct, Unit};
    use proptest::prelude::*;

    #[test]
    fn units_stay_distinct() {
        let rem = Len::rem(125);
        let pct = Length::<Pct>::pct(125);
        assert_eq!(rem.hundredths(), 125);
        assert_eq!(pct.hundredths(), 125);
        assert_eq!(<crate::length::Rem as Unit>::SUFFIX, "rem");
        assert_eq!(<Pct as Unit>::SUFFIX, "%");
    }

    #[test]
    fn arithmetic_saturates_and_clamps_like_css() {
        let high = Len::rem(i32::MAX);
        assert_eq!(high.add(Len::rem(1)).hundredths(), i32::MAX);
        assert_eq!(Len::rem(i32::MIN).sub(Len::rem(1)).hundredths(), i32::MIN);
        let reversed = Len::rem(500).clamp(Len::rem(900), Len::rem(100));
        assert_eq!(reversed.hundredths(), 900);
    }

    // A seed do harness é configurável por `PROPTEST_RNG_SEED`, sem arquivo externo.
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(32))]

        #[test]
        fn new_e_hundredths_sao_inversos(hundredths in any::<i32>()) {
            prop_assert_eq!(Len::new(hundredths).hundredths(), hundredths);
            prop_assert_eq!(Length::<Pct>::new(hundredths).hundredths(), hundredths);
            prop_assert_eq!(Length::<Fr>::new(hundredths).hundredths(), hundredths);
        }
    }
}
