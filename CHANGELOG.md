# Changelog

## [0.2.3] - 2026-12-22

### Corrigido

- `palette!`/`css!` aceitam comprimentos decimais em `rem` (`0.5rem`, `1.25rem`, `-0.75rem`),
  separando número e unidade sem ponto flutuante; fração abaixo de `0.01rem` falha em compilação
  em vez de arredondar (ADR 0010).
- `verify.only_gate` valida em ambas as direções o manifesto e o diretório de ADRs, sem exigir
  ADRs históricos no diff vigente; o helper de diff sem uso foi removido (ADR 0011).
- Metadado `repository` corrigido para `https://github.com/auy-project/css-auy` e documentação de
  uso/versão sincronizada para `0.2.3`.

## [0.2.2] - 2026-12-21

- Adequação ao MAIA/project-guidelines: manifesto único `MODULE.md`, ADRs em `docs/adr/`,
  referências/uso/operação/evidência em `docs/`, configs canônicos e `gate-report/1`.
- `html-auy 0.2.3` consumido do crates.io (opcional sob `document`; ADR 0009).
- `ProjectionKind` ganha `trace`, `visual` e `telemetry` (escalar, sem `value`/`name`).
- `golden/` consolidado em `golden/css-auy/`; `target/` de exemplos removido do índice.
- Versão do workspace e das dependências internas elevada para `0.2.2`, reconciliando as tags
  `v0.2.0`/`v0.2.1` com a primeira publicação no crates.io.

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
- Licença dual `MIT OR Apache-2.0` adotada; textos em `LICENSE-MIT` e `LICENSE-APACHE`.
- Nenhum crate foi publicado por este changelog.
