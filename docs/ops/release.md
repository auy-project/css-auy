# Release

## Pré-requisitos

1. `html-auy 0.2.3` disponível no crates.io e resolvido pelo `Cargo.lock` (sem path local).
2. `./run.sh gen --check` e `./run.sh verify --all --strict` verdes duas vezes.
3. `cargo deny check`, `cargo machete`, `typos --config _typos.toml .` quando as ferramentas
   estiverem instaladas; ausência é reportada como `not_run`, nunca como verde inventado.
4. `CARGO_REGISTRY_TOKEN` configurado no ambiente de release.

## Ordem de publicação

1. `css-auy-macros-core`
2. `css-auy-macros`
3. `css-auy`

Cada passo: `cargo package --list -p <crate> --locked`, `cargo package -p <crate> --locked`,
`cargo publish --dry-run -p <crate> --locked`, depois `cargo publish -p <crate> --locked`.
Aguarde o crate aparecer no índice antes do próximo.

## Tag e rollback

A tag anotada `vX.Y.Z` deve corresponder à versão do workspace. Depois da publicação,
`yank` na ordem inversa e nova versão corretiva; a tag não é movida. O registro histórico
do release 0.2.0 está em [`release-0.2.0.md`](release-0.2.0.md).
