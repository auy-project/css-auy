fn parse_scalar(raw: &str) -> Yaml {
    let value = raw.trim();
    if value == "[]" {
        return Yaml::List(Vec::new());
    }
    if value.starts_with('[') && value.ends_with(']') {
        let inside = &value[1..value.len() - 1];
        let items = inside
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(|item| Yaml::Scalar(unquote(item)))
            .collect();
        return Yaml::List(items);
    }
    Yaml::Scalar(unquote(value))
}

fn unquote(raw: &str) -> String {
    let value = raw.trim();
    if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
        value[1..value.len() - 1].replace("\\\"", "\"")
    } else {
        value.to_string()
    }
}

fn sha256(bytes: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state = [
        0x6a09e667_u32,
        0xbb67ae85,
        0x3c6ef372,
        0xa54ff53a,
        0x510e527f,
        0x9b05688c,
        0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_length = u64::try_from(bytes.len())
        .unwrap_or(u64::MAX)
        .saturating_mul(8);
    let mut message = bytes.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_length.to_be_bytes());
    for chunk in message.chunks_exact(64) {
        let mut words = [0_u32; 64];
        for index in 0..16 {
            let offset = index * 4;
            words[index] = u32::from_be_bytes([
                chunk[offset],
                chunk[offset + 1],
                chunk[offset + 2],
                chunk[offset + 3],
            ]);
        }
        for index in 16..64 {
            let small_zero = words[index - 15].rotate_right(7)
                ^ words[index - 15].rotate_right(18)
                ^ (words[index - 15] >> 3);
            let small_one = words[index - 2].rotate_right(17)
                ^ words[index - 2].rotate_right(19)
                ^ (words[index - 2] >> 10);
            words[index] = words[index - 16]
                .wrapping_add(small_zero)
                .wrapping_add(words[index - 7])
                .wrapping_add(small_one);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h) = (
            state[0], state[1], state[2], state[3], state[4], state[5], state[6], state[7],
        );
        for index in 0..64 {
            let big_one = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choose = (e & f) ^ ((!e) & g);
            let temp_one = h
                .wrapping_add(big_one)
                .wrapping_add(choose)
                .wrapping_add(K[index])
                .wrapping_add(words[index]);
            let big_zero = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let temp_two = big_zero.wrapping_add(majority);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp_one);
            d = c;
            c = b;
            b = a;
            a = temp_one.wrapping_add(temp_two);
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }
    state.iter().map(|value| format!("{value:08x}")).collect()
}

fn manifests_hash(manifests: &[Manifest]) -> String {
    let mut joined = Vec::new();
    for manifest in manifests {
        joined.extend_from_slice(&manifest.bytes);
        joined.push(b'\n');
    }
    format!("sha256:{}", sha256(&joined))
}

fn contract_schema(manifest: &Manifest, verb: &str) -> String {
    format!("{}/{verb}/1", manifest.id)
}

fn input_fingerprint(manifest: &Manifest, verb: &str) -> String {
    let canonical = format!(
        "{}|{}|{}",
        manifest.id,
        verb,
        contract_schema(manifest, verb)
    );
    format!("sha256:{}", sha256(canonical.as_bytes()))
}

fn golden_path(root: &Path, manifest: &Manifest, verb: &str) -> PathBuf {
    root.join("golden")
        .join(&manifest.id)
        .join(format!("{verb}.json"))
}

fn sidecar_path(root: &Path, manifest: &Manifest, verb: &str) -> PathBuf {
    root.join("golden")
        .join(&manifest.id)
        .join(format!("{verb}.meta.json"))
}

fn golden_payload(root: &Path, manifest: &Manifest, verb: &str) -> Result<String, CliError> {
    let mut anchor = Vec::new();
    for contract in manifest.source_files(root) {
        anchor.extend_from_slice(&fs::read(contract)?);
    }
    let registered = find_operation(verb);
    let operation_label = registered.map_or(verb, |item| item.id);
    let node = SemanticNode::new(
        format!("{}.{}", manifest.id, verb),
        registered.map_or(manifest.name.as_str(), |item| item.name),
        Nature::Action,
        format!("sha256:{}", sha256(&anchor)),
        "pt-BR",
    )
    .map_err(semantic_failure)?
    .with_status(Status::Saved);
    let mut out = String::from("{\"module\":\"");
    push_json_escaped(&mut out, &manifest.id);
    out.push_str("\",\"verb\":\"");
    push_json_escaped(&mut out, verb);
    out.push_str("\",\"contract_schema\":\"");
    push_json_escaped(&mut out, &contract_schema(manifest, verb));
    out.push_str("\",\"semantic\":");
    out.push_str(&node.to_json());
    out.push_str(",\"operations\":[");
    for (position, name) in manifest.operations.iter().enumerate() {
        if position != 0 {
            out.push(',');
        }
        out.push('"');
        push_json_escaped(&mut out, name);
        out.push('"');
    }
    out.push_str("],\"invariants\":[");
    for (position, invariant) in manifest.invariants.iter().enumerate() {
        if position != 0 {
            out.push(',');
        }
        out.push('"');
        push_json_escaped(&mut out, &invariant.id);
        out.push('"');
    }
    out.push_str("],\"summary\":\"");
    push_json_escaped(&mut out, &manifest.summary);
    out.push_str("\",\"events\":");
    out.push_str(&manifest.events.len().to_string());
    out.push_str(",\"operation\":\"");
    push_json_escaped(&mut out, operation_label);
    out.push_str("\"}\n");
    Ok(out)
}

fn sidecar_payload(golden: &str, manifest: &Manifest, verb: &str) -> String {
    let mut out = String::from("{\"format\":\"");
    out.push_str(FORMAT);
    out.push_str("\",\"generator\":\"");
    out.push_str(GENERATOR);
    out.push_str("\",\"module\":\"");
    push_json_escaped(&mut out, &manifest.id);
    out.push_str("\",\"verb\":\"");
    push_json_escaped(&mut out, verb);
    out.push_str("\",\"contract_schema\":\"");
    push_json_escaped(&mut out, &contract_schema(manifest, verb));
    out.push_str("\",\"input_fingerprint\":\"");
    out.push_str(&input_fingerprint(manifest, verb));
    out.push_str("\",\"marker\":\"");
    push_json_escaped(&mut out, MARKER);
    out.push_str("\",\"golden_sha256\":\"");
    out.push_str(&sha256(golden.as_bytes()));
    out.push_str("\"}\n");
    out
}

fn index_payload(manifests: &[Manifest]) -> String {
    let mut out = String::from("{\"version\":1,\"marker\":\"");
    push_json_escaped(&mut out, MARKER);
    out.push_str("\",\"manifestsHash\":\"");
    out.push_str(&manifests_hash(manifests));
    out.push_str("\",\"modules\":[");
    for (position, manifest) in manifests.iter().enumerate() {
        if position != 0 {
            out.push(',');
        }
        out.push_str("{\"id\":\"");
        push_json_escaped(&mut out, &manifest.id);
        out.push_str("\",\"token\":\"");
        push_json_escaped(&mut out, &manifest.token);
        out.push_str("\",\"owner\":\"");
        push_json_escaped(&mut out, &manifest.owner);
        out.push_str("\",\"context\":{\"token\":\"");
        push_json_escaped(&mut out, &manifest.context);
        out.push_str("\"}");
        out.push_str(",\"roles\":{");
        for (role_position, role) in ["contract", "use_case", "world", "proof"]
            .iter()
            .enumerate()
        {
            if role_position != 0 {
                out.push(',');
            }
            out.push('"');
            out.push_str(role);
            out.push_str("\":[");
            for (item_position, item) in manifest.role(role).iter().enumerate() {
                if item_position != 0 {
                    out.push(',');
                }
                out.push('"');
                push_json_escaped(&mut out, item);
                out.push('"');
            }
            out.push(']');
        }
        out.push_str("},\"operations\":[");
        for (op_position, operation) in manifest.operations.iter().enumerate() {
            if op_position != 0 {
                out.push(',');
            }
            out.push('"');
            push_json_escaped(&mut out, operation);
            out.push('"');
        }
        out.push_str("],\"commands\":{");
        for (command_position, command) in ["test", "verify", "context"].iter().enumerate() {
            if command_position != 0 {
                out.push(',');
            }
            out.push('"');
            out.push_str(command);
            out.push_str("\":\"");
            if let Some(value) = manifest.command(command) {
                push_json_escaped(&mut out, value);
            }
            out.push('"');
        }
        out.push_str("}}\n");
    }
    out.push_str("],\"dependencies\":[");
    let mut dependency_items = Vec::new();
    for dependency in manifests {
        for raw in &dependency.dependencies {
            let (to, via) = raw.split_once('@').unwrap_or((raw.as_str(), "contract"));
            let mut item = String::from("{\"from\":\"");
            push_json_escaped(&mut item, &dependency.id);
            item.push_str("\",\"to\":\"");
            push_json_escaped(&mut item, to);
            item.push_str("\",\"via\":\"");
            push_json_escaped(&mut item, via);
            item.push_str("\"}");
            dependency_items.push(item);
        }
    }
    out.push_str(&dependency_items.join(","));
    out.push_str("]}\n");
    out
}

fn command_gen(args: &[String]) -> Result<(String, String), CliError> {
    let check = args.iter().any(|item| item == "--check");
    let root = root_dir()?;
    let manifests = discover()?;
    let index = index_payload(&manifests);
    let mut expected: Vec<(PathBuf, String)> = vec![(root.join("index.json"), index)];
    for manifest in &manifests {
        for verb in &manifest.golden {
            let golden = golden_payload(&root, manifest, verb)?;
            expected.push((golden_path(&root, manifest, verb), golden.clone()));
            expected.push((
                sidecar_path(&root, manifest, verb),
                sidecar_payload(&golden, manifest, verb),
            ));
        }
    }
    let mut generated = 0usize;
    for (path, payload) in expected {
        if check {
            let current = fs::read(&path).unwrap_or_default();
            if current != payload.as_bytes() {
                return Err(CliError::new(
                    "gen.only_path",
                    format!("Derivado divergente: {}", path.display()),
                    "Rode `repo gen` para regenerar; nunca edite derivados à mão.",
                )
                .with_exit(4));
            }
        } else {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&path, payload.as_bytes())?;
            generated += 1;
        }
    }
    let data = format!(
        "{{\"generated\":{generated},\"modules\":{},\"check\":{}}}",
        manifests.len(),
        check
    );
    Ok(("gen".to_string(), data))
}

fn command_index(args: &[String]) -> Result<(String, String), CliError> {
    let check = args.iter().any(|item| item == "--check");
    let all = args.iter().any(|item| item == "--all");
    if !all && !check {
        return Err(CliError::new(
            "repo.scope",
            "Varredura global exige --all.",
            "Use `repo index --all` ou `repo index --check`.",
        ));
    }
    let root = root_dir()?;
    let manifests = discover()?;
    let payload = index_payload(&manifests);
    if check {
        let current = fs::read(root.join("index.json")).unwrap_or_default();
        if current != payload.as_bytes() {
            return Err(CliError::new(
                "index.fresh",
                "Índice divergente dos manifestos.",
                "Rode `repo index --all`.",
            )
            .with_exit(4));
        }
    } else {
        fs::write(root.join("index.json"), payload.as_bytes())?;
    }
    Ok((
        "index".to_string(),
        format!("{{\"manifestsHash\":\"{}\"}}", manifests_hash(&manifests)),
    ))
}

fn selected_manifest<'a>(
    manifests: &'a [Manifest],
    args: &[String],
) -> Result<&'a Manifest, CliError> {
    let selected = args
        .iter()
        .find_map(|item| item.strip_prefix("module="))
        .ok_or_else(|| {
            CliError::new(
                "repo.scope",
                "module ausente.",
                "Passe module=<id> ou module=<token>.",
            )
        })?;
    let options = manifests
        .iter()
        .map(|item| item.id.clone())
        .collect::<Vec<_>>();
    manifests
        .iter()
        .find(|item| item.id == selected || item.token == selected)
        .ok_or_else(|| {
            CliError::new(
                "unmatched.module",
                format!("Módulo fora do conjunto: {selected}"),
                format!(
                    "Módulos válidos: {}. {}",
                    options.join(", "),
                    suggest(selected, &options)
                ),
            )
        })
}

fn suggest(input: &str, options: &[String]) -> String {
    let normalized = normalize(input);
    let mut best: Option<(usize, &String)> = None;
    for option in options {
        let distance = levenshtein(&normalized, &normalize(option), 24);
        match best {
            Some((current, _)) if distance >= current => {}
            _ => best = Some((distance, option)),
        }
    }
    match best {
        Some((distance, option)) if distance * 2 <= option.len() => format!("Sugestão: {option}."),
        _ => String::from("Sem sugestão determinística."),
    }
}

fn normalize(raw: &str) -> String {
    raw.to_lowercase()
        .chars()
        .filter(|character| !matches!(character, ':' | '-' | '_'))
        .collect()
}

