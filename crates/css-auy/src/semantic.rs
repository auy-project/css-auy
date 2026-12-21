//! Nó semântico e projeções derivadas, no sentido da tese AIOA.
//!
//! Este módulo é aditivo: não altera a emissão de CSS, não lê ambiente e não cria
//! modo acessível paralelo. `semantic` é a projeção-base; `json`, `summary`, `cli`,
//! `voice`, `trace`, `visual` e `telemetry` derivam do mesmo nó. A camada CSS chamada
//! `a11y` continua sendo uma camada de folha, não uma projeção nem um modo separado.

use alloc::{format, string::String, vec::Vec};
use core::fmt::{self, Write};

/// Papel determinável por programa de um nó com significado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nature {
    /// Texto livre.
    Text,
    /// Valor monetário.
    Money,
    /// Data.
    Date,
    /// Hora.
    Time,
    /// Duração.
    Duration,
    /// Percentual.
    Percentage,
    /// Identificador.
    Identifier,
    /// Quantidade.
    Quantity,
    /// Booleano.
    Boolean,
    /// Escolha em enum fechado.
    Enum,
    /// Estado observável.
    Status,
    /// Ação nomeada.
    Action,
    /// Ligação.
    Link,
    /// Mídia com alternativa.
    Media,
    /// Agrupamento.
    Group,
}

impl Nature {
    /// Forma canônica em minúsculas, usada nas projeções.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Money => "money",
            Self::Date => "date",
            Self::Time => "time",
            Self::Duration => "duration",
            Self::Percentage => "percentage",
            Self::Identifier => "identifier",
            Self::Quantity => "quantity",
            Self::Boolean => "boolean",
            Self::Enum => "enum",
            Self::Status => "status",
            Self::Action => "action",
            Self::Link => "link",
            Self::Media => "media",
            Self::Group => "group",
        }
    }

    /// interpreta a forma canônica; fora do conjunto fechado falha.
    pub fn parse(raw: &str) -> Result<Self, SemanticError> {
        match raw {
            "text" => Ok(Self::Text),
            "money" => Ok(Self::Money),
            "date" => Ok(Self::Date),
            "time" => Ok(Self::Time),
            "duration" => Ok(Self::Duration),
            "percentage" => Ok(Self::Percentage),
            "identifier" => Ok(Self::Identifier),
            "quantity" => Ok(Self::Quantity),
            "boolean" => Ok(Self::Boolean),
            "enum" => Ok(Self::Enum),
            "status" => Ok(Self::Status),
            "action" => Ok(Self::Action),
            "link" => Ok(Self::Link),
            "media" => Ok(Self::Media),
            "group" => Ok(Self::Group),
            other => Err(SemanticError::new(
                "semantic.invalid_nature",
                format!("natureza fora do conjunto fechado: {other}"),
                "cargo test -p css-auy --locked",
                "Use um dos quinze valores canônicos de `Nature`.",
            )),
        }
    }
}

impl fmt::Display for Nature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Registro fechado de naturezas, na ordem canônica das projeções.
pub const NATURES: [Nature; 15] = [
    Nature::Text,
    Nature::Money,
    Nature::Date,
    Nature::Time,
    Nature::Duration,
    Nature::Percentage,
    Nature::Identifier,
    Nature::Quantity,
    Nature::Boolean,
    Nature::Enum,
    Nature::Status,
    Nature::Action,
    Nature::Link,
    Nature::Media,
    Nature::Group,
];

/// Estado observável de um nó, do conjunto fechado da tese.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Ainda não iniciado.
    Idle,
    /// Em curso.
    Saving,
    /// Concluído e persistido.
    Saved,
    /// Indisponível.
    Disabled,
    /// Falha com próximo passo.
    Error,
    /// Acesso bloqueado.
    Locked,
    /// Prestes a expirar.
    Expiring,
    /// Expirado.
    Expired,
    /// Recuperação disponível.
    RecoveryAvailable,
    /// Sessão encerrada.
    LoggedOut,
}

impl Status {
    /// Forma canônica com hífen quando aplicável.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Saving => "saving",
            Self::Saved => "saved",
            Self::Disabled => "disabled",
            Self::Error => "error",
            Self::Locked => "locked",
            Self::Expiring => "expiring",
            Self::Expired => "expired",
            Self::RecoveryAvailable => "recovery-available",
            Self::LoggedOut => "logged-out",
        }
    }

    /// interpreta a forma canônica; fora do conjunto fechado falha.
    pub fn parse(raw: &str) -> Result<Self, SemanticError> {
        match raw {
            "idle" => Ok(Self::Idle),
            "saving" => Ok(Self::Saving),
            "saved" => Ok(Self::Saved),
            "disabled" => Ok(Self::Disabled),
            "error" => Ok(Self::Error),
            "locked" => Ok(Self::Locked),
            "expiring" => Ok(Self::Expiring),
            "expired" => Ok(Self::Expired),
            "recovery-available" => Ok(Self::RecoveryAvailable),
            "logged-out" => Ok(Self::LoggedOut),
            other => Err(SemanticError::new(
                "semantic.invalid_status",
                format!("estado fora do conjunto fechado: {other}"),
                "cargo test -p css-auy --locked",
                "Use um dos dez valores canônicos de `Status`.",
            )),
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Registro fechado de estados, na ordem canônica das projeções.
pub const STATUSES: [Status; 10] = [
    Status::Idle,
    Status::Saving,
    Status::Saved,
    Status::Disabled,
    Status::Error,
    Status::Locked,
    Status::Expiring,
    Status::Expired,
    Status::RecoveryAvailable,
    Status::LoggedOut,
];

/// Alternativa textual para mídia; cada faixa carrega seu próprio idioma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alternative {
    media: String,
    kind: String,
    text: String,
    lang: String,
}

impl Alternative {
    /// Constrói uma alternativa; campos vazios são erro estruturado.
    pub fn new(
        media: impl Into<String>,
        kind: impl Into<String>,
        text: impl Into<String>,
        lang: impl Into<String>,
    ) -> Result<Self, SemanticError> {
        let media = media.into();
        let kind = kind.into();
        let text = text.into();
        let lang = lang.into();
        if media.is_empty() || kind.is_empty() || text.is_empty() || lang.is_empty() {
            return Err(SemanticError::new(
                "semantic.empty_alternative",
                "alternativa de mídia exige media, kind, text e lang",
                "cargo test -p css-auy --locked",
                "Preencha os quatro campos; nenhum pode ser vazio.",
            ));
        }
        Ok(Self {
            media,
            kind,
            text,
            lang,
        })
    }

    /// Meio da alternativa (`image`, `audio`, `video` ou texto).
    pub fn media(&self) -> &str {
        &self.media
    }

    /// Papel da alternativa (`description`, `transcript`, `caption`, ...).
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// Texto equivalente da alternativa.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Idioma do texto, como etiqueta BCP 47.
    pub fn lang(&self) -> &str {
        &self.lang
    }
}

/// Um nó com significado. Sem `status` e `alternative` por omissão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticNode {
    id: String,
    name: String,
    nature: Nature,
    value: String,
    lang: String,
    status: Option<Status>,
    alternative: Vec<Alternative>,
}

impl SemanticNode {
    /// Constrói o nó com os cinco campos obrigatórios.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        nature: Nature,
        value: impl Into<String>,
        lang: impl Into<String>,
    ) -> Result<Self, SemanticError> {
        let id = id.into();
        let name = name.into();
        let value = value.into();
        let lang = lang.into();
        if id.is_empty() || name.is_empty() || value.is_empty() || lang.is_empty() {
            return Err(SemanticError::new(
                "semantic.missing_field",
                "id, name, value e lang sao obrigatorios",
                "cargo test -p css-auy --locked",
                "Preencha os quatro campos antes de projetar o nó.",
            ));
        }
        Ok(Self {
            id,
            name,
            nature,
            value,
            lang,
            status: None,
            alternative: Vec::new(),
        })
    }

    /// Anexa um estado observável ao mesmo nó.
    pub fn with_status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    /// Anexa uma alternativa por mídia, com idioma próprio.
    pub fn with_alternative(mut self, alternative: Alternative) -> Self {
        self.alternative.push(alternative);
        self
    }

    /// Token canônico compartilhado com contrato, teste, tabela e CLI.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Nome legível: o que é, não como se parece.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Papel determinável por programa.
    pub fn nature(&self) -> Nature {
        self.nature
    }

    /// Equivalente textual do valor.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Idioma do texto, como etiqueta BCP 47.
    pub fn lang(&self) -> &str {
        &self.lang
    }

    /// Estado observável, quando declarado.
    pub fn status(&self) -> Option<Status> {
        self.status
    }

    /// Alternativas por mídia, na ordem de declaração.
    pub fn alternatives(&self) -> &[Alternative] {
        &self.alternative
    }

    /// Projeção `semantic`: a árvore canônica em JSON, com chaves em ordem fixa.
    pub fn to_json(&self) -> String {
        let mut out = String::from("{\"id\":");
        out.push_str(&json_string(&self.id));
        out.push_str(",\"name\":");
        out.push_str(&json_string(&self.name));
        out.push_str(",\"nature\":");
        out.push_str(&json_string(self.nature.as_str()));
        out.push_str(",\"value\":");
        out.push_str(&json_string(&self.value));
        out.push_str(",\"lang\":");
        out.push_str(&json_string(&self.lang));
        if let Some(status) = self.status {
            out.push_str(",\"status\":");
            out.push_str(&json_string(status.as_str()));
        }
        if !self.alternative.is_empty() {
            out.push_str(",\"alternative\":[");
            for (position, item) in self.alternative.iter().enumerate() {
                if position != 0 {
                    out.push(',');
                }
                out.push_str("{\"media\":");
                out.push_str(&json_string(item.media()));
                out.push_str(",\"kind\":");
                out.push_str(&json_string(item.kind()));
                out.push_str(",\"text\":");
                out.push_str(&json_string(item.text()));
                out.push_str(",\"lang\":");
                out.push_str(&json_string(item.lang()));
                out.push('}');
            }
            out.push(']');
        }
        out.push('}');
        out
    }

    /// Projeção `summary`: ordem fixa, adequada a `ctx` e ao terminal simples.
    pub fn to_summary(&self) -> String {
        let mut out = format!(
            "{} | {} | {} | {} | {}",
            self.id,
            self.name,
            self.nature.as_str(),
            self.value,
            self.lang
        );
        if let Some(status) = self.status {
            out.push_str(" | ");
            out.push_str(status.as_str());
        }
        out
    }

    /// Projeção `cli`: legível sem cor, sem terminal moderno e sem símbolo como único sinal.
    pub fn to_cli(&self) -> String {
        let mut out = format!(
            "{}: {} [{}] = {} (lang={}",
            self.id,
            self.name,
            self.nature.as_str(),
            self.value,
            self.lang
        );
        if let Some(status) = self.status {
            out.push_str(", status=");
            out.push_str(status.as_str());
        }
        out.push(')');
        out
    }

    /// Projeção `voice`: nome e estado vocalizáveis, com o mesmo `id`.
    pub fn to_voice(&self) -> String {
        let mut out = format!(
            "{}. {} {}. Idioma: {}.",
            self.id,
            self.name,
            self.nature.as_str(),
            self.lang
        );
        if let Some(status) = self.status {
            out.push_str(" Estado: ");
            out.push_str(status.as_str());
            out.push('.');
        }
        out
    }

    /// Projeção `trace`: linha determinística para diagnóstico técnico.
    pub fn to_trace(&self) -> String {
        let mut out = format!(
            "id={} name=\"{}\" nature={} value=\"{}\" lang={}",
            self.id,
            self.name,
            self.nature.as_str(),
            self.value,
            self.lang
        );
        if let Some(status) = self.status {
            out.push_str(" status=");
            out.push_str(status.as_str());
        }
        out
    }

    /// Projeção `visual`: cartão textual sem depender de cor, ícone ou posição.
    pub fn to_visual(&self) -> String {
        let mut out = format!(
            "[{}] {} — {}\nvalor: {} ({}) — idioma {}",
            self.id,
            self.nature.as_str(),
            self.name,
            self.value,
            self.nature.as_str(),
            self.lang
        );
        if let Some(status) = self.status {
            out.push_str("\nestado: ");
            out.push_str(status.as_str());
        }
        out
    }

    /// Projeção `telemetry`: apenas escalares, sem `value`/`name` e sem PII.
    pub fn to_telemetry(&self) -> String {
        let mut out = String::from("{\"id\":");
        out.push_str(&json_string(&self.id));
        out.push_str(",\"nature\":");
        out.push_str(&json_string(self.nature.as_str()));
        out.push_str(",\"lang\":");
        out.push_str(&json_string(&self.lang));
        out.push_str(",\"status\":");
        match self.status {
            Some(status) => out.push_str(&json_string(status.as_str())),
            None => out.push_str("null"),
        }
        out.push('}');
        out
    }
}

/// Projeções registradas. `semantic` é a base; as demais não reconstruem regra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionKind {
    /// Árvore canônica; base das demais.
    Semantic,
    /// Contrato de dados estável.
    Json,
    /// Resumo determinístico.
    Summary,
    /// Saída de operador, legível sem cor.
    Cli,
    /// Saída vocalizável.
    Voice,
    /// Linha técnica determinística.
    Trace,
    /// Representação visual textual.
    Visual,
    /// Projeção escalar sem PII.
    Telemetry,
}

impl ProjectionKind {
    /// Forma canônica do `kind`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Semantic => "semantic",
            Self::Json => "json",
            Self::Summary => "summary",
            Self::Cli => "cli",
            Self::Voice => "voice",
            Self::Trace => "trace",
            Self::Visual => "visual",
            Self::Telemetry => "telemetry",
        }
    }

    /// interpreta o `kind`; fora do registro falha antes de existir superfície.
    pub fn parse(raw: &str) -> Result<Self, SemanticError> {
        match raw {
            "semantic" => Ok(Self::Semantic),
            "json" => Ok(Self::Json),
            "summary" => Ok(Self::Summary),
            "cli" => Ok(Self::Cli),
            "voice" => Ok(Self::Voice),
            "trace" => Ok(Self::Trace),
            "visual" => Ok(Self::Visual),
            "telemetry" => Ok(Self::Telemetry),
            other => Err(SemanticError::new(
                "semantic.exhaustive",
                format!("kind sem projetor: {other}"),
                "cargo test -p css-auy --locked",
                "Registre um projetor derivado de `semantic` antes de usar este `kind`.",
            )),
        }
    }
}

impl fmt::Display for ProjectionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Registro exaustivo de projeções. Toda entrada tem projetor neste módulo.
pub const PROJECTORS: [ProjectionKind; 8] = [
    ProjectionKind::Semantic,
    ProjectionKind::Json,
    ProjectionKind::Summary,
    ProjectionKind::Cli,
    ProjectionKind::Voice,
    ProjectionKind::Trace,
    ProjectionKind::Visual,
    ProjectionKind::Telemetry,
];

/// Aplica um projetor registrado ao nó. Nenhum ramo padrão: `kind` novo falha.
pub fn project(kind: ProjectionKind, node: &SemanticNode) -> String {
    match kind {
        ProjectionKind::Semantic | ProjectionKind::Json => node.to_json(),
        ProjectionKind::Summary => node.to_summary(),
        ProjectionKind::Cli => node.to_cli(),
        ProjectionKind::Voice => node.to_voice(),
        ProjectionKind::Trace => node.to_trace(),
        ProjectionKind::Visual => node.to_visual(),
        ProjectionKind::Telemetry => node.to_telemetry(),
    }
}

/// Operação nomeada, com o mesmo `id` em AST, contrato, teste e CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operation {
    /// Identificador canônico da operação.
    pub id: &'static str,
    /// Nome legível da operação.
    pub name: &'static str,
    /// Projeção-base da operação.
    pub projection: ProjectionKind,
}

/// Registro fechado de operações (cinco entradas, abaixo do teto de oito).
pub const OPERATIONS: [Operation; 5] = [
    Operation {
        id: "render",
        name: "Emitir folha canônica",
        projection: ProjectionKind::Semantic,
    },
    Operation {
        id: "audit-file",
        name: "Auditar CSS de terceiros",
        projection: ProjectionKind::Json,
    },
    Operation {
        id: "audit-document",
        name: "Auditar folha e documento",
        projection: ProjectionKind::Summary,
    },
    Operation {
        id: "compose",
        name: "Compor folhas",
        projection: ProjectionKind::Cli,
    },
    Operation {
        id: "project",
        name: "Projetar nó semântico",
        projection: ProjectionKind::Voice,
    },
];

/// Consulta uma operação pelo identificador canônico. Fora do registro, `None`.
pub fn find_operation(id: &str) -> Option<&'static Operation> {
    OPERATIONS.iter().find(|operation| operation.id == id)
}

/// Erro estruturado do contrato semântico, no formato da tese.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticError {
    code: &'static str,
    message: String,
    reproduce: &'static str,
    retryable: bool,
    hint: &'static str,
}

impl SemanticError {
    /// Constrói um erro com `reproduce` que existe.
    pub fn new(
        code: &'static str,
        message: impl Into<String>,
        reproduce: &'static str,
        hint: &'static str,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            reproduce,
            hint,
            retryable: false,
        }
    }

    /// Habilita repetição automática apenas quando o chamador declara idempotência.
    pub fn with_retryable(mut self, retryable: bool) -> Self {
        self.retryable = retryable;
        self
    }

    /// Código observável.
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Mensagem legível, sem repetir valor sensível.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Comando que reproduz a falha; sempre existe.
    pub fn reproduce(&self) -> &'static str {
        self.reproduce
    }

    /// Próximo passo, sem valor sensível.
    pub fn hint(&self) -> &'static str {
        self.hint
    }

    /// Devolve o valor declarado pelo chamador; padrão é `false`.
    pub fn retryable(&self) -> bool {
        self.retryable
    }

    /// Envelope JSON determinístico, com cinco chaves em ordem fixa.
    pub fn to_json(&self) -> String {
        let mut out = String::from("{\"code\":");
        out.push_str(&json_string(self.code));
        out.push_str(",\"message\":");
        out.push_str(&json_string(&self.message));
        out.push_str(",\"reproduce\":");
        out.push_str(&json_string(self.reproduce));
        out.push_str(",\"hint\":");
        out.push_str(&json_string(self.hint));
        out.push_str(",\"retryable\":");
        out.push_str(if self.retryable { "true" } else { "false" });
        out.push('}');
        out
    }
}

impl fmt::Display for SemanticError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl core::error::Error for SemanticError {}

fn json_string(raw: &str) -> String {
    let mut out = String::from("\"");
    for character in raw.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if other.is_control() => {
                write!(out, "\\u{:04x}", u32::from(other)).unwrap_or_default();
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node() -> SemanticNode {
        SemanticNode::new(
            "css-auy.render",
            "Folha canônica",
            Nature::Text,
            "@layer a11y",
            "pt-BR",
        )
        .unwrap()
        .with_status(Status::Saved)
    }

    #[test]
    fn node_requires_the_five_canonical_fields() {
        let empty = SemanticNode::new("", "Nome", Nature::Text, "valor", "pt-BR");
        assert!(empty.is_err());
        let good = node();
        assert_eq!(good.id(), "css-auy.render");
        assert_eq!(good.nature(), Nature::Text);
        assert_eq!(good.status(), Some(Status::Saved));
    }

    #[test]
    fn enums_reject_unknown_values() {
        assert!(Nature::parse("amount").is_err());
        assert!(Status::parse("issued").is_err());
        assert_eq!(Nature::Text.as_str(), "text");
        assert_eq!(Status::RecoveryAvailable.as_str(), "recovery-available");
    }

    #[test]
    fn projections_are_deterministic_and_registry_is_exhaustive() {
        let node = node();
        assert_eq!(PROJECTORS.len(), 8);
        for kind in PROJECTORS {
            assert_eq!(project(kind, &node), project(kind, &node));
        }
        assert!(project(ProjectionKind::Semantic, &node).contains("\"lang\":\"pt-BR\""));
        assert!(ProjectionKind::parse("voice-override").is_err());
        let telemetry = node.to_telemetry();
        assert!(telemetry.contains("\"id\":\"css-auy.render\""));
        assert!(!telemetry.contains("Folha"));
        assert!(!telemetry.contains("@layer a11y"));
    }

    #[test]
    fn operations_are_a_closed_set() {
        assert!(OPERATIONS.len() <= 8);
        assert!(find_operation("render").is_some());
        assert!(find_operation("shell").is_none());
    }

    #[test]
    fn errors_teach_the_next_command_without_echoing_a_value() {
        let error = SemanticError::new(
            "semantic.invalid_nature",
            "natureza fora do conjunto",
            "cargo test -p css-auy --locked",
            "Use um valor de `Nature`.",
        );
        let json = error.to_json();
        assert!(json.contains("\"code\":\"semantic.invalid_nature\""));
        assert!(json.contains("cargo test"));
        assert!(!error.retryable());
    }

    #[test]
    fn closed_registries_round_trip_through_canonical_names() {
        for nature in NATURES {
            assert_eq!(Nature::parse(nature.as_str()), Ok(nature));
        }
        for status in STATUSES {
            assert_eq!(Status::parse(status.as_str()), Ok(status));
        }
    }

    #[test]
    fn retryable_is_declared_not_guessed() {
        let error = SemanticError::new(
            "semantic.io",
            "falha transitória",
            "cargo test -p css-auy --locked",
            "Repita quando a fonte estiver disponível.",
        );
        assert!(!error.retryable());
        assert!(error.clone().with_retryable(true).retryable());
        assert!(
            error
                .with_retryable(true)
                .to_json()
                .contains("\"retryable\":true")
        );
    }

    #[test]
    fn alternative_carries_its_own_language() {
        let alternative = Alternative::new("image", "description", "Painel", "pt-BR").unwrap();
        let node = node().with_alternative(alternative);
        let json = node.to_json();
        assert!(json.contains("\"media\":\"image\""));
        assert!(json.contains("\"lang\":\"pt-BR\""));
    }
}
