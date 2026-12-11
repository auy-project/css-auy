//! AST tipado e emissor canônico de `calc` (D16, D18, D19, D31).
//!
//! A unidade vive no tipo `T`: somar `rem` com `em` não compila, e `Length<Fr>` não tem
//! implementação de [`CalcValue`]. A AST produzida por [`Expr::normalize`] é estável: dobrar
//! constantes com aritmética saturante, remover identidades, achatar e ordenar operandos
//! comutativos. O emissor usa parênteses mínimos por precedência e suprime `calc` aninhado
//! redundante quando a aritmética já está dentro de outro `calc`.

use core::borrow::Borrow;
use core::cmp::Ordering;
use core::num::NonZeroI32;

use crate::alloc::collections::BTreeSet;
use crate::alloc::{boxed::Box, format, string::String, vec::Vec};
use crate::ident::TokenName;
use crate::length::{Ch, Dvh, Em, Length, Pct, Rem, Unit};
use crate::token::Var;
use crate::value::{Scalar, render_hundredths};
mod sealed {
    pub trait Sealed {}
}

/// Posição do operando na operação; a direita exige parênteses em mais casos.
enum Side {
    Left,
    Right,
}

/// Valor numérico que pode entrar em uma expressão `calc`.
///
/// Trait selada: somente as unidades válidas em `calc` são implementadas. `Length<Fr>` fica
/// de fora porque `fr` não é comprimento (D31).
pub trait CalcValue: Copy + sealed::Sealed {
    /// Constrói um valor a partir de centésimos da unidade.
    fn from_hundredths(hundredths: i32) -> Self;

    /// Valor em centésimos da unidade.
    fn hundredths(&self) -> i32;

    /// Sufixo CSS da unidade.
    fn suffix(&self) -> &'static str;

    /// Serializa o átomo na forma canônica.
    ///
    /// Dentro de `calc` o zero mantém a unidade; fora dela o zero é apenas `0`.
    fn render(&self, in_calc: bool) -> String {
        render_hundredths(self.hundredths(), self.suffix(), !in_calc)
    }
}

macro_rules! impl_calc_value {
    ($($unit:ident),+ $(,)?) => {
        $(
            impl sealed::Sealed for Length<$unit> {}

            impl CalcValue for Length<$unit> {
                fn from_hundredths(hundredths: i32) -> Self {
                    Self::new(hundredths)
                }

                fn hundredths(&self) -> i32 {
                    self.hundredths()
                }

                fn suffix(&self) -> &'static str {
                    <$unit as Unit>::SUFFIX
                }
            }
        )+
    };
}

impl_calc_value!(Rem, Em, Ch, Pct, Dvh);

/// Expressão aritmética fechada, com a unidade no tipo `T`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr<T: CalcValue> {
    /// Átomo numérico na unidade de `T`.
    Value(T),
    /// Referência a uma custom property registrada.
    Var(Var),
    /// Soma de dois operandos.
    Add(Box<Self>, Box<Self>),
    /// Subtração de dois operandos.
    Sub(Box<Self>, Box<Self>),
    /// Multiplicação por um [`Scalar`] adimensional.
    Mul(Box<Self>, Scalar),
    /// Divisão por um inteiro não nulo.
    Div(Box<Self>, NonZeroI32),
    /// Mínimo de uma lista de operandos.
    Min(Vec<Self>),
    /// Máximo de uma lista de operandos.
    Max(Vec<Self>),
    /// `clamp(MIN, VAL, MAX)` com semântica CSS, inclusive `MIN > MAX`.
    Clamp {
        /// Limite inferior.
        min: Box<Self>,
        /// Valor a ser limitado.
        val: Box<Self>,
        /// Limite superior.
        max: Box<Self>,
    },
}

#[expect(
    clippy::should_implement_trait,
    reason = "a API expõe construtores nomeados, não implementações dos operadores"
)]
impl<T: CalcValue> Expr<T> {
    /// Constrói um átomo numérico.
    #[must_use]
    pub fn value(value: T) -> Self {
        Self::Value(value)
    }

    /// Constrói uma referência a token.
    #[must_use]
    pub fn var(var: Var) -> Self {
        Self::Var(var)
    }

    /// Constrói uma soma.
    #[must_use]
    pub fn add(left: Self, right: Self) -> Self {
        Self::Add(Box::new(left), Box::new(right)).normalize()
    }

    /// Constrói uma subtração.
    #[must_use]
    pub fn sub(left: Self, right: Self) -> Self {
        Self::Sub(Box::new(left), Box::new(right)).normalize()
    }

    /// Constrói uma multiplicação por escalar.
    #[must_use]
    pub fn mul(inner: Self, scalar: Scalar) -> Self {
        Self::Mul(Box::new(inner), scalar).normalize()
    }

    /// Constrói uma divisão por inteiro não nulo.
    #[must_use]
    pub fn div(inner: Self, divisor: NonZeroI32) -> Self {
        Self::Div(Box::new(inner), divisor).normalize()
    }

    /// Constrói um mínimo a partir de um array, fatia ou iterador de expressões.
    #[must_use]
    pub fn min<I>(values: I) -> Self
    where
        I: IntoIterator,
        I::Item: Borrow<Self>,
    {
        Self::Min(
            values
                .into_iter()
                .map(|item| item.borrow().clone())
                .collect(),
        )
        .normalize()
    }

    /// Constrói um máximo a partir de um array, fatia ou iterador de expressões.
    #[must_use]
    pub fn max<I>(values: I) -> Self
    where
        I: IntoIterator,
        I::Item: Borrow<Self>,
    {
        Self::Max(
            values
                .into_iter()
                .map(|item| item.borrow().clone())
                .collect(),
        )
        .normalize()
    }

    /// Constrói `clamp(MIN, VAL, MAX)` sem reordenar os limites.
    #[must_use]
    pub fn clamp(min: Self, val: Self, max: Self) -> Self {
        Self::Clamp {
            min: Box::new(min),
            val: Box::new(val),
            max: Box::new(max),
        }
        .normalize()
    }

    /// Normaliza a AST de forma idempotente.
    ///
    /// Dobra operações entre constantes com aritmética saturante, aplica identidades,
    /// achata somas e listas de mesmo tipo e ordena operandos comutativos pela forma canônica
    /// renderizada, desempatando pela precedência. `clamp` segue `max(MIN, min(VAL, MAX))`,
    /// inclusive quando `MIN > MAX`.
    #[must_use]
    pub fn normalize(self) -> Self {
        match self {
            Self::Value(value) => Self::Value(value),
            Self::Var(var) => Self::Var(var),
            Self::Add(left, right) => Self::normalize_add(*left, *right),
            Self::Sub(left, right) => Self::normalize_sub(*left, *right),
            Self::Mul(inner, scalar) => Self::normalize_mul(*inner, scalar),
            Self::Div(inner, divisor) => Self::normalize_div(*inner, divisor),
            Self::Min(values) => Self::normalize_variadic(values, true),
            Self::Max(values) => Self::normalize_variadic(values, false),
            Self::Clamp { min, val, max } => Self::normalize_clamp(*min, *val, *max),
        }
    }

    /// Emite a forma canônica da expressão.
    #[must_use]
    pub fn render(&self) -> String {
        self.render_in(false)
    }

    /// Referências de token usadas na expressão, em ordem canônica.
    pub(crate) fn collect_tokens(&self, out: &mut BTreeSet<TokenName>) {
        match self {
            Self::Value(_) => {}
            Self::Var(var) => {
                out.insert(var.name());
            }
            Self::Add(left, right) | Self::Sub(left, right) => {
                left.collect_tokens(out);
                right.collect_tokens(out);
            }
            Self::Mul(inner, _) | Self::Div(inner, _) => inner.collect_tokens(out),
            Self::Min(values) | Self::Max(values) => {
                for value in values {
                    value.collect_tokens(out);
                }
            }
            Self::Clamp { min, val, max } => {
                min.collect_tokens(out);
                val.collect_tokens(out);
                max.collect_tokens(out);
            }
        }
    }

    fn normalize_add(left: Self, right: Self) -> Self {
        let left = left.normalize();
        let right = right.normalize();

        if let (Self::Value(a), Self::Value(b)) = (&left, &right) {
            return Self::Value(T::from_hundredths(
                a.hundredths().saturating_add(b.hundredths()),
            ));
        }
        if left.is_zero() {
            return right;
        }
        if right.is_zero() {
            return left;
        }

        let mut flat = Vec::with_capacity(2);
        left.collect_add(&mut flat);
        right.collect_add(&mut flat);

        let mut total: i32 = 0;
        let mut has_value = false;
        let mut terms = Vec::with_capacity(flat.len());
        for term in flat {
            if let Self::Value(value) = &term {
                has_value = true;
                total = total.saturating_add(value.hundredths());
            } else {
                terms.push(term);
            }
        }
        if has_value && total != 0 {
            terms.push(Self::Value(T::from_hundredths(total)));
        }
        terms.sort_by(Self::cmp_expr);

        let mut terms = terms.into_iter();
        let Some(first) = terms.next() else {
            return Self::Value(T::from_hundredths(0));
        };
        let Some(second) = terms.next() else {
            return first;
        };
        let mut result = Self::Add(Box::new(first), Box::new(second));
        for term in terms {
            result = Self::Add(Box::new(result), Box::new(term));
        }
        result
    }

    fn normalize_sub(left: Self, right: Self) -> Self {
        let left = left.normalize();
        let right = right.normalize();

        if let (Self::Value(a), Self::Value(b)) = (&left, &right) {
            return Self::Value(T::from_hundredths(
                a.hundredths().saturating_sub(b.hundredths()),
            ));
        }
        if right.is_zero() {
            return left;
        }
        Self::Sub(Box::new(left), Box::new(right))
    }

    fn normalize_mul(inner: Self, scalar: Scalar) -> Self {
        let inner = inner.normalize();
        let factor = scalar.hundredths_value();

        if factor == 0 {
            return Self::Value(T::from_hundredths(0));
        }
        if factor == 100 {
            return inner;
        }
        if let Self::Value(value) = &inner {
            return Self::Value(T::from_hundredths(Self::scale_hundredths(
                value.hundredths(),
                factor,
            )));
        }
        match inner {
            Self::Mul(nested, nested_scalar) => {
                let combined = Self::scale_hundredths(nested_scalar.hundredths_value(), factor);
                Self::normalize_mul(*nested, Scalar::hundredths(combined))
            }
            other => Self::Mul(Box::new(other), scalar),
        }
    }

    #[expect(
        clippy::arithmetic_side_effects,
        reason = "o divisor é não nulo por construção e a divisão é saturante"
    )]
    fn normalize_div(inner: Self, divisor: NonZeroI32) -> Self {
        let inner = inner.normalize();

        if divisor.get() == 1 {
            return inner;
        }
        if let Self::Value(value) = &inner {
            return Self::Value(T::from_hundredths(
                value.hundredths().saturating_div(divisor.get()),
            ));
        }
        Self::Div(Box::new(inner), divisor)
    }

    fn normalize_variadic(items: Vec<Self>, is_min: bool) -> Self {
        let mut flat = Vec::with_capacity(items.len());
        for item in items {
            match item.normalize() {
                Self::Min(inner) if is_min => flat.extend(inner),
                Self::Max(inner) if !is_min => flat.extend(inner),
                other => flat.push(other),
            }
        }

        let mut folded: Option<i32> = None;
        let mut terms = Vec::with_capacity(flat.len());
        for term in flat {
            if let Self::Value(value) = &term {
                folded = Some(match folded {
                    Some(current) if is_min => current.min(value.hundredths()),
                    Some(current) => current.max(value.hundredths()),
                    None => value.hundredths(),
                });
            } else {
                terms.push(term);
            }
        }
        if let Some(hundredths) = folded {
            terms.push(Self::Value(T::from_hundredths(hundredths)));
        }
        terms.sort_by(Self::cmp_expr);
        terms.dedup_by(|left, right| left.render() == right.render());

        let mut terms = terms.into_iter();
        let Some(first) = terms.next() else {
            return Self::Value(T::from_hundredths(0));
        };
        let Some(second) = terms.next() else {
            return first;
        };
        let mut collected = Vec::new();
        collected.push(first);
        collected.push(second);
        collected.extend(terms);
        if is_min {
            Self::Min(collected)
        } else {
            Self::Max(collected)
        }
    }

    fn normalize_clamp(min: Self, val: Self, max: Self) -> Self {
        let min = min.normalize();
        let val = val.normalize();
        let max = max.normalize();

        if let (Self::Value(a), Self::Value(b), Self::Value(c)) = (&min, &val, &max) {
            let lower = a.hundredths();
            let upper = c.hundredths();
            return Self::Value(T::from_hundredths(lower.max(b.hundredths().min(upper))));
        }
        Self::Clamp {
            min: Box::new(min),
            val: Box::new(val),
            max: Box::new(max),
        }
    }

    fn is_zero(&self) -> bool {
        matches!(self, Self::Value(value) if value.hundredths() == 0)
    }

    fn scale_hundredths(value: i32, factor: i32) -> i32 {
        let product = i64::from(value)
            .saturating_mul(i64::from(factor))
            .saturating_div(100);
        match i32::try_from(product) {
            Ok(scaled) => scaled,
            Err(_) if product < 0 => i32::MIN,
            Err(_) => i32::MAX,
        }
    }

    fn precedence(&self) -> u8 {
        match self {
            Self::Add(..) | Self::Sub(..) => 1,
            Self::Mul(..) | Self::Div(..) => 2,
            Self::Value(..)
            | Self::Var(..)
            | Self::Min(..)
            | Self::Max(..)
            | Self::Clamp { .. } => 3,
        }
    }

    fn sort_key(&self) -> (String, u8) {
        (self.render(), self.precedence())
    }

    fn cmp_expr(left: &Self, right: &Self) -> Ordering {
        left.sort_key().cmp(&right.sort_key())
    }

    fn collect_add(self, out: &mut Vec<Self>) {
        match self {
            Self::Add(left, right) => {
                left.collect_add(out);
                right.collect_add(out);
            }
            other => out.push(other),
        }
    }

    fn render_in(&self, in_calc: bool) -> String {
        match self {
            Self::Value(value) => value.render(in_calc),
            Self::Var(var) => var.render(),
            Self::Add(left, right) => {
                let body = format!(
                    "{} + {}",
                    self.render_child(left, Side::Left, true),
                    self.render_child(right, Side::Right, true)
                );
                Self::wrap_calc(body, in_calc)
            }
            Self::Sub(left, right) => {
                let body = format!(
                    "{} - {}",
                    self.render_child(left, Side::Left, true),
                    self.render_child(right, Side::Right, true)
                );
                Self::wrap_calc(body, in_calc)
            }
            Self::Mul(inner, scalar) => {
                let operand = self.render_child(inner, Side::Left, true);
                let factor = render_hundredths(scalar.hundredths_value(), "", true);
                Self::wrap_calc(format!("{operand} * {factor}"), in_calc)
            }
            Self::Div(inner, divisor) => {
                let operand = self.render_child(inner, Side::Left, true);
                Self::wrap_calc(format!("{operand} / {divisor}"), in_calc)
            }
            Self::Min(values) => Self::render_function("min", values),
            Self::Max(values) => Self::render_function("max", values),
            Self::Clamp { min, val, max } => {
                let mut out = String::from("clamp(");
                out.push_str(&min.render_argument());
                out.push_str(", ");
                out.push_str(&val.render_argument());
                out.push_str(", ");
                out.push_str(&max.render_argument());
                out.push(')');
                out
            }
        }
    }

    fn render_child(&self, child: &Self, side: Side, in_calc: bool) -> String {
        let child_precedence = child.precedence();
        let needs_parens = match side {
            Side::Left => child_precedence < self.precedence(),
            Side::Right => child_precedence <= self.precedence(),
        };
        let rendered = child.render_in(in_calc);
        if needs_parens {
            format!("({rendered})")
        } else {
            rendered
        }
    }

    fn wrap_calc(body: String, in_calc: bool) -> String {
        if in_calc {
            body
        } else {
            format!("calc({body})")
        }
    }

    fn render_function(name: &str, values: &[Self]) -> String {
        let mut out = String::from(name);
        out.push('(');
        for (index, value) in values.iter().enumerate() {
            if index != 0 {
                out.push_str(", ");
            }
            out.push_str(&value.render_argument());
        }
        out.push(')');
        out
    }

    /// Argumento de `min`/`max`/`clamp`: o zero mantém a unidade, mas aritmética precisa de
    /// `calc(...)`, porque as funções matemáticas não aceitam expressões nuas.
    fn render_argument(&self) -> String {
        match self {
            Self::Add(..) | Self::Sub(..) | Self::Mul(..) | Self::Div(..) => self.render_in(false),
            _ => self.render_in(true),
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use core::num::NonZeroI32;
    use proptest::prelude::*;

    use super::{CalcValue, Expr};
    use crate::ident::TokenName;
    use crate::length::{Ch, Dvh, Em, Fr, Len, Length, Pct, Rem};
    use crate::token::Var;
    use crate::value::Scalar;

    const TWO: NonZeroI32 = match NonZeroI32::new(2) {
        Some(value) => value,
        None => NonZeroI32::MIN,
    };

    fn len(hundredths: i32) -> Len {
        Len::rem(hundredths)
    }

    fn var(name: &'static str) -> Var {
        Var::new(TokenName::unchecked(name))
    }

    #[test]
    fn normalizacao_e_idempotente() {
        let expr = Expr::mul(
            Expr::add(Expr::value(len(100)), Expr::var(var("surface"))),
            Scalar::hundredths(150),
        );
        let once = expr.normalize();
        let twice = once.clone().normalize();
        assert_eq!(once, twice);
        assert_eq!(once.render(), twice.render());
    }

    #[test]
    fn adicao_e_comutativa() {
        let a = Expr::value(len(100));
        let b = Expr::var(var("ink"));
        assert_eq!(
            Expr::add(a.clone(), b.clone()).render(),
            Expr::add(b, a).render()
        );

        let folded = Expr::add(Expr::value(len(25)), Expr::value(len(75))).normalize();
        let reversed = Expr::add(Expr::value(len(75)), Expr::value(len(25))).normalize();
        assert_eq!(folded, reversed);
        assert_eq!(folded.render(), "1rem");
    }

    #[test]
    fn operandos_sao_ordenados_pela_forma_canonica() {
        let ink: Expr<Len> = Expr::var(var("ink"));
        let surface: Expr<Len> = Expr::var(var("surface"));
        assert_eq!(
            Expr::add(ink.clone(), surface.clone()).normalize().render(),
            "calc(var(--auy-ink) + var(--auy-surface))"
        );
        assert_eq!(
            Expr::add(surface, ink).normalize().render(),
            "calc(var(--auy-ink) + var(--auy-surface))"
        );
    }

    #[test]
    fn dobra_constantes_com_aritmetica_saturante() {
        assert_eq!(
            Expr::add(Expr::value(len(100)), Expr::value(len(50))).normalize(),
            Expr::value(len(150))
        );
        assert_eq!(
            Expr::sub(Expr::value(len(200)), Expr::value(len(50))).normalize(),
            Expr::value(len(150))
        );
        assert_eq!(
            Expr::mul(Expr::value(len(100)), Scalar::hundredths(250)).normalize(),
            Expr::value(len(250))
        );
        assert_eq!(
            Expr::div(Expr::value(len(100)), TWO).normalize(),
            Expr::value(len(50))
        );
        assert_eq!(
            Expr::sub(Expr::value(len(i32::MIN)), Expr::value(len(1))).normalize(),
            Expr::value(len(i32::MIN))
        );
    }

    #[test]
    fn zero_dentro_de_calc_mantem_a_unidade() {
        assert_eq!(Expr::value(len(0)).render(), "0");
        let with_zero = Expr::add(
            Expr::min([Expr::value(len(0)), Expr::var(var("ink"))]),
            Expr::var(var("surface")),
        );
        assert_eq!(
            with_zero.render(),
            "calc(min(0rem, var(--auy-ink)) + var(--auy-surface))"
        );
        assert_eq!(
            Expr::div(Expr::min([Expr::value(len(0)), Expr::var(var("ink"))]), TWO).render(),
            "calc(min(0rem, var(--auy-ink)) / 2)"
        );
    }

    #[test]
    fn clamp_preserva_semantica_css_com_limites_invertidos() {
        let expr = Expr::clamp(
            Expr::value(len(200)),
            Expr::var(var("surface")),
            Expr::value(len(100)),
        )
        .normalize();
        assert_eq!(expr.render(), "clamp(2rem, var(--auy-surface), 1rem)");
        assert_eq!(
            Expr::clamp(
                Expr::value(len(200)),
                Expr::value(len(50)),
                Expr::value(len(100))
            )
            .normalize()
            .render(),
            "2rem"
        );
    }

    #[test]
    fn nao_emite_calc_aninhado_redundante() {
        let expr = Expr::mul(
            Expr::add(Expr::var(var("surface")), Expr::value(len(25))),
            Scalar::hundredths(200),
        )
        .normalize();
        let rendered = expr.render();
        assert!(!rendered.contains("calc(calc("));
        assert_eq!(rendered, "calc((0.25rem + var(--auy-surface)) * 2)");

        let nested = Expr::add(
            Expr::mul(Expr::var(var("ink")), Scalar::hundredths(150)),
            Expr::value(len(100)),
        )
        .normalize();
        assert_eq!(nested.render(), "calc(1rem + var(--auy-ink) * 1.5)");
    }

    #[test]
    fn aritmetica_usa_parenteses_minimos() {
        let a = Expr::var(var("ink"));
        let b = Expr::var(var("surface"));
        let c = Expr::value(len(100));
        assert_eq!(
            Expr::sub(a.clone(), Expr::sub(b.clone(), c)).render(),
            "calc(var(--auy-ink) - (var(--auy-surface) - 1rem))"
        );
        assert_eq!(
            Expr::mul(Expr::add(a, b), Scalar::hundredths(150)).render(),
            "calc((var(--auy-ink) + var(--auy-surface)) * 1.5)"
        );
        assert_eq!(
            Expr::min([
                Expr::add(Expr::var(var("ink")), Expr::value(len(50))),
                Expr::value(len(100))
            ])
            .render(),
            "min(1rem, calc(0.5rem + var(--auy-ink)))"
        );
    }

    #[test]
    fn normalizacao_de_listas_e_estavel() {
        let expr = Expr::min([
            Expr::value(len(200)),
            Expr::var(var("surface")),
            Expr::min([Expr::value(len(100)), Expr::var(var("ink"))]),
        ])
        .normalize();
        let again = expr.clone().normalize();
        assert_eq!(expr, again);
        assert_eq!(expr.render(), again.render());
        assert_eq!(
            expr.render(),
            "min(1rem, var(--auy-ink), var(--auy-surface))"
        );
    }

    #[test]
    fn unidades_validas_sao_as_quatro_mais_dvh() {
        assert_eq!(Length::<Rem>::new(100).suffix(), "rem");
        assert_eq!(Length::<Em>::new(100).suffix(), "em");
        assert_eq!(Length::<Ch>::new(100).suffix(), "ch");
        assert_eq!(Length::<Pct>::new(100).suffix(), "%");
        assert_eq!(Length::<Dvh>::new(100).suffix(), "dvh");
        // `Length<Fr>` não implementa `CalcValue`: `Expr::value(Length::<Fr>::new(100))`
        // seria erro de compilação (D31).
        let _sem_fr = Length::<Fr>::new(100);
    }
    #[test]
    fn funcoes_dentro_de_calc_mantem_calc_nos_argumentos() {
        let arithmetic = Expr::add(Expr::var(var("ink")), Expr::value(len(50)));
        let expression = Expr::add(
            Expr::min([arithmetic, Expr::value(len(100))]),
            Expr::var(var("surface")),
        );
        assert_eq!(
            expression.render(),
            "calc(min(1rem, calc(0.5rem + var(--auy-ink))) + var(--auy-surface))"
        );

        let clamped = Expr::clamp(
            Expr::add(Expr::var(var("ink")), Expr::value(len(25))),
            Expr::var(var("surface")),
            Expr::value(len(200)),
        );
        assert_eq!(
            clamped.render(),
            "clamp(calc(0.25rem + var(--auy-ink)), var(--auy-surface), 2rem)"
        );
    }

    fn leaf() -> impl Strategy<Value = Expr<Len>> {
        prop_oneof![
            (-400i32..=400).prop_map(|hundredths| Expr::value(len(hundredths))),
            Just(Expr::var(var("ink"))),
            Just(Expr::var(var("surface"))),
        ]
    }

    fn expression() -> impl Strategy<Value = Expr<Len>> {
        leaf().prop_recursive(3, 16, 2, |inner| {
            prop_oneof![
                (inner.clone(), inner.clone()).prop_map(|(left, right)| Expr::add(left, right)),
                (inner.clone(), inner.clone()).prop_map(|(left, right)| Expr::sub(left, right)),
                (inner.clone(), (-200i32..=200))
                    .prop_map(|(value, factor)| Expr::mul(value, Scalar::hundredths(factor))),
                (inner.clone(), Just(TWO)).prop_map(|(value, divisor)| Expr::div(value, divisor)),
                prop::collection::vec(inner.clone(), 1..=3).prop_map(Expr::min),
                prop::collection::vec(inner.clone(), 1..=3).prop_map(Expr::max),
                (inner.clone(), inner.clone(), inner)
                    .prop_map(|(min, val, max)| Expr::clamp(min, val, max)),
            ]
        })
    }

    // Config padrão do proptest: o harness pode fixar a seed por `PROPTEST_RNG_SEED`,
    // sem depender de arquivo externo.
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(32))]

        #[test]
        fn normalize_e_idempotente(expr in expression()) {
            let once = expr.normalize();
            let twice = once.clone().normalize();
            prop_assert_eq!(once, twice);
        }

        #[test]
        fn add_e_comutativo(left in expression(), right in expression()) {
            prop_assert_eq!(
                Expr::add(left.clone(), right.clone()).render(),
                Expr::add(right, left).render()
            );
        }

        #[test]
        fn min_e_max_sao_comutativos(left in expression(), right in expression()) {
            prop_assert_eq!(
                Expr::min([left.clone(), right.clone()]).render(),
                Expr::min([right.clone(), left.clone()]).render()
            );
            prop_assert_eq!(
                Expr::max([left.clone(), right.clone()]).render(),
                Expr::max([right, left]).render()
            );
        }
    }
}
