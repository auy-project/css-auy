# css-auy

> **Status:** M0–M5 concluídos; contrato formalizado em `0.2.0`.
> As garantias e proibições em `docs/design/` continuam sendo a fonte de verdade; cada mudança de
> contrato passa por `docs/design/decisoes.md` antes do código.
> Notas em [`CHANGELOG.md`](CHANGELOG.md) e checklist em [`docs/release/0.2.0.md`](docs/release/0.2.0.md).

**CSS é um artefato, não um texto.** A folha é construída por tipos que só conseguem expressar
declarações válidas, a saída é canônica byte a byte, e o que não é decidível estaticamente **não é
prometido** — é medido pelo navegador.

## O que é

- Uma biblioteca Rust para declarar CSS tipado: tokens, camadas, regras, cores com contraste
  verificado em `const fn`, e emissão determinística.
- Uma camada de acessibilidade emitida por construção, sempre presente e sempre por último na tela.
- Um conjunto de auditores: da folha tipada, de CSS de terceiros e da relação folha × documento.
- Um validador opcional de classes Tailwind (`tw!`), para equipes que escrevem Tailwind no
  consumidor sem abrir mão de erro em compilação.

## O que não é

Não é framework, não é template engine, não é VDOM, não é sanitizador, não é camada HTTP, não abre
navegador e não calcula layout. Não gera utilitários de aparência no núcleo tipado e não substitui o
gate de pintura do consumidor. A lista vinculante está em [`02-limites`](docs/design/02-limites.md).

## Três pilares

| Pilar | Mecanismo | Garantia |
|---|---|---|
| falha em compilação | vocabulário + valores tipados + `const` assert | declaração inválida, token inexistente e par de cor ilegível não compilam |
| determinismo | ordem explícita, zero `HashMap`, zero `float` no crate público, emissor canônico | mesma entrada → mesmos bytes; `ETag` estável |
| acessibilidade | camada `a11y` emitida pelo crate + pares verificados + `audit` folha × documento | o estrutural está garantido; o pintado continua no `sniff` |

## Três crates

```text
css-auy-macros-core   spec, parser de declaração, codegen; sem proc_macro
        ▲
css-auy-macros        css!, palette!, tw!; superfície mínima
        ▲
css-auy               tokens, folha, emissor canônico, audit, validação Tailwind
```

## Relação com html-auy

A integração é **opcional e unidirecional**:

```text
css-auy ──(feature document)──▶ html-auy + audit
html-auy ──✗──▶ css-auy
```

`css-auy` pode conhecer `html-auy`; `html-auy` nunca conhece `css-auy`, nunca reexporta CSS e nunca
emite `<style>`. O contrato completo está em [`10-integracoes`](docs/design/10-integracoes.md).

## Tailwind

Tailwind é uma camada de autoria do **consumidor**, não o modelo da folha tipada. O `css-auy` pode
validar strings de classes em tempo de compilação (`tw!`) e auditar o CSS compilado, mas utilities
não entram no `StyleSheet`. Ver [`06-tailwind`](docs/design/06-tailwind.md).

## Documentação

O índice e a ordem de leitura estão em [`docs/design/README.md`](docs/design/README.md). O registro
das decisões está em [`docs/design/decisoes.md`](docs/design/decisoes.md).
O plano de adesão AIOA é um rascunho, não contrato: [`docs/design/00-plano-aioa.md`](docs/design/00-plano-aioa.md).
O rascunho de defesa e desempenho está em [`docs/design/01-defesa-e-desempenho.md`](docs/design/01-defesa-e-desempenho.md).

## Exemplo de projeto

```rust
// Folha tipada: o builder é o contrato; a macro é açúcar.
let sheet = StyleSheet::new()
    .rule(
        LayerId::COMPONENTS,
        Selector::class(Class::Card),
        [
            Decl::background(Var::SurfaceRaised),
            Decl::padding(Space::Md),
            Decl::radius(Radius::Sm),
            Decl::text(BODY), // TextPair: contraste provado em const fn
        ],
    )?;
let css = sheet.render()?;

// Tailwind no consumidor: a string é validada em compilação, não é o modelo da folha.
html! {
    button type="button"
        class=(Class::of(&[tw!(
            "inline-flex items-center gap-2 rounded-sm bg-zinc-900 px-4 py-2.5
             text-sm font-semibold text-white transition-colors hover:bg-zinc-800"
        )]))
    {
        M::Save
    }
}
```

Exemplo ilustrativo: os nomes de domínio (`Var`, `Space`, `Radius`) vêm da spec/consumidor; o
código compilável está em `examples/portal/`. Usos cruzados e verificáveis — com `html-auy`, sem
ele, com Askama e com `tw!` junto de `css!` no mesmo escopo — estão em `examples/e2e/`.

## Features

| Feature | Habilita | Dependências puxadas |
|---|---|---|
| (default) | builder, tokens, emissor canônico, baseline `a11y` e `StyleSheet::audit()` | nenhuma (`no_std + alloc`) |
| `audit` | `css_auy::audit::file` para CSS de terceiros | `cssparser` |
| `macros` | `css!`, `css_static!`, `palette!`, `classes!` e `StaticSheet` | `css-auy-macros` |
| `tailwind` | `tw!`, `TwClass` e a política da allowlist | `macros` |
| `document` | `audit::document`, `Composition` e a ponte com `html-auy` | `audit`, `html-auy`, `html5ever` |

As macros são explícitas por decisão D38: o caminho padrão continua com árvore normal sem
dependências. `document` implica `audit` porque a auditoria de montagem reusa os limites e os ids
estáveis do auditor de arquivo.

## Requisitos

- Rust edition 2024, MSRV 1.92; toolchain de desenvolvimento pinada em 1.100 (D35).
- `no_std` + `alloc` no crate público; `audit`, `document` e `tailwind` são features opcionais.
  `audit`/`document` podem exigir `std` por causa dos parsers; a árvore normal não.
- Licença: Apache-2.0 no seed atual. A paridade com o `html-auy` (MIT OR Apache-2.0) é uma decisão
  aberta a resolver antes do primeiro release.

## Camada AIOA (aditiva)

O repositório agora expõe um único caminho de trabalho segundo a tese AIOA:

```bash
./run.sh gen --check          # derivados byte-idênticos, sem escrita
./run.sh ctx module=css-auy --brief
./run.sh verify --all --strict
./run.sh measure
```

Cada crate publicado tem `MODULE.md` com dono, token, papéis, comandos e invariantes.
O `repo` gera `index.json` e `golden/<módulo>/<verbo>.json` com sidecar de oito chaves,
roda 14 gates de base na ordem fixa mais `secrets.absent`, `semantic.contract`,
`semantic.exhaustive` e `evidence.semantic`, e devolve erro estruturado com `code`,
`message`, `reproduce`, `hint` e `retryable`. `stdout` é dado; `stderr` é log.

`crates/css-auy/src/semantic.rs` acrescenta `SemanticNode` com `id`, `name`, `nature`,
`value` e `lang`, enums fechados e projeções `semantic`, `json`, `summary`, `cli` e
`voice`. Não existe projeção `a11y`: a camada CSS chamada `a11y` continua sendo uma
camada de cascata emitida por último, não um modo acessível paralelo. Nenhuma assinatura
pública de CSS mudou e a árvore normal continua `no_std + alloc`.

O mapa completo, as três perguntas (custo, exclusão, autoridade), os limites não
provados com dono e próximo comando, e as decisões ligadas ao diff estão em
[`docs/design/12-aioa.md`](docs/design/12-aioa.md) e
[`decisions/`](decisions/). Teste verde fora de `repo verify` é informação, não pronto.
