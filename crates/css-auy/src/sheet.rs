//! Folha tipada e emissor canônico. A saída segue a ordem exata de
//! [`docs/design/04-determinismo.md`](https://github.com/st-all-one/css-auy/blob/main/docs/design/04-determinismo.md):
//! declaração de camadas, `@property` por nome, baseline `a11y`, regras por camada.

use core::fmt;
use core::fmt::Write as _;

use crate::alloc::{
    collections::BTreeMap, collections::BTreeSet, format, string::String, vec::Vec,
};
use crate::color::{TextPair, Weight};
use crate::element::Element;
use crate::expr::Expr;
use crate::ident::{Class, TokenName};
use crate::layer::{LayerId, LayerOrder};
use crate::length::{Ch, Dvh, Em, Len, Length, Pct};
use crate::spec;
use crate::token::{Syntax, Token, Var};
use crate::value::{
    AlignItems, Display, Duration, FlexWrap, JustifyContent, Ratio, State, TextAlign, TypeScale,
    WhiteSpace, render_duration, render_length,
};

/// CSS canônico. Não é construível a partir de `String` fora do emissor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Css(String);

impl Css {
    /// Conteúdo CSS.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    #[cfg_attr(
        not(feature = "document"),
        allow(
            dead_code,
            reason = "usado apenas pela composição sob a feature document"
        )
    )]
    /// Construtor interno para emissão canônica já montada (composição de folhas).
    pub(crate) fn from_canonical(raw: String) -> Self {
        Self(raw)
    }
}
impl fmt::Display for Css {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Erro de montagem ou emissão da folha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderError {
    /// Regra em camada fora da ordem declarada.
    LayerNotInOrder(LayerId),
    /// Seletor não permitido na camada.
    SelectorNotAllowed(LayerId, Selector),
    /// Propriedade não permitida na camada.
    PropertyNotAllowed(LayerId, &'static str),
    /// Token referenciado sem registro.
    TokenNotRegistered(TokenName),
    /// Token de `color` que não é o primeiro plano do par de contraste.
    TextPairTokenMismatch {
        /// Nome do token referenciado por `color`.
        name: TokenName,
    },
    /// `syntax` do token não corresponde à declaração que o referencia.
    TokenSyntaxMismatch {
        /// Nome do token referenciado.
        name: TokenName,
        /// `syntax` exigida pela declaração.
        expected: Syntax,
        /// `syntax` registrada no token.
        found: Syntax,
    },
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LayerNotInOrder(layer) => write!(f, "camada fora da ordem: {layer}"),
            Self::SelectorNotAllowed(layer, selector) => {
                write!(f, "seletor `{selector}` não é permitido em `{layer}`")
            }
            Self::PropertyNotAllowed(layer, property) => {
                write!(f, "propriedade `{property}` não é permitida em `{layer}`")
            }
            Self::TokenNotRegistered(name) => write!(f, "token sem @property: {name}"),
            Self::TextPairTokenMismatch { name } => {
                write!(f, "token `{name}` não é o primeiro plano do TextPair")
            }
            Self::TokenSyntaxMismatch {
                name,
                expected,
                found,
            } => write!(
                f,
                "token `{name}` espera {}, encontrado {}",
                expected.as_str(),
                found.as_str()
            ),
        }
    }
}

impl core::error::Error for RenderError {}

/// Seletor simples: classe, classe com estado ou elemento. Não há id, descendente, `:has` ou `*`
/// construível pelo consumidor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selector {
    /// Seletor de elemento, em `reset`/`base`.
    Element(Element),
    /// Seletor de classe.
    Class(Class),
    /// Classe com estado.
    ClassState(Class, State),
}

impl Selector {
    /// Seletor de elemento.
    pub const fn element(element: Element) -> Self {
        Self::Element(element)
    }

    /// Seletor de classe.
    pub const fn class(class: Class) -> Self {
        Self::Class(class)
    }

    /// Aplica um estado a uma classe. Elementos não aceitam estado.
    pub const fn state(self, state: State) -> Option<Self> {
        match self {
            Self::Class(class) => Some(Self::ClassState(class, state)),
            Self::ClassState(_, _) | Self::Element(_) => None,
        }
    }

    /// Texto canônico do seletor.
    pub fn render(&self) -> String {
        match self {
            Self::Element(element) => String::from(element.as_str()),
            Self::Class(class) => format!(".{}", class.as_str()),
            Self::ClassState(class, state) => format!(".{}{}", class.as_str(), state.as_str()),
        }
    }
}

impl fmt::Display for Selector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render())
    }
}

/// Propriedades de comprimento aceitas por [`StyleSheet::calc_rule`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcProperty {
    /// `gap`.
    Gap,
    /// `padding-block`.
    PaddingBlock,
    /// `padding-inline`.
    PaddingInline,
    /// `margin-inline`.
    MarginInline,
    /// `margin-block`.
    MarginBlock,
    /// `inline-size`.
    InlineSize,
    /// `block-size`.
    BlockSize,
    /// `min-inline-size`.
    MinInlineSize,
    /// `max-inline-size`.
    MaxInlineSize,
    /// `border-width`.
    BorderWidth,
    /// `border-radius`.
    BorderRadius,
}

impl CalcProperty {
    /// Nome canônico da propriedade.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gap => "gap",
            Self::PaddingBlock => "padding-block",
            Self::PaddingInline => "padding-inline",
            Self::MarginInline => "margin-inline",
            Self::MarginBlock => "margin-block",
            Self::InlineSize => "inline-size",
            Self::BlockSize => "block-size",
            Self::MinInlineSize => "min-inline-size",
            Self::MaxInlineSize => "max-inline-size",
            Self::BorderWidth => "border-width",
            Self::BorderRadius => "border-radius",
        }
    }
}

/// AST de `calc` com a unidade no tipo, convertida de [`Expr`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcExpr {
    /// Expressão em `rem`.
    Rem(Expr<Len>),
    /// Expressão em `em`.
    Em(Expr<Length<Em>>),
    /// Expressão em `ch`.
    Ch(Expr<Length<Ch>>),
    /// Expressão em porcentagem.
    Pct(Expr<Length<Pct>>),
    /// Expressão em `dvh`.
    Dvh(Expr<Length<Dvh>>),
}

impl CalcExpr {
    /// Serialização canônica da AST, produzida por [`Expr::render`].
    #[must_use]
    pub fn render(&self) -> String {
        match self {
            Self::Rem(expr) => expr.render(),
            Self::Em(expr) => expr.render(),
            Self::Ch(expr) => expr.render(),
            Self::Pct(expr) => expr.render(),
            Self::Dvh(expr) => expr.render(),
        }
    }

    fn collect_tokens(&self, out: &mut BTreeSet<TokenName>) {
        match self {
            Self::Rem(expr) => expr.collect_tokens(out),
            Self::Em(expr) => expr.collect_tokens(out),
            Self::Ch(expr) => expr.collect_tokens(out),
            Self::Pct(expr) => expr.collect_tokens(out),
            Self::Dvh(expr) => expr.collect_tokens(out),
        }
    }
}

macro_rules! calc_expr_from {
    ($($variant:ident($unit:ty)),+ $(,)?) => {
        $(
            impl From<Expr<$unit>> for CalcExpr {
                fn from(expr: Expr<$unit>) -> Self {
                    Self::$variant(expr.normalize())
                }
            }
        )+
    };
}

calc_expr_from!(
    Rem(Len),
    Em(Length<Em>),
    Ch(Length<Ch>),
    Pct(Length<Pct>),
    Dvh(Length<Dvh>)
);

/// Declaração tipada. A tabela da spec decide o tipo do valor e as camadas onde ele aparece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decl {
    /// `background: var(…)`.
    Background(Var),
    /// `color: var(…)`, com par de contraste provado.
    Color(TextPair, Var),
    /// `border-color: var(…)`.
    BorderColor(Var),
    /// `border-width`.
    BorderWidth(Len),
    /// `border-radius`.
    BorderRadius(Len),
    /// `padding-inline`.
    PaddingInline(Len),
    /// `padding-block`.
    PaddingBlock(Len),
    /// `margin-inline`.
    MarginInline(Len),
    /// `margin-block`.
    MarginBlock(Len),
    /// `gap`.
    Gap(Len),
    /// `inline-size`.
    InlineSize(Len),
    /// `block-size`.
    BlockSize(Len),
    /// `min-inline-size`.
    MinInlineSize(Len),
    /// `min-block-size`.
    MinBlockSize(Len),
    /// `max-inline-size`.
    MaxInlineSize(Len),
    /// `font-size`, por token de escala.
    FontSize(TypeScale),
    /// `font-weight`.
    FontWeight(Weight),
    /// `line-height`.
    LineHeight(Ratio),
    /// `text-align`.
    TextAlign(TextAlign),
    /// `display`.
    Display(Display),
    /// `align-items`.
    AlignItems(AlignItems),
    /// `justify-content`.
    JustifyContent(JustifyContent),
    /// `flex-wrap`.
    FlexWrap(FlexWrap),
    /// `opacity`.
    Opacity(Ratio),
    /// `transition-duration`.
    TransitionDuration(Duration),
    /// `white-space`.
    WhiteSpace(WhiteSpace),
}

macro_rules! decl_constructors {
    ($($method:ident($ty:ty) => $variant:ident),+ $(,)?) => {
        impl Decl {
            $(
                #[doc = concat!("Declaração `", stringify!($variant), "`.")]
                pub const fn $method(value: $ty) -> Self {
                    Self::$variant(value)
                }
            )+
        }
    };
}

decl_constructors! {
    background(Var) => Background,
    border_color(Var) => BorderColor,
    border_width(Len) => BorderWidth,
    border_radius(Len) => BorderRadius,
    padding_inline(Len) => PaddingInline,
    padding_block(Len) => PaddingBlock,
    margin_inline(Len) => MarginInline,
    margin_block(Len) => MarginBlock,
    gap(Len) => Gap,
    inline_size(Len) => InlineSize,
    block_size(Len) => BlockSize,
    min_inline_size(Len) => MinInlineSize,
    min_block_size(Len) => MinBlockSize,
    max_inline_size(Len) => MaxInlineSize,
    font_size(TypeScale) => FontSize,
    font_weight(Weight) => FontWeight,
    line_height(Ratio) => LineHeight,
    text_align(TextAlign) => TextAlign,
    display(Display) => Display,
    align_items(AlignItems) => AlignItems,
    justify_content(JustifyContent) => JustifyContent,
    flex_wrap(FlexWrap) => FlexWrap,
    opacity(Ratio) => Opacity,
    transition_duration(Duration) => TransitionDuration,
    white_space(WhiteSpace) => WhiteSpace,
}

impl Decl {
    /// `color` com par de contraste provado e token do primeiro plano.
    pub const fn color(pair: TextPair, var: Var) -> Self {
        Self::Color(pair, var)
    }
}

impl Decl {
    /// Nome da propriedade na spec.
    pub fn property(&self) -> &'static str {
        match self {
            Self::Background(_) => "background",
            Self::Color(_, _) => "color",
            Self::BorderColor(_) => "border-color",
            Self::BorderWidth(_) => "border-width",
            Self::BorderRadius(_) => "border-radius",
            Self::PaddingInline(_) => "padding-inline",
            Self::PaddingBlock(_) => "padding-block",
            Self::MarginInline(_) => "margin-inline",
            Self::MarginBlock(_) => "margin-block",
            Self::Gap(_) => "gap",
            Self::InlineSize(_) => "inline-size",
            Self::BlockSize(_) => "block-size",
            Self::MinInlineSize(_) => "min-inline-size",
            Self::MinBlockSize(_) => "min-block-size",
            Self::MaxInlineSize(_) => "max-inline-size",
            Self::FontSize(_) => "font-size",
            Self::FontWeight(_) => "font-weight",
            Self::LineHeight(_) => "line-height",
            Self::TextAlign(_) => "text-align",
            Self::Display(_) => "display",
            Self::AlignItems(_) => "align-items",
            Self::JustifyContent(_) => "justify-content",
            Self::FlexWrap(_) => "flex-wrap",
            Self::Opacity(_) => "opacity",
            Self::TransitionDuration(_) => "transition-duration",
            Self::WhiteSpace(_) => "white-space",
        }
    }

    /// Referência de token usada pela declaração, se houver.
    pub fn var(&self) -> Option<Var> {
        match self {
            Self::Background(var) | Self::BorderColor(var) | Self::Color(_, var) => Some(*var),
            Self::FontSize(scale) => Some(Var::new(token_name(scale.token_name()))),
            _ => None,
        }
    }

    /// Serialização canônica do valor.
    pub fn render_value(&self) -> String {
        match self {
            Self::Background(var) | Self::BorderColor(var) | Self::Color(_, var) => var.render(),
            Self::BorderWidth(value)
            | Self::BorderRadius(value)
            | Self::PaddingInline(value)
            | Self::PaddingBlock(value)
            | Self::MarginInline(value)
            | Self::MarginBlock(value)
            | Self::Gap(value)
            | Self::InlineSize(value)
            | Self::BlockSize(value)
            | Self::MinInlineSize(value)
            | Self::MinBlockSize(value)
            | Self::MaxInlineSize(value) => render_length(*value, false),
            Self::FontSize(scale) => Var::new(token_name(scale.token_name())).render(),
            Self::FontWeight(value) => format!("{}", value.value()),
            Self::LineHeight(value) | Self::Opacity(value) => {
                render_hundredths_u32(value.hundredths_value())
            }
            Self::TextAlign(value) => String::from(value.as_str()),
            Self::Display(value) => String::from(value.as_str()),
            Self::AlignItems(value) => String::from(value.as_str()),
            Self::JustifyContent(value) => String::from(value.as_str()),
            Self::FlexWrap(value) => String::from(value.as_str()),
            Self::TransitionDuration(value) => render_duration(*value),
            Self::WhiteSpace(value) => String::from(value.as_str()),
        }
    }
}

fn render_hundredths_u32(value: u32) -> String {
    crate::value::render_hundredths(i32::try_from(value).unwrap_or(i32::MAX), "", true)
}

fn token_name(raw: &'static str) -> TokenName {
    // Nomes da spec são literais validados por `tools/validate_css_spec.py`.
    TokenName::unchecked(raw)
}

#[derive(Debug, Clone)]
enum RuleKind {
    Declarations(Vec<Decl>),
    Calc {
        property: CalcProperty,
        expr: CalcExpr,
        tokens: Vec<TokenName>,
    },
}

#[derive(Debug, Clone)]
struct Rule {
    layer: LayerId,
    selector: Selector,
    kind: RuleKind,
}

impl Rule {
    fn declarations(&self) -> &[Decl] {
        match &self.kind {
            RuleKind::Declarations(declarations) => declarations,
            RuleKind::Calc { .. } => &[],
        }
    }
}

/// Visão imutável de uma regra registrada, para auditoria de documento (D23).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SheetRule<'a> {
    layer: LayerId,
    selector: Selector,
    declarations: &'a [Decl],
}

impl SheetRule<'_> {
    /// Camada da regra.
    pub const fn layer(&self) -> LayerId {
        self.layer
    }

    /// Seletor da regra.
    pub const fn selector(&self) -> Selector {
        self.selector
    }

    /// Declarações na ordem de registro.
    pub const fn declarations(&self) -> &[Decl] {
        self.declarations
    }
}

/// Achado de auditoria estrutural da folha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Id estável da regra.
    pub id: &'static str,
    /// Mensagem de uma linha.
    pub message: String,
}

impl Finding {
    /// Constrói um achado.
    pub fn new(id: &'static str, message: impl Into<String>) -> Self {
        Self {
            id,
            message: message.into(),
        }
    }
}

/// Folha tipada. `new()` já contém a baseline `a11y` e os tokens que ela referencia.
#[derive(Debug, Clone)]
pub struct StyleSheet {
    order: LayerOrder,
    tokens: BTreeMap<TokenName, Token>,
    used: BTreeSet<TokenName>,
    rules: Vec<Rule>,
}

impl Default for StyleSheet {
    fn default() -> Self {
        Self::new()
    }
}

impl StyleSheet {
    /// Folha com ordem padrão, baseline `a11y` e tokens reservados.
    pub fn new() -> Self {
        let mut tokens = BTreeMap::new();
        let used = baseline_tokens();
        for row in spec::TOKENS {
            if let Ok(token) = Token::from_spec(row) {
                tokens.insert(token.name(), token);
            }
        }
        Self {
            order: LayerOrder::default(),
            tokens,
            used,
            rules: Vec::new(),
        }
    }

    /// Usa uma ordem de camadas explícita.
    pub fn with_order(order: LayerOrder) -> Self {
        let mut sheet = Self::new();
        sheet.order = order;
        sheet
    }

    /// Registra uma custom property.
    pub fn token(mut self, token: Token) -> Self {
        self.tokens.insert(token.name(), token);
        self
    }

    /// Registra várias custom properties.
    pub fn palette(mut self, tokens: impl IntoIterator<Item = Token>) -> Self {
        for token in tokens {
            self.tokens.insert(token.name(), token);
        }
        self
    }

    /// Emite todos os tokens registrados, mesmo os não referenciados.
    pub fn palette_all(mut self) -> Self {
        for name in self.tokens.keys().copied() {
            self.used.insert(name);
        }
        self
    }

    /// Emite um token específico.
    pub fn with_token(mut self, name: TokenName) -> Self {
        self.used.insert(name);
        self
    }

    /// Adiciona uma regra, validando camada, seletor, escopo da propriedade e tokens.
    pub fn rule(
        mut self,
        layer: LayerId,
        selector: Selector,
        declarations: impl IntoIterator<Item = Decl>,
    ) -> Result<Self, RenderError> {
        if !self.order.contains(layer) {
            return Err(RenderError::LayerNotInOrder(layer));
        }
        if !selector_allowed(layer, selector) {
            return Err(RenderError::SelectorNotAllowed(layer, selector));
        }
        let declarations: Vec<Decl> = declarations.into_iter().collect();
        for decl in &declarations {
            let property = decl.property();
            if !property_allowed(property, layer.as_str()) {
                return Err(RenderError::PropertyNotAllowed(layer, property));
            }
            if let Some(var) = decl.var() {
                self.used.insert(var.name());
            }
        }
        self.rules.push(Rule {
            layer,
            selector,
            kind: RuleKind::Declarations(declarations),
        });
        Ok(self)
    }

    /// Adiciona uma regra de comprimento cujo valor é uma AST `calc` tipada.
    pub fn calc_rule(
        mut self,
        layer: LayerId,
        selector: Selector,
        property: CalcProperty,
        expr: impl Into<CalcExpr>,
    ) -> Result<Self, RenderError> {
        if !self.order.contains(layer) {
            return Err(RenderError::LayerNotInOrder(layer));
        }
        if !selector_allowed(layer, selector) {
            return Err(RenderError::SelectorNotAllowed(layer, selector));
        }
        if !property_allowed(property.as_str(), layer.as_str()) {
            return Err(RenderError::PropertyNotAllowed(layer, property.as_str()));
        }
        let expr = expr.into();
        let mut names = BTreeSet::new();
        expr.collect_tokens(&mut names);
        self.used.extend(names.iter().copied());
        self.rules.push(Rule {
            layer,
            selector,
            kind: RuleKind::Calc {
                property,
                expr,
                tokens: names.into_iter().collect(),
            },
        });
        Ok(self)
    }

    /// Regras de declaração registradas, na ordem de registro. A baseline `a11y` e as regras
    /// `calc_rule` não aparecem aqui: a baseline é emitida pelo crate e `calc` não é uma `Decl`.
    pub fn rules(&self) -> impl Iterator<Item = SheetRule<'_>> {
        self.rules.iter().filter_map(|rule| {
            let RuleKind::Declarations(declarations) = &rule.kind else {
                return None;
            };
            Some(SheetRule {
                layer: rule.layer,
                selector: rule.selector,
                declarations,
            })
        })
    }

    /// Camada e seletor de toda regra registrada, inclusive `calc_rule`.
    ///
    /// Auditorias que só precisam saber que uma classe tem regra devem usar este iterador:
    /// [`Self::rules`] expõe apenas regras com [`Decl`], porque uma regra `calc` não é uma `Decl`.
    pub fn rule_heads(&self) -> impl Iterator<Item = (LayerId, Selector)> + '_ {
        self.rules.iter().map(|rule| (rule.layer, rule.selector))
    }

    /// Token registrado sob um nome validado, para auditoria de documento (D23).
    pub fn get_token(&self, name: TokenName) -> Option<&Token> {
        self.tokens.get(&name)
    }

    fn validate_syntax(&self, name: TokenName, expected: Syntax) -> Result<(), RenderError> {
        let Some(token) = self.tokens.get(&name) else {
            return Err(RenderError::TokenNotRegistered(name));
        };
        let found = token.syntax();
        if found == expected {
            Ok(())
        } else {
            Err(RenderError::TokenSyntaxMismatch {
                name,
                expected,
                found,
            })
        }
    }

    fn validate_text_pair(&self, pair: TextPair, var: Var) -> Result<(), RenderError> {
        let name = var.name();
        let Some(token) = self.tokens.get(&name) else {
            return Err(RenderError::TokenNotRegistered(name));
        };
        if token.syntax() != Syntax::Color || token.initial_color() != Some(pair.foreground()) {
            return Err(RenderError::TextPairTokenMismatch { name });
        }
        Ok(())
    }

    fn validate_rule(&self, rule: &Rule) -> Result<(), RenderError> {
        match &rule.kind {
            RuleKind::Declarations(declarations) => {
                for decl in declarations {
                    self.validate_declaration(decl)?;
                }
            }
            RuleKind::Calc { tokens, .. } => {
                for name in tokens {
                    self.validate_syntax(*name, Syntax::Length)?;
                }
            }
        }
        Ok(())
    }

    fn validate_declaration(&self, decl: &Decl) -> Result<(), RenderError> {
        if let Decl::Color(pair, var) = decl {
            return self.validate_text_pair(*pair, *var);
        }
        if let Some(expected) = expected_syntax(decl.property())
            && let Some(var) = decl.var()
        {
            self.validate_syntax(var.name(), expected)?;
        }
        Ok(())
    }

    /// Emite CSS com a declaração global de camadas.
    pub fn render(&self) -> Result<Css, RenderError> {
        self.render_inner(true)
    }

    /// Emite só as regras, para composição com uma declaração global externa (D34).
    pub fn render_without_layer_declaration(&self) -> Result<Css, RenderError> {
        self.render_inner(false)
    }

    fn render_inner(&self, manifest: bool) -> Result<Css, RenderError> {
        let mut out = String::new();
        if manifest {
            out.push_str(&self.order.manifest());
        }
        for name in &self.used {
            let Some(token) = self.tokens.get(name) else {
                return Err(RenderError::TokenNotRegistered(*name));
            };
            out.push_str(&token.render());
        }
        for rule in &self.rules {
            self.validate_rule(rule)?;
        }
        for layer in self.order.layers() {
            if *layer == LayerId::A11Y {
                for rule in spec::A11Y_RULES {
                    Self::render_baseline_rule(&mut out, rule);
                }
            }
            let mut written = false;
            for rule in self.rules.iter().filter(|rule| rule.layer == *layer) {
                if !written && *layer == LayerId::PRINT {
                    out.push_str("@media print {\n");
                }
                written = true;
                out.push_str(&renderer_rule(
                    rule,
                    if *layer == LayerId::PRINT { 2 } else { 0 },
                ));
            }
            if written && *layer == LayerId::PRINT {
                out.push_str("}\n");
            }
        }
        Ok(Css(out))
    }

    fn render_baseline_rule(out: &mut String, rule: &spec::A11yRule) {
        let nested = !rule.media.is_empty();
        if nested {
            writeln!(out, "@media ({}) {{", rule.media).unwrap_or(());
        }
        let indent = if nested { 2 } else { 0 };
        let selector_pad = " ".repeat(indent);
        let decl_pad = " ".repeat(indent.saturating_add(2));
        writeln!(out, "{selector_pad}{} {{", rule.selector).unwrap_or(());
        for (property, value) in rule.declarations {
            writeln!(out, "{decl_pad}{property}: {value};").unwrap_or(());
        }
        writeln!(out, "{selector_pad}}}").unwrap_or(());
        if nested {
            out.push_str("}\n");
        }
    }

    /// Auditoria estrutural, sempre disponível e determinística.
    pub fn audit(&self) -> Vec<Finding> {
        let mut findings = Vec::new();
        for name in &self.used {
            if !self.tokens.contains_key(name) {
                findings.push(Finding::new(
                    "token_untyped",
                    format!("token sem @property: {name}"),
                ));
            }
        }
        for name in self.tokens.keys() {
            if !self.used.contains(name) {
                findings.push(Finding::new(
                    "token_unused",
                    format!("token não usado: {name}"),
                ));
            }
        }
        for rule in &self.rules {
            for decl in rule.declarations() {
                let property = decl.property();
                if !property_allowed(property, rule.layer.as_str()) {
                    findings.push(Finding::new(
                        "layer_rule_mismatch",
                        format!("{property} fora do escopo de {}", rule.layer),
                    ));
                }
                if property == "color" && !matches!(decl, Decl::Color(_, _)) {
                    findings.push(Finding::new(
                        "component_without_text_pair",
                        format!("cor sem TextPair em {}", rule.selector),
                    ));
                }
                if property.starts_with("--") && rule.layer != LayerId::TOKENS {
                    findings.push(Finding::new(
                        "custom_property_outside_tokens",
                        format!("custom property fora de tokens em {}", rule.layer),
                    ));
                }
            }
            if rule.layer == LayerId::STATE
                && let Selector::Class(class) | Selector::ClassState(class, _) = rule.selector
            {
                let has_base = self.rules.iter().any(|base| {
                    base.layer == LayerId::BASE
                        && matches!(base.selector, Selector::Class(found) if found == class)
                });
                if !has_base {
                    findings.push(Finding::new(
                        "state_without_base",
                        format!("estado sem regra base: {}", rule.selector),
                    ));
                }
            }
        }
        findings
    }
}

fn expected_syntax(property: &str) -> Option<Syntax> {
    match property {
        "background" | "border-color" | "color" => Some(Syntax::Color),
        "border-width" | "border-radius" | "padding-inline" | "padding-block" | "margin-inline"
        | "margin-block" | "gap" | "inline-size" | "block-size" | "min-inline-size"
        | "min-block-size" | "max-inline-size" | "max-block-size" | "font-size" => {
            Some(Syntax::Length)
        }
        _ => None,
    }
}

fn renderer_rule(rule: &Rule, indent: usize) -> String {
    let selector_pad = " ".repeat(indent);
    let decl_pad = " ".repeat(indent.saturating_add(2));
    let mut out = format!("{selector_pad}{} {{\n", rule.selector.render());
    match &rule.kind {
        RuleKind::Declarations(declarations) => {
            for decl in declarations {
                writeln!(
                    out,
                    "{decl_pad}{}: {};",
                    decl.property(),
                    decl.render_value()
                )
                .unwrap_or(());
            }
        }
        RuleKind::Calc { property, expr, .. } => {
            writeln!(out, "{decl_pad}{}: {};", property.as_str(), expr.render()).unwrap_or(());
        }
    }
    writeln!(out, "{selector_pad}}}").unwrap_or(());
    out
}

fn property_allowed(property: &str, layer: &str) -> bool {
    spec::PROPERTIES
        .iter()
        .any(|row| row.name == property && row.scopes.contains(&layer))
}

fn selector_allowed(layer: LayerId, selector: Selector) -> bool {
    match layer {
        LayerId::RESET | LayerId::BASE | LayerId::PRINT => true,
        LayerId::COMPONENTS | LayerId::STATE | LayerId::UTILITIES => {
            matches!(selector, Selector::Class(_) | Selector::ClassState(_, _))
        }
        _ => false,
    }
}

fn baseline_tokens() -> BTreeSet<TokenName> {
    let mut used = BTreeSet::new();
    for rule in spec::A11Y_RULES {
        for (_, value) in rule.declarations {
            collect_reference(value, &mut used);
        }
    }
    used
}

fn collect_reference(value: &'static str, used: &mut BTreeSet<TokenName>) {
    for piece in value.split("var(--auy-").skip(1) {
        let Some((name, _)) = piece.split_once(')') else {
            continue;
        };
        if let Ok(name) = TokenName::new(name) {
            used.insert(name);
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::vec::Vec;

    use super::{CalcProperty, Decl, Expr, RenderError, Selector, StyleSheet};
    use crate::color::{Color, FontSize, TextPair, Weight};
    use crate::element::Element;
    use crate::ident::{Class, TokenName};
    use crate::layer::{LayerId, LayerOrder};
    use crate::length::Len;
    use crate::token::{Initial, Syntax, Token, Var};
    use crate::value::{Duration, TypeScale};

    fn pair() -> TextPair {
        let Ok(pair) = TextPair::new(Color::grey(0), Color::grey(255)) else {
            panic!("preto sobre branco é AAA")
        };
        pair
    }

    fn brand() -> Token {
        let Ok(name) = TokenName::new("brand") else {
            panic!("nome válido")
        };
        Token::new(
            name,
            Syntax::Color,
            true,
            Initial::color(Color::new(85, 90, 200)),
        )
    }

    fn brand_var() -> Var {
        let Ok(name) = TokenName::new("brand") else {
            panic!("nome válido")
        };
        Var::new(name)
    }

    #[test]
    fn baseline_is_always_present() {
        let Ok(css) = StyleSheet::new().render() else {
            panic!("folha padrão deve renderizar")
        };
        let text = css.as_str();
        assert!(text.starts_with(
            "@layer tokens, reset, base, components, state, utilities, a11y, print;\n"
        ));
        assert!(text.contains("@property --auy-focus-ring {"));
        assert!(text.contains(":focus-visible {"));
        assert!(text.contains("@media (prefers-reduced-motion: reduce) {"));
        assert!(text.ends_with("}\n"));
    }

    #[test]
    fn rules_keep_registration_order_inside_layer() {
        let Ok(card) = Class::new("card") else {
            panic!("classe válida")
        };
        let Ok(other) = Class::new("other") else {
            panic!("classe válida")
        };
        let first_rule = match StyleSheet::new().token(brand()).rule(
            LayerId::COMPONENTS,
            Selector::class(card),
            [Decl::background(brand_var())],
        ) {
            Ok(sheet) => sheet,
            Err(error) => panic!("regra válida: {error}"),
        };
        let sheet = match first_rule.rule(
            LayerId::COMPONENTS,
            Selector::class(other),
            [Decl::transition_duration(Duration::millis(150))],
        ) {
            Ok(sheet) => sheet,
            Err(error) => panic!("regra válida: {error}"),
        };
        let Ok(css) = sheet.render() else {
            panic!("render")
        };
        let text = css.as_str();
        let card = text.find(".card {").unwrap_or(0);
        let other = text.find(".other {").unwrap_or(0);
        assert!(card < other);
    }

    #[test]
    fn properties_and_selectors_are_scope_checked() {
        let Ok(card) = Class::new("card") else {
            panic!("classe válida")
        };
        let bad = StyleSheet::new().rule(
            LayerId::TOKENS,
            Selector::class(card),
            [Decl::background(brand_var())],
        );
        assert!(matches!(bad, Err(RenderError::SelectorNotAllowed(..))));
        let good = StyleSheet::new().rule(
            LayerId::BASE,
            Selector::element(Element::Body),
            [Decl::font_size(TypeScale::Body)],
        );
        assert!(good.is_ok());
    }

    #[test]
    fn audit_finds_unused_token_and_state_without_base() {
        let Ok(card) = Class::new("card") else {
            panic!("classe válida")
        };
        let Some(hover) = Selector::class(card).state(crate::value::State::Hover) else {
            panic!("classe aceita estado")
        };
        let sheet = match StyleSheet::new().token(brand()).rule(
            LayerId::STATE,
            hover,
            [Decl::opacity(crate::value::Ratio::hundredths(80))],
        ) {
            Ok(sheet) => sheet,
            Err(error) => panic!("regra válida: {error}"),
        };
        let ids: Vec<&str> = sheet.audit().iter().map(|finding| finding.id).collect();
        assert!(ids.contains(&"token_unused"));
        assert!(ids.contains(&"state_without_base"));
    }

    #[test]
    fn css_has_no_string_constructor() {
        let Ok(css) = StyleSheet::new().render() else {
            panic!("render")
        };
        assert_ne!(css.as_str(), "");
        let _values = (pair(), FontSize::centipx(2400), Weight::Bold, Len::rem(100));
    }

    #[test]
    fn baseline_follows_custom_layer_order() {
        let Ok(order) = LayerOrder::new([LayerId::TOKENS, LayerId::PRINT, LayerId::A11Y]) else {
            panic!("ordem válida")
        };
        let sheet = match StyleSheet::with_order(order).rule(
            LayerId::PRINT,
            Selector::element(Element::Body),
            [Decl::padding_inline(Len::rem(100))],
        ) {
            Ok(sheet) => sheet,
            Err(error) => panic!("regra de impressão válida: {error}"),
        };
        let Ok(css) = sheet.render() else {
            panic!("render")
        };
        let text = css.as_str();
        let print = text.find("@media print {").unwrap_or(0);
        let focus = text.find(":focus-visible {").unwrap_or(0);
        assert!(
            print < focus,
            "print deve vir antes de a11y na ordem declarada"
        );
    }

    #[test]
    fn color_requires_token_to_be_pair_foreground() {
        let Ok(name) = TokenName::new("ink") else {
            panic!("nome válido");
        };
        let sheet = match StyleSheet::new()
            .token(Token::new(
                name,
                Syntax::Color,
                true,
                Initial::color(Color::grey(250)),
            ))
            .rule(
                LayerId::BASE,
                Selector::element(Element::Body),
                [Decl::color(pair(), Var::new(name))],
            ) {
            Ok(sheet) => sheet,
            Err(error) => panic!("regra válida: {error}"),
        };
        assert_eq!(
            sheet.render().err(),
            Some(RenderError::TextPairTokenMismatch { name })
        );
    }

    #[test]
    fn audit_still_reports_unregistered_tokens() {
        let Ok(name) = TokenName::new("ink") else {
            panic!("nome válido");
        };
        let sheet = StyleSheet::new().with_token(name);
        assert!(
            sheet
                .audit()
                .iter()
                .any(|finding| finding.id == "token_untyped")
        );
    }

    #[test]
    fn token_syntax_is_checked_at_render() {
        let Ok(background) = TokenName::new("surface") else {
            panic!("nome válido");
        };
        let background_sheet = match StyleSheet::new()
            .token(Token::new(
                background,
                Syntax::Length,
                true,
                Initial::length(Len::rem(100)),
            ))
            .rule(
                LayerId::BASE,
                Selector::element(Element::Body),
                [Decl::background(Var::new(background))],
            ) {
            Ok(sheet) => sheet,
            Err(error) => panic!("regra válida: {error}"),
        };
        assert_eq!(
            background_sheet.render().err(),
            Some(RenderError::TokenSyntaxMismatch {
                name: background,
                expected: Syntax::Color,
                found: Syntax::Length,
            })
        );

        let Ok(font) = TokenName::new("font-body") else {
            panic!("nome válido");
        };
        let font_sheet = match StyleSheet::new()
            .token(Token::new(
                font,
                Syntax::Color,
                true,
                Initial::color(Color::grey(0)),
            ))
            .rule(
                LayerId::BASE,
                Selector::element(Element::Body),
                [Decl::font_size(TypeScale::Body)],
            ) {
            Ok(sheet) => sheet,
            Err(error) => panic!("regra válida: {error}"),
        };
        assert_eq!(
            font_sheet.render().err(),
            Some(RenderError::TokenSyntaxMismatch {
                name: font,
                expected: Syntax::Length,
                found: Syntax::Color,
            })
        );
    }

    #[test]
    fn calc_rule_registers_tokens_and_keeps_registration_order() {
        let Ok(name) = TokenName::new("space") else {
            panic!("nome válido");
        };
        let expression: Expr<Len> = Expr::add(Expr::value(Len::rem(50)), Expr::var(Var::new(name)));
        let with_token = StyleSheet::new().token(Token::new(
            name,
            Syntax::Length,
            false,
            Initial::length(Len::rem(100)),
        ));
        let Ok(display) = with_token.rule(
            LayerId::BASE,
            Selector::element(Element::Body),
            [Decl::display(crate::value::Display::None)],
        ) else {
            panic!("regra inicial válida");
        };
        let Ok(calc) = display.calc_rule(
            LayerId::BASE,
            Selector::element(Element::Body),
            CalcProperty::PaddingInline,
            expression,
        ) else {
            panic!("regra calc válida");
        };
        let sheet = match calc.rule(
            LayerId::BASE,
            Selector::element(Element::Body),
            [Decl::white_space(crate::value::WhiteSpace::PreWrap)],
        ) {
            Ok(sheet) => sheet,
            Err(error) => panic!("regra final válida: {error}"),
        };
        let css = match sheet.render() {
            Ok(css) => css,
            Err(error) => panic!("render: {error}"),
        };
        let text = css.as_str();
        assert!(text.contains("@property --auy-space {"));
        assert!(
            text.contains("padding-inline: calc(0.5rem + var(--auy-space));\n"),
            "saída inesperada: {text}"
        );
        let display = text.find("display: none;").unwrap_or(0);
        let calc = text.find("padding-inline:").unwrap_or(0);
        let white_space = text.find("white-space:").unwrap_or(0);
        assert!(display < calc && calc < white_space);
    }

    #[test]
    fn calc_rule_rejects_non_length_tokens() {
        let Ok(name) = TokenName::new("space") else {
            panic!("nome válido");
        };
        let sheet = match StyleSheet::new()
            .token(Token::new(
                name,
                Syntax::Color,
                false,
                Initial::color(Color::grey(0)),
            ))
            .calc_rule(
                LayerId::BASE,
                Selector::element(Element::Body),
                CalcProperty::Gap,
                Expr::<Len>::var(Var::new(name)),
            ) {
            Ok(sheet) => sheet,
            Err(error) => panic!("regra válida: {error}"),
        };
        assert_eq!(
            sheet.render().err(),
            Some(RenderError::TokenSyntaxMismatch {
                name,
                expected: Syntax::Length,
                found: Syntax::Color,
            })
        );
    }
}
