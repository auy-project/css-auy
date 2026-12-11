//! Nomes CSS passam todos por [`CssIdent`]. Não existe porta pública que aceite `String` crua
//! para classe, token ou camada (D17, D26).

use core::fmt;

use crate::IdentError;

const fn valid_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

const fn valid_rest(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
}

const fn check_rest(bytes: &[u8]) -> bool {
    match bytes.split_first() {
        Some((byte, tail)) => valid_rest(*byte) && check_rest(tail),
        None => true,
    }
}

/// Identificador CSS validado: `[-_a-zA-Z0-9]`, sem começar por dígito nem por `--`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CssIdent<'a>(&'a str);

impl<'a> CssIdent<'a> {
    /// Valida e constrói. `const`: a checagem acontece em compilação quando usada em constante.
    pub const fn new(raw: &'a str) -> Result<Self, IdentError> {
        match raw.as_bytes().split_first() {
            None => Err(IdentError::Empty),
            Some((first, tail)) => {
                if *first == b'-' {
                    return match tail.split_first() {
                        Some((second, _)) if *second == b'-' => Err(IdentError::ReservedPrefix),
                        _ => Err(IdentError::InvalidStart),
                    };
                }
                if !valid_start(*first) {
                    return Err(IdentError::InvalidStart);
                }
                if !check_rest(tail) {
                    return Err(IdentError::InvalidChar);
                }
                Ok(Self(raw))
            }
        }
    }

    /// Construtor interno para literais da própria biblioteca, já validados pela spec.
    pub(crate) const fn unchecked(raw: &'a str) -> Self {
        Self(raw)
    }

    /// Texto validado, sem prefixo.
    pub const fn as_str(&self) -> &'a str {
        self.0
    }
}

impl fmt::Display for CssIdent<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

macro_rules! ident_newtype {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(CssIdent<'static>);

        impl $name {
            /// Valida o nome e constrói o valor.
            pub const fn new(raw: &'static str) -> Result<Self, IdentError> {
                match CssIdent::new(raw) {
                    Ok(id) => Ok(Self(id)),
                    Err(err) => Err(err),
                }
            }

            /// Nome validado, sem prefixo.
            pub const fn as_str(&self) -> &'static str {
                self.0.as_str()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

ident_newtype!(Class, "Classe de componente: identificador CSS validado.");
ident_newtype!(
    TokenName,
    "Nome de custom property, sem o prefixo `--auy-`."
);

impl TokenName {
    /// Construtor interno para nomes de tokens da spec, validados pelo gerador.
    pub(crate) const fn unchecked(raw: &'static str) -> Self {
        Self(CssIdent::unchecked(raw))
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::{Class, CssIdent, TokenName, check_rest};
    use crate::IdentError;

    #[test]
    fn accepts_spec_grammar() {
        for raw in ["a", "_card", "card-2", "Card", "x1_y-z"] {
            let Ok(id) = CssIdent::new(raw) else {
                panic!("deveria aceitar {raw}");
            };
            assert_eq!(id.as_str(), raw);
        }
        assert!(check_rest(b"-_09Az"));
    }

    #[test]
    fn rejects_injection_shapes() {
        assert_eq!(CssIdent::new(""), Err(IdentError::Empty));
        assert_eq!(CssIdent::new("1card"), Err(IdentError::InvalidStart));
        assert_eq!(CssIdent::new("--evil"), Err(IdentError::ReservedPrefix));
        assert_eq!(CssIdent::new("-evil"), Err(IdentError::InvalidStart));
        assert_eq!(
            CssIdent::new("card;color:red"),
            Err(IdentError::InvalidChar)
        );
        assert_eq!(CssIdent::new("card{"), Err(IdentError::InvalidChar));
        assert_eq!(CssIdent::new("card ext"), Err(IdentError::InvalidChar));
        assert_eq!(Class::new("a(b)"), Err(IdentError::InvalidChar));
        assert_eq!(TokenName::new("--x"), Err(IdentError::ReservedPrefix));
    }

    #[test]
    fn ident_is_const() {
        const OK: CssIdent<'static> = match CssIdent::new("tokens") {
            Ok(id) => id,
            Err(_) => panic!("literal válido"),
        };
        assert_eq!(OK.as_str(), "tokens");
    }
}
