# 01 — Arquitetura

> **Status: contrato** para a forma dos crates e das fronteiras; **proposta** para detalhes de
> implementação ainda não exercitados.

## 1. Visão

Três crates em linha, uma spec normativa, tabelas geradas e nenhuma dependência no caminho normal.

```text
css-auy-macros-core   spec, parser de declaração, codegen; sem proc_macro
        ▲
css-auy-macros        css!, palette!, tw!; superfície mínima
        ▲
css-auy               tokens, folha, emissor canônico, audit, validação Tailwind
```

## 2. Pacotes

| Pacote | Responsabilidade | Dependências |
|---|---|---|
| `css-auy-macros-core` | tabela de propriedades/valores gerada, `const fn` de contraste, emissor canônico de declaração, parser da gramática literal | `proc-macro2`, `quote` |
| `css-auy-macros` | `css!`, `palette!`, `tw!`; conversão OKLCH→sRGB em tempo de expansão | `css-auy-macros-core` |
| `css-auy` | `StyleSheet`, `LayerId`/`LayerOrder`, `Selector`, `Decl`, `Length<U>`, `Color`, `TextPair`, `Var<T>`, `Expr<T>`, `CssIdent`, `StaticSheet`, `audit`, `TwClass` | `core`/`alloc`; `audit` → `cssparser`; `document` → `html-auy` + `audit`; `tailwind` → `css-auy-macros/tailwind` |

O crate público é `no_std` + `alloc`. Features opcionais não vazam para a árvore normal.

## 3. Árvore do repositório

```text
css-auy/
  Cargo.toml              # workspace dos três crates
  rust-toolchain.toml     # pin 1.100 (D35); MSRV 1.92 em rust-version
  AGENTS.md
  README.md
  spec/
    css.toml              # fonte normativa do vocabulário CSS
    tailwind.toml         # fonte normativa da allowlist/política Tailwind
  tools/
    gen_css_spec.py       # tabelas + LUTs + baseline a11y; --check
    gen_tw_spec.py        # allowlist.rs + policy.rs; --check
    validate_css_spec.py  # contagens, escopos, rastreabilidade
    check_links.py
    oklch_vectors.json    # paridade Python ↔ Rust
  crates/
    css-auy-macros-core/
    css-auy-macros/
    css-auy/
  examples/portal/        # o portal do html-auy, sem CSS à mão
  fuzz/                   # scanner de folha (feature audit)
  docs/
    design/
```

Estado após M5: existem três crates (`css-auy`, `css-auy-macros`, `css-auy-macros-core`),
`spec/css.toml`, `spec/tailwind.toml`, os geradores de spec/Tailwind/OKLCH, os módulos `audit`,
`tw`, `document` e `composition`, `examples/portal/`, `fuzz/` e os orçamentos de bytes.

## 4. Dependências

```mermaid
flowchart LR
  S[spec/css.toml] -->|gen_css_spec.py| A[css-auy-macros-core]
  S -->|gen_css_spec.py| C[css-auy]
  T[spec/tailwind.toml] -->|gen_tw_spec.py| B[css-auy-macros]
  T -->|gen_tw_spec.py| C
  A --> B
  B --> C
  C -.->|feature audit| P[cssparser]
  C -.->|feature document| H[html-auy + audit]
```

Regras:

- A seta entre crates do projeto é sempre para baixo (macros-core → macros → css-auy).
- `css-auy` → `html-auy` só existe sob `document`.
- `html-auy` → `css-auy` não existe em nenhuma feature, teste ou dev-dependency do `html-auy`.
- `cssparser` só existe sob `audit`.
- O validador Tailwind não adiciona dependência externa: é parser de string gerado pela spec.

## 5. Fronteira com o html-auy

```text
css-auy ──(document)──▶ html-auy + audit
html-auy ──✗──▶ css-auy
```

- `document` habilita `audit::document(&StyleSheet, &str)` e o impl direto de `ClassToken` em `TwClass`; não há blanket impl (D24).
- `html-auy` não reexporta nada de `css-auy`; `css-auy` não altera a árvore normal do `html-auy`.
- A ordem de assets é do consumidor: `html_auy::Asset::style("/assets/app.css")` para a folha tipada e
  `html_auy::Asset::style("/assets/tw.css")` para Tailwind, na ordem declarada.
- A camada `a11y` deve ser a última na ordem global de camadas, mesmo com duas folhas.

Detalhes em [`10-integracoes`](10-integracoes.md).

## 6. Fronteira com Tailwind

Tailwind é autoria do consumidor. O `css-auy` pode:

- validar strings de classe em compilação (`tw!`, feature `tailwind`);
- auditar o CSS compilado do Tailwind (`audit::file`);
- fornecer a baseline `a11y` e os tokens que o tema do consumidor referencia.

O `css-auy` não pode:

- representar utilities no `StyleSheet`;
- gerar utilities de aparência;
- depender do Tailwind no caminho normal;
- prometer `audit::document` para classes Tailwind (ele não vê a regra correspondente).

Detalhes em [`06-tailwind`](06-tailwind.md).

## 7. Fronteira com o sniff

O `sniff` mede o que só o navegador sabe: contraste composto, alvo, foco obscurecido, oclusão,
reflow, animação. Nenhuma regra dessa lista vira tipo no `css-auy`. A regra de ouro é a do
[`23` do html-auy]: nenhum gate substitui o outro.

## 8. no_std, features e lints

- `#![no_std]` com `extern crate alloc` no crate público.
- `default = []`.
- `audit = ["dep:cssparser"]`.
- `document = ["audit", "dep:html-auy", "html-auy/audit"]`.
- `tailwind = ["css-auy-macros/tailwind"]`.
- `audit` e `document` podem exigir `std` (parsers); a árvore normal continua `no_std + alloc`.
- Lints do workspace iguais aos do `html-auy`: `unsafe_code = "forbid"`, `unwrap_used`, `panic`,
  `indexing_slicing`, `arithmetic_side_effects`, `as_conversions`… com **uma** exceção documentada:
  o módulo gerado de LUT/contraste carrega `#[expect]` com motivo, porque a aritmética é a razão de
  ele existir.
- Sem `build.rs`. As tabelas são geradas e versionadas; o CI roda `--check`.

## 9. Versões

- Edition 2024; MSRV 1.92; toolchain de desenvolvimento 1.100 (D35).
- Versão vigente `0.2.0`; os três crates publicam em ordem de dependência.
- Licença do seed: Apache-2.0. Paridade com o `html-auy` (MIT OR Apache-2.0) é decisão aberta.

## 10. Repositório separado

Este projeto vive em repositório próprio, separado do `html-auy`. A integração é por dependência
opcional e versão publicada, não por workspace compartilhado.

Revisitar a separação se:

1. o skew de versão entre `css-auy` e `html-auy` causar falha recorrente de integração;
2. o CI combinado for necessário em toda mudança (hoje é possível por checkout de dois repositórios);
3. a coordenação de releases custar mais que o acoplamento economizaria.

Enquanto nenhum dos três ocorrer, a separação preserva o público, a MSRV e o ciclo de release
independentes do `css-auy`.
