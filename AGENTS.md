# css-auy — guia de agentes

Leia [`MODULE.md`](MODULE.md) primeiro; ele é o único manifesto do módulo e vence sobre
documentação derivada. O domínio CSS está em [`docs/design/README.md`](docs/design/README.md) e
as decisões em [`docs/adr/README.md`](docs/adr/README.md). `./run.sh verify --strict` é o único
sinal de pronto; teste verde fora dele é informação.

## Missão

`css-auy` trata CSS como **artefato**: declarações construídas por tipos, saída canônica byte a
byte, camada `a11y` por construção e auditoria explícita. O crate não é framework, template
engine, VDOM, sanitizador nem camada HTTP. O consumidor é dono de I/O, rotas, sessão, headers,
locale, design e gates de navegador.

## Mapa e autoridade

1. [`MODULE.md`](MODULE.md) — identidade, `adoption: critical`, contratos, operações, invariantes.
2. [`docs/design/`](docs/design/README.md) — princípios, limites, API, determinismo, a11y, Tailwind.
3. [`docs/adr/`](docs/adr/README.md) — decisões migradas (`0001`–`0006`), adequação (`0007`),
   exceção de tamanho (`0008`) e consumo do `html-auy` 0.2.3 do registry (`0009`).
4. [`docs/ref/`](docs/ref/README.md), [`docs/usage/`](docs/usage/README.md),
   [`docs/ops/`](docs/ops/runbook.md), [`docs/evidence/`](docs/evidence/README.md).

`spec/*.toml` são normativos; tabelas Rust geradas são derivados. Não edite derivados à mão:
`index.json`, `golden/**`, `docs/ref/api.txt`, `docs/ref/boundary-contracts.jsonl` e tabelas com
marcador `@generated`.

## Superfície única

```bash
./run.sh gen --check
./run.sh ctx module=css-auy --brief
./run.sh test module=css-auy
./run.sh verify --self-test
./run.sh verify module=css-auy --strict
./run.sh measure
```

- `tools/repo` emite envelope `{success, command, data?, error?, warnings?}` e `gate-report/1`
  com `status`, `claim`, `not_proven`, `not_run` e `waivers`; `--strict` bloqueia `fail`,
  `not_verified` e `waived`.
- `html-auy 0.2.3` é consumido do crates.io (opcional sob `document`); o CI não depende de
  checkout irmão. Não inverta a seta: `html-auy` nunca depende de `css-auy`.
- Mudança de contrato, gate, fronteira, dependência ou exceção exige ADR em `docs/adr/` no mesmo diff.

## Regras duras

1. Sem `unsafe`; `no_std + alloc` no crate público padrão.
2. Lints negam `unwrap_used`, `expect_used`, `panic`, `unreachable`, indexação, aritmética não
   verificada, `as` e impressão; allow exige `reason`.
3. Sem dependência normal no crate público; features explícitas (`audit`, `macros`, `tailwind`,
   `document`). Sem `build.rs`.
4. `StyleSheet` não aceita `String` crua nem `From<&str>`; `calc` só via `Expr<T>`; `!important`
   não existe.
5. A camada `a11y` é sempre emitida e é a última; `without_a11y()` não existe.
6. Nenhuma regra de pintura (contraste composto, oclusão, alvo, reflow, foco obscurecido) vira
   tipo; isso é `sniff`.
7. Tailwind é autoria do consumidor e não amplia o `StyleSheet`.
8. Saída canônica: sem `HashMap`, relógio, locale, float ou ordem implícita.
9. `SemanticNode` é a base única; `trace`, `visual` e `telemetry` derivam do mesmo nó. `telemetry`
   carrega apenas escalares e nunca `value`/`name`.
10. Erro público tem `code`, `message`, `reproduce`, `hint` e `retryable`, sem ecoar valor sensível.
11. Nome de classe/token/layer/animação é `CssIdent`; unidade em `Length<U>`; `a11y` depois de
    toda camada estética.
12. Documentação e comentários em pt-BR; `SKILL.md`, `llms.txt` e `llms-full.txt` em inglês.

## Validação

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --no-default-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked
python3 tools/check_links.py
python3 tools/check_file_length.py .
python3 tools/semantic_evidence.py validate
python3 -m unittest discover -s tools/tests -v
./run.sh gen --check
./run.sh verify --self-test
./run.sh verify module=css-auy --strict
./run.sh measure
```

Supply chain quando disponível: `cargo deny check`, `cargo machete`, `typos --config _typos.toml .`,
`cargo audit`. Ferramenta ausente vira `not_run` no `verify`, nunca verde inventado.

## Checklist de aceitação

- [ ] Preserva CSS como artefato, sem runtime e sem `String` crua.
- [ ] Compila com `--all-features` e sem features; árvore normal `no_std + alloc`.
- [ ] `a11y` presente e por último; `LayerOrder` intacto.
- [ ] Identificadores por `CssIdent`; `calc` por `Expr<T>`; unidade no tipo.
- [ ] Projeções derivadas de `SemanticNode`; telemetria sem PII.
- [ ] Testes cobrem o caminho alterado (golden, trybuild, audit, unidade, tw).
- [ ] Spec, tabelas geradas, golden, `index.json` e docs sincronizados.
- [ ] Nenhuma regra de pintura virou tipo.
- [ ] ADR no mesmo diff quando contrato/gate/fronteira/exceção mudou.
- [ ] MSRV, clippy, docs, links e `verify --strict` passam.
