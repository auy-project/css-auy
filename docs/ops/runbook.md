# Runbook de operação

## Ambiente

- Rust 1.100 no dia a dia; MSRV 1.92 testada em job separado.
- `html-auy 0.2.3` é consumido do crates.io (opcional sob `document`).
- `run.sh` é o único caminho de `gen|index|ctx|test|verify|run|replay|measure|demo|golden`.

## Verificação

```bash
./run.sh gen --check
./run.sh verify --self-test
./run.sh verify module=css-auy --strict
./run.sh measure
```

`stdout` é dado JSON; `stderr` é log. Com `--json`, `stdout` contém
`{success, command, data?, error?, warnings?}`. Exit canônico: 2 inválido, 4 conflito,
5 I/O, 8 schema, 70 interno.

## CI

O workflow `.github/workflows/ci.yml` executa fmt, clippy, testes, docs, links, spec,
supply chain e `./run.sh verify --all --strict` sem checkout irmão; `html-auy 0.2.3` vem do
crates.io e fica travado no `Cargo.lock`.

## Release

Ver [`release.md`](release.md). Publicação exige `CARGO_REGISTRY_TOKEN` e ordem
`css-auy-macros-core → css-auy-macros → css-auy`.

## Rollback

Antes da publicação, reverta o bump e o changelog. Depois, faça yank na ordem inversa e
publique versão de correção; tags não são movidas.
