fn rust_gates(root: &Path, _manifest: &Manifest) -> Vec<Gate> {
    let mut out = Vec::new();
    // `evidence.semantic` é registrado em `not_run` para a biblioteca sem interface direta;
    // o registro exclusion-evidence/1 é validado por `tools/semantic_evidence.py validate`.
    let fmt_ok = cargo_ok(&["fmt", "--all", "--", "--check"], root);
    out.push(gate(
        "fmt.check",
        "workspace",
        fmt_ok,
        "Rode cargo fmt --all.",
        Instant::now(),
    ));
    let size_ok = command_ok("python3", &["tools/check_file_length.py", "."], root);
    out.push(gate(
        "size.file_length",
        ".",
        size_ok,
        "Separe o arquivo ou registre exceção em ADR.",
        Instant::now(),
    ));
    let lints_ok = fs::read_to_string(root.join("Cargo.toml"))
        .unwrap_or_default()
        .lines()
        .filter(|line| {
            line.starts_with("disallowed_")
                || line.starts_with("unused_footnote")
                || line.starts_with("redundant_homepage")
                || line.starts_with("assert_is_empty")
                || line.starts_with("missing_safety_doc")
        })
        .count()
        >= 6
        && fs::read_to_string(root.join("tools/repo/Cargo.toml"))
            .unwrap_or_default()
            .contains("workspace = true");
    out.push(gate(
        "lint.sync",
        "Cargo.toml",
        lints_ok,
        "Atualize lints canônicos e herde no tools/repo.",
        Instant::now(),
    ));
    let clippy_ok = cargo_ok(
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
        root,
    );
    out.push(gate(
        "lint.clippy",
        "workspace",
        clippy_ok,
        "Corrija os warnings do clippy.",
        Instant::now(),
    ));
    let clippy_min_ok = cargo_ok(
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--no-default-features",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
        root,
    );
    out.push(gate(
        "lint.clippy.min",
        "workspace",
        clippy_min_ok,
        "Corrija o clippy sem features padrão.",
        Instant::now(),
    ));
    let doc_ok = command_env_ok(
        "cargo",
        &[
            "doc",
            "--workspace",
            "--no-deps",
            "--all-features",
            "--locked",
        ],
        root,
        "RUSTDOCFLAGS",
        "-D warnings",
    );
    out.push(gate(
        "doc.build",
        "workspace",
        doc_ok,
        "RUSTDOCFLAGS='-D warnings' cargo doc --all-features.",
        Instant::now(),
    ));
    let links_ok = command_ok("python3", &["tools/check_links.py"], root);
    out.push(gate(
        "doc.links",
        "docs/",
        links_ok,
        "Corrija links relativos quebrados.",
        Instant::now(),
    ));
    if command_exists("typos") {
        let ok = command_ok("typos", &["--config", "_typos.toml", "."], root);
        out.push(gate(
            "doc.typos",
            ".",
            ok,
            "Corrija erros ortográficos ou o dicionário.",
            Instant::now(),
        ));
    }
    let unit_ok = cargo_ok(&["test", "-q", "--workspace", "--lib", "--locked"], root);
    out.push(gate(
        "test.unit",
        "workspace",
        unit_ok,
        "Corrija testes unitários.",
        Instant::now(),
    ));
    let integration_ok = cargo_ok(&["test", "-q", "--workspace", "--tests", "--locked"], root);
    out.push(gate(
        "test.integration",
        "workspace",
        integration_ok,
        "Corrija testes de integração.",
        Instant::now(),
    ));
    let compile_fail_ok = cargo_ok(
        &[
            "test",
            "-q",
            "-p",
            "css-auy",
            "--test",
            "macro_fail",
            "--locked",
        ],
        root,
    );
    out.push(gate(
        "test.compile_fail",
        "crates/css-auy/tests/macro_fail.rs",
        compile_fail_ok,
        "Atualize snapshots trybuild.",
        Instant::now(),
    ));
    let e2e_ok = command_ok(
        "cargo",
        &["test", "--manifest-path", "examples/e2e/Cargo.toml"],
        root,
    );
    out.push(gate(
        "test.e2e",
        "examples/e2e",
        e2e_ok,
        "Corrija os exemplos e2e/portal.",
        Instant::now(),
    ));
    let property_ok = cargo_ok(&["test", "-q", "--workspace", "--locked", "property"], root);
    out.push(gate(
        "test.property",
        "workspace",
        property_ok,
        "Corrija testes de propriedade.",
        Instant::now(),
    ));
    let no_default_ok = cargo_ok(
        &[
            "test",
            "-q",
            "--workspace",
            "--no-default-features",
            "--locked",
        ],
        root,
    );
    out.push(gate(
        "test.no_default",
        "workspace",
        no_default_ok,
        "Corrija a árvore sem features padrão.",
        Instant::now(),
    ));
    if command_exists("cargo-deny") || cargo_subcommand("deny") {
        let ok = cargo_ok(&["deny", "check"], root);
        out.push(gate(
            "deps.policy",
            "deny.toml",
            ok,
            "Corrija licenças, advisories ou bans.",
            Instant::now(),
        ));
    }
    if command_exists("cargo-machete") {
        let ok = command_ok("cargo-machete", &[], root);
        out.push(gate(
            "deps.unused",
            "workspace",
            ok,
            "Remova dependências sem uso.",
            Instant::now(),
        ));
    }
    if command_exists("cargo-hack") || cargo_subcommand("hack") {
        let ok = cargo_ok(
            &[
                "hack",
                "check",
                "--workspace",
                "--each-feature",
                "--all-targets",
                "--locked",
            ],
            root,
        );
        out.push(gate(
            "feature.matrix",
            "workspace",
            ok,
            "Corrija a matriz de features.",
            Instant::now(),
        ));
    }
    let api_ok = command_ok("python3", &["tools/gen_api.py", "--check"], root);
    out.push(gate(
        "api.snapshot",
        "docs/ref/api.txt",
        api_ok,
        "Rode python3 tools/gen_api.py.",
        Instant::now(),
    ));
    let identity_ok = ["css-auy", "css-auy-macros", "css-auy-macros-core"]
        .iter()
        .all(|name| {
            let text = fs::read_to_string(root.join("crates").join(name).join("Cargo.toml"))
                .unwrap_or_default();
            [
                "name",
                "version.workspace",
                "license.workspace",
                "repository.workspace",
                "readme",
                "publish.workspace",
                "documentation",
                "description",
                "keywords",
                "categories",
            ]
            .iter()
            .all(|key| text.contains(key))
        });
    out.push(gate(
        "manifest.identity",
        "crates/*/Cargo.toml",
        identity_ok,
        "Complete a identidade de publicação dos três crates.",
        Instant::now(),
    ));
    let pkg_ok = cargo_ok(
        &[
            "package",
            "--list",
            "-p",
            "css-auy-macros-core",
            "--locked",
            "--allow-dirty",
        ],
        root,
    );
    out.push(gate(
        "pkg.check",
        "crates/css-auy-macros-core",
        pkg_ok,
        "Corrija o pacote do crate núcleo.",
        Instant::now(),
    ));
    let sonar_token_ok = !read_tree_contains(root, "SONAR_TOKEN=sqa_");
    out.push(gate(
        "quality.sonar.token",
        ".",
        sonar_token_ok,
        "Remova token Sonar versionado.",
        Instant::now(),
    ));
    if command_exists("sonar-scanner") && env::var_os("SONAR_HOST_URL").is_some() {
        let ok = command_ok("sonar-scanner", &[], root);
        out.push(gate(
            "quality.sonar",
            "sonar-project.properties",
            ok,
            "Corrija o quality gate do Sonar.",
            Instant::now(),
        ));
    }
    let obs_ok = !fs::read_to_string(root.join("crates/css-auy/Cargo.toml"))
        .unwrap_or_default()
        .to_lowercase()
        .contains("telemetry");
    out.push(gate(
        "obs.instrument.coverage",
        "crates/css-auy/Cargo.toml",
        obs_ok,
        "Crate no_std não deve carregar runtime de telemetria.",
        Instant::now(),
    ));
    out
}

fn collect_pub_symbols(sources: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let split = |text: &str| {
        text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .filter(|word| !word.is_empty())
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    for content in sources {
        let mut in_use = false;
        for line in content.lines() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("//") {
                continue;
            }
            if trimmed.starts_with("pub use ") {
                in_use = true;
            }
            if in_use {
                for word in split(trimmed) {
                    if !matches!(
                        word.as_str(),
                        "pub" | "use" | "as" | "self" | "super" | "crate"
                    ) {
                        out.insert(word);
                    }
                }
                if trimmed.contains(';') {
                    in_use = false;
                }
                continue;
            }
            for prefix in [
                "pub mod ",
                "pub fn ",
                "pub const ",
                "pub static ",
                "pub struct ",
                "pub enum ",
                "pub trait ",
                "pub type ",
            ] {
                if let Some(rest) = trimmed.strip_prefix(prefix)
                    && let Some(name) = split(rest).into_iter().next()
                {
                    out.insert(name);
                }
            }
        }
    }
    out
}

fn command_exists(program: &str) -> bool {
    env::var_os("PATH")
        .is_some_and(|paths| env::split_paths(&paths).any(|dir| dir.join(program).is_file()))
}

fn cargo_subcommand(name: &str) -> bool {
    command_exists(&format!("cargo-{name}"))
}

fn command_ok(program: &str, args: &[&str], root: &Path) -> bool {
    let owned = args.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    run_captured(program, &owned, root).is_ok_and(|(ok, _, _)| ok)
}

fn cargo_ok(args: &[&str], root: &Path) -> bool {
    command_ok("cargo", args, root)
}

fn command_env_ok(program: &str, args: &[&str], root: &Path, key: &str, value: &str) -> bool {
    Command::new(program)
        .args(args)
        .current_dir(root)
        .env(key, value)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn read_tree_contains(root: &Path, needle: &str) -> bool {
    for dir in ["crates", "docs", ".github", "examples"] {
        let base = root.join(dir);
        if !base.exists() {
            continue;
        }
        let mut stack = vec![base];
        while let Some(current) = stack.pop() {
            let Ok(entries) = fs::read_dir(current) else {
                continue;
            };
            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();
                if path.is_dir() {
                    if path
                        .file_name()
                        .is_some_and(|n| n == "target" || n == ".git")
                    {
                        continue;
                    }
                    stack.push(path);
                } else if path.is_file() {
                    if let Ok(text) = fs::read_to_string(&path) {
                        if text.contains(needle) {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

