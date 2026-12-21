//! Provas do contrato AIOA aditivo: semântica única, projeções exaustivas e erro acionável.

use css_auy::{
    Alternative, Nature, OPERATIONS, PROJECTORS, ProjectionKind, SemanticError, SemanticNode,
    Status, StructuredError, find_operation, project,
};

#[allow(
    clippy::unwrap_used,
    reason = "Fixture determinística em teste de contrato."
)]
fn sample() -> SemanticNode {
    SemanticNode::new(
        "css-auy.total",
        "Valor total da folha",
        Nature::Money,
        "R$ 10,00",
        "pt-BR",
    )
    .unwrap()
    .with_status(Status::Saved)
    .with_alternative(Alternative::new("image", "description", "Nota com total", "pt-BR").unwrap())
}

#[test]
fn projections_preserve_the_canonical_contract() {
    let node = sample();
    assert!(OPERATIONS.len() <= 8);
    assert_eq!(PROJECTORS.len(), 8);
    let semantic = project(ProjectionKind::Semantic, &node);
    for kind in PROJECTORS {
        let output = project(kind, &node);
        for token in ["css-auy.total", "money", "pt-BR", "saved"] {
            assert!(output.contains(token), "projeção {kind} perdeu {token}");
        }
        if matches!(kind, ProjectionKind::Json) {
            assert_eq!(output, semantic);
        }
        if matches!(kind, ProjectionKind::Telemetry) {
            assert!(!output.contains("R$ 10,00"));
            assert!(!output.contains("Valor total"));
            assert!(output.contains("\"status\":\"saved\""));
        }
    }
}

#[test]
fn voice_and_cli_projections_announce_state_without_color() {
    let node = sample();
    let cli = project(ProjectionKind::Cli, &node);
    let voice = project(ProjectionKind::Voice, &node);
    assert!(cli.contains("status=saved"));
    assert!(voice.contains("Estado: saved"));
    assert!(!node.to_json().contains("recovery-available"));
}

#[test]
fn domain_states_do_not_pollute_the_semantic_status_enum() {
    assert!(Status::parse("issued").is_err());
    assert!(Status::parse("recovery-available").is_ok());
    assert!(Nature::parse("amount").is_err());
    assert!(ProjectionKind::parse("voice-override").is_err());
}

#[test]
fn structured_errors_teach_the_next_command_without_echoing_values() {
    let error = StructuredError::new(
        "css_auy.contract.invalid",
        "declaração fora da spec",
        "cargo test -p css-auy --locked",
        "Consulte docs/design/03-api.md.",
    );
    let json = error.to_json();
    assert!(json.contains("\"code\":\"css_auy.contract.invalid\""));
    assert!(json.contains("\"reproduce\":\"cargo test"));
    assert!(!json.contains("retryable\":true"));
    assert!(!error.retryable());
}

#[test]
fn operation_registration_fails_loud_for_unknown_ids() {
    assert!(find_operation("render").is_some());
    assert!(find_operation("shell").is_none());
    let error = SemanticError::new(
        "unmatched.operation",
        "Operação desconhecida.",
        "cargo run --quiet --locked -p css-auy-repo -- run op=render",
        "Operações válidas: render, audit-file, audit-document, compose, project.",
    );
    let expected = format!(
        "Operações válidas: {}.",
        OPERATIONS
            .iter()
            .map(|operation| operation.id)
            .collect::<Vec<_>>()
            .join(", ")
    );
    assert_eq!(error.hint(), expected);
    assert!(error.to_json().contains("unmatched.operation"));
}
