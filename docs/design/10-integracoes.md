# 10 — Integrações

> **Status: contrato** para a direção das dependências e para a divisão de gates; **proposta** para
> detalhes de wiring ainda não implementados.

## 1. html-auy

```text
css-auy ──(feature document)──▶ html-auy + audit
html-auy ──✗──▶ css-auy
```

Regras:

- `html-auy` nunca depende de `css-auy`, nunca reexporta CSS e nunca emite `<style>`. A integração
  existe só na direção `css-auy → html-auy`.
- A feature `document` habilita `audit::document(&StyleSheet, &str)` e o blanket impl de
  `ClassToken`.
- `html-auy` continua `no_std` + `alloc`; a árvore normal dele não ganha `cssparser` nem nada do
  `css-auy`.
- O `css-auy` declara a versão mínima de `html-auy` que a feature `document` suporta. Skew de versão
  é erro de CI, não surpresa de runtime.

Classes:

```rust
html! {
    button type="button"
        class=(Class::of(&[tw!(
            "inline-flex items-center gap-2 rounded-sm px-4 py-2.5 text-sm font-semibold"
        )]))
    {
        M::Save
    }
}
```

`TwClass` implementa `html_auy::ClassToken` diretamente sob `document`, então `Class::of` aceita o
resultado de `tw!` sem adaptador. Não há blanket impl. Sem a feature `document`, o `css-auy` tem o
próprio trait de mesma forma. Um `classes!` compartilhado pode gerar o enum de classes usado pelos
dois crates.

## 2. Tailwind

O CSS do Tailwind é um artefato do consumidor, compilado no pipeline dele:

- `tw!` valida as strings em compilação;
- a saída é pinada, com hash, sem JIT em runtime;
- a ordem global de camadas é declarada uma vez e verificada no CSS final;
- preflight desligado ou substituído;
- `audit::file` audita o CSS compilado;
- `sniff` mede a pintura.

O detalhe está em [`06-tailwind`](06-tailwind.md).

## 3. sniff

O `sniff` é o gate de pintura do consumidor. Ele não substitui invariante do crate, e nenhuma
invariante do crate dispensa o `sniff`.

```bash
# 1) o crate garantiu o estático
cargo test

# 2) o consumidor mede o que só o browser sabe
sniff capture "$URL" -s "main" --depth 5 > main.jsonl
sniff check main.jsonl --rules
sniff check main.jsonl --uniform
```

O contrato entre os dois é a tabela de decidibilidade: o que o `sniff` mede não vira tipo, e o que o
tipo garante não é remedido como se fosse dúvida.

## 4. Matriz de gates

| Gate | Ferramenta | O que fecha | Não fecha |
|---|---|---|---|
| construção | `css!` + tipos + `tw!` | vocabulário, valor, par de cor, camada, classe Tailwind válida | layout, pintura |
| montagem | `audit::document` | folha × documento, semântica de lista/tabela, alvo declarado | o que o browser compõe |
| pintura | `sniff` | contraste composto, oclusão, foco, reflow, animação | declaração inválida |

Regra de ouro: **nenhum gate substitui o outro**.

## 5. Ordem de camadas e assets

A ordem resolvida desejada é:

```text
tokens < reset < base < components < state < utilities < tailwind < a11y < print
```

- A ordem vem de `LayerOrder` e é declarada uma vez; `a11y` é invariante depois das camadas estéticas.
- O Tailwind fica contido antes de `a11y` e `print`; a forma exata de conter depende da versão do
  Tailwind e é verificada por teste no CSS final, não presumida.
- Os assets são declarados na ordem do código:

```rust
let assets = [
    html_auy::Asset::style("/assets/app.css")?, // folha do consumidor
    html_auy::Asset::style("/assets/tw.css")?,  // Tailwind do consumidor
].into_iter().collect();
```

## 6. CSP, cache e ETag

- `style-src 'self'`; nenhum CSS inline no caminho normal. `style=` do `html-auy` é escape hatch
  auditado e exige decisão de `style-src-attr`.
- Asset com hash: `Cache-Control: public, max-age=31536000, immutable`.
- `ETag` é do consumidor: `sha256` dos bytes finais, na ordem declarada dos assets. O `css-auy` não
  tem dependência de hash.
- SRI usa `sha384` dos mesmos bytes canônicos, calculado no gerador e entregue como `Integrity` ao
  `html-auy`, junto com `CrossOrigin`. A folha não contém digest próprio: bytes canônicos são a
  pré-condição; o hash é derivado, nunca escrito na folha.
- `/sw.js` e o manifest continuam sem hash, por razão técnica do `html-auy`.

### 6.1 Ponte com `template-auy`

`template-auy` não emite CSS e não adiciona propriedades de estilo: ele passa `CssIdent`/`TwClass`
para `html-auy` e declara `AssetKey`. Toda decisão de folha permanece aqui:

- `css.critical` é `html_auy::Asset::style` resolvido no composition root e emitido como um único `<link>` no
  início de `<head>`; o limite de folhas render-blocking continua o de `06` §4;
- `StyleSheet::new()` sempre inclui a camada `a11y` por último; `without_a11y()` não existe e a
  template não pode desligá-la;
- `:focus-visible`, `prefers-reduced-motion`, `prefers-color-scheme`, `prefers-contrast`,
  `forced-colors`, zoom 400% e alvo ≥24 px são regras desta camada ou da checklist manual de F8,
  nunca tipos novos na template;
- `sha384`/SRI é derivado por `auy gen` sobre os bytes canônicos de `Css::as_str()` e entregue como
  `Integrity` + `CrossOrigin` ao `html-auy`; a template não calcula digest;
- uma variante inline de CSS só entra com ADR, medição de LCP/FCP e hash estático em
  `style-src 'sha256-…'` — nunca por request, nunca com `unsafe-inline`.

Se um token ou regra de estilo novo for necessário para uma view, muda `css-auy`/`spec/css.toml` e
seu golden; `template-auy` apenas o nomeia como `CssIdent` ou `AssetKey`.

## 7. Checklist do consumidor

- [ ] Uma fonte de tokens.
- [ ] Ordem global de camadas declarada uma vez.
- [ ] Tailwind pinado, saída com hash, sem JIT em runtime.
- [ ] Preflight desligado/substituído.
- [ ] `tw!` no lugar de string crua.
- [ ] `audit::file` no CI sobre o CSS compilado.
- [ ] `sniff`/axe no e2e.
- [ ] Ordem de assets testada.
- [ ] `ETag` do corpo final.
- [ ] Nenhum `Class::new` cru para classe Tailwind.
- [ ] `LayerOrder` explícito e testado.
- [ ] Tokens com prefixo reservado e sem colisão com o Tailwind.
- [ ] `audit::document` com `DocumentContext` do `tw.css` (ou prefixo).

## 8. O que nunca se inverte

- `html-auy` dependendo de `css-auy`.
- Regra de pintura virando tipo.
- Tailwind virando o modelo do `StyleSheet`.
- `sniff` sendo dispensado porque o crate "já garante acessibilidade".
- `audit` sendo tratado como sanitizador.

## 9. Cenários e2e de usabilidade

`examples/e2e/` é um consumidor standalone com um fixture compartilhado; os quatro cenários usam
os mesmos tokens, classes e bytes de CSS, então a prova é de interoperabilidade, não de duplicação:

| Cenário | Feature | O que prova |
|---|---|---|
| `without_html` | nenhuma | `css!` = builder = `css_static!`, `audit::file`, `ClassToken`, álgebra de valores; sem `html-auy` na árvore |
| `with_html` | `document` | `html!` + `Class::of` com `tw!` e classes tipadas; `audit::document` acha defeito real e fica limpo no caso correto |
| `with_askama` | `askama` | template `.html` recebe `StaticSheet` e classes de `css-auy`; o CSS dentro de `<style>` não sofre escaping e o HTML resultante é auditável |
| `mixed_scope` | `document` (opcional) | `tw!` e `css!` no mesmo escopo, ordem de camadas com `tailwind` antes de `a11y`; também roda sem features |

Askama é dependência **somente** deste exemplo standalone (D39). O crate público não a conhece:
`cargo tree --manifest-path examples/e2e/Cargo.toml --no-default-features -e normal` não contém
`askama` nem `html-auy`. O gate de pintura (`sniff`) continua fora do repositório; nenhum destes
testes afirma medir contraste composto, oclusão, foco obscurecido ou reflow.
