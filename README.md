# css-auy

**CSS é um artefato, não um texto.** Uma biblioteca Rust para declarar CSS tipado, com saída
canônica byte a byte, baseline `a11y` emitida por construção e auditoria explícita.

Contrato executável: [`MODULE.md`](MODULE.md). Uso: [`USAGE.md`](USAGE.md) e
[`docs/usage/README.md`](docs/usage/README.md). Documentação: [`docs/README.md`](docs/README.md).
Notas: [`CHANGELOG.md`](CHANGELOG.md). Release: [`docs/ops/release.md`](docs/ops/release.md).

## O que é

- Builder tipado (`StyleSheet`), tokens, camadas, cores com contraste em `const fn` e emissor
  determinístico.
- Camada `a11y` sempre presente e por último; sem `without_a11y()`.
- Auditores opcionais (`audit`, `document`) e validação Tailwind (`tw!`) no consumidor.
- `SemanticNode` com projeções `semantic`, `json`, `summary`, `cli`, `voice`, `trace`, `visual`
  e `telemetry` derivadas do mesmo nó.

## O que não é

Não é framework, template engine, VDOM, sanitizador, camada HTTP nem calcula layout ou pintura.
Contraste composto, alvo, foco obscurecido, reflow e leitor de tela pertencem ao `sniff` e ao
consumidor. Os limites são vinculantes em [`docs/design/02-limites.md`](docs/design/02-limites.md).

## Três crates

```text
css-auy-macros-core   spec, parser e codegen; sem proc_macro
        ▲
css-auy-macros        css!, palette!, classes!, tw!
        ▲
css-auy               tokens, folha, emissor, audit, document, Tailwind
```

`html-auy` é integração opcional e unidirecional sob `document`, consumida da versão `0.2.3`
do crates.io.

## Features

| Feature | Habilita | Dependências |
|---|---|---|
| (default) | builder, tokens, emissor, baseline `a11y`, `audit` de folha | nenhuma (`no_std + alloc`) |
| `audit` | `audit::file` para CSS de terceiros | `cssparser` |
| `macros` | `css!`, `css_static!`, `palette!`, `classes!`, `StaticSheet` | `css-auy-macros` |
| `tailwind` | `tw!`, `TwClass` e política de allowlist | `macros` |
| `document` | `audit::document`, `Composition` e ponte com `html-auy` | `audit`, `html-auy`, `html5ever` |

## Comandos

```bash
./run.sh gen --check
./run.sh ctx module=css-auy --brief
./run.sh verify --self-test
./run.sh verify module=css-auy --strict
./run.sh measure
```

`./run.sh verify --strict` é o único sinal de pronto. `stdout` é dado JSON; `stderr` é log.
Exit canônico: 2 inválido, 4 conflito, 5 I/O, 8 schema, 70 interno.

## Requisitos e licença

Rust edition 2024, MSRV 1.92, toolchain de desenvolvimento 1.100. `no_std + alloc` no caminho
padrão. Licença `MIT OR Apache-2.0`; textos em [`LICENSE-MIT`](LICENSE-MIT) e
[`LICENSE-APACHE`](LICENSE-APACHE).
