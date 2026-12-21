fn contains_secret(raw: &str) -> bool {
    if raw.contains("/home/") || raw.contains("/tmp/") || raw.contains("/Users/") {
        return true;
    }
    for token in [
        "sk-",
        "bearer ",
        "password=",
        "secret=",
        "-----BEGIN",
        "http://",
        "https://",
    ] {
        if raw.to_lowercase().contains(token) {
            return true;
        }
    }
    for word in raw.split_whitespace() {
        if let Some((local, domain)) = word.split_once('@')
            && !local.is_empty()
            && domain.contains('.')
        {
            return true;
        }
    }
    looks_like_uuid(raw)
}

fn looks_like_uuid(raw: &str) -> bool {
    for candidate in raw.split(|character: char| !character.is_ascii_hexdigit() && character != '-')
    {
        let parts = candidate.split('-').collect::<Vec<_>>();
        if parts.len() != 5 {
            continue;
        }
        let lengths = [8_usize, 4, 4, 4, 12];
        if parts.iter().zip(lengths).all(|(part, length)| {
            part.len() == length && part.chars().all(|character| character.is_ascii_hexdigit())
        }) {
            return true;
        }
    }
    false
}

fn walk_rs(directory: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(directory) else {
        return out;
    };
    let mut entries = entries.filter_map(Result::ok).collect::<Vec<_>>();
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            out.extend(walk_rs(&path));
        } else if path.extension() == Some(OsStr::new("rs")) {
            out.push(path);
        }
    }
    out
}

fn semantic_failure(error: SemanticError) -> CliError {
    CliError::new(error.code(), error.message(), error.hint())
}

fn projection_options() -> Vec<String> {
    PROJECTORS
        .iter()
        .map(|kind| kind.as_str().to_string())
        .collect()
}

fn selected_or_first<'a>(
    manifests: &'a [Manifest],
    args: &[String],
) -> Result<&'a Manifest, CliError> {
    if args.iter().any(|item| item.starts_with("module=")) {
        selected_manifest(manifests, args)
    } else {
        manifests
            .first()
            .ok_or_else(|| CliError::new("manifest.missing", "Nenhum módulo.", "Rode repo gen."))
    }
}

fn requested_projection(args: &[String]) -> Result<String, CliError> {
    let mut kind = String::from("semantic");
    let mut items = args.iter();
    while let Some(item) = items.next() {
        if item == "--projection" {
            kind = items
                .next()
                .ok_or_else(|| {
                    CliError::new(
                        "unmatched.projection",
                        "Projeção ausente.",
                        "Passe --projection=<kind> ou --projection <kind>.",
                    )
                })?
                .clone();
        } else if let Some(value) = item.strip_prefix("--projection=") {
            kind = value.to_string();
        }
    }
    Ok(kind)
}

fn ensure_unambiguous_operation(
    manifests: &[Manifest],
    args: &[String],
    requested: &str,
) -> Result<(), CliError> {
    let owners = manifests
        .iter()
        .filter(|item| item.operations.iter().any(|name| name == requested))
        .map(|item| item.id.as_str())
        .collect::<Vec<_>>();
    if owners.len() > 1 && !args.iter().any(|item| item.starts_with("module=")) {
        return Err(CliError::new(
            "unmatched.operation",
            format!("Operação ambígua: {requested}"),
            format!("Passe module=<id>. Donos: {}", owners.join(", ")),
        ));
    }
    Ok(())
}

fn run_projection<'a>(
    manifests: &'a [Manifest],
    args: &[String],
    requested: &str,
    kind: &str,
) -> Result<(&'a Manifest, &'static Operation, String), CliError> {
    ensure_unambiguous_operation(manifests, args, requested)?;
    let manifest = selected_or_first(manifests, args)?;
    let operation = find_operation(requested).ok_or_else(|| {
        let options = OPERATIONS
            .iter()
            .map(|item| item.id.to_string())
            .collect::<Vec<_>>();
        CliError::new(
            "unmatched.operation",
            format!("Operação desconhecida: {requested}"),
            format!(
                "Operações válidas: {}. {}",
                options.join(", "),
                suggest(requested, &options)
            ),
        )
    })?;
    let projector = ProjectionKind::parse(kind).map_err(semantic_failure)?;
    let node = SemanticNode::new(
        format!("{}.{}", manifest.id, operation.id),
        operation.name,
        Nature::Action,
        format!("op:{}", operation.id),
        "pt-BR",
    )
    .map_err(semantic_failure)?
    .with_status(Status::Saved);
    Ok((manifest, operation, project(projector, &node)))
}

fn command_run(args: &[String]) -> Result<(String, String), CliError> {
    let manifests = discover()?;
    let requested = args
        .iter()
        .find_map(|item| item.strip_prefix("op="))
        .ok_or_else(|| {
            CliError::new(
                "unmatched.operation",
                "op ausente.",
                "Passe op=<id> do registro fechado.",
            )
        })?;
    let kind = requested_projection(args)?;
    let options = projection_options();
    if !options.contains(&kind) {
        return Err(CliError::new(
            "unmatched.projection",
            format!("Projeção fora do registro: {kind}"),
            format!("Projeções válidas: {}", options.join(", ")),
        ));
    }
    let (_, operation, projection) = run_projection(&manifests, args, requested, &kind)?;
    let dry_run = args.iter().any(|item| item == "--dry-run");
    let data = format!(
        "{{\"operation\":\"{}\",\"projection\":\"{}\",\"dry_run\":{},\"output\":{}}}",
        operation.id,
        projector_name(&kind)?,
        dry_run,
        json_string_value(&projection)
    );
    Ok(("run".to_string(), data))
}

fn projector_name(kind: &str) -> Result<&'static str, CliError> {
    ProjectionKind::parse(kind)
        .map(ProjectionKind::as_str)
        .map_err(semantic_failure)
}

fn command_demo(_args: &[String]) -> Result<(String, String), CliError> {
    let manifests = discover()?;
    let (_, _, projection) = run_projection(&manifests, &[], "render", "semantic")?;
    Ok(("demo".to_string(), projection))
}

fn command_golden(args: &[String]) -> Result<(String, String), CliError> {
    let manifests = discover()?;
    let manifest = selected_or_first(&manifests, args)?;
    let verb = args
        .iter()
        .find_map(|item| item.strip_prefix("trace="))
        .map(str::to_string)
        .or_else(|| manifest.golden.first().cloned())
        .ok_or_else(|| {
            CliError::new("unmatched.trace", "trace ausente.", "Passe trace=<verbo>.")
        })?;
    if !manifest.golden.contains(&verb) {
        return Err(CliError::new(
            "unmatched.trace",
            format!("Trace fora do registro: {verb}"),
            format!("Traces válidos: {}", manifest.golden.join(", ")),
        ));
    }
    Ok((
        "golden".to_string(),
        golden_payload(&root_dir()?, manifest, &verb)?,
    ))
}

fn command_replay(args: &[String]) -> Result<(String, String), CliError> {
    let manifests = discover()?;
    let manifest = selected_manifest(&manifests, args)?;
    let verb = args
        .iter()
        .find_map(|item| item.strip_prefix("trace="))
        .ok_or_else(|| {
            CliError::new("unmatched.trace", "trace ausente.", "Passe trace=<verbo>.")
        })?;
    let sidecar =
        fs::read_to_string(sidecar_path(&root_dir()?, manifest, verb)).unwrap_or_default();
    if sidecar.is_empty() {
        return Err(CliError::new(
            "policy.mismatch",
            "Trilha selada ausente.",
            "Rode `repo gen` antes de replay.",
        )
        .with_exit(3));
    }
    if !sidecar.contains(&format!("\"format\":\"{FORMAT}\"")) {
        return Err(CliError::new(
            "ast.version",
            "Versão de sidecar desconhecida.",
            "Rode `repo gen` com a versão atual.",
        )
        .with_exit(8));
    }
    let golden = golden_payload(&root_dir()?, manifest, verb)?;
    let current = sha256(golden.as_bytes());
    if !sidecar.contains(&format!("\"golden_sha256\":\"{current}\"")) {
        return Err(CliError::new(
            "ast.signature",
            "Assinatura do golden divergente.",
            "Rode `repo gen` ou reverta a edição manual.",
        )
        .with_exit(8));
    }
    Ok((
        "replay".to_string(),
        format!(
            "{{\"module\":\"{}\",\"trace\":\"{}\",\"status\":\"replayed\"}}",
            manifest.id, verb
        ),
    ))
}

fn command_measure(args: &[String]) -> Result<(String, String), CliError> {
    let started = Instant::now();
    let _ = args;
    let manifests = discover()?;
    let root = root_dir()?;
    let index = index_payload(&manifests);
    if fs::read(root.join("index.json")).unwrap_or_default() != index.as_bytes() {
        return Err(CliError::new(
            "index.fresh",
            "Índice divergente antes da medição.",
            "Rode `repo index --all`.",
        )
        .with_exit(4));
    }
    let batches: [&[&str]; 4] = [
        &["test", "-q", "--locked", "-p", "css-auy-repo"],
        &["test", "-q", "--locked", "-p", "css-auy", "--lib"],
        &["test", "-q", "--locked", "-p", "css-auy", "--test", "aioa"],
        &[
            "test",
            "-q",
            "--locked",
            "-p",
            "css-auy-macros-core",
            "--lib",
        ],
    ];
    let mut tests_ok = true;
    let mut tests = 0usize;
    for batch in batches {
        let (ok, passed) = cargo_test_counts(batch, &root);
        tests_ok &= ok;
        tests += passed;
    }
    let mut failures = 0usize;
    let mut assertions = 0usize;
    for manifest in &manifests {
        let gates = verify_module(&root, &manifests, manifest);
        assertions += gates.len();
        failures += gates.iter().filter(|item| item.status == "fail").count();
    }
    let golden = golden_payload(&root, &manifests[0], &manifests[0].golden[0])?;
    let elapsed = started.elapsed().as_millis();
    let data = format!(
        "{{\"language\":\"rust\",\"system\":\"css-auy\",\"status\":\"{}\",\"tests\":{},\"assertions\":{},\"gates\":{},\"golden_sha256\":\"{}\",\"elapsed_ms\":{},\"runner\":\"native\"}}",
        if tests_ok && failures == 0 && tests > 0 {
            "pass"
        } else {
            "fail"
        },
        tests,
        assertions,
        all_gates(true).len(),
        sha256(golden.as_bytes()),
        elapsed
    );
    Ok(("measure".to_string(), data))
}

