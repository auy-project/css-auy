# ADR 0007 — Adequação ao MAIA/guidelines e `html-auy` local 0.2.3

- Status: superado por ADR-0009
- Data: 2026-12-21
- Dono: st-all-one

## Gatilho

A revisão do `css-auy` contra o MAIA e `project-guidelines/` encontrou: três `MODULE.md`
divergindo do modelo de módulo único; `adoption`/`waivers`/invariantes sem `oracle` e
`counterexample`; árvore `docs/` sem `adr/`, `ref/`, `usage/`, `ops/` e `evidence/`;
ausência de linters canônicos/supply chain; artefatos `target/` versionados; link quebrado;
projeções sem `trace`, `visual` e `telemetry`; e dependência `html-auy` apontando 0.2.0
enquanto o checkout local já está em 0.2.3.

## Pedido

Adequar o repositório ao contrato vigente sem quebrar a API pública nem o golden de CSS,
com `html-auy 0.2.3` vinculado localmente enquanto o registry/release do `html-auy` não
estabiliza.

## População afetada

Mantenedores e agentes em contexto limpo (um manifesto e um comando de pronto), integradores
que consomem as projeções semânticas e operadores de CI que precisam de gate-report/1 e
gate verde. Consumidores finais de HTML/CSS continuam dependendo de `sniff` e de evidência
humana; a biblioteca não entrega interface direta.

## Oráculo

`./run.sh gen --check`, `./run.sh verify module=css-auy --strict` duas vezes, `./run.sh measure`,
`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`,
`cargo test --workspace --locked`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features`,
`python3 tools/check_links.py`, `python3 tools/semantic_evidence.py validate` e
`python3 tools/check_file_length.py .`.

## Contraexemplo

Manter três manifestos, remover o ADR de exceção de tamanho ou remover `trace`/`visual`/`telemetry`
de `PROJECTORS` deve produzir `fail` em `manifest.valid`, `size.file_length` ou
`semantic.exhaustive`; alterar `golden/` à mão deve produzir `fail` em `gen.only_path`.

## Alternativa real

Manter a árvore antiga e apenas trocar o número em `Cargo.toml` para `0.2.3`. Custo menor
agora, mas deixa o repositório fora do catálogo de gates, sem evidência de exclusão, sem
`deny.toml` e com documentação duplicada; rejeitada porque perpetua a divergência que a
revisão apontou.

## Escolha

Um `MODULE.md` na raiz com `adoption: critical`, `waivers: []`, contratos por símbolo e
invariantes com `oracle`/`counterexample`; `docs/adr/` recebe as decisões migradas e novas;
`docs/ref`, `docs/usage`, `docs/ops` e `docs/evidence` passam a existir; configs canônicos
(`deny.toml`, `_typos.toml`, `.gitattributes`, `sonar-project.properties`, lints/clippy)
são aplicados; `tools/repo` passa a emitir `gate-report/1` com `claim`/`not_proven`,
`not_run`, self-test e gates Rust; `ProjectionKind` ganha `trace`, `visual` e `telemetry`;
`html-auy` fica em `{ version = "0.2.3", path = "../html-auy/crates/html-auy" }` e o CI
prepara o checkout irmão enquanto a publicação não estiver disponível.

## Consequência

`./run.sh verify module=...` deixa de aceitar múltiplos módulos e `golden/css-auy*/` antigos
são removidos em favor de `golden/css-auy/<verbo>.json`. Arquivos legados acima de 500 linhas
ficam listados em ADR 0008 até a separação por responsabilidade. O gate `evidence.semantic`
recebe registro honesto `not_verified`; para a biblioteca sem interface de produto ele não
bloqueia `verify`, mas o registro permanece visível e datado.

## Não provado

Ausência de amostragem com NVDA/VoiceOver/TalkBack, funcionamento real no navegador,
qualidade de pintura e publicação no crates.io. O gate de evidência não substitui `sniff`.

## Gatilho de reavaliação

`html-auy 0.2.3` estável no crates.io (trocar path por versão de registry), ou `evidence.semantic`
passar a existir para uma superfície de interface do módulo (gate bloqueante), ou
`verify --all --strict` deixar de passar por causa de waiver/exceção.
