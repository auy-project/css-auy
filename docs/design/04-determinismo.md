# 04 — Determinismo

> **Status: contrato.** A forma canônica da saída é promessa pública: mudá-la muda o `ETag` do
> consumidor e exige release minor com nota de changelog.

## 1. O contrato de bytes

A saída é canônica nesta ordem exata:

1. `@layer` na ordem exata de `LayerOrder` — uma vez, primeiro. O default é
   `tokens, reset, base, components, state, utilities, a11y, print`; camadas do consumidor entram
   antes de `a11y`.
2. Blocos `@property`, ordenados por **nome de token** (`BTreeMap`), cada um com `syntax`, `inherits`
   e `initial-value`. Nomes usam `CssIdent` e prefixo reservado (`--auy-*`) por padrão.
   `@property` não é regra de estilo: não conta como declaração fora de camada.
3. Regras por camada na ordem de `LayerOrder` e, dentro da camada, na **ordem de registro**.
   Nunca sort: em CSS a ordem é semântica.
4. `\n` apenas; sem BOM, sem comentário, sem linha em branco dupla; o arquivo termina com `\n`.
5. Uma declaração por linha, `prop: value;`, indentação de 2 espaços, seletor em linha própria.
6. Números: inteiros em centésimos, fração com no máximo duas casas e zeros à direita removidos
   (`1.25rem`, `1.2rem`, `1rem`); `0` sem unidade no topo da declaração; dentro de `calc`, o zero
   carrega a unidade (`0rem`, `0%`). Sem notação científica (D36).
7. `calc` só existe via `Expr<T>`: forma normalizada, `calc(...)` para aritmética, `min()`/`max()`/
   `clamp()` no topo, parênteses mínimos por precedência, espaços canônicos em ` + `, ` - `, ` * `,
   ` / `. Nenhum `calc` aninhado redundante.
8. Cores: `#rrggbb` minúsculo quando opaco; `oklch(L C H / A)` só quando houver alfa; `rgb()` nunca.
   A conversão OKLCH→sRGB é ponto fixo inteiro; `f64` transcendental não entra na saída.

## 2. O que não existe, e por quê

| Não existe | Por quê |
|---|---|
| `HashMap`/`HashSet` em caminho de emissão | iteração não determinística; use `BTreeMap`/`Vec` |
| `f32`/`f64` no crate público | unidades são inteiros; a única conversão de cor é na macro |
| hash de escopo | classes são vocabulário do consumidor; colisão se resolve por prefixo |
| `DefaultHasher` | randomizado por processo e instável entre releases |
| ordem de declaração do `struct` como ordem de saída | a ordem é o `Vec` de regras, não o fonte |
| comentário no CSS emitido | o artefato é mínimo e estável; comentário é da fonte Rust |
| `f64` transcendental na conversão de cor | ponto fixo inteiro e vetores de referência |
| ordem de `@layer` fixada pela primeira ocorrência | `LayerOrder` explícito e teste da ordem resolvida |

Se algum dia um hash for inevitável, o algoritmo é fixo, documentado e testado com vetores; nunca
`DefaultHasher`.

## 3. Macro e builder

A saída da macro é **byte-idêntica** à do builder equivalente. Um teste golden compara os dois. Isso
impede que a conveniência da macro vire um segundo emissor com regras próprias.

## 4. Testes do contrato

- `insta` com três fixtures: portal, documentação e formulário denso; comparação byte a byte.
- `proptest` afirmando:
  - `a == b ⇒ render(a) == render(b)`;
  - a emissão é independente da ordem de inserção de tokens;
  - a emissão é independente da ordem de declaração de regras apenas quando a ordem é explicitamente
    normalizada (não é: regras preservam registro).
- Um teste que falha se `HashMap` aparecer no caminho de emissão (grep no código gerado ou lint).
- `LayerOrder`: golden da declaração e da ordem resolvida com Tailwind; `trybuild` para `a11y` fora de último.
- `Expr`: `proptest` de normalização idempotente, comutatividade, associatividade e `render(e) == render(normalize(e))`.
- OKLCH: vetores de referência **inteiros** (não `f64`) para todas as amostras da paleta.

## 5. Tailwind e o artefato composto

O CSS do Tailwind é um **artefato separado**, não gerado pelo `css-auy`:

- versão pinada, lockfile commitado, saída com hash de conteúdo;
- sem `latest`, sem CDN de terceiro no caminho recomendado;
- sem JIT em runtime;
- a ordem das classes no atributo `class` não muda a cascata do Tailwind (ele ordena as utilities na
  própria camada), então a ordenação/deduplicação de `Class::of` é segura;
- a ordem dos **arquivos** importa: a declaração global de `@layer` deve acontecer uma vez, no
  primeiro CSS carregado, e vir de `LayerOrder`; `a11y` e `print` ficam depois das camadas do
  Tailwind. Se o Tailwind for carregado em `@layer tailwind`, essa camada precisa estar no
  `LayerOrder` antes de `a11y`.

O `ETag` da página composta é do consumidor: `sha256` dos bytes finais, na ordem declarada dos assets.
O `css-auy` não tem dependência de hash e não calcula `ETag`.

## 6. Onde o determinismo pode quebrar

| Fonte | Mitigação |
|---|---|
| Tailwind com versão flutuante | pin + lockfile + hash no nome |
| concatenação manual de CSS legado | `audit::file` no CI do consumidor |
| ordem de `<link>` trocada | ordem de assets é a ordem do código; teste de assets |
| token duplicado em duas folhas | uma fonte de verdade por token |
| `@layer` declarado duas vezes com ordens diferentes | declaração única global; teste da ordem resolvida |
