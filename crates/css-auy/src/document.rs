//! Auditoria folha × documento (M5). Implementada sob a feature `document`.
//!
//! As sete regras são as de `docs/design/05-acessibilidade.md` §4.3. Cada achado nasce de uma
//! declaração tipada da folha e da estrutura do documento — nunca de uma medição de pintura.
//! Achados de regras sem classe na folha vêm primeiro, na ordem de registro; os demais seguem a
//! pré-ordem do documento e, no mesmo nó, a ordem fixa de [`RuleId::ALL`].
//!
//! [`RcDom`] não guarda offsets de origem. As posições são 1-based e decididas por uma varredura
//! monotônica do markup original: quando a busca não encontra a tag, a posição é `1:1`.

use core::fmt;
use core::fmt::Write as _;

use crate::alloc::{
    collections::BTreeMap, collections::BTreeSet, format, string::String, string::ToString,
    vec::Vec,
};
use crate::audit::{AuditPolicy, POLICY_VERSION};
use crate::sheet::{Decl, Selector, StyleSheet};
use crate::token::{Token, Var};
use crate::value::{Display, State};

use html5ever::tendril::TendrilSink;
use html5ever::{ParseOpts, parse_document};
use markup5ever_rcdom::{Handle, NodeData, RcDom};

/// Limiar declarado de alvo mínimo: `150` centésimos de `rem` = `24px` (WCAG 2.5.8).
pub const MIN_TARGET_CENTIREM: i32 = 150;

/// Identificador estável de uma regra de auditoria folha × documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleId {
    /// Classe no documento sem regra correspondente na folha.
    ClassWithoutRule,
    /// Regra de classe na folha sem uso no documento.
    RuleWithoutClass,
    /// `table` com classe que troca `display` por `grid`/`flex`.
    TableLayoutBroken,
    /// `ul`/`ol` com classe que remove a caixa da lista; `list-style` em CSS externo é `audit::file`.
    ListSemanticsLost,
    /// Elemento focável sem indicador `:focus-visible` próprio ou ancestral.
    FocusableWithoutIndicator,
    /// Par de texto cuja cor declarada difere do fundo declarado no ancestral.
    TextPairConflict,
    /// Elemento interativo com alvo declarado abaixo do mínimo.
    TargetBelowMin,
}

impl RuleId {
    /// Todas as regras, na ordem fixa e estável da saída.
    pub const ALL: [Self; 7] = [
        Self::ClassWithoutRule,
        Self::RuleWithoutClass,
        Self::TableLayoutBroken,
        Self::ListSemanticsLost,
        Self::FocusableWithoutIndicator,
        Self::TextPairConflict,
        Self::TargetBelowMin,
    ];

    /// Id estável usado em JSON e em relatórios.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ClassWithoutRule => "class_without_rule",
            Self::RuleWithoutClass => "rule_without_class",
            Self::TableLayoutBroken => "table_layout_broken",
            Self::ListSemanticsLost => "list_semantics_lost",
            Self::FocusableWithoutIndicator => "focusable_without_indicator",
            Self::TextPairConflict => "text_pair_conflict",
            Self::TargetBelowMin => "target_below_min",
        }
    }

    /// Mensagem genérica de uma linha para a regra.
    pub const fn message(self) -> &'static str {
        match self {
            Self::ClassWithoutRule => "class used in document has no rule in the sheet",
            Self::RuleWithoutClass => "sheet class is not used in the document",
            Self::TableLayoutBroken => "table display cannot be grid or flex",
            Self::ListSemanticsLost => "list box is removed by display: none",
            Self::FocusableWithoutIndicator => "focusable element has no :focus-visible indicator",
            Self::TextPairConflict => "text pair conflicts with the declared ancestor background",
            Self::TargetBelowMin => "interactive target is declared below the 24px minimum",
        }
    }
}

/// Achado determinístico de [`audit()`], com posição 1-based no markup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentFinding {
    /// Regra violada.
    pub rule: RuleId,
    /// Mensagem curta e estável de uma linha.
    pub message: String,
    /// Linha 1-based, quando decidível; `1` no fallback.
    pub line: u32,
    /// Coluna 1-based, quando decidível; `1` no fallback.
    pub column: u32,
}

/// Causa da rejeição de um contexto de documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentErrorKind {
    /// Versão da política não reconhecida.
    UnsupportedPolicyVersion,
    /// Markup maior que `max_input`.
    InputTooLarge,
    /// Markup com mais tokens que `max_tokens`.
    TokenLimit,
    /// Profundidade de elementos maior que `max_depth`.
    DepthLimit,
}

impl DocumentErrorKind {
    /// Texto estável do erro.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnsupportedPolicyVersion => "unsupported audit policy version",
            Self::InputTooLarge => "input exceeds max_input",
            Self::TokenLimit => "input exceeds max_tokens",
            Self::DepthLimit => "element depth exceeds max_depth",
        }
    }
}

/// Erro de limite com posição 1-based; nunca resulta de `panic`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentError {
    /// Causa da rejeição.
    pub kind: DocumentErrorKind,
    /// Linha 1-based do problema.
    pub line: u32,
    /// Coluna 1-based do problema.
    pub column: u32,
}

impl fmt::Display for DocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}:{}", self.kind.as_str(), self.line, self.column)
    }
}

impl core::error::Error for DocumentError {}

/// Resultado determinístico de [`audit()`], com JSON escrito à mão.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocumentReport {
    findings: Vec<DocumentFinding>,
    errors: Vec<DocumentError>,
}

impl DocumentReport {
    /// Achados na ordem descrita no módulo.
    pub fn findings(&self) -> &[DocumentFinding] {
        &self.findings
    }

    /// Erros de política do contexto, se houver.
    pub fn errors(&self) -> &[DocumentError] {
        &self.errors
    }

    /// JSON determinístico: `{"findings":[...],"errors":[...]}`.
    pub fn to_json(&self) -> String {
        let mut out = String::from("{\"findings\":[");
        for (index, finding) in self.findings.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str("{\"rule\":");
            escape_json(&mut out, finding.rule.as_str());
            out.push_str(",\"line\":");
            out.push_str(&finding.line.to_string());
            out.push_str(",\"column\":");
            out.push_str(&finding.column.to_string());
            out.push_str(",\"message\":");
            escape_json(&mut out, &finding.message);
            out.push('}');
        }
        out.push_str("],\"errors\":[");
        for (index, error) in self.errors.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str("{\"kind\":");
            escape_json(&mut out, error.kind.as_str());
            out.push_str(",\"line\":");
            out.push_str(&error.line.to_string());
            out.push_str(",\"column\":");
            out.push_str(&error.column.to_string());
            out.push('}');
        }
        out.push_str("]}");
        out
    }
}

/// Contexto de documento: snapshot imutável do markup, posições e classes Tailwind conhecidas.
#[derive(Debug, Clone)]
pub struct DocumentContext {
    markup: String,
    lower: String,
    nodes: Vec<NodeSnapshot>,
    known_tailwind: BTreeSet<String>,
    prefix: Option<&'static str>,
    error: Option<DocumentError>,
}

impl DocumentContext {
    /// Parseia o markup com a política padrão. Limites são guardados como erro, não `panic`.
    #[must_use]
    pub fn new(markup: &str) -> Self {
        match Self::build(markup, &AuditPolicy::default()) {
            Ok(context) => context,
            Err(error) => Self {
                markup: String::from(markup),
                lower: String::new(),
                nodes: Vec::new(),
                known_tailwind: BTreeSet::new(),
                prefix: None,
                error: Some(error),
            },
        }
    }

    /// Parseia o markup com uma política explícita, propagando o erro de limite.
    pub fn try_new(markup: &str, policy: &AuditPolicy) -> Result<Self, DocumentError> {
        Self::build(markup, policy)
    }

    /// Aprende classes Tailwind dos seletores de um `tw.css` já compilado.
    #[must_use]
    pub fn tailwind(mut self, css: &str) -> Self {
        for class in tailwind_classes(css) {
            self.known_tailwind.insert(class);
        }
        self
    }

    /// Trata classes com este prefixo de namespace como Tailwind conhecido.
    #[must_use]
    pub fn tailwind_prefix(mut self, prefix: &'static str) -> Self {
        self.prefix = Some(prefix);
        self
    }

    /// `true` se a classe é conhecida do `tw.css` ou do prefixo informado.
    fn is_known_tailwind(&self, token: &str) -> bool {
        let lower = token.to_ascii_lowercase();
        if self.known_tailwind.contains(&lower) {
            return true;
        }
        self.prefix.is_some_and(|prefix| {
            let lower_prefix = prefix.to_ascii_lowercase();
            if lower_prefix.ends_with('-') {
                return lower.starts_with(&lower_prefix);
            }
            lower.strip_prefix(&lower_prefix).is_some_and(|rest| {
                rest.is_empty()
                    || rest.starts_with('-')
                    || rest.starts_with(':')
                    || rest.starts_with('/')
            })
        })
    }

    fn build(markup: &str, policy: &AuditPolicy) -> Result<Self, DocumentError> {
        if policy.version != POLICY_VERSION {
            return Err(DocumentError {
                kind: DocumentErrorKind::UnsupportedPolicyVersion,
                line: 1,
                column: 1,
            });
        }
        if markup.len() > policy.max_input {
            return Err(DocumentError {
                kind: DocumentErrorKind::InputTooLarge,
                line: 1,
                column: 1,
            });
        }
        let tokens = u32::try_from(markup.split_whitespace().count()).unwrap_or(u32::MAX);
        if tokens > policy.max_tokens {
            return Err(DocumentError {
                kind: DocumentErrorKind::TokenLimit,
                line: 1,
                column: 1,
            });
        }
        let dom = parse_document(RcDom::default(), ParseOpts::default()).one(markup);
        let lower = markup.to_ascii_lowercase();
        let nodes = collect(&dom.document, &lower, markup);
        if let Some(deep) = nodes.iter().find(|node| node.depth > policy.max_depth) {
            return Err(DocumentError {
                kind: DocumentErrorKind::DepthLimit,
                line: deep.line,
                column: deep.column,
            });
        }
        Ok(Self {
            markup: String::from(markup),
            lower,
            nodes,
            known_tailwind: BTreeSet::new(),
            prefix: None,
            error: None,
        })
    }
}

/// Elemento visitado na pré-ordem, com o mínimo de atributos que as regras precisam.
#[derive(Debug, Clone)]
struct NodeSnapshot {
    tag: String,
    classes: Vec<String>,
    href: bool,
    tabindex: bool,
    parent: Option<usize>,
    depth: u32,
    start: usize,
    tag_end: usize,
    located: bool,
    line: u32,
    column: u32,
}

impl NodeSnapshot {
    fn focusable(&self) -> bool {
        match self.tag.as_str() {
            "button" | "input" | "select" | "textarea" | "summary" => true,
            "a" => self.href,
            _ => self.tabindex,
        }
    }
}

/// Declarações agregadas de uma classe, na ordem de registro da folha.
#[derive(Debug, Default)]
struct ClassInfo {
    declarations: Vec<Decl>,
    focus_indicator: bool,
}

/// Audita a folha contra o documento, devolvendo achados determinísticos.
#[must_use]
pub fn audit(sheet: &StyleSheet, context: &DocumentContext) -> DocumentReport {
    let Some(error) = context.error else {
        return audit_document(sheet, context);
    };
    DocumentReport {
        findings: Vec::new(),
        errors: Vec::from([error]),
    }
}

fn audit_document(sheet: &StyleSheet, context: &DocumentContext) -> DocumentReport {
    let mut classes: BTreeMap<&str, ClassInfo> = BTreeMap::new();
    let mut sheet_order: Vec<&str> = Vec::new();
    for (_, selector) in sheet.rule_heads() {
        let class = match selector {
            Selector::Class(class) | Selector::ClassState(class, _) => class,
            Selector::Element(_) => continue,
        };
        let name = class.as_str();
        if !classes.contains_key(name) {
            sheet_order.push(name);
        }
        classes.entry(name).or_default();
    }
    for rule in sheet.rules() {
        let (class, focus) = match rule.selector() {
            Selector::Class(class) => (class, false),
            Selector::ClassState(class, state) => (class, state == State::FocusVisible),
            Selector::Element(_) => continue,
        };
        let info = classes.entry(class.as_str()).or_default();
        info.declarations
            .extend(rule.declarations().iter().copied());
        if focus && has_focus_indicator(rule.declarations()) {
            info.focus_indicator = true;
        }
    }

    let mut used: BTreeSet<&str> = BTreeSet::new();
    for node in &context.nodes {
        for token in &node.classes {
            used.insert(token.as_str());
        }
    }

    let mut findings = Vec::new();
    for name in sheet_order {
        if !used.contains(name) {
            let message = format!("sheet class `.{name}` is not used in the document");
            findings.push(DocumentFinding {
                rule: RuleId::RuleWithoutClass,
                message,
                line: 1,
                column: 1,
            });
        }
    }

    for node in &context.nodes {
        for rule in RuleId::ALL {
            match rule {
                RuleId::ClassWithoutRule => {
                    check_class_without_rule(node, context, &classes, &mut findings);
                }
                RuleId::RuleWithoutClass => {}
                RuleId::TableLayoutBroken => {
                    check_table(node, &classes, &mut findings);
                }
                RuleId::ListSemanticsLost => {
                    check_list(node, &classes, &mut findings);
                }
                RuleId::FocusableWithoutIndicator => {
                    check_focus(node, &context.nodes, &classes, &mut findings);
                }
                RuleId::TextPairConflict => {
                    check_text_pair(node, &context.nodes, &classes, sheet, &mut findings);
                }
                RuleId::TargetBelowMin => {
                    check_target(node, &classes, &mut findings);
                }
            }
        }
    }
    DocumentReport {
        findings,
        errors: Vec::new(),
    }
}

fn check_class_without_rule(
    node: &NodeSnapshot,
    context: &DocumentContext,
    classes: &BTreeMap<&str, ClassInfo>,
    findings: &mut Vec<DocumentFinding>,
) {
    for token in &node.classes {
        if classes.contains_key(token.as_str()) || context.is_known_tailwind(token) {
            continue;
        }
        let (line, column) = class_position(context, node, token);
        findings.push(DocumentFinding {
            rule: RuleId::ClassWithoutRule,
            message: format!("class `.{token}` has no rule in the sheet"),
            line,
            column,
        });
    }
}

fn check_table(
    node: &NodeSnapshot,
    classes: &BTreeMap<&str, ClassInfo>,
    findings: &mut Vec<DocumentFinding>,
) {
    if node.tag != "table" {
        return;
    }
    let broken = node.classes.iter().any(|token| {
        classes.get(token.as_str()).is_some_and(|info| {
            info.declarations
                .iter()
                .any(|decl| matches!(decl, Decl::Display(Display::Grid | Display::Flex)))
        })
    });
    if broken {
        findings.push(DocumentFinding {
            rule: RuleId::TableLayoutBroken,
            message: String::from(RuleId::TableLayoutBroken.message()),
            line: node.line,
            column: node.column,
        });
    }
}

fn check_list(
    node: &NodeSnapshot,
    classes: &BTreeMap<&str, ClassInfo>,
    findings: &mut Vec<DocumentFinding>,
) {
    if node.tag != "ul" && node.tag != "ol" {
        return;
    }
    let lost = node.classes.iter().any(|token| {
        classes.get(token.as_str()).is_some_and(|info| {
            info.declarations
                .iter()
                .any(|decl| matches!(decl, Decl::Display(Display::None)))
        })
    });
    if lost {
        findings.push(DocumentFinding {
            rule: RuleId::ListSemanticsLost,
            message: String::from(RuleId::ListSemanticsLost.message()),
            line: node.line,
            column: node.column,
        });
    }
}

fn check_focus(
    node: &NodeSnapshot,
    nodes: &[NodeSnapshot],
    classes: &BTreeMap<&str, ClassInfo>,
    findings: &mut Vec<DocumentFinding>,
) {
    if !node.focusable() {
        return;
    }
    let own = node.classes.iter().any(|token| {
        classes
            .get(token.as_str())
            .is_some_and(|info| info.focus_indicator)
    });
    if !own && !ancestors_have_focus(nodes, node.parent, classes) {
        findings.push(DocumentFinding {
            rule: RuleId::FocusableWithoutIndicator,
            message: String::from(RuleId::FocusableWithoutIndicator.message()),
            line: node.line,
            column: node.column,
        });
    }
}

fn check_text_pair(
    node: &NodeSnapshot,
    nodes: &[NodeSnapshot],
    classes: &BTreeMap<&str, ClassInfo>,
    sheet: &StyleSheet,
    findings: &mut Vec<DocumentFinding>,
) {
    let Some((background_var, background_color)) = nearest_background(nodes, node.parent, classes)
        .and_then(|var| {
            sheet
                .get_token(var.name())
                .and_then(Token::initial_color)
                .map(|color| (var, color))
        })
    else {
        return;
    };
    for token in &node.classes {
        let Some(info) = classes.get(token.as_str()) else {
            continue;
        };
        for decl in &info.declarations {
            if let Decl::Color(pair, _) = decl
                && pair.background() != background_color
            {
                findings.push(DocumentFinding {
                    rule: RuleId::TextPairConflict,
                    message: format!(
                        "class `.{token}` text pair background differs from ancestor `{}`",
                        background_var.name().as_str()
                    ),
                    line: node.line,
                    column: node.column,
                });
            }
        }
    }
}

fn check_target(
    node: &NodeSnapshot,
    classes: &BTreeMap<&str, ClassInfo>,
    findings: &mut Vec<DocumentFinding>,
) {
    if !node.focusable() {
        return;
    }
    for token in &node.classes {
        let Some(info) = classes.get(token.as_str()) else {
            continue;
        };
        for decl in &info.declarations {
            let below = match decl {
                Decl::MinInlineSize(len) | Decl::MinBlockSize(len) => {
                    len.hundredths() < MIN_TARGET_CENTIREM
                }
                _ => false,
            };
            if below {
                findings.push(DocumentFinding {
                    rule: RuleId::TargetBelowMin,
                    message: format!("class `.{token}` declares a target below 24px"),
                    line: node.line,
                    column: node.column,
                });
            }
        }
    }
}

fn has_focus_indicator(declarations: &[Decl]) -> bool {
    declarations.iter().any(|decl| {
        matches!(
            decl,
            Decl::Background(_)
                | Decl::BorderColor(_)
                | Decl::BorderWidth(_)
                | Decl::Color(_, _)
                | Decl::Opacity(_)
        ) || matches!(decl, Decl::Display(display) if *display != Display::None)
    })
}

/// Percorre ancestrais com limite de saltos: um documento hostil não gera loop infinito.
fn ancestors(
    nodes: &[NodeSnapshot],
    mut parent: Option<usize>,
) -> impl Iterator<Item = &NodeSnapshot> {
    let mut hops = 0usize;
    core::iter::from_fn(move || {
        if hops >= nodes.len() {
            return None;
        }
        let index = parent?;
        let node = nodes.get(index)?;
        parent = node.parent;
        hops = hops.saturating_add(1);
        Some(node)
    })
}

fn ancestors_have_focus(
    nodes: &[NodeSnapshot],
    parent: Option<usize>,
    classes: &BTreeMap<&str, ClassInfo>,
) -> bool {
    ancestors(nodes, parent).any(|ancestor| {
        ancestor.classes.iter().any(|token| {
            classes
                .get(token.as_str())
                .is_some_and(|info| info.focus_indicator)
        })
    })
}

fn nearest_background(
    nodes: &[NodeSnapshot],
    parent: Option<usize>,
    classes: &BTreeMap<&str, ClassInfo>,
) -> Option<Var> {
    for ancestor in ancestors(nodes, parent) {
        for token in &ancestor.classes {
            let Some(info) = classes.get(token.as_str()) else {
                continue;
            };
            for decl in &info.declarations {
                if let Decl::Background(var) = decl {
                    return Some(*var);
                }
            }
        }
    }
    None
}

/// Pré-ordem iterativa: pilha explícita, sem recursão sobre markup arbitrário.
type Frame = (Handle, Option<usize>, u32);

fn collect(document: &Handle, lower: &str, markup: &str) -> Vec<NodeSnapshot> {
    let mut nodes = Vec::new();
    let mut stack: Vec<Frame> = Vec::new();
    stack.push((document.clone(), None, 0));
    let mut cursor = 0usize;
    while let Some((handle, parent, depth)) = stack.pop() {
        let NodeData::Element { name, attrs, .. } = &handle.data else {
            push_children(&mut stack, &handle, parent, depth);
            continue;
        };
        let tag = name.local.as_ref().to_string();
        let borrowed = attrs.borrow();
        let attributes: Vec<(String, String)> = borrowed
            .iter()
            .map(|attr| (attr.name.local.as_ref().to_string(), attr.value.to_string()))
            .collect();
        drop(borrowed);
        let classes = attributes
            .iter()
            .find(|(name, _)| name == "class")
            .map(|(_, value)| value.split_whitespace().map(String::from).collect())
            .unwrap_or_default();
        let href = attributes.iter().any(|(name, _)| name == "href");
        let tabindex = attributes.iter().any(|(name, _)| name == "tabindex");
        let (start, tag_end, located) = locate_tag(&tag, lower, &mut cursor);
        let (line, column) = if located {
            line_column(markup, start)
        } else {
            (1, 1)
        };
        nodes.push(NodeSnapshot {
            tag,
            classes,
            href,
            tabindex,
            parent,
            depth,
            start,
            tag_end,
            located,
            line,
            column,
        });
        let index = nodes.len().saturating_sub(1);
        push_children(&mut stack, &handle, Some(index), depth.saturating_add(1));
    }
    nodes
}

fn push_children(stack: &mut Vec<Frame>, handle: &Handle, parent: Option<usize>, depth: u32) {
    let children = handle.children.borrow();
    for child in children.iter().rev() {
        stack.push((child.clone(), parent, depth));
    }
}

fn locate_tag(tag: &str, lower: &str, cursor: &mut usize) -> (usize, usize, bool) {
    let needle = format!("<{tag}");
    let from = lower.get(*cursor..).unwrap_or("");
    let Some(relative) = from.find(&needle) else {
        return (0, 0, false);
    };
    let start = cursor.saturating_add(relative);
    let boundary = start.saturating_add(needle.len());
    let valid = lower
        .as_bytes()
        .get(boundary)
        .is_none_or(|byte| byte.is_ascii_whitespace() || *byte == b'>' || *byte == b'/');
    if !valid {
        return (0, 0, false);
    }
    let end = lower
        .get(start..)
        .and_then(|tail| tail.find('>'))
        .map_or(lower.len(), |relative_end| {
            start.saturating_add(relative_end).saturating_add(1)
        });
    *cursor = end;
    (start, end, true)
}

fn class_position(context: &DocumentContext, node: &NodeSnapshot, token: &str) -> (u32, u32) {
    if !node.located {
        return (1, 1);
    }
    let Some(opening) = context.lower.get(node.start..node.tag_end) else {
        return line_column(&context.markup, node.start);
    };
    let Some(attribute) = opening.find("class=") else {
        return line_column(&context.markup, node.start);
    };
    let value_at = node
        .start
        .saturating_add(attribute)
        .saturating_add("class=".len());
    let Some(after_equal) = context.lower.get(value_at..node.tag_end) else {
        return line_column(&context.markup, node.start);
    };
    let Some(quote) = after_equal.as_bytes().first().copied() else {
        return line_column(&context.markup, node.start);
    };
    if quote != b'"' && quote != b'\'' {
        return line_column(&context.markup, node.start);
    }
    let value_start = value_at.saturating_add(1);
    let Some(value_tail) = context.lower.get(value_start..node.tag_end) else {
        return line_column(&context.markup, node.start);
    };
    let Some(value_len) = value_tail.as_bytes().iter().position(|byte| *byte == quote) else {
        return line_column(&context.markup, node.start);
    };
    let Some(value) = context
        .lower
        .get(value_start..value_start.saturating_add(value_len))
    else {
        return line_column(&context.markup, node.start);
    };
    let needle = token.to_ascii_lowercase();
    let mut from = 0usize;
    while let Some(relative) = value.get(from..).and_then(|tail| tail.find(&needle)) {
        let at = from.saturating_add(relative);
        let before = value.as_bytes().get(at.saturating_sub(1)).copied();
        let after = value
            .as_bytes()
            .get(at.saturating_add(needle.len()))
            .copied();
        let bounded = before.is_none_or(|byte| byte.is_ascii_whitespace())
            && after.is_none_or(|byte| byte.is_ascii_whitespace());
        if bounded {
            return line_column(&context.markup, value_start.saturating_add(at));
        }
        from = at.saturating_add(1);
    }
    line_column(&context.markup, node.start)
}

/// Converte offset de byte em posição 1-based; quando o offset é inválido, devolve `1:1`.
fn line_column(markup: &str, offset: usize) -> (u32, u32) {
    let Some(before) = markup.get(..offset.min(markup.len())) else {
        return (1, 1);
    };
    let line = before
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        .saturating_add(1);
    let column = before
        .rfind('\n')
        .map_or(before.len(), |newline| {
            before.len().saturating_sub(newline.saturating_add(1))
        })
        .saturating_add(1);
    (
        u32::try_from(line).unwrap_or(u32::MAX),
        u32::try_from(column).unwrap_or(u32::MAX),
    )
}

/// Extrai nomes de classes de seletores de um `tw.css`: variantes escapadas (`\:`, `\[`) são
/// convertidas de volta nos caracteres usados no atributo `class` do documento.
fn tailwind_classes(css: &str) -> BTreeSet<String> {
    let mut classes = BTreeSet::new();
    let bytes = css.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes.get(index) != Some(&b'.') {
            index = index.saturating_add(1);
            continue;
        }
        let mut token = String::new();
        let mut cursor = index.saturating_add(1);
        while let Some(&byte) = bytes.get(cursor) {
            if byte == b'\\' {
                if let Some(&escaped) = bytes.get(cursor.saturating_add(1)) {
                    token.push(char::from(escaped));
                    cursor = cursor.saturating_add(2);
                    continue;
                }
                break;
            }
            if byte.is_ascii_alphanumeric()
                || matches!(byte, b'-' | b'_' | b'/' | b'[' | b']' | b'%')
            {
                token.push(char::from(byte));
                cursor = cursor.saturating_add(1);
                continue;
            }
            break;
        }
        if !token.is_empty() {
            classes.insert(token);
        }
        index = cursor.max(index.saturating_add(1));
    }
    classes
}

/// Escapa uma string para JSON, incluindo controles ASCII.
fn escape_json(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if c < '\u{20}' => {
                let _written = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(feature = "document")]
const _: fn(&'static str) -> html_auy::Class = html_auy::Class::new;
#[cfg(all(feature = "document", feature = "tailwind"))]
impl html_auy::ClassToken for crate::tw::TwClass {
    fn as_str(self) -> &'static str {
        Self::as_str(self)
    }
}
