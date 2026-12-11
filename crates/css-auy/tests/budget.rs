//! Orçamento de bytes versionado em `tests/budgets.json` (D33).
//!
//! Aumento silencioso de qualquer fixture quebra este teste; a mudança do
//! valor exige justificativa no PR e release minor se a forma canônica mudar.

const PORTAL: &str = include_str!("fixtures/portal.css");
const DOCUMENTATION: &str = include_str!("fixtures/documentation.css");
const FORM: &str = include_str!("fixtures/form.css");
const PORTAL_APP: &str = include_str!("../../../examples/portal/app.css");

const BASELINE: &str = include_str!("../../../tests/budgets.json");

#[test]
fn fixtures_stay_within_versioned_bytes() {
    assert!(BASELINE.contains("\"version\": 1"));
    assert_eq!(PORTAL.len(), 1576, "portal.css cresceu");
    assert_eq!(DOCUMENTATION.len(), 1187, "documentation.css cresceu");
    assert_eq!(FORM.len(), 1196, "form.css cresceu");
    assert_eq!(PORTAL_APP.len(), 2152, "app.css do portal cresceu");
}
