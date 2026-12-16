# Changelog

Todas as mudanças notáveis de `css-auy` ficam aqui. O formato segue
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) e a versão segue `0.x` com minor para
qualquer quebra de compilação.

## [0.2.0] - 2026-12-16

Primeira versão formal do contrato M0–M5. A API é a mesma linha `0.x`; a integração opcional com
`html-auy` acompanha `html-auy 0.2.0`.

### Added

- Núcleo tipado de CSS: tokens, camadas, seletores, declarações e valores fechados.
- Emissor canônico determinístico, sem `HashMap` no crate público e com ordem explícita.
- Baseline `a11y` emitida pelo crate, sempre presente e por último na tela.
- `audit::file` para a folha tipada e `audit::document` para a relação folha × documento, sob a
  feature `document`.
- Validação de classes Tailwind (`TwClass`/`tw!`) sem misturar utilities no `StyleSheet`.
- Macros `css!`, `palette!`, `classes!`, `css_static!` e `StaticSheet`.
- `Composition` e integração opcional e unidirecional com `html-auy`.
- Fuzz, portal de exemplo e suíte e2e de usabilidade.

### Changed

- Versão do workspace e das dependências internas elevada de `0.1.0` para `0.2.0`.
- Dependência opcional de `html-auy` alinhada a `0.2.0`.

### Limits

- Contraste **pintado** continua no `sniff`/navegador; o crate garante o estrutural.
- A decisão de licença D14 continua aberta; o crate permanece `Apache-2.0` até decisão registrada.
- Nenhum crate foi publicado por este changelog.
