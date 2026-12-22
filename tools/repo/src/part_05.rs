fn gate_json(item: &Gate) -> String {
    let mut out = String::from("{\"id\":\"");
    out.push_str(item.id);
    out.push_str("\",\"status\":\"");
    out.push_str(item.status);
    out.push_str("\",\"claim\":");
    out.push_str(&json_string_value(item.claim));
    out.push_str(",\"not_proven\":");
    out.push_str(&json_string_value(item.not_proven));
    out.push_str(",\"file\":");
    out.push_str(&json_string_value(&item.file));
    out.push_str(",\"line\":");
    out.push_str(&item.line.to_string());
    out.push_str(",\"hint\":");
    out.push_str(&json_string_value(&item.hint));
    out.push_str(",\"ms\":");
    out.push_str(&item.ms.to_string());
    out.push('}');
    out
}

fn verify_module(root: &Path, manifests: &[Manifest], manifest: &Manifest) -> Vec<Gate> {
    let mut out = Vec::new();
    let manifest_file = manifest
        .path
        .strip_prefix(root)
        .unwrap_or(&manifest.path)
        .display()
        .to_string();
    out.push(gate(
        "manifest.valid",
        &manifest_file,
        !manifest.owner.is_empty()
            && !manifest.invariants.is_empty()
            && !manifest.contracts.is_empty()
            && manifest.adoption == "critical"
            && manifest.waivers.is_empty(),
        "owner, adoption critical, contratos, invariantes com oracle/counterexample e waivers vazios são obrigatórios.",
        Instant::now(),
    ));

    let tokens = manifests
        .iter()
        .filter(|item| item.token == manifest.token)
        .count();
    out.push(gate(
        "token.unique",
        &manifest_file,
        tokens == 1,
        "Escolha um token canônico e atualize o índice.",
        Instant::now(),
    ));

    let mut all_sources = Vec::new();
    for crate_dir in ["css-auy", "css-auy-macros", "css-auy-macros-core"] {
        for source in walk_rs(&root.join("crates").join(crate_dir).join("src")) {
            if let Ok(content) = fs::read_to_string(&source) {
                all_sources.push(content);
            }
        }
    }
    let exported = collect_pub_symbols(&all_sources);
    let contracts = manifest.contracts.iter().cloned().collect::<BTreeSet<_>>();
    let mut missing = Vec::new();
    for symbol in &contracts {
        if !exported.contains(symbol) {
            missing.push(symbol.clone());
        }
    }
    out.push(gate(
        "surface.exports",
        &manifest_file,
        missing.is_empty() && contracts.len() >= 50,
        &format!(
            "Símbolos ausentes na superfície pública: {}",
            missing.join(", ")
        ),
        Instant::now(),
    ));

    let cargo = root.join("crates").join(&manifest.id).join("Cargo.toml");
    let cargo_text = fs::read_to_string(&cargo).unwrap_or_default();
    let mut leaked = Vec::new();
    if manifest.id == "css-auy" {
        let mut in_dependencies = false;
        for line in cargo_text.lines() {
            let trimmed = line.trim();
            if trimmed == "[dependencies]" {
                in_dependencies = true;
                continue;
            }
            if trimmed.starts_with('[') {
                in_dependencies = false;
            }
            if in_dependencies && trimmed.contains('=') && !trimmed.contains("optional = true") {
                leaked.push(
                    trimmed
                        .split('=')
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .to_string(),
                );
            }
        }
    }
    out.push(gate(
        "boundary.imports",
        "crates/css-auy/Cargo.toml",
        leaked.is_empty(),
        "Dependência opcional vazou para a árvore normal.",
        Instant::now(),
    ));

    let sources = manifest.source_files(root);
    let sql = sources.iter().any(|path| {
        fs::read_to_string(path)
            .unwrap_or_default()
            .lines()
            .any(|line| {
                let upper = line.to_uppercase();
                (upper.trim_start().starts_with("SELECT ") && !upper.contains("=>"))
                    || upper.contains("DELETE FROM ")
                    || (upper.contains("INSERT INTO ") && upper.contains(" VALUES "))
                    || (upper.contains("UPDATE ") && upper.contains(" SET "))
            })
    });
    out.push(gate(
        "boundary.data",
        &manifest_file,
        !sql && manifest.tables.is_empty(),
        "Nenhuma tabela é declarada neste módulo.",
        Instant::now(),
    ));

    let proofs = manifest.role("proof");
    let cases = manifest.role("use_case");
    let located = proofs.iter().all(|item| {
        safe_path(root, item)
            .map(|path| path.is_file())
            .unwrap_or(false)
    }) && cases.iter().all(|item| {
        safe_path(root, item)
            .map(|path| path.is_file())
            .unwrap_or(false)
    });
    out.push(gate(
        "test.located",
        &manifest_file,
        located,
        "Todo caso de uso precisa de prova localizada.",
        Instant::now(),
    ));

    let test_command = manifest.command("test").unwrap_or_default();
    let test_argv = split_argv(test_command);
    let test_live = test_argv.first().is_some_and(|program| {
        command_resolves(program, root)
            && run_captured(program, &test_argv[1..], root).is_ok_and(|(ok, _, _)| ok)
    });
    let live = ["verify", "context"].iter().all(|name| {
        manifest.command(name).is_some_and(|value| {
            split_argv(value)
                .first()
                .is_some_and(|program| command_resolves(program, root))
        })
    }) && test_live;
    out.push(gate(
        "commands.live",
        &manifest_file,
        live,
        "Corrija os comandos do manifesto; teste declarado deve passar.",
        Instant::now(),
    ));

    let expected_verify = format!("./run.sh verify module={} --strict", manifest.id);
    let listed = manifest.decisions.iter().collect::<BTreeSet<_>>();
    let mut decisions_ok = manifest.decisions.iter().all(|id| {
        root.join(format!("docs/adr/{id}.md")).is_file()
    });
    if let Ok(entries) = fs::read_dir(root.join("docs/adr")) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(OsStr::to_str) != Some("md") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(OsStr::to_str) else {
                decisions_ok = false;
                continue;
            };
            if stem == "README" || stem == "TEMPLATE" {
                continue;
            }
            if !listed.contains(&stem.to_string()) {
                decisions_ok = false;
            }
        }
    } else {
        decisions_ok = false;
    }
    let golden_ok = manifest
        .golden
        .iter()
        .all(|verb| sidecar_path(root, manifest, verb).is_file());
    out.push(gate(
        "verify.only_gate",
        &manifest_file,
        manifest.command("verify") == Some(expected_verify.as_str()) && decisions_ok && golden_ok,
        "Cada ADR declarado existe, todo ADR do diretório está em MODULE.md e os sidecars existem.",
        Instant::now(),
    ));

    let (ctx, included, dropped) = ctx_text(root, manifest, false).unwrap_or_default();
    let disclosure_ok = dropped
        .iter()
        .all(|item| item.contains("meio:") && item.contains("população:"))
        && manifest.read_first.iter().all(|item| {
            included.contains(item)
                || dropped
                    .iter()
                    .any(|note| note.starts_with(&format!("{item}:")))
        });
    out.push(gate(
        "ctx.always_verifies",
        &manifest_file,
        ctx.len() <= BUDGET_CTX
            && ctx.trim_end().ends_with(&format!(
                "./run.sh verify module={} --strict",
                manifest.id
            ))
            && disclosure_ok,
        "ctx deve caber no orçamento, terminar em verify e declarar cada corte por meio e população.",
        Instant::now(),
    ));

    let fresh = fs::read(root.join("index.json")).unwrap_or_default()
        == index_payload(manifests).as_bytes();
    out.push(gate(
        "index.fresh",
        "index.json",
        fresh,
        "Rode `repo index --all`.",
        Instant::now(),
    ));

    let index_ok = fs::read(root.join("index.json")).unwrap_or_default()
        == index_payload(manifests).as_bytes();
    let golden_ok = manifest.golden.iter().all(|verb| {
        let expected = golden_payload(root, manifest, verb).unwrap_or_default();
        fs::read(golden_path(root, manifest, verb)).unwrap_or_default() == expected.as_bytes()
            && fs::read(sidecar_path(root, manifest, verb)).unwrap_or_default()
                == sidecar_payload(&expected, manifest, verb).as_bytes()
    });
    out.push(gate(
        "gen.only_path",
        "index.json",
        index_ok && golden_ok,
        "Rode `repo gen`; não edite derivados.",
        Instant::now(),
    ));

    let deterministic = cases.iter().all(|item| {
        let path = safe_path(root, item).unwrap_or(root.join(item));
        fs::read_to_string(path).is_ok_and(|content| !contains_forbidden_default(&content))
    });
    out.push(gate(
        "determinism.injected",
        &manifest_file,
        deterministic,
        "Injete relógio, id e I/O no papel mundo.",
        Instant::now(),
    ));

    let error_keys = ["code", "reproduce", "hint", "retryable"];
    let declared = !manifest.errors.is_empty()
        && manifest.errors.iter().all(|item| {
            let path = safe_path(root, item).unwrap_or(root.join(item));
            fs::read_to_string(path)
                .is_ok_and(|content| error_keys.iter().all(|key| content.contains(key)))
        });
    let executed = cargo_test_ok(
        &["test", "-q", "-p", "css-auy", "--lib", "--locked", "error"],
        root,
    ) && cargo_test_ok(
        &[
            "test",
            "-q",
            "-p",
            "css-auy-macros-core",
            "--lib",
            "--locked",
            "structured_error",
        ],
        root,
    );
    out.push(gate(
        "errors.structured",
        &manifest_file,
        declared && executed,
        "Todo erro público precisa de code, message, reproduce, hint e retryable, com teste executado.",
        Instant::now(),
    ));

    let operations_ok = !manifest.operations.is_empty()
        && manifest.operations.len() <= 20
        && manifest.operations.iter().collect::<BTreeSet<_>>().len() == manifest.operations.len()
        && cargo_test_ok(
            &[
                "test",
                "-q",
                "-p",
                "css-auy",
                "--test",
                "aioa",
                "--locked",
                "operation_registration_fails_loud",
            ],
            root,
        )
        && manifest.events.is_empty();
    out.push(gate(
        "dispatch.fail_loud",
        &manifest_file,
        operations_ok,
        "Operações canônicas e únicas, eventos fechados; fora do registro falha antes de agir.",
        Instant::now(),
    ));

    let (ctx_for_secrets, _, _) = ctx_text(root, manifest, false).unwrap_or_default();
    let mut secrets_clean = !contains_secret(&ctx_for_secrets);
    for verb in &manifest.golden {
        for path in [
            golden_path(root, manifest, verb),
            sidecar_path(root, manifest, verb),
        ] {
            if let Ok(content) = fs::read_to_string(path)
                && contains_secret(&content)
            {
                secrets_clean = false;
            }
        }
    }
    out.push(gate(
        "secrets.absent",
        "ctx + golden/",
        secrets_clean,
        "Remova ator/token de ctx e golden; value_echoed:false; saídas grandes viram sha256 + fixture.",
        Instant::now(),
    ));
    let semantic_contract = cargo_test_ok(
        &[
            "test",
            "-q",
            "-p",
            "css-auy",
            "--lib",
            "--locked",
            "semantic::tests",
        ],
        root,
    );
    out.push(gate(
        "semantic.contract",
        "crates/css-auy/src/semantic.rs",
        semantic_contract,
        "Nó exige cinco campos, enums fechados e estado observável.",
        Instant::now(),
    ));
    let exhaustive = cargo_test_ok(
        &[
            "test",
            "-q",
            "-p",
            "css-auy",
            "--test",
            "aioa",
            "--locked",
            "projections",
        ],
        root,
    );
    out.push(gate(
        "semantic.exhaustive",
        "crates/css-auy/src/semantic.rs",
        exhaustive,
        "Registre um projetor derivado de semantic antes de aceitar novo kind.",
        Instant::now(),
    ));
    out.extend(rust_gates(root, manifest));
    out
}

