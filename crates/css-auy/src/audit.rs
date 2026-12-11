//! Auditoria de CSS de terceiros (`audit::file`).
//!
//! O subconjunto aceito é declarado: regras com seletor e bloco de declarações,
//! at-rules `@layer`, `@media`, `@import`, `@charset` e `@namespace`, valores com
//! funções e blocos entre parênteses/colchetes. Qualquer outra construção
//! (nesting de regras, `@supports`, `@container`, bloco curly em valor, ...)
//! é erro de parse com `Span`, nunca `panic`.
//!
//! As dez regras daqui são as de `docs/design/05-acessibilidade.md` §4.2.
//! Achados são ordenados por posição no fonte e, na mesma posição, pela ordem
//! fixa do array de regras. A saída não depende de ambiente, relógio ou locale.

use core::fmt;
use core::fmt::{Display, Write as _};

use cssparser::{
    BasicParseError, BasicParseErrorKind, CowRcStr, Delimiter, ParseError, ParseErrorKind, Parser,
    SourceLocation, Token,
};

use crate::alloc::{
    string::{String, ToString},
    vec::Vec,
};

#[cfg(feature = "document")]
pub use crate::document::audit as document;
#[cfg(feature = "document")]
pub use crate::document::{
    DocumentContext, DocumentFinding, DocumentReport, RuleId as DocumentRuleId,
};

/// Versão da política entendida por este auditor.
pub const POLICY_VERSION: u32 = 1;

/// Limites de uma auditoria. Todos os campos são públicos e a política é versionada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuditPolicy {
    /// Versão do formato da política; diferente de [`POLICY_VERSION`] é erro.
    pub version: u32,
    /// Tamanho máximo da entrada, em bytes.
    pub max_input: usize,
    /// Profundidade máxima de blocos aninhados.
    pub max_depth: u32,
    /// Número máximo de tokens, incluindo whitespace e comentários.
    pub max_tokens: u32,
}

impl Default for AuditPolicy {
    fn default() -> Self {
        Self {
            version: POLICY_VERSION,
            max_input: 1024 * 1024,
            max_depth: 64,
            max_tokens: 100_000,
        }
    }
}

/// Posição 1-based (linha e coluna) no fonte auditado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span {
    /// Linha, começando em 1.
    pub line: u32,
    /// Coluna, começando em 1, contada em unidades de código UTF-16 pelo `cssparser`.
    pub column: u32,
}

impl Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.column)
    }
}

/// Identificador estável de uma regra de auditoria de arquivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleId {
    /// `!important` numa declaração.
    NoImportant,
    /// `@import`.
    NoImport,
    /// Declaração fora de `@layer`.
    NoUnlayered,
    /// `@layer` posterior inverte a ordem já declarada.
    NoReverseOrder,
    /// `list-style: none` em `ul`/`ol`.
    NoListStyleNone,
    /// `display: grid`/`flex` em `table`.
    NoTableDisplayOverride,
    /// Remoção de `outline` sem substituto em `:focus-visible`.
    NoOutlineRemovalWithoutFocusVisible,
    /// `transition: all`.
    NoTransitionAll,
    /// Comprimento em `px` fora de `@media print`.
    NoFixedPxOutsidePrint,
    /// `content-visibility` sem `contain-intrinsic-size`.
    NoContentVisibilityWithoutIntrinsicSize,
}

impl RuleId {
    /// Todas as regras, na ordem fixa e estável.
    pub const ALL: [Self; 10] = [
        Self::NoImportant,
        Self::NoImport,
        Self::NoUnlayered,
        Self::NoReverseOrder,
        Self::NoListStyleNone,
        Self::NoTableDisplayOverride,
        Self::NoOutlineRemovalWithoutFocusVisible,
        Self::NoTransitionAll,
        Self::NoFixedPxOutsidePrint,
        Self::NoContentVisibilityWithoutIntrinsicSize,
    ];

    /// Id estável usado em JSON e SARIF.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NoImportant => "no_important",
            Self::NoImport => "no_import",
            Self::NoUnlayered => "no_unlayered",
            Self::NoReverseOrder => "no_reverse_order",
            Self::NoListStyleNone => "no_list_style_none",
            Self::NoTableDisplayOverride => "no_table_display_override",
            Self::NoOutlineRemovalWithoutFocusVisible => "no_outline_removal_without_focus_visible",
            Self::NoTransitionAll => "no_transition_all",
            Self::NoFixedPxOutsidePrint => "no_fixed_px_outside_print",
            Self::NoContentVisibilityWithoutIntrinsicSize => {
                "no_content_visibility_without_intrinsic_size"
            }
        }
    }

    /// Mensagem única e estável de uma linha.
    pub const fn message(self) -> &'static str {
        match self {
            Self::NoImportant => "!important is forbidden; use layer order",
            Self::NoImport => "@import is forbidden",
            Self::NoUnlayered => "declaration must be inside @layer",
            Self::NoReverseOrder => "@layer reorders a previously declared layer",
            Self::NoListStyleNone => "list-style: none removes list semantics on ul/ol",
            Self::NoTableDisplayOverride => "table display cannot be overridden with grid/flex",
            Self::NoOutlineRemovalWithoutFocusVisible => {
                "outline removed without a :focus-visible replacement"
            }
            Self::NoTransitionAll => "transition: all is forbidden",
            Self::NoFixedPxOutsidePrint => "px length is only allowed inside @media print",
            Self::NoContentVisibilityWithoutIntrinsicSize => {
                "content-visibility requires contain-intrinsic-size"
            }
        }
    }

    const fn rank(self) -> usize {
        match self {
            Self::NoImportant => 0,
            Self::NoImport => 1,
            Self::NoUnlayered => 2,
            Self::NoReverseOrder => 3,
            Self::NoListStyleNone => 4,
            Self::NoTableDisplayOverride => 5,
            Self::NoOutlineRemovalWithoutFocusVisible => 6,
            Self::NoTransitionAll => 7,
            Self::NoFixedPxOutsidePrint => 8,
            Self::NoContentVisibilityWithoutIntrinsicSize => 9,
        }
    }
}

/// Um achado estável: regra, posição e mensagem de uma linha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditFinding {
    /// Regra violada.
    pub rule: RuleId,
    /// Onde a violação começa.
    pub span: Span,
    /// Mensagem curta e estável.
    pub message: &'static str,
}

/// Resultado determinístico de [`file()`], com serializadores escritos à mão.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AuditReport {
    findings: Vec<AuditFinding>,
}

impl AuditReport {
    /// Achados em ordem de fonte e, em empate, de regra.
    pub fn findings(&self) -> &[AuditFinding] {
        &self.findings
    }

    /// JSON determinístico: `{"version":1,"findings":[...]}`.
    pub fn to_json(&self) -> String {
        let mut out = String::from("{\"version\":1,\"findings\":[");
        for (index, finding) in self.findings.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str("{\"rule\":");
            escape_json(&mut out, finding.rule.as_str());
            out.push_str(",\"line\":");
            out.push_str(&finding.span.line.to_string());
            out.push_str(",\"column\":");
            out.push_str(&finding.span.column.to_string());
            out.push_str(",\"message\":");
            escape_json(&mut out, finding.message);
            out.push('}');
        }
        out.push_str("]}");
        out
    }

    /// SARIF 2.1.0 determinístico, com as dez regras e os achados nessa ordem.
    pub fn to_sarif(&self) -> String {
        let mut out = String::from(
            "{\"version\":\"2.1.0\",\"$schema\":\"https://json.schemastore.org/sarif-2.1.0.json\",\"runs\":[{\"tool\":{\"driver\":{\"name\":\"css-auy-audit\",\"version\":\"1\",\"rules\":[",
        );
        for (index, rule) in RuleId::ALL.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str("{\"id\":");
            escape_json(&mut out, rule.as_str());
            out.push_str(",\"name\":");
            escape_json(&mut out, rule.as_str());
            out.push_str(",\"shortDescription\":{\"text\":");
            escape_json(&mut out, rule.message());
            out.push_str("}}");
        }
        out.push_str("]}},\"results\":[");
        for (index, finding) in self.findings.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str("{\"ruleId\":");
            escape_json(&mut out, finding.rule.as_str());
            out.push_str(",\"level\":\"error\",\"message\":{\"text\":");
            escape_json(&mut out, finding.message);
            out.push_str("},\"locations\":[{\"physicalLocation\":{\"artifactLocation\":{\"uri\":\"input.css\"},\"region\":{\"startLine\":");
            out.push_str(&finding.span.line.to_string());
            out.push_str(",\"startColumn\":");
            out.push_str(&finding.span.column.to_string());
            out.push_str("}}}]}");
        }
        out.push_str("]}]}");
        out
    }
}

/// Causa de uma rejeição da auditoria.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditErrorKind {
    /// Versão da política não reconhecida.
    UnsupportedPolicyVersion,
    /// Entrada maior que `max_input`.
    InputTooLarge,
    /// Bloco mais profundo que `max_depth`.
    DepthLimit,
    /// Entrada com mais tokens que `max_tokens`.
    TokenLimit,
    /// Construção fora do subconjunto declarado.
    UnsupportedConstruct,
    /// CSS inválido para o parser.
    InvalidSyntax,
}

impl AuditErrorKind {
    const fn as_str(self) -> &'static str {
        match self {
            Self::UnsupportedPolicyVersion => "unsupported audit policy version",
            Self::InputTooLarge => "input exceeds max_input",
            Self::DepthLimit => "nesting exceeds max_depth",
            Self::TokenLimit => "input exceeds max_tokens",
            Self::UnsupportedConstruct => "unsupported CSS construct",
            Self::InvalidSyntax => "invalid CSS syntax",
        }
    }
}

/// Erro com causa e posição; nunca resulta de `panic`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuditError {
    /// Causa da rejeição.
    pub kind: AuditErrorKind,
    /// Posição aproximada do problema.
    pub span: Span,
}

impl Display for AuditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}", self.kind.as_str(), self.span)
    }
}

impl core::error::Error for AuditError {}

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

// ── Representação interna do subconjunto ────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Origin {
    span: Span,
    offset: usize,
}

#[derive(Clone, Debug)]
enum AtomKind {
    Ident(String),
    Dimension(String),
    Delim(char),
    Colon,
    Semicolon,
    Comma,
    WhiteSpace,
    Zero,
    Other,
}

#[derive(Clone, Debug)]
struct Atom {
    kind: AtomKind,
    span: Span,
    offset: usize,
}

impl Atom {
    fn is_ident(&self, name: &str) -> bool {
        matches!(&self.kind, AtomKind::Ident(value) if value.as_str() == name)
    }

    fn is_any_ident(&self) -> bool {
        matches!(self.kind, AtomKind::Ident(_))
    }

    fn is_delim(&self, ch: char) -> bool {
        matches!(self.kind, AtomKind::Delim(value) if value == ch)
    }

    fn is_colon(&self) -> bool {
        matches!(self.kind, AtomKind::Colon)
    }

    fn is_whitespace(&self) -> bool {
        matches!(self.kind, AtomKind::WhiteSpace)
    }
}

fn simple_atom(kind: AtomKind, origin: Origin) -> Atom {
    Atom {
        kind,
        span: origin.span,
        offset: origin.offset,
    }
}

#[derive(Debug)]
struct Decl {
    name: String,
    value: Vec<Atom>,
    origin: Origin,
}

#[derive(Debug)]
struct ParsedRule {
    prelude: Vec<Atom>,
    decls: Vec<Decl>,
    layered: bool,
    print: bool,
}

#[derive(Debug)]
struct InternalFinding {
    rule: RuleId,
    origin: Origin,
}

#[derive(Debug)]
struct Scanner {
    policy: AuditPolicy,
    layers: Vec<String>,
    findings: Vec<InternalFinding>,
    tokens: u64,
    depth: u32,
    print: bool,
    layered: bool,
}

fn audit_error(kind: AuditErrorKind, span: Span) -> AuditError {
    AuditError { kind, span }
}

fn custom(error: AuditError) -> ParseError<AuditError> {
    ParseError {
        kind: ParseErrorKind::Custom(error),
    }
}

fn to_audit(error: ParseError<AuditError>, span: Span) -> AuditError {
    match error.kind {
        ParseErrorKind::Custom(inner) => inner,
        ParseErrorKind::Basic(BasicParseErrorKind::TooManyNestedBlocks) => {
            audit_error(AuditErrorKind::DepthLimit, span)
        }
        ParseErrorKind::Basic(_) => audit_error(AuditErrorKind::InvalidSyntax, span),
    }
}

fn is_eof(error: &BasicParseError) -> bool {
    error.kind == BasicParseErrorKind::EndOfInput
}

fn span_from(location: SourceLocation) -> Span {
    Span {
        line: location.line.saturating_add(1),
        column: location.column,
    }
}

fn here(parser: &Parser<'_>) -> Span {
    span_from(parser.state().source_location())
}

fn origin_here(parser: &Parser<'_>) -> Origin {
    Origin {
        span: here(parser),
        offset: parser.state().position().byte_index(),
    }
}

fn lower(name: &CowRcStr<'_>) -> String {
    name.as_ref().to_ascii_lowercase()
}

fn count_token(scanner: &mut Scanner, span: Span) -> Result<(), AuditError> {
    scanner.tokens = scanner.tokens.saturating_add(1);
    if scanner.tokens > u64::from(scanner.policy.max_tokens) {
        return Err(audit_error(AuditErrorKind::TokenLimit, span));
    }
    Ok(())
}

fn enter_block(scanner: &mut Scanner, origin: Origin) -> Result<(), AuditError> {
    if scanner.depth.saturating_add(1) > scanner.policy.max_depth {
        return Err(audit_error(AuditErrorKind::DepthLimit, origin.span));
    }
    scanner.depth = scanner.depth.saturating_add(1);
    Ok(())
}

fn leave_block(scanner: &mut Scanner) {
    scanner.depth = scanner.depth.saturating_sub(1);
}

fn push_finding(scanner: &mut Scanner, rule: RuleId, origin: Origin) {
    scanner.findings.push(InternalFinding { rule, origin });
}

/// Varre CSS de terceiros sob a política informada.
///
/// Erros de limite e de parse devolvem `AuditError` com posição; nenhuma
/// construção do subconjunto causa `panic`.
pub fn file(css: &str, policy: &AuditPolicy) -> Result<AuditReport, AuditError> {
    let first = Span { line: 1, column: 1 };
    if policy.version != POLICY_VERSION {
        return Err(audit_error(AuditErrorKind::UnsupportedPolicyVersion, first));
    }
    if css.len() > policy.max_input {
        return Err(audit_error(AuditErrorKind::InputTooLarge, first));
    }

    let mut parser = Parser::new(css);
    // O limite do cssparser é só rede de segurança; a política é verificada antes.
    parser.set_nested_block_limit(255);
    let mut scanner = Scanner {
        policy: *policy,
        layers: Vec::new(),
        findings: Vec::new(),
        tokens: 0,
        depth: 0,
        print: false,
        layered: false,
    };
    let mut rules = Vec::new();
    parse_sheet(&mut parser, &mut scanner, &mut rules)?;
    analyze(&rules, &mut scanner);
    scanner
        .findings
        .sort_by_key(|finding| (finding.origin.offset, finding.rule.rank()));
    Ok(AuditReport {
        findings: scanner
            .findings
            .into_iter()
            .map(|finding| AuditFinding {
                rule: finding.rule,
                span: finding.origin.span,
                message: finding.rule.message(),
            })
            .collect(),
    })
}

// ── Parser do subconjunto ───────────────────────────────────────────────────

/// Lê uma lista de regras até o fim do parser delimitado atual.
fn parse_sheet(
    parser: &mut Parser<'_>,
    scanner: &mut Scanner,
    rules: &mut Vec<ParsedRule>,
) -> Result<(), AuditError> {
    loop {
        parser.skip_whitespace();
        let state = parser.state();
        let origin = origin_here(parser);
        match parser.next() {
            Err(error) if is_eof(&error) => return Ok(()),
            Err(_) => return Err(audit_error(AuditErrorKind::InvalidSyntax, origin.span)),
            Ok(Token::AtKeyword(name)) => {
                let name = lower(name);
                parse_at_rule(parser, scanner, rules, &name, origin)?;
            }
            Ok(_) => {
                parser.reset(&state);
                parse_qualified_rule(parser, scanner, rules, origin)?;
            }
        }
    }
}

fn read_block(
    parser: &mut Parser<'_>,
    scanner: &mut Scanner,
    atoms: &mut Vec<Atom>,
    origin: Origin,
) -> Result<(), AuditError> {
    enter_block(scanner, origin)?;
    atoms.push(Atom {
        kind: AtomKind::Other,
        span: origin.span,
        offset: origin.offset,
    });
    let result = parser
        .parse_nested_block(|nested| read_atoms(nested, scanner, atoms).map_err(custom))
        .map_err(|error| to_audit(error, origin.span));
    leave_block(scanner);
    result
}

/// Lê tokens hasta o delimitador do parser atual, achatando funções e blocos.
fn read_atoms(
    parser: &mut Parser<'_>,
    scanner: &mut Scanner,
    atoms: &mut Vec<Atom>,
) -> Result<(), AuditError> {
    loop {
        let origin = origin_here(parser);
        let token = match parser.next_including_whitespace_and_comments() {
            Ok(token) => token.clone(),
            Err(error) if is_eof(&error) => return Ok(()),
            Err(_) => return Err(audit_error(AuditErrorKind::InvalidSyntax, origin.span)),
        };
        count_token(scanner, origin.span)?;
        match token {
            Token::CurlyBracketBlock | Token::AtKeyword(_) => {
                return Err(audit_error(
                    AuditErrorKind::UnsupportedConstruct,
                    origin.span,
                ));
            }
            Token::Function(_) | Token::ParenthesisBlock | Token::SquareBracketBlock => {
                read_block(parser, scanner, atoms, origin)?;
            }
            Token::Comment(_) => {}
            Token::WhiteSpace(_) => atoms.push(simple_atom(AtomKind::WhiteSpace, origin)),
            Token::Ident(name) => atoms.push(simple_atom(AtomKind::Ident(lower(&name)), origin)),
            Token::Dimension {
                unit, int_value, ..
            } => atoms.push(simple_atom(
                if int_value == Some(0) {
                    AtomKind::Zero
                } else {
                    AtomKind::Dimension(lower(&unit))
                },
                origin,
            )),
            Token::Number { int_value, .. } => atoms.push(simple_atom(
                if int_value == Some(0) {
                    AtomKind::Zero
                } else {
                    AtomKind::Other
                },
                origin,
            )),
            Token::Delim(ch) => atoms.push(simple_atom(AtomKind::Delim(ch), origin)),
            Token::Colon => atoms.push(simple_atom(AtomKind::Colon, origin)),
            Token::Semicolon => atoms.push(simple_atom(AtomKind::Semicolon, origin)),
            Token::Comma => atoms.push(simple_atom(AtomKind::Comma, origin)),
            Token::Percentage { .. }
            | Token::QuotedString(_)
            | Token::UnquotedUrl(_)
            | Token::Hash(_)
            | Token::IDHash(_)
            | Token::IncludeMatch
            | Token::DashMatch
            | Token::PrefixMatch
            | Token::SuffixMatch
            | Token::SubstringMatch
            | Token::CDO
            | Token::CDC
            | Token::BadUrl(_)
            | Token::BadString(_)
            | Token::CloseCurlyBracket
            | Token::CloseSquareBracket
            | Token::CloseParenthesis => atoms.push(simple_atom(AtomKind::Other, origin)),
        }
    }
}

fn parse_qualified_rule(
    parser: &mut Parser<'_>,
    scanner: &mut Scanner,
    rules: &mut Vec<ParsedRule>,
    origin: Origin,
) -> Result<(), AuditError> {
    let mut prelude = Vec::new();
    parser
        .parse_until_before(
            Delimiter::CurlyBracketBlock | Delimiter::Semicolon,
            |input| read_atoms(input, scanner, &mut prelude).map_err(custom),
        )
        .map_err(|error| to_audit(error, origin.span))?;

    let block = origin_here(parser);
    match parser.next() {
        Err(error) if is_eof(&error) => Ok(()),
        Err(_) => Err(audit_error(AuditErrorKind::InvalidSyntax, block.span)),
        Ok(Token::Semicolon) => Ok(()),
        Ok(Token::CurlyBracketBlock) => {
            enter_block(scanner, block)?;
            let mut decls = Vec::new();
            let result = parser
                .parse_nested_block(|input| {
                    parse_declarations(input, scanner, &mut decls).map_err(custom)
                })
                .map_err(|error| to_audit(error, block.span));
            leave_block(scanner);
            result?;
            rules.push(ParsedRule {
                prelude,
                decls,
                layered: scanner.layered,
                print: scanner.print,
            });
            Ok(())
        }
        Ok(_) => Err(audit_error(
            AuditErrorKind::UnsupportedConstruct,
            block.span,
        )),
    }
}

fn parse_declarations(
    parser: &mut Parser<'_>,
    scanner: &mut Scanner,
    decls: &mut Vec<Decl>,
) -> Result<(), AuditError> {
    loop {
        parser.skip_whitespace();
        let origin = origin_here(parser);
        match parser.next() {
            Err(error) if is_eof(&error) => return Ok(()),
            Err(_) => return Err(audit_error(AuditErrorKind::InvalidSyntax, origin.span)),
            Ok(Token::Semicolon) => {}
            Ok(Token::Ident(name)) => {
                let name = lower(name);
                let colon = origin_here(parser);
                match parser.next() {
                    Ok(Token::Colon) => {}
                    _ => return Err(audit_error(AuditErrorKind::InvalidSyntax, colon.span)),
                }
                let mut value = Vec::new();
                parser
                    .parse_until_before(Delimiter::Semicolon, |input| {
                        read_atoms(input, scanner, &mut value).map_err(custom)
                    })
                    .map_err(|error| to_audit(error, origin.span))?;
                decls.push(Decl {
                    name,
                    value,
                    origin,
                });
                match parser.next() {
                    Ok(Token::Semicolon) => {}
                    Err(error) if is_eof(&error) => {}
                    Err(_) => return Err(audit_error(AuditErrorKind::InvalidSyntax, origin.span)),
                    Ok(_) => {
                        return Err(audit_error(
                            AuditErrorKind::UnsupportedConstruct,
                            origin.span,
                        ));
                    }
                }
            }
            Ok(_) => {
                return Err(audit_error(
                    AuditErrorKind::UnsupportedConstruct,
                    origin.span,
                ));
            }
        }
    }
}

fn parse_at_rule(
    parser: &mut Parser<'_>,
    scanner: &mut Scanner,
    rules: &mut Vec<ParsedRule>,
    name: &str,
    origin: Origin,
) -> Result<(), AuditError> {
    let mut prelude = Vec::new();
    parser
        .parse_until_before(
            Delimiter::CurlyBracketBlock | Delimiter::Semicolon,
            |input| read_atoms(input, scanner, &mut prelude).map_err(custom),
        )
        .map_err(|error| to_audit(error, origin.span))?;
    if !mentions_print(&prelude) {
        check_px_prelude(&prelude, scanner);
    }

    let block = origin_here(parser);
    match parser.next() {
        Err(error) if is_eof(&error) => statement_at_rule(name, &prelude, scanner, origin),
        Err(_) => Err(audit_error(AuditErrorKind::InvalidSyntax, block.span)),
        Ok(Token::Semicolon) => statement_at_rule(name, &prelude, scanner, origin),
        Ok(Token::CurlyBracketBlock) => {
            let context = match name {
                "layer" => {
                    declare_layers(&prelude, scanner, origin);
                    (scanner.print, true)
                }
                "media" => (scanner.print || mentions_print(&prelude), scanner.layered),
                _ => {
                    return Err(audit_error(
                        AuditErrorKind::UnsupportedConstruct,
                        origin.span,
                    ));
                }
            };
            run_block(parser, scanner, rules, context, block)
        }
        Ok(_) => Err(audit_error(
            AuditErrorKind::UnsupportedConstruct,
            block.span,
        )),
    }
}

fn statement_at_rule(
    name: &str,
    prelude: &[Atom],
    scanner: &mut Scanner,
    origin: Origin,
) -> Result<(), AuditError> {
    match name {
        "import" => {
            push_finding(scanner, RuleId::NoImport, origin);
            Ok(())
        }
        "layer" => {
            declare_layers(prelude, scanner, origin);
            Ok(())
        }
        "charset" | "namespace" => Ok(()),
        _ => Err(audit_error(
            AuditErrorKind::UnsupportedConstruct,
            origin.span,
        )),
    }
}

fn run_block(
    parser: &mut Parser<'_>,
    scanner: &mut Scanner,
    rules: &mut Vec<ParsedRule>,
    context: (bool, bool),
    block: Origin,
) -> Result<(), AuditError> {
    enter_block(scanner, block)?;
    let saved = (scanner.print, scanner.layered);
    (scanner.print, scanner.layered) = context;
    let result = parser
        .parse_nested_block(|input| parse_sheet(input, scanner, rules).map_err(custom))
        .map_err(|error| to_audit(error, block.span));
    (scanner.print, scanner.layered) = saved;
    leave_block(scanner);
    result
}

/// Primeira aparição de cada camada fixa a ordem; uma inversão posterior é achado.
fn declare_layers(prelude: &[Atom], scanner: &mut Scanner, origin: Origin) {
    let names: Vec<String> = prelude
        .iter()
        .filter_map(|atom| match &atom.kind {
            AtomKind::Ident(name) => Some(name.clone()),
            _ => None,
        })
        .collect();
    for name in &names {
        if !scanner.layers.iter().any(|layer| layer == name) {
            scanner.layers.push(name.clone());
        }
    }
    let positions: Vec<usize> = names
        .iter()
        .filter_map(|name| scanner.layers.iter().position(|layer| layer == name))
        .collect();
    for (index, first) in positions.iter().enumerate() {
        if positions
            .iter()
            .skip(index.saturating_add(1))
            .any(|later| first > later)
        {
            push_finding(scanner, RuleId::NoReverseOrder, origin);
            return;
        }
    }
}

fn mentions_print(prelude: &[Atom]) -> bool {
    let mut previous: Option<&Atom> = None;
    for atom in prelude {
        if atom.is_whitespace() {
            continue;
        }
        if atom.is_ident("print") {
            return !previous.is_some_and(|name| name.is_ident("not"));
        }
        previous = Some(atom);
    }
    false
}

fn check_px_prelude(prelude: &[Atom], scanner: &mut Scanner) {
    if scanner.print {
        return;
    }
    if let Some(atom) = first_px(prelude) {
        push_finding(
            scanner,
            RuleId::NoFixedPxOutsidePrint,
            Origin {
                span: atom.span,
                offset: atom.offset,
            },
        );
    }
}

// ── Regras ──────────────────────────────────────────────────────────────────

fn analyze(rules: &[ParsedRule], scanner: &mut Scanner) {
    let focus_replacement = rules.iter().any(|rule| {
        selector_has_focus_visible(&rule.prelude) && rule.decls.iter().any(is_focus_indicator)
    });
    for rule in rules {
        for decl in &rule.decls {
            check_decl(rule, decl, focus_replacement, scanner);
        }
        check_content_visibility(rule, scanner);
    }
}

fn first_ident(value: &[Atom]) -> Option<&str> {
    value
        .iter()
        .find(|atom| !atom.is_whitespace())
        .and_then(|atom| {
            if let AtomKind::Ident(name) = &atom.kind {
                Some(name.as_str())
            } else {
                None
            }
        })
}

fn has_important(value: &[Atom]) -> bool {
    value.windows(2).any(|pair| {
        pair.first().is_some_and(|a| a.is_delim('!'))
            && pair.get(1).is_some_and(|b| b.is_ident("important"))
    })
}

fn first_px(value: &[Atom]) -> Option<&Atom> {
    value
        .iter()
        .find(|atom| matches!(&atom.kind, AtomKind::Dimension(unit) if unit == "px"))
}

fn is_zero(value: &[Atom]) -> bool {
    value.iter().any(|atom| matches!(atom.kind, AtomKind::Zero))
}

fn outline_removed(value: &[Atom]) -> bool {
    matches!(first_ident(value), Some("none" | "hidden")) || is_zero(value)
}

fn is_focus_indicator(decl: &Decl) -> bool {
    match decl.name.as_str() {
        "outline" | "outline-style" => {
            !matches!(first_ident(&decl.value), Some("none" | "hidden")) && !is_zero(&decl.value)
        }
        _ => false,
    }
}

fn selector_has_focus_visible(prelude: &[Atom]) -> bool {
    prelude.windows(2).any(|pair| {
        pair.first().is_some_and(Atom::is_colon)
            && pair.get(1).is_some_and(|a| a.is_ident("focus-visible"))
    })
}

fn starts_compound(atom: &Atom) -> bool {
    atom.is_any_ident() || atom.is_colon() || atom.is_delim('.') || atom.is_delim('#')
}

fn group_targets(group: &[&Atom], name: &str) -> bool {
    let mut atoms = group.iter().copied();
    while let Some(atom) = atoms.next() {
        if !atom.is_ident(name) {
            continue;
        }
        let mut following = atoms.clone().peekable();
        let mut targets = true;
        while let Some(next) = following.next() {
            match &next.kind {
                AtomKind::WhiteSpace => {
                    if following.peek().is_some_and(|after| starts_compound(after)) {
                        targets = false;
                        break;
                    }
                }
                AtomKind::Delim('>' | '+' | '~') => {
                    targets = false;
                    break;
                }
                _ => {}
            }
        }
        if targets {
            return true;
        }
    }
    false
}

/// Seletor cujo último composto é `name` (`ul`, `ol` ou `table`).
fn selector_targets(prelude: &[Atom], name: &str) -> bool {
    let mut group: Vec<&Atom> = Vec::new();
    for atom in prelude {
        if matches!(atom.kind, AtomKind::Comma) {
            if group_targets(&group, name) {
                return true;
            }
            group.clear();
        } else {
            group.push(atom);
        }
    }
    group_targets(&group, name)
}

fn check_decl(rule: &ParsedRule, decl: &Decl, focus_replacement: bool, scanner: &mut Scanner) {
    if has_important(&decl.value) {
        push_finding(scanner, RuleId::NoImportant, decl.origin);
    }
    if !rule.layered {
        push_finding(scanner, RuleId::NoUnlayered, decl.origin);
    }
    if !rule.print
        && let Some(atom) = first_px(&decl.value)
    {
        push_finding(
            scanner,
            RuleId::NoFixedPxOutsidePrint,
            Origin {
                span: atom.span,
                offset: atom.offset,
            },
        );
    }
    match decl.name.as_str() {
        "list-style" | "list-style-type" => {
            if first_ident(&decl.value) == Some("none")
                && (selector_targets(&rule.prelude, "ul") || selector_targets(&rule.prelude, "ol"))
            {
                push_finding(scanner, RuleId::NoListStyleNone, decl.origin);
            }
        }
        "display" => {
            let display = first_ident(&decl.value);
            if matches!(
                display,
                Some("grid" | "inline-grid" | "flex" | "inline-flex")
            ) && selector_targets(&rule.prelude, "table")
            {
                push_finding(scanner, RuleId::NoTableDisplayOverride, decl.origin);
            }
        }
        "outline" | "outline-style" => {
            if outline_removed(&decl.value) && !focus_replacement {
                push_finding(
                    scanner,
                    RuleId::NoOutlineRemovalWithoutFocusVisible,
                    decl.origin,
                );
            }
        }
        "transition" | "transition-property" if first_ident(&decl.value) == Some("all") => {
            push_finding(scanner, RuleId::NoTransitionAll, decl.origin);
        }
        _ => {}
    }
}

fn check_content_visibility(rule: &ParsedRule, scanner: &mut Scanner) {
    let intrinsic = rule
        .decls
        .iter()
        .any(|decl| decl.name == "contain-intrinsic-size");
    for decl in &rule.decls {
        if decl.name == "content-visibility"
            && matches!(first_ident(&decl.value), Some("auto" | "hidden"))
            && !intrinsic
        {
            push_finding(
                scanner,
                RuleId::NoContentVisibilityWithoutIntrinsicSize,
                decl.origin,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_json_strings() {
        let mut out = String::new();
        escape_json(&mut out, "a\"b\\c\nd\te\u{1}f");
        assert_eq!(out, "\"a\\\"b\\\\c\\nd\\te\\u0001f\"");
    }

    #[test]
    fn json_output_is_byte_exact() {
        let report = file(
            "@layer a { button { color: red !important; } }",
            &AuditPolicy::default(),
        )
        .unwrap_or_else(|error| panic!("{error:?}"));
        assert_eq!(report.findings().len(), 1);
        assert_eq!(
            report.to_json(),
            "{\"version\":1,\"findings\":[{\"rule\":\"no_important\",\"line\":1,\"column\":21,\"message\":\"!important is forbidden; use layer order\"}]}"
        );
    }

    #[test]
    fn sarif_output_is_byte_exact() {
        let report = file(
            "@layer a { button { color: red; } }",
            &AuditPolicy::default(),
        )
        .unwrap_or_else(|error| panic!("{error:?}"));
        let expected = "{\"version\":\"2.1.0\",\"$schema\":\"https://json.schemastore.org/sarif-2.1.0.json\",\"runs\":[{\"tool\":{\"driver\":{\"name\":\"css-auy-audit\",\"version\":\"1\",\"rules\":[{\"id\":\"no_important\",\"name\":\"no_important\",\"shortDescription\":{\"text\":\"!important is forbidden; use layer order\"}},{\"id\":\"no_import\",\"name\":\"no_import\",\"shortDescription\":{\"text\":\"@import is forbidden\"}},{\"id\":\"no_unlayered\",\"name\":\"no_unlayered\",\"shortDescription\":{\"text\":\"declaration must be inside @layer\"}},{\"id\":\"no_reverse_order\",\"name\":\"no_reverse_order\",\"shortDescription\":{\"text\":\"@layer reorders a previously declared layer\"}},{\"id\":\"no_list_style_none\",\"name\":\"no_list_style_none\",\"shortDescription\":{\"text\":\"list-style: none removes list semantics on ul/ol\"}},{\"id\":\"no_table_display_override\",\"name\":\"no_table_display_override\",\"shortDescription\":{\"text\":\"table display cannot be overridden with grid/flex\"}},{\"id\":\"no_outline_removal_without_focus_visible\",\"name\":\"no_outline_removal_without_focus_visible\",\"shortDescription\":{\"text\":\"outline removed without a :focus-visible replacement\"}},{\"id\":\"no_transition_all\",\"name\":\"no_transition_all\",\"shortDescription\":{\"text\":\"transition: all is forbidden\"}},{\"id\":\"no_fixed_px_outside_print\",\"name\":\"no_fixed_px_outside_print\",\"shortDescription\":{\"text\":\"px length is only allowed inside @media print\"}},{\"id\":\"no_content_visibility_without_intrinsic_size\",\"name\":\"no_content_visibility_without_intrinsic_size\",\"shortDescription\":{\"text\":\"content-visibility requires contain-intrinsic-size\"}}]}},\"results\":[]}]}";
        assert_eq!(report.to_sarif(), expected);
    }
}
