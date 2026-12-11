# 03 — API

> **Status: proposta.** A forma geral é contrato; nomes de métodos e assinaturas exatas podem mudar
> até a implementação. O que não pode mudar é o que a API **não** oferece.

> **Estado:** M0–M5 entregues: `CssIdent`, `Class`, `TokenName`, `LayerId`, `LayerOrder`,
> `Element`, `Length<U>`, `Color`, `FontSize`, `Weight`, `TextPair`, `Token`, `Var`, `Initial`,
> `Expr<T>`, `StyleSheet`, `Selector`, `Decl`, `Css`, `StyleSheet::audit()`, `AuditPolicy`,
> `AuditReport`, `audit::file`, `TwClass`, `tw!`, `css!`, `palette!`, `classes!`, `css_static!`,
> `StaticSheet`, `audit::document`, `DocumentContext`, `Composition`, `ClassToken` e a ponte
> `html_auy::ClassToken`. Na API entregue, `Selector::state` devolve `Option<Selector>` e `Var` é
> newtype sobre `TokenName`, não o enum gerado por `palette!`; os exemplos com nomes de domínio são
> ilustrativos.

## 1. O contrato é o builder

A macro é conveniência sobre o builder. Toda garantia provada pela macro existe também no builder;
toda saída da macro é byte-idêntica ao builder equivalente.

```rust
let sheet = StyleSheet::new()
    .palette(Var::ALL)
    .rule(
        LayerId::BASE,
        Selector::element(Element::Body),
        [Decl::text(BODY), Decl::font_size(TypeScale::Body)],
    )?
    .rule(
        LayerId::COMPONENTS,
        Selector::class(Class::Card),
        [
            Decl::background(Var::SurfaceRaised),
            Decl::padding(Space::Md),
            Decl::radius(Radius::Sm),
        ],
    )?;

let css = sheet.render()?;
```

`StyleSheet` não tem construtor público a partir de `String` nem `From<&str>`.

## 2. Tipos centrais

| Tipo | Papel | Invariante |
|---|---|---|
| `StyleSheet` | folha tipada | sempre contém `a11y`; sem construtor de string |
| `LayerId` | identificador de camada | `CssIdent` estático; camadas do consumidor são valores explícitos |
| `LayerOrder` | ordem de camadas | `a11y` depois de toda camada estética; sem duplicatas |
| `Selector` | seletor | classe em components/state/utilities; elemento em reset/base |
| `Decl` | declaração | propriedade da spec + valor do tipo correspondente |
| `CalcProperty` | propriedade de comprimento em `calc_rule` | enum fechado, nomes da spec; nenhuma propriedade dinâmica |
| `CalcExpr` | AST de `calc` por unidade | `Rem`/`Em`/`Ch`/`Pct`/`Dvh`, normalizada na conversão de `Expr<T>` |
| `Length<U>` | comprimento com unidade | `Len = Length<Rem>`; `Em`, `Ch`, `Pct`, `Fr`, `Dvh` distintos |
| `Color` | cor | `[u8; 3]` + luminância relativa em `const fn` |
| `TextPair` | par texto/fundo | AAA por padrão; `aa()` explícito; `large()` exige `FontSize`/`Weight` |
| `Var` | custom property | nome `CssIdent`, `@property` com `inherits` e `initial-value`; `Syntax` validada no emissor |
| `Expr<T>` | expressão tipada | AST de `calc` fechada, normalizada e canônica |
| `CssIdent` | identificador CSS | gramática restrita; sem string crua |
| `StaticSheet` | folha `&'static str` | saída da macro; `const` e sem `alloc` |
| `A11yTheme` | tema da baseline | defaults de sistema; não remove a camada |
| `Space`, `TypeScale`, `Radius`, `Elevation` | escalas | enums gerados da spec |
| `State` | estado | enum fechado |
| `TwClass` | classe Tailwind validada | construtor privado; `ClassToken` |
| `FontSize` | tamanho de texto | novo tipo com `is_large(weight)` |
| `Weight` | peso da fonte | enum fechado |
| `Composition` | composição de folhas | uma declaração `@layer` na ordem resolvida |
| `AuditPolicy` | limites da auditoria | versionada; defaults documentados |
| `AuditReport` | achados | ids estáveis; JSON/SARIF determinístico |

## 3. Camadas

A camada é um identificador validado, não um enum fechado: o consumidor precisa inserir as camadas
do Tailwind e as suas próprias.

```rust
pub struct LayerId(CssIdent<'static>);

impl LayerId {
    pub const TOKENS: Self = Self::from_static("tokens");
    // reset, base, components, state, utilities, a11y, print
    pub fn new(name: &'static str) -> Result<Self, IdentError>;
}

pub struct LayerOrder(Vec<LayerId>);

impl LayerOrder {
    pub fn new(layers: impl IntoIterator<Item = LayerId>) -> Result<Self, LayerOrderError>;
    pub fn with_layer(self, layer: LayerId) -> Result<Self, LayerOrderError>;
```

O default é `tokens, reset, base, components, state, utilities, a11y, print`. `a11y` é obrigatória e
precisa vir depois de toda camada estética; `print` é camada de mídia e pode vir antes ou depois de
`a11y` (o default é depois). `with_layer` insere a camada nova **antes** de `a11y` (e de `print`,
quando este aparece sem `a11y`); a ordem resolve a camada do Tailwind do consumidor sem deixar a
baseline sobrescrita. Regra em camada fora da ordem é erro. `StyleSheet::without_a11y()` não existe.

`LayerOrder::manifest()` emite a declaração global; `StyleSheet::render_without_layer_declaration()`
emite só as regras; `Composition` junta folhas e emite uma única declaração na ordem resolvida.
Regra em `LayerId::PRINT` é envolvida em `@media print` pelo emissor; blocos `@media` da mesma camada
preservam a ordem de registro. `StyleSheet::rule_heads()` expõe camada e seletor de todas as regras,
inclusive `calc_rule`; `StyleSheet::rules()` expõe só as regras com `Decl`.

## 4. Seletores

```rust
Selector::class(Class::Card)
Selector::class(Class::Card).state(State::Hover)
Selector::element(Element::Body)
```

Não existe seletor composto, descendente, de id, de atributo (fora de reset/base), `:has` ou
universal. O seletor é a única porta para a cascata; quanto menor o vocabulário, mais previsível o
resultado.

`Class` e `Var` são `CssIdent` validados; não existe `Class::new(&str)` sem validação.

`Element` é gerado de `spec/css.toml` com os elementos estilizáveis; o CI de integração o compara com
`spec/elements.toml` do `html-auy`. `CssIdent` aceita `[-_a-zA-Z0-9]`, não começa por dígito nem por
`--`; `Var` emite `--<namespace>-<nome>` com namespace default `auy`.

## 5. Valores

- `Length<U>` tem a unidade no tipo: `Len = Length<Rem>`; `Length::rem(125)` = `1.25rem`.
- Aritmética é saturante e verificada; sem `panic` e sem estouro silencioso.
- `Expr<T>` compõe `Value`, `Var`, `Add`, `Sub`, `Mul(Scalar)`, `Div(NonZeroI32)`, `Min`, `Max` e
  `Clamp`. A AST é normalizada (dobramento de constantes, identidades, achatamento, ordem total dos
  operandos comutativos) e o emissor serializa a forma canônica.
- `Var<T>` referencia uma custom property registrada; o `@property` correspondente é emitido no bloco
  de tokens, com `syntax`, `inherits` e `initial-value`. Cores e tema herdam; espaçamento, raio e
  duração não herdam.
- `Color` não é valor de regra direta: a regra referencia `Var`. `Color` existe na paleta e no
  diagnóstico; a conversão OKLCH→sRGB é determinística em ponto fixo inteiro.
- `TextPair::new(fg, bg)` exige AAA em `const`; `TextPair::aa` desce para 4.5:1 de forma explícita e
  auditável; `TextPair::large(fg, bg, size, weight)` usa 3:1 e exige `FontSize`/`Weight` que
  satisfaçam o critério WCAG de texto grande (≥ 24px normal ou ≥ 18,66px negrito).

`@property` usa `inherits: true` para cor/tema e `false` para espaçamento, raio, duração e opacidade.
`initial-value` é obrigatório, válido para a `syntax`, com unidade (`0s` para tempo) e sem `var()`.
`Expr<T>` segue a semântica CSS de `clamp` (inclusive `MIN > MAX`); `Fr` não entra em `calc`.
`StyleSheet::calc_rule(layer, selector, CalcProperty::Gap, Expr::…)` emite a AST canônica sem
aceitar string de `calc`; variáveis usadas na expressão são registradas e exigem `Syntax::Length`.
`.token(Var::X)` emite um token; `.palette(Var::ALL)` emite todos; tokens referenciados são sempre
emitidos. `render()` rejeita `TextPair` cujo token de primeiro plano diverge do par provado
(`TextPairTokenMismatch`) e token de sintaxe incompatível com a propriedade (`TokenSyntaxMismatch`).

## 6. Macros (feature `macros`; `tw!` também sob `tailwind`, D38)

### `palette!`

```rust
palette! {
    namespace = "auy"; // opcional; default = "auy"
    pub enum Var {
        Ink            = oklch(0.24 0.02 250),
        Surface        = oklch(0.98 0.01 250),
        SurfaceRaised  = oklch(0.99 0.01 250),
        Brand          = oklch(0.55 0.14 250),
        Md             = 1rem,
    }
}
```

Gera `enum Var` com `as_str()`, `color() -> Color` (const, para `<color>`), `token() -> Token`,
`ALL` (exaustivo) e `TOKENS` (para `.palette(Var::TOKENS)`). A conversão OKLCH→sRGB roda no crate
de macro, em ponto fixo inteiro com 4096 vetores de paridade; o crate público nunca converte cor.

### `css!`

```rust
css! {
    layers [tokens, reset, base, components, state, utilities, "tailwind", a11y, print];
    // opcional: com `classes`, `components` vira match exaustivo; sem ele, chaves são paths.
    classes Class { Card, Button }
    palette Var { ink = oklch(0.24 0.02 250), surface = oklch(0.98 0.01 250) }
    base {
        body { text: (ink, surface); font-size: body; }
    }
    components {
        Card => { background: surface; padding: md; radius: sm; }
        Card:hover => { background: surface-raised; }
    }
}
```

A chave de `components` é uma variante do enum de classes do consumidor. A macro expande para `match`
exaustivo: variante sem braço é erro de compilação; braço sem variante é erro de resolução de path.
A expansão é uma expressão `Result<StyleSheet, RenderError>`. Identificador nu resolve contra os
enums gerados e da paleta pelo nome único; nome ambíguo é erro.

### `css_static!`

`css_static!` aceita o mesmo subconjunto de `css!` e devolve `StaticSheet(&'static str)`, sem
alocação em runtime. A literal é serializada pelo mesmo AST canônico do builder: declaração de
camadas, `@property` por nome, baseline, regras por camada na ordem de registro. Um teste de bytes
comprova `css_static! == css!?.render()?`.

### `tw!`

```rust
tw!("inline-flex items-center gap-2 rounded-sm px-4 py-2.5 text-sm transition-colors hover:bg-zinc-800");
```

Valida a string em tempo de compilação contra a allowlist gerada e a política de proibições, e
expande para `TwClass` (construtor privado). A string não entra no `StyleSheet`; ela é a classe
Tailwind do consumidor.

Detalhes em [`06-tailwind`](06-tailwind.md).

## 7. Integração com `Class`/`ClassToken`

`TwClass` implementa `html_auy::ClassToken` diretamente sob `document` (trait externa, tipo local).
O `css-auy` define o próprio trait de mesma forma (`fn as_str(self) -> &'static str`) para uso sem a
feature. Não há blanket impl. `Class::of(&[tw!("…")])` funciona sem adaptador.

## 8. Auditores

```rust
// sempre disponível: sobre o valor tipado
for finding in sheet.audit() { /* … */ }

// feature `audit`: CSS de terceiros, com política versionada
for finding in css_auy::audit::file(css_text, &AuditPolicy::default()) { /* … */ }

// features `document` + `audit`: folha × documento, com contexto de classes externas
let context = DocumentContext::new(&markup).tailwind(&tw_css);
for finding in css_auy::audit::document(&sheet, context) { /* … */ }
```

`AuditReport` tem ids estáveis e serialização JSON/SARIF determinística, escrita à mão (sem `serde`).
`AuditPolicy` versionada define `max_input`, `max_depth` e `max_tokens`; exceder é erro com span,
nunca `panic`.

As regras de cada nível estão em [`05-acessibilidade`](05-acessibilidade.md) §4. A ordem dos achados
é determinística: pré-ordem do documento e, dentro dele, a ordem fixa do array de regras.

## 9. Diagnósticos

Mensagem de uma linha: identificador da regra + mensagem. Em `trybuild`, toda mensagem normativa é
um snapshot lido por alguém que não o autor. Erros de resolução de nome listam o token e o mais
próximo.

## 10. O que a API não tem

- `StyleSheet::from_str`, `From<&str>`, `Raw`, `PreEscaped`, `|safe`.
- `Decl::raw`, `Decl::important`, `Selector::id`, `Selector::descendant`, `Selector::universal`.
- Nome de propriedade, elemento, camada, classe ou token como `String` crua; `calc` como string.
- `String` no lugar de `Var` para cor.
- `float` em qualquer assinatura pública.
- Blanket impl de `ClassToken`.
