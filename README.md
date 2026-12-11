# css-auy

> **Status:** pré-implementação. Este repositório guarda o contrato de projeto, não a biblioteca.
> Nenhuma API aqui está publicada. Os documentos de `docs/design/` são a fonte de verdade até o
> primeiro release, e toda mudança de contrato passa por eles antes do código.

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

## Exemplo de projeto (ainda não compilável)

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

## Requisitos

- Rust edition 2024, MSRV 1.92; toolchain de desenvolvimento pinada em 1.99.
- `no_std` + `alloc` no crate público; `audit`, `document` e `tailwind` são features opcionais.
  `audit`/`document` podem exigir `std` por causa dos parsers; a árvore normal não.
- Licença: Apache-2.0 no seed atual. A paridade com o `html-auy` (MIT OR Apache-2.0) é uma decisão
  aberta a resolver antes do primeiro release.
