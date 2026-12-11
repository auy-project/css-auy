//! Token de classe no vocabulário do `css-auy`, sem dependência de features.
//!
//! A trait tem a mesma forma da `html_auy::ClassToken`, mas não há impl blanket: cada tipo
//! concreto implementa a ponte explicitamente (D24). Sob `document`, a ponte com o `html-auy`
//! é feita em `crate::document`.
use core::fmt;

use crate::Class;

/// Token de classe gerado pelo vocabulário de design do consumidor.
pub trait ClassToken: Copy + fmt::Debug {
    /// Nome da classe, sem o ponto.
    fn as_str(self) -> &'static str;
}

impl ClassToken for Class {
    fn as_str(self) -> &'static str {
        #[expect(
            clippy::use_self,
            reason = "Self::as_str resolveria para a trait e causaria recursão"
        )]
        Class::as_str(&self)
    }
}
