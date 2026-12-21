#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_gates_keep_the_canonical_order() {
        assert_eq!(BASE_GATES.len(), 14);
        assert_eq!(BASE_GATES[0], "manifest.valid");
        assert_eq!(BASE_GATES[13], "dispatch.fail_loud");
        assert_eq!(all_gates(false), BASE_GATES);
        assert_eq!(
            all_gates(true).len(),
            BASE_GATES.len() + CONDITIONAL_GATES.len() + RUST_GATES.len()
        );
        assert_eq!(all_gates(true)[14], "secrets.absent");
        assert_eq!(all_gates(true)[15], "semantic.contract");
        assert_eq!(all_gates(true)[16], "semantic.exhaustive");
        assert_eq!(all_gates(true)[17], "evidence.semantic");
        assert_eq!(all_gates(true)[18], "fmt.check");
    }

    #[test]
    fn unknown_operation_fails_loud_with_a_deterministic_suggestion() {
        assert_eq!(
            suggest("rendr", &["render".to_string()]),
            "Sugestão: render."
        );
        assert!(suggest("xyz", &["render".to_string()]).contains("Sem sugestão"));
        let error = CliError::new("unmatched.operation", "desconhecida", "próximo passo");
        assert!(error.to_json().ends_with("\",\"retryable\":false}"));
    }

    #[test]
    fn ambiguous_operation_requires_an_explicit_module() {
        let fake = |id: &str, operation: &str| Manifest {
            path: PathBuf::new(),
            bytes: Vec::new(),
            id: id.to_string(),
            token: id.to_string(),
            name: id.to_string(),
            owner: "dono".to_string(),
            adoption: "critical".to_string(),
            waivers: Vec::new(),
            context: String::new(),
            summary: String::new(),
            contracts: Vec::new(),
            operations: vec![operation.to_string()],
            events: Vec::new(),
            roles: Yaml::Null,
            errors: Vec::new(),
            tables: Vec::new(),
            commands: Yaml::Null,
            read_first: Vec::new(),
            golden: Vec::new(),
            dependencies: Vec::new(),
            decisions: Vec::new(),
            invariants: Vec::new(),
        };
        let manifests = vec![
            fake("css-auy", "tw-validate"),
            fake("css-auy-macros", "tw-validate"),
        ];
        assert!(ensure_unambiguous_operation(&manifests, &[], "tw-validate").is_err());
        let scoped = vec!["module=css-auy".to_string()];
        assert!(ensure_unambiguous_operation(&manifests, &scoped, "tw-validate").is_ok());
    }

    #[test]
    fn projection_argument_accepts_both_canonical_forms() {
        let spaced = vec!["--projection".to_string(), "voice".to_string()];
        assert_eq!(requested_projection(&spaced).unwrap(), "voice");
        let joined = vec!["--projection=cli".to_string()];
        assert_eq!(requested_projection(&joined).unwrap(), "cli");
        assert!(requested_projection(&["--projection".to_string()]).is_err());
    }

    #[test]
    fn forbidden_default_detector_catches_a_removed_seam() {
        assert!(contains_forbidden_default("Instant::now()"));
        assert!(contains_forbidden_default("resolve(\"a\")"));
        assert!(contains_forbidden_default("Instance::new()"));
        assert!(contains_forbidden_default("File::open(\"x\")"));
        assert!(!contains_forbidden_default("clock.now()"));
    }

    #[test]
    fn projection_registry_matches_the_library() {
        assert_eq!(
            projection_options(),
            PROJECTORS
                .iter()
                .map(|kind| kind.as_str().to_string())
                .collect::<Vec<_>>()
        );
        assert_eq!(projection_options().len(), 8);
        assert!(projection_options().contains(&"trace".to_string()));
        assert!(projection_options().contains(&"visual".to_string()));
        assert!(projection_options().contains(&"telemetry".to_string()));
    }

    #[test]
    fn paths_are_closed_and_relative() {
        let root = Path::new("/repo");
        assert!(safe_path(root, "crates/css-auy/MODULE.md").is_ok());
        assert!(safe_path(root, "/etc/passwd").is_err());
        assert!(safe_path(root, "../segredo").is_err());
    }

    #[test]
    fn yaml_parses_nested_maps_and_quoted_rules() {
        let input = "id: css-auy\npublic:\n  contracts:\n    - lib.rs\ninvariants:\n  - id: a.b\n    rule: \"texto: com dois pontos\"\n    test: prova.rs\n";
        let yaml = parse_yaml(input).unwrap();
        assert_eq!(yaml.text("id"), Some("css-auy"));
        let public = yaml.field("public").unwrap();
        assert_eq!(public.list("contracts"), vec!["lib.rs".to_string()]);
        let invariants = yaml.field("invariants").unwrap();
        let Yaml::List(items) = invariants else {
            panic!("invariants deve ser lista");
        };
        assert_eq!(items[0].text("id"), Some("a.b"));
        assert_eq!(items[0].text("rule"), Some("texto: com dois pontos"));
    }

    #[test]
    fn secret_detector_matches_value_shape_not_domain_names() {
        assert!(!contains_secret("billing.invoice"));
        assert!(contains_secret("pessoa@example.com"));
        assert!(contains_secret("token sk-abcdef"));
        assert!(contains_secret("/home/one/chave"));
    }

    #[test]
    fn envelope_has_fixed_key_order() {
        let text = envelope("verify", "{}", None, &[]);
        assert!(text.starts_with(
            "{\"success\":true,\"command\":\"verify\",\"data\":{},\"error\":null,\"warnings\":[]}"
        ));
    }

    #[test]
    fn sha256_is_stable() {
        assert_eq!(
            sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
