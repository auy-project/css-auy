# css-auy 0.2.0 (histórico)

> **Estado histórico:** preparação de 2026-12-16; existem tags locais/remotas `v0.2.0` e
> `v0.2.1` apontando para commits cujo `Cargo.toml` ainda declara `0.2.0`. O processo
> vigente está em [`release.md`](release.md); a reconciliação de versão/tag foi feita no
> release `0.2.2`.

## O que entrou

- Workspace e dependências internas em `0.2.0`.
- `CHANGELOG.md` com a consolidação de M0–M5.
- Integração opcional com `html-auy` sob a feature `document`.
- README e documentos de arquitetura/roadmap.

## Ordem de publicação

1. `css-auy-macros-core`
2. `css-auy-macros`
3. `css-auy`

## Rollback

Antes da publicação: reverter o bump e o `CHANGELOG.md`. Depois da publicação: yank dos
crates na ordem inversa e uma versão de correção; a tag não é movida.
