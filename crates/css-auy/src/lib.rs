//! CSS como artefato: declarações construídas por tipos, saída canônica byte a byte e
//! acessibilidade emitida por construção.
//!
//! O crate não faz I/O, não lê ambiente, não conhece locale e não aceita CSS cru no caminho
//! normal. Ele recebe valores já decididos e devolve dados determinísticos. As garantias moram
//! em camadas distintas, da mais barata para a mais cara:
//!
//! - **tipo** — [`CssIdent`], [`LayerId`], [`Length`], [`TextPair`]; o que não
//!   compila não precisa ser revisado;
//! - **folha** — `StyleSheet` e o emissor canônico;
//! - **documento** — `audit` sobre a folha e o markup do consumidor;
//! - **pintura** — `sniff` no navegador; nada disso vira tipo.
//!
//! ```
//! use css_auy::{CssIdent, LayerId, LayerOrder};
//!
//! let ident = CssIdent::new("card").expect("identificador válido");
//! assert_eq!(ident.as_str(), "card");
//! let order = LayerOrder::default();
//! assert_eq!(order.manifest(), "@layer tokens, reset, base, components, state, utilities, a11y, print;\n");
//! assert!(order.contains(LayerId::A11Y));
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs, unreachable_pub)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

#[cfg(test)]
extern crate std;

// Faz `::css_auy::…` resolver dentro do próprio crate (a expansão das macros usa caminho absoluto).
extern crate self as css_auy;

#[cfg(feature = "audit")]
pub mod audit;

pub mod color;
#[cfg(feature = "document")]
pub mod composition;
#[cfg(feature = "document")]
pub mod document;
pub mod element;

mod class_token;
mod error;
pub mod expr;
pub mod ident;
pub mod layer;
pub mod length;
pub mod semantic;
pub mod sheet;
pub mod spec;
pub mod token;
pub mod value;

#[cfg(feature = "tailwind")]
pub mod tw;

mod static_sheet;

#[cfg(feature = "audit")]
pub use audit::{AuditError, AuditErrorKind, AuditFinding, AuditPolicy, AuditReport, RuleId, Span};

pub use color::{Color, ContrastError, FontSize, TextPair, Weight};
#[cfg(feature = "document")]
pub use composition::{Composition, CompositionError};
#[cfg(feature = "document")]
pub use document::{
    DocumentContext, DocumentError, DocumentErrorKind, DocumentFinding, DocumentReport,
    RuleId as DocumentRuleId,
};
pub use element::Element;
pub use error::{IdentError, LayerOrderError, StructuredError};
pub use expr::{CalcValue, Expr};
pub use ident::{Class, CssIdent, TokenName};
pub use layer::{LayerId, LayerOrder};
pub use length::{Ch, Dvh, Em, Fr, Len, Length, Pct, Rem, Unit};
pub use sheet::{
    CalcExpr, CalcProperty, Css, Decl, Finding, RenderError, Selector, SheetRule, StyleSheet,
};

pub use token::{Initial, Syntax, Token, TokenError, Var};

pub use class_token::ClassToken;
#[cfg(feature = "tailwind")]
pub use css_auy_macros::tw;
#[cfg(feature = "tailwind")]
pub use tw::TwClass;

#[cfg(feature = "macros")]
pub use css_auy_macros::{classes, css, css_static, palette};
pub use semantic::{
    Alternative, Nature, OPERATIONS, Operation, PROJECTORS, ProjectionKind, SemanticError,
    SemanticNode, Status, find_operation, project,
};
pub use static_sheet::StaticSheet;
pub use value::{
    AlignItems, Display, Duration, FlexWrap, JustifyContent, Ratio, Scalar, State, TextAlign,
    TypeScale, WhiteSpace,
};
