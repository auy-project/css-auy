# AIOA-03 — `repo` como único caminho de pronto

Gatilho: 2026-12-11. Antes da mudança, `rg 'repo verify|manifest.valid|index.fresh' .` não encontrava comando canônico: a CI rodava 20 comandos esparcidos, um teste verde fora dela não era sinal de pronto e não havia índice, golden com sidecar nem erro com `reproduce`. `find golden -name '*.meta.json' | wc -l` devolvia `0`.

População afetada: agentes que precisam de erro acionável em vez de nova varredura, operadores de CI que precisam de latência previsível e mantenedores que precisam comparar o mesmo relatório entre máquinas. Não há efeito consequente no crate: `repo` não publica, cobra, envia, apaga nem altera permissão; `--check` e `--dry-run` são freios, não autorização.

Alternativa real: manter apenas uma etapa de CI com os comandos existentes e documentar a ordem em `AGENTS.md`. Custo medido: a matriz de `docs/design/08-testes.md` lista 20 comandos, dos quais quatro não eram executados em `.github/workflows/ci.yml` (`gen_oklch_vectors.py --check`, `cargo check --manifest-path fuzz/Cargo.toml`, `cargo deny/audit/machete`, `cargo package`). Rejeitada porque não produz envelope, não orça `ctx`, não acumula falhas e não impede que golden seja editado à mão sem rastro.

Escolha: crate `tools/repo` com binário `repo`, sem dependências externas, implementando `gen [--check]`, `index [--all]`, `ctx module=X`, `test module=X`, `verify module=X [--strict|--all]`, `run op=<id> [--projection] [--dry-run]`, `replay` e `measure`. `verify` rota 14 gates de base na ordem fixa mais `secrets.absent`, com `{id,status,file,line,hint,ms}` acumulados. `golden/<módulo>/<verbo>.json` e `.meta.json` são gerados por `repo gen`; sidecar tem exatamente oito chaves na ordem da tese. `run.sh` é a única superfície de shell e não aceita comando arbitrário do chamador.

Consequência: um novo binário entra no workspace e precisa passar `cargo fmt`, `cargo clippy`, `cargo test` e `cargo doc`. `verify --strict` passou a ser o sinal de pronto em `AGENTS.md` e na CI; os comandos antigos permanecem como prova de domínio, não como segundo caminho de verificação. `ctx --brief` é orçado a 12.288 bytes e declara `included`, `dropped` e `reason`. O custo de geração e verificação é medido por `./run.sh measure`, com `runner: "native"` e `elapsed_ms` cobrindo índice, gates e asserções internas — não a suíte completa da CI.

Gatilho de reavaliação: se qualquer gate, desligado por um run isolado, não mudar diff, erro, custo ou uso, ele sai da matriz com ADR ligada ao diff. Comando de prova: `cargo test -p css-auy-repo --locked` (teste `base_gates_keep_the_canonical_order`) e `./run.sh measure`.

## Revisão de release 0.2.0 (2026-12-16)
Escolha: manter `repo` como único caminho de geração, contexto, teste e verificação.
Divergência: nenhuma nova; a matriz de gates e a ordem fixa não mudam.
Prova: `cargo test -p css-auy-repo --locked`.
Licença: D14 decidida por `MIT OR Apache-2.0`; textos em `LICENSE-MIT`/`LICENSE-APACHE`.
Diff de toolchain (1.100) + A/B do bench: mantido; prova `cargo bench -p css-auy --bench render --no-run`.
