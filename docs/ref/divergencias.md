# Divergências da revisão MAIA/guidelines

Registro das divergências encontradas na revisão do `css-auy` e o estado após a adequação.

| # | Divergência | Estado | Oráculo |
|---|---|---|---|
| 1 | `html-auy` em 0.2.0 no lock enquanto a versão necessária é 0.2.3 | corrigido; `html-auy 0.2.3` resolvido do crates.io | `Cargo.toml`, `Cargo.lock`, `cargo check --workspace --all-targets --all-features --locked` |
| 2 | `target/` de exemplos versionado (≈745 MiB) | corrigido; removido do índice e ignorado | `.gitignore`, `git ls-files 'examples/*/target'` |
| 3 | Três `MODULE.md` por crate, fora do modelo de módulo único | corrigido; `MODULE.md` raiz | `manifest.valid` |
| 4 | Sem `adoption`, `waivers` e invariantes com `oracle`/`counterexample` | corrigido | `MODULE.md`, `manifest.valid` |
| 5 | Árvore `docs/` sem `adr/`, `ref/`, `usage/`, `ops`, `evidence` | corrigido | `docs/README.md`, `doc.links` |
| 6 | Link quebrado para `../../../FRAMEWORK/...` | corrigido | `tools/check_links.py` |
| 7 | Configs ausentes (`deny`, typos, gitattributes, sonar) | corrigido | `deps.policy`, `quality.sonar.token` |
| 8 | Lints/clippy divergentes do template e `tools/repo` sem herdar workspace | corrigido | `lint.sync`, `lint.clippy` |
| 9 | `ProjectionKind` só com 5 projeções; faltam `trace`, `visual`, `telemetry` | corrigido | `semantic.exhaustive`, `semantic.telemetry` |
| 10 | Sem registro `exclusion-evidence/1` | corrigido com registro honesto `not_verified` | `tools/semantic_evidence.py validate` |
| 11 | `gate-report/1`, `not_run`, `self-test` ausentes no `repo` | corrigido | `./run.sh verify --self-test`, JSON de `verify` |
| 12 | Arquivos legados >500 linhas | exceção ADR 0008, lista fechada | `size.file_length` |
| 13 | Sem workflow de release e versão/tag divergentes | `.github/workflows/release.yml` presente; versão/tag reconciliadas no release `0.2.2`; `html-auy 0.2.3` disponível no crates.io | `docs/ops/release.md`, `.github/workflows/release.yml`, `Cargo.toml` |
| 14 | `docs/release/0.2.0.md` dizia "sem tag" | movido para `docs/ops/release-0.2.0.md` e marcado histórico | `doc.links` |

## Limites não provados

- Pintura, contraste composto, alvo medido, reflow, foco obscurecido e uso real por leitor de
  tela continuam fora do crate e pertencem a `sniff`/amostragem humana. Ver
  [`../ops/telemetria.md`](../ops/telemetria.md) e [`../evidence/semantic/css-library.json`](../evidence/semantic/css-library.json).
- A publicação do `css-auy` ainda não foi exercitada; a integração `document` consome
  `html-auy 0.2.3` do crates.io.
