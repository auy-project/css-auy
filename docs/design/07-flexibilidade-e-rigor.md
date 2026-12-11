# 07 — Flexibilidade e rigor

> **Status: decisão de método.** A criatividade é um requisito; a validação em compilação também. Este
> documento define onde cada uma mora.

## 1. O princípio

Um vocabulário fechado responde "quais propriedades existem?". Uma invariante responde "quais
combinações são válidas?". A primeira limita a criatividade; a segunda a canaliza.

O `TextPair` é o modelo: qualquer cor é aceita, desde que o par prove contraste. O objetivo é ter
mais invariantes desse tipo e menos listas fechadas.

## 2. Seis alavancas

| Alavanca | O que abre | Mecanismo Rust | Custo |
|---|---|---|---|
| Vocabulário gerado | mais propriedades e valores | `css.toml` → enums + validadores `const fn` | baixo por item |
| **Álgebra de valores** | composição sem nomes novos | newtypes, `Expr<T>`, `Var<T>`, `const fn` | médio |
| **Gramática literal** | escrever `1.5rem`, `hover:bg-…` | proc-macro com spans e sugestões | médio-alto |
| **Spec do consumidor** | vocabulário próprio do projeto | trait `Spec` + gerador + overlay de `css.toml` | alto |
| Escape contido | o que ninguém previu | CSS do consumidor auditado; `raw!` orçado se aprovado | baixo, com dívida |
| Componentes | variantes de design system | enums/builders em crate separada | organizacional |

A ordem de preferência é: **invariante → composição → gramática validada → vocabulário novo → escape**.

## 3. Onde cada garantia mora

| O que a regra precisa ver | Mecanismo | Exemplo |
|---|---|---|
| o valor sozinho | newtype + `const fn` | contraste, unidade, faixa, inteiro |
| a regra inteira | typestate do builder ou `const` assert no macro | `color` exige `TextPair`; `outline-none` exige `:focus-visible` |
| a folha inteira | `StyleSheet::audit` | token não usado, camada errada, estado sem base |
| a folha + documento | `audit::document` | classe sem regra, `<table>` em `grid`, alvo mínimo |
| a pintura | `sniff`/navegador | contraste composto, oclusão, foco obscurecido |

Nenhuma regra sobe de linha porque a API ficou mais flexível. Essa é a definição operacional de "sem
prejuízo".

## 4. Álgebra de valores

Em vez de aumentar a lista de propriedades, aumente o que cada valor sabe compor:

```rust
pub struct Length<U: Unit>(i32); // unidade no tipo; Len = Length<Rem>

impl<U: Unit> Length<U> {
    pub const fn add(self, other: Self) -> Self;   // saturante, sem panic
    pub const fn clamp(self, min: Self, max: Self) -> Self;
}

pub enum Expr<T> { /* Value, Var, Add, Sub, Mul, Div, Min, Max, Clamp */ }
```

O mesmo vale para `Expr<T>` (soma, subtração, multiplicação por escalar, divisão por não-zero,
mínimo, máximo, `clamp`, referência a variável), `Var<T>` (custom property registrada com
`@property`) e cores (`mix`, `alpha` com regra de posição). O emissor normaliza e serializa a AST
canônica; o determinismo não depende de string e `calc` nunca é texto livre.

## 5. Gramática literal

O `html!` prova o modelo: o usuário escreve a sintaxe da linguagem, o macro parseia em compilação e
rejeita o inválido. O equivalente para CSS:

```rust
tw!("px-4 py-2.5 text-sm font-semibold transition-colors hover:bg-zinc-800");
css_literal!("padding-block: 1.5rem; background: var(--surface);");
```

Não é parser de CSS em runtime; é parser de um **subconjunto da spec** em compilação, com spans e
sugestões. `tw!` valida contra a allowlist gerada e a política; `css_literal!` mapeia para a IR
tipada. É a alavanca que melhor preserva a expertise Tailwind sem abrir mão da checagem.

Contenção: só o que a spec declara, nenhum valor arbitrário, nenhuma propriedade dinâmica, e todos
os erros normativos cobertos por `trybuild`.

`css_literal!` só aceita `calc` se ele parsear para `Expr<T>` com unidades compatíveis.

## 6. Spec do consumidor

```rust
pub trait Spec {
    type Property: PropertySpec;
    type Value: ValueSpec;
}
pub struct StyleSheet<S: Spec> { /* … */ }
```

O gerador produz `PortalSpec` a partir de um `css.toml` do consumidor, sobreposto à spec base. A
baseline `a11y` não pertence ao overlay: `StyleSheet::new()` a inclui por uma bound
(`S: IncludesA11y`), então nenhuma spec criativa consegue removê-la.

Custos: monomorphização, mensagens de erro, documentação e testes gerados por propriedade. É o
endgame do `css-auy` como produto, não o MVP. **Adiado** até haver consumidor externo.

## 7. Escape

Duas formas, com tradeoffs diferentes:

- **CSS do consumidor, fora da folha tipada** (padrão): o exótico vive num `app.css` próprio,
  carregado depois, auditado por `audit::file` e medido pelo `sniff`. A `StyleSheet` continua pura;
  a página carrega dois artefatos.
- **`raw!` dentro da folha** (só com decisão explícita): literal `&'static str`, em camada própria,
  tipo `RawDecl` com sítio embutido (`file!()`/`line!()`) e orçamento no `audit`. É o modelo de
  `unsafe`: contido, marcado, revisado. Nunca em `tokens` ou `a11y`.

O primeiro preserva a identidade do crate; o segundo preserva o artefato único. O padrão é o
primeiro; o segundo exige justificativa e orçamento.

## 8. Componentes

A aplicação vê `Button::primary()`, `Card::raised()`, `CheckRow::new(label)`; só a crate do design
system vê utilities. A fronteira é o `pub` do Rust: o app não consegue nomear uma utility porque o
tipo não a expõe. A criatividade mora onde há revisão; a garantia mora na API consumida.

## 9. Mecanismos Rust

- **Newtype com construtor privado** (parse, don't validate): `TextPair`, `Target`, `Len`, `TwClass`.
- **Trait selada para o núcleo** e trait `Spec` aberta para extensão controlada.
- **`const fn` + `const` assert**: valida no compilador o que é decidível nos valores.
- **Proc-macro com spans** e `#[diagnostic::on_unimplemented]`: erro legível é parte da garantia.
- **Typestate/`PhantomData`** para invariantes de sequência (`Rule<NeedsContrast>` → `Rule<Ready>`).
- **Codegen de TOML versionado** (sem `build.rs`): a spec é fonte de verdade; as tabelas são
  derivadas e checadas no CI.
- **`trybuild` + `proptest` + golden**: a promessa de compilação e o determinismo são testados.
- **Trait de regra de auditoria**: se o vocabulário abre, a auditoria abre junto; as regras de `a11y`
  permanecem fixas.
- **`LayerOrder`** com invariante de `a11y` e **`Expr<T>`** com normalização canônica para `calc`.
- **`CssIdent`** como porta única de nomes CSS.

## 10. Procedimento para uma regra nova

1. É decidível só pelo valor? → tipo/newtype + `const fn`.
2. É decidível por uma regra? → typestate do builder ou `const` assert no macro.
3. É decidível pela folha? → `StyleSheet::audit`.
4. É decidível pela folha + documento? → `audit::document`.
5. Depende da pintura? → `sniff`; **não** vira tipo.
6. Não cabe em nenhuma? → a regra não existe. Não há camada advisory.

Toda regra nova declara a linha do §3 a que pertence, com teste que prova a rejeição.

## 11. O que não fazer

- Abrir construtor de `String` no `StyleSheet`.
- Aceitar nome de propriedade ou elemento dinâmico.
- Mover regra de pintura para o tipo.
- Abrir a spec sem gerar os testes correspondentes.
- Permitir `raw` nas camadas `tokens`/`a11y`.
- Duplicar tokens em dois sistemas (`@theme` e `palette!`) sem fonte única.
- Trocar uma invariante por uma lista fechada só porque é mais fácil de implementar.

## 12. Sequência recomendada

1. Vocabulário gerado + álgebra de valores + `tw!` (cobre a equipe Tailwind).
2. Baseline `a11y` + `audit` de folha.
3. Gramática literal `css_literal!` para o consumidor que quer escrever CSS-like.
4. Spec aberta do consumidor só com consumidor externo.
5. `raw!` só se houver requisito de artefato único e orçamento aprovado.

## 13. Estado da implementação (2026-12-11)

A revisão pós-M5 registrou em [D39](decisoes.md#d39--alcance-da-revisão-de-flexibilidade-2026-12-11)
o que passou a existir e o que continua adiado com gatilho. Em resumo:

| Item | Estado |
|---|---|
| Vocabulário gerado, `CssIdent`, traits seladas, codegen de TOML, `trybuild`/golden | implementados |
| Álgebra de valores (`Length<U>`, `Expr<T>`, `Var`, `calc_rule` com normalização canônica) | implementada; `Var<T>` genérico, `mix` e `alpha` adiados com gatilho (D39) |
| `tw!` e escape contido (`audit::file`) | implementados; `raw!` continua exigindo decisão nova (D8) |
| Componentes via `classes!` e `ClassToken` | implementados; crate de design system separado entra com segundo consumidor |
| Gramática literal `css_literal!` | adiada com gatilho (D10/D39); `css!` continua com valores da spec |
| Spec aberta do consumidor | adiada (D9) |
| Trait extensível de regra de auditoria e `Span` em todo diagnóstico | adiados com gatilho (D11/D39) |

Os quatro cenários de uso cruzado — `html-auy`, nenhum deles, Askama e `tw!` + `css!` no mesmo
escopo — são executados por `examples/e2e/`; ver [10-integracoes](10-integracoes.md) §1 e §2.
