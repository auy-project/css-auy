fn levenshtein(left: &str, right: &str, limit: usize) -> usize {
    let left_chars = left.chars().collect::<Vec<_>>();
    let right_chars = right.chars().collect::<Vec<_>>();
    let mut previous = (0..=right_chars.len()).collect::<Vec<_>>();
    for (row, left_char) in left_chars.iter().enumerate() {
        let mut current = vec![row + 1];
        for (column, right_char) in right_chars.iter().enumerate() {
            let substitute = previous[column] + usize::from(left_char != right_char);
            let insert = current[column] + 1;
            let delete = previous[column + 1] + 1;
            current.push(substitute.min(insert).min(delete));
        }
        previous = current;
    }
    let distance = previous[right_chars.len()];
    if distance > limit {
        limit + 1
    } else {
        distance
    }
}

fn ctx_text(root: &Path, manifest: &Manifest, full: bool) -> Result<CtxPackage, CliError> {
    let mut included = Vec::new();
    let mut dropped = Vec::new();
    let closing = format!("./run.sh verify module={} --strict\n", manifest.id);
    let budget = BUDGET_CTX.saturating_sub(closing.len() + 16);
    const REASON: &str = "meio: agente sem memória; população: integradores; use --full-content";
    let summary = format!(
        "# semantic-contract (derivado de css_auy::semantic)\nnature: {}\nstatus: {}\noperations: {}\nprojections: {}\n",
        NATURES
            .iter()
            .map(|item| item.as_str())
            .collect::<Vec<_>>()
            .join(","),
        STATUSES
            .iter()
            .map(|item| item.as_str())
            .collect::<Vec<_>>()
            .join(","),
        OPERATIONS
            .iter()
            .map(|item| item.id)
            .collect::<Vec<_>>()
            .join(","),
        PROJECTORS
            .iter()
            .map(|item| item.as_str())
            .collect::<Vec<_>>()
            .join(",")
    );
    let mut output = summary;
    let mut used = output.len();
    included.push("semantic-contract".to_string());
    for raw in &manifest.read_first {
        let path = if raw == "MODULE.md" {
            manifest.path.clone()
        } else {
            safe_path(root, raw)?
        };
        let content = fs::read_to_string(&path)?;
        let header = format!("# {raw}\n");
        let mut slice = content.as_str();
        if used + header.len() + slice.len() > budget {
            if full {
                dropped.push(format!("{raw}: fora do orçamento; {REASON}"));
                continue;
            }
            let remaining = budget.saturating_sub(used + header.len());
            if remaining < 256 {
                dropped.push(format!("{raw}: fora do orçamento; {REASON}"));
                continue;
            }
            slice = truncate_utf8(slice, remaining);
            dropped.push(format!("{raw}: cortado a {remaining} bytes; {REASON}"));
        }
        used += header.len() + slice.len() + 1;
        included.push(raw.clone());
        output.push_str(&header);
        output.push_str(slice);
        output.push('\n');
    }
    output.push_str(&closing);
    Ok((output, included, dropped))
}

fn command_ctx(args: &[String]) -> Result<(String, String), CliError> {
    let manifests = discover()?;
    let manifest = selected_manifest(&manifests, args)?;
    let root = root_dir()?;
    let full = args.iter().any(|item| item == "--full-content");
    let (text, included, dropped) = ctx_text(&root, manifest, full)?;
    let data = format!(
        "{{\"module\":\"{}\",\"bytes\":{},\"included\":{},\"dropped\":{},\"reason\":{},\"package\":{}}}",
        manifest.id,
        text.len(),
        json_array(&included),
        json_array(&dropped),
        if dropped.is_empty() {
            "null".to_string()
        } else {
            json_string_value(&dropped.join("; "))
        },
        json_string_value(&text)
    );
    Ok(("ctx".to_string(), data))
}

fn json_array(items: &[String]) -> String {
    let mut out = String::from("[");
    for (position, item) in items.iter().enumerate() {
        if position != 0 {
            out.push(',');
        }
        out.push_str(&json_string_value(item));
    }
    out.push(']');
    out
}

fn json_string_value(raw: &str) -> String {
    let mut out = String::from("\"");
    push_json_escaped(&mut out, raw);
    out.push('"');
    out
}

fn truncate_utf8(raw: &str, cap: usize) -> &str {
    if raw.len() <= cap {
        return raw;
    }
    let mut end = cap;
    while end > 0 && !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

fn split_argv(command: &str) -> Vec<String> {
    command.split_whitespace().map(str::to_string).collect()
}

fn command_resolves(program: &str, root: &Path) -> bool {
    if program.contains('/') {
        let candidate = if let Some(stripped) = program.strip_prefix("./") {
            root.join(stripped)
        } else {
            PathBuf::from(program)
        };
        return candidate.is_file();
    }
    env::var_os("PATH").is_some_and(|paths| {
        env::split_paths(&paths).any(|directory| directory.join(program).is_file())
    })
}

fn run_captured(
    program: &str,
    args: &[String],
    root: &Path,
) -> Result<(bool, String, String), CliError> {
    let output = Command::new(program)
        .args(args)
        .current_dir(root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()?;
    Ok((
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    ))
}

fn cargo_test_ok(args: &[&str], root: &Path) -> bool {
    let owned = args.iter().map(|item| item.to_string()).collect::<Vec<_>>();
    run_captured("cargo", &owned, root).is_ok_and(|(ok, _, _)| ok)
}

fn cargo_test_counts(args: &[&str], root: &Path) -> (bool, usize) {
    let owned = args.iter().map(|item| item.to_string()).collect::<Vec<_>>();
    match run_captured("cargo", &owned, root) {
        Ok((ok, stdout, _)) => {
            let tests = stdout
                .lines()
                .filter_map(|line| line.strip_prefix("test result: ok. "))
                .filter_map(|line| line.split_whitespace().next())
                .filter_map(|count| count.parse::<usize>().ok())
                .sum();
            (ok, tests)
        }
        Err(_) => (false, 0),
    }
}

fn git_changed_names(root: &Path) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let commands: [&[&str]; 4] = [
        &["diff", "--name-only", "HEAD"],
        &["diff", "--cached", "--name-only", "HEAD"],
        &["show", "--pretty=format:", "--name-only", "HEAD"],
        &["ls-files", "--others", "--exclude-standard"],
    ];
    for command in commands {
        let owned = command
            .iter()
            .map(|item| item.to_string())
            .collect::<Vec<_>>();
        if let Ok((_, stdout, _)) = run_captured("git", &owned, root) {
            for line in stdout.lines() {
                names.insert(line.to_string());
            }
        }
    }
    names
}

fn contains_forbidden_default(content: &str) -> bool {
    [
        "SystemTime::",
        "Instant::now",
        "rand::",
        "thread_rng",
        "std::fs::",
        "File::open",
        "std::env::",
        "resolve(",
        "Instance::",
        "SELECT ",
        "DELETE FROM",
    ]
    .iter()
    .any(|pattern| content.contains(pattern))
}

fn command_test(args: &[String]) -> Result<(String, String), CliError> {
    let manifests = discover()?;
    let manifest = selected_manifest(&manifests, args)?;
    let command = manifest.command("test").ok_or_else(|| {
        CliError::new(
            "commands.live",
            "Comando de teste ausente no manifesto.",
            "Declare commands.test.",
        )
    })?;
    let argv = split_argv(command);
    let program = argv.first().ok_or_else(|| {
        CliError::new("commands.live", "Comando vazio.", "Declare commands.test.")
    })?;
    let root = root_dir()?;
    if !command_resolves(program, &root) {
        return Err(CliError::new(
            "commands.live",
            format!("Comando não resolve: {program}"),
            "Corrija commands.test no manifesto.",
        )
        .with_exit(3));
    }
    let (ok, _, stderr) = run_captured(program, &argv[1..], &root)?;
    if !ok {
        if !stderr.is_empty() {
            eprintln!("{stderr}");
        }
        return Err(CliError::new(
            "repo.test",
            "Testes do módulo falharam.",
            "Corrija a falha e rode o comando novamente.",
        )
        .with_exit(4));
    }
    Ok((
        "test".to_string(),
        format!("{{\"module\":\"{}\",\"status\":\"pass\"}}", manifest.id),
    ))
}

fn all_gates(include_conditional: bool) -> Vec<&'static str> {
    let mut gates = BASE_GATES.to_vec();
    if include_conditional {
        gates.extend_from_slice(&CONDITIONAL_GATES);
        gates.extend_from_slice(&RUST_GATES);
    }
    gates
}

fn verify_self_test() -> Result<(String, String), CliError> {
    let checks = [
        (
            "forbidden_default",
            contains_forbidden_default("Instant::now()"),
        ),
        (
            "clock_port_allowed",
            !contains_forbidden_default("clock.now()"),
        ),
        ("secret_email", contains_secret("pessoa@example.com")),
        ("secret_domain_ok", !contains_secret("billing.invoice")),
        (
            "path_closed",
            safe_path(Path::new("/repo"), "../segredo").is_err(),
        ),
        (
            "suggestion",
            suggest("rendr", &["render".to_string()]).contains("render"),
        ),
    ];
    let mut bad = Vec::new();
    for (name, ok) in checks {
        if !ok {
            bad.push(name);
        }
    }
    if !bad.is_empty() {
        return Err(CliError::new(
            "verify.self_test",
            format!("self-test falhou: {}", bad.join(", ")),
            "Corrija os detectores do repo ou os fixtures do self-test.",
        ));
    }
    let data = "{\"schema\":\"verify-self-test/1\",\"passed\":true,\"cases\":[\"forbidden_default\",\"clock_port_allowed\",\"secret_email\",\"secret_domain_ok\",\"path_closed\",\"suggestion\"]}".to_string();
    Ok(("verify".to_string(), data))
}

fn not_run_reason(id: &str) -> &'static str {
    match id {
        "evidence.semantic" => {
            "biblioteca sem interface direta; registro exclusion-evidence/1 validado como not_verified por tools/semantic_evidence.py"
        }
        "doc.typos" => "binário typos indisponível localmente; CI executa o gate",
        "deps.policy" => "cargo-deny indisponível localmente; CI executa o gate",
        "deps.unused" => "cargo-machete indisponível localmente; CI executa o gate",
        "feature.matrix" => "cargo-hack indisponível localmente; CI executa o gate",
        "quality.sonar" => {
            "servidor SonarQube ausente localmente; CI executa quando SONAR_HOST_URL existe"
        }
        "proof.verus" => "Verus é opcional e não foi adotado para este crate",
        "proof.no_cheating" => "Verus é opcional e não foi adotado para este crate",
        "proof.fmt" => "Verus é opcional e não foi adotado para este crate",
        "agent.measure" => {
            "instrumento externo agent-measure/1 ausente; medição interna é reportada por measure"
        }
        "api.semver" => "sem baseline publicado no crates.io; a primeira publicação é o baseline",
        "pkg.dry_run" => {
            "dry-run de registry exige publicação ordenada de css-auy-macros-core → css-auy-macros → css-auy"
        }
        "obs.instrument.skip_all" => {
            "sem runtime de telemetria em crate no_std; ver docs/ops/telemetria.md"
        }
        "obs.instrument.targets" => {
            "sem runtime de telemetria em crate no_std; ver docs/ops/telemetria.md"
        }
        "obs.instrument.elapsed_ns" => {
            "sem runtime de telemetria em crate no_std; ver docs/ops/telemetria.md"
        }
        "obs.instrument.ab_variant" => {
            "sem runtime de telemetria em crate no_std; ver docs/ops/telemetria.md"
        }
        _ => "gate opcional indisponível neste ambiente; CI executa quando a ferramenta existe",
    }
}

fn command_verify(args: &[String]) -> Result<(String, String), CliError> {
    if args.iter().any(|item| item == "--self-test") {
        return verify_self_test();
    }
    let strict = args.iter().any(|item| item == "--strict");
    let all = args.iter().any(|item| item == "--all");
    let manifests = discover()?;
    let manifest = if all {
        manifests.first().ok_or_else(|| {
            CliError::new(
                "manifest.missing",
                "Nenhum manifesto disponível.",
                "Crie MODULE.md.",
            )
        })?
    } else {
        selected_manifest(&manifests, args)?
    };
    let root = root_dir()?;
    let gates = verify_module(&root, &manifests, manifest);
    let pass = gates.iter().filter(|item| item.status == "pass").count();
    let fail = gates.iter().filter(|item| item.status == "fail").count();
    let not_verified = gates
        .iter()
        .filter(|item| item.status == "not_verified")
        .count();
    let waived = gates.iter().filter(|item| item.status == "waived").count();
    let present = gates.iter().map(|item| item.id).collect::<BTreeSet<_>>();
    let mut not_run = Vec::new();
    let extras = [
        "proof.no_cheating",
        "proof.fmt",
        "agent.measure",
        "api.semver",
        "pkg.dry_run",
        "obs.instrument.skip_all",
        "obs.instrument.targets",
        "obs.instrument.elapsed_ns",
        "obs.instrument.ab_variant",
    ];
    for id in all_gates(true).into_iter().chain(extras) {
        if !present.contains(id) {
            not_run.push(format!(
                "{{\"gate\":{},\"required_at\":\"critical\",\"reason\":{}}}",
                json_string_value(id),
                json_string_value(not_run_reason(id))
            ));
        }
    }
    let waivers = manifest
        .waivers
        .iter()
        .map(|gate| format!(
            "{{\"gate\":{},\"owner\":\"st-all-one\",\"reason\":\"registro em MODULE.md\",\"expires\":\"2027-06-21\",\"residual\":\"ver MODULE.md\",\"next\":\"./run.sh verify\"}}",
            json_string_value(gate)
        ))
        .collect::<Vec<_>>()
        .join(",");
    let data = format!(
        "{{\"schema\":\"gate-report/1\",\"catalog_version\":\"1.0.0\",\"adoption\":{},\"gates\":[{}],\"not_run\":[{}],\"waivers\":[{}],\"summary\":{{\"pass\":{},\"fail\":{},\"not_verified\":{},\"waived\":{},\"not_run\":{}}}}}",
        json_string_value(&manifest.adoption),
        gates.iter().map(gate_json).collect::<Vec<_>>().join(","),
        not_run.join(","),
        waivers,
        pass,
        fail,
        not_verified,
        waived,
        not_run.len()
    );
    let blocked = fail > 0 || (strict && (not_verified > 0 || waived > 0));
    if blocked {
        let error = CliError::new(
            "verify.failed",
            format!("{fail} gate(s) falharam, {not_verified} not_verified e {waived} waived"),
            "Leia os gates com status fail/not_verified/waived e corrija a causa-raiz.",
        )
        .with_exit(4);
        emit(&envelope("verify", &data, Some(&error), &[]));
        std::process::exit(4);
    }
    Ok(("verify".to_string(), data))
}

