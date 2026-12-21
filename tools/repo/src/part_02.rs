fn gate(id: &'static str, file: &str, ok: bool, hint: &str, started: Instant) -> Gate {
    let (claim, not_proven) = gate_meta(id);
    Gate {
        id,
        status: if ok { "pass" } else { "fail" },
        claim,
        not_proven,
        file: file.to_string(),
        line: 1,
        hint: hint.to_string(),
        ms: started.elapsed().as_millis(),
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let outcome = dispatch(&args);
    match outcome {
        Ok((command, data)) => {
            if matches!(command.as_str(), "measure" | "golden" | "demo") {
                emit(&data);
            } else {
                emit(&envelope(&command, &data, None, &[]));
            }
        }
        Err(error) => {
            let code = error.exit;
            emit(&envelope("repo", "{}", Some(&error), &[]));
            std::process::exit(code);
        }
    }
}

fn emit(text: &str) {
    let mut stdout = io::stdout().lock();
    drop(stdout.write_all(text.as_bytes()));
    drop(stdout.flush());
}

fn envelope(command: &str, data: &str, error: Option<&CliError>, warnings: &[String]) -> String {
    let mut out = String::from("{\"success\":");
    out.push_str(if error.is_none() { "true" } else { "false" });
    out.push_str(",\"command\":\"");
    push_json_escaped(&mut out, command);
    out.push_str("\",\"data\":");
    out.push_str(data);
    out.push_str(",\"error\":");
    match error {
        Some(failure) => out.push_str(&failure.to_json()),
        None => out.push_str("null"),
    }
    out.push_str(",\"warnings\":[");
    for (position, warning) in warnings.iter().enumerate() {
        if position != 0 {
            out.push(',');
        }
        out.push('"');
        push_json_escaped(&mut out, warning);
        out.push('"');
    }
    out.push_str("]}\n");
    out
}

fn push_json_escaped(out: &mut String, raw: &str) {
    for character in raw.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if other.is_control() => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", u32::from(other));
            }
            other => out.push(other),
        }
    }
}

fn dispatch(args: &[String]) -> Result<(String, String), CliError> {
    let command = args.first().map(String::as_str).ok_or_else(|| {
        CliError::new(
            "unmatched.command",
            "Comando ausente.",
            "Use gen, index, ctx, test, verify, run, replay, measure, golden ou demo.",
        )
    })?;
    match command {
        "gen" => command_gen(args),
        "index" => command_index(args),
        "ctx" => command_ctx(args),
        "test" => command_test(args),
        "verify" => command_verify(args),
        "run" => command_run(args),
        "replay" => command_replay(args),
        "measure" => command_measure(args),
        "golden" => command_golden(args),
        "demo" => command_demo(args),
        other => Err(CliError::new(
            "unmatched.command",
            format!("Comando fora do registro: {other}"),
            format!(
                "Comandos válidos: {}",
                [
                    "gen", "index", "ctx", "test", "verify", "run", "replay", "measure", "golden",
                    "demo"
                ]
                .join(", ")
            ),
        )),
    }
}

fn root_dir() -> Result<PathBuf, CliError> {
    env::current_dir().map_err(CliError::from)
}

fn safe_path(root: &Path, raw: &str) -> Result<PathBuf, CliError> {
    let candidate = Path::new(raw);
    if candidate.is_absolute() {
        return Err(CliError::new(
            "repo.path.open",
            "Caminho absoluto recusado no manifesto.",
            "Declare caminhos relativos à raiz do repositório.",
        ));
    }
    if candidate
        .components()
        .any(|part| matches!(part, Component::ParentDir))
    {
        return Err(CliError::new(
            "repo.path.open",
            "Traversal de diretório recusado no manifesto.",
            "Declare caminhos relativos sem `..`.",
        ));
    }
    Ok(root.join(candidate))
}

fn discover() -> Result<Vec<Manifest>, CliError> {
    let root = root_dir()?;
    let path = root.join("MODULE.md");
    if !path.is_file() {
        return Err(CliError::new(
            "manifest.missing",
            "MODULE.md ausente na raiz.",
            "Crie o manifesto único do módulo na raiz.",
        ));
    }
    Ok(vec![parse_manifest(&root, &path)?])
}

fn parse_manifest(_root: &Path, path: &Path) -> Result<Manifest, CliError> {
    let bytes = fs::read(path)?;
    let text = String::from_utf8(bytes.clone()).map_err(|_| {
        CliError::new(
            "manifest.encoding",
            "MODULE.md não é UTF-8.",
            "Reescreva o manifesto em UTF-8.",
        )
        .with_exit(8)
    })?;
    let front = front_matter(&text)?;
    let yaml = parse_yaml(&front)?;
    let string = |key: &str| -> Result<String, CliError> {
        yaml.text(key).map(str::to_string).ok_or_else(|| {
            CliError::new(
                "manifest.valid",
                format!("Campo obrigatório ausente: {key}"),
                "Preencha o campo no front matter de MODULE.md.",
            )
            .with_exit(8)
        })
    };
    let data = yaml.field("data").ok_or_else(|| {
        CliError::new(
            "manifest.valid",
            "Seção data ausente.",
            "Declare data.tables em MODULE.md.",
        )
        .with_exit(8)
    })?;
    let context = yaml
        .field("context")
        .and_then(|item| item.text("token"))
        .unwrap_or_default()
        .to_string();
    let roles = yaml.field("roles").cloned().unwrap_or(Yaml::Null);
    let commands = yaml.field("commands").cloned().unwrap_or(Yaml::Null);
    let mut invariants = Vec::new();
    if let Some(Yaml::List(items)) = yaml.field("invariants") {
        for item in items {
            if let Yaml::Map(_) = item {
                invariants.push(Invariant {
                    id: item.text("id").unwrap_or_default().to_string(),
                    rule: item.text("rule").unwrap_or_default().to_string(),
                    test: item.text("test").unwrap_or_default().to_string(),
                });
            }
        }
    }
    if invariants
        .iter()
        .any(|item| item.id.is_empty() || item.rule.is_empty() || item.test.is_empty())
    {
        return Err(CliError::new(
            "manifest.valid",
            "Invariante sem id, rule ou test.",
            "Toda invariante precisa de identificador, regra e prova localizada.",
        )
        .with_exit(8));
    }
    if let Some(Yaml::List(items)) = yaml.field("invariants") {
        for item in items {
            let oracle = item.text("oracle").unwrap_or_default();
            let counterexample = item.text("counterexample").unwrap_or_default();
            if !matches!(oracle, "derived" | "expert" | "requester") || counterexample.is_empty() {
                return Err(CliError::new(
                    "manifest.valid",
                    "Invariante exige oracle (derived|expert|requester) e counterexample.",
                    "Preencha oracle e counterexample em MODULE.md.",
                )
                .with_exit(8));
            }
        }
    }
    let adoption = string("adoption")?;
    if !matches!(adoption.as_str(), "core" | "system" | "critical") {
        return Err(CliError::new(
            "manifest.valid",
            format!("adoption fora do conjunto: {adoption}"),
            "Use core, system ou critical.",
        )
        .with_exit(8));
    }
    let waivers = yaml
        .field("waivers")
        .map(|item| match item {
            Yaml::List(items) => items
                .iter()
                .filter_map(|entry| match entry {
                    Yaml::Scalar(value) => Some(value.clone()),
                    _ => None,
                })
                .collect(),
            Yaml::Null | Yaml::Scalar(_) => Vec::new(),
            _ => Vec::new(),
        })
        .unwrap_or_default();
    let manifest = Manifest {
        path: path.to_path_buf(),
        bytes,
        id: string("id")?,
        token: string("token")?,
        name: string("name")?,
        owner: string("owner")?,
        adoption,
        waivers,
        context,
        summary: string("summary")?,
        contracts: yaml
            .field("public")
            .map(|item| item.list("contracts"))
            .unwrap_or_default(),
        operations: yaml
            .field("public")
            .map(|item| item.list("operations"))
            .unwrap_or_default(),
        events: yaml
            .field("public")
            .map(|item| item.list("events"))
            .unwrap_or_default(),
        roles,
        errors: yaml.list("errors"),
        tables: data.list("tables"),
        commands,
        read_first: yaml.list("read_first"),
        golden: yaml.list("golden"),
        dependencies: yaml.list("dependencies"),
        decisions: yaml.list("decisions"),
        invariants,
    };
    if manifest.owner.is_empty() || manifest.id.is_empty() || manifest.token.is_empty() {
        return Err(CliError::new(
            "manifest.valid",
            "owner, id e token são obrigatórios.",
            "Preencha o front matter antes de verificar.",
        )
        .with_exit(8));
    }
    Ok(manifest)
}

fn front_matter(text: &str) -> Result<String, CliError> {
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some("---") {
        return Err(CliError::new(
            "manifest.schema",
            "Front matter ausente.",
            "Comece MODULE.md com `---`.",
        )
        .with_exit(8));
    }
    let mut out = String::new();
    for line in lines {
        if line.trim() == "---" {
            return Ok(out);
        }
        out.push_str(line);
        out.push('\n');
    }
    Err(CliError::new(
        "manifest.schema",
        "Front matter não fechado.",
        "Feche o bloco com `---`.",
    )
    .with_exit(8))
}

#[derive(Debug, Clone)]
struct YamlLine {
    indent: usize,
    text: String,
}

fn parse_yaml(input: &str) -> Result<Yaml, CliError> {
    let lines = input
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim_end();
            if trimmed.trim().is_empty() || trimmed.trim_start().starts_with('#') {
                return None;
            }
            let indent = trimmed.len() - trimmed.trim_start().len();
            Some(YamlLine {
                indent,
                text: trimmed.trim_start().to_string(),
            })
        })
        .collect::<Vec<_>>();
    let mut position = 0usize;
    let value = parse_block(&lines, &mut position, 0)?;
    Ok(value)
}

fn parse_block(lines: &[YamlLine], position: &mut usize, indent: usize) -> Result<Yaml, CliError> {
    if *position >= lines.len() {
        return Ok(Yaml::Null);
    }
    if lines[*position].text.strip_prefix("- ").is_some() || lines[*position].text == "-" {
        return parse_list(lines, position, indent);
    }
    let mut entries = Vec::new();
    while *position < lines.len()
        && lines[*position].indent == indent
        && !lines[*position].text.starts_with("- ")
    {
        let (key, raw) = split_key(&lines[*position].text).ok_or_else(|| {
            CliError::new(
                "manifest.schema",
                "Linha de manifesto inválida.",
                "Use `chave: valor` ou lista com `- valor`.",
            )
            .with_exit(8)
        })?;
        *position += 1;
        let value = if raw.is_empty() {
            parse_child(lines, position, indent)?
        } else {
            parse_scalar(&raw)
        };
        entries.push((key, value));
    }
    Ok(Yaml::Map(entries))
}

fn parse_list(lines: &[YamlLine], position: &mut usize, indent: usize) -> Result<Yaml, CliError> {
    let mut items = Vec::new();
    while *position < lines.len()
        && lines[*position].indent == indent
        && (lines[*position].text.starts_with("- ") || lines[*position].text == "-")
    {
        let rest = lines[*position]
            .text
            .strip_prefix("- ")
            .unwrap_or("")
            .trim()
            .to_string();
        *position += 1;
        if rest.is_empty() {
            items.push(parse_child(lines, position, indent)?);
            continue;
        }
        if split_key(&rest).is_some() {
            let mut entries = Vec::new();
            if let Some((key, raw)) = split_key(&rest) {
                let value = if raw.is_empty() {
                    parse_child(lines, position, indent)?
                } else {
                    parse_scalar(&raw)
                };
                entries.push((key, value));
            }
            while *position < lines.len() && lines[*position].indent > indent {
                let child_indent = lines[*position].indent;
                let child = parse_block(lines, position, child_indent)?;
                if let Yaml::Map(extra) = child {
                    entries.extend(extra);
                } else {
                    return Err(CliError::new(
                        "manifest.schema",
                        "Item de lista misturou mapa e escalar.",
                        "Use itens de lista homogeneous no front matter.",
                    )
                    .with_exit(8));
                }
            }
            items.push(Yaml::Map(entries));
        } else {
            items.push(parse_scalar(&rest));
        }
    }
    Ok(Yaml::List(items))
}

fn parse_child(
    lines: &[YamlLine],
    position: &mut usize,
    parent_indent: usize,
) -> Result<Yaml, CliError> {
    if *position >= lines.len() || lines[*position].indent <= parent_indent {
        return Ok(Yaml::Null);
    }
    let indent = lines[*position].indent;
    parse_block(lines, position, indent)
}

fn split_key(raw: &str) -> Option<(String, String)> {
    let mut quoted = false;
    for (index, character) in raw.char_indices() {
        match character {
            '"' => quoted = !quoted,
            ':' if !quoted => {
                let key = raw[..index].trim();
                let value = raw[index + 1..].trim();
                if key.is_empty() {
                    return None;
                }
                return Some((key.to_string(), value.to_string()));
            }
            _ => {}
        }
    }
    None
}

