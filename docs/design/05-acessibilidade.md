# 05 — Acessibilidade

> **Status: contrato.** A baseline `a11y` é sempre emitida e sempre a última de tela. As regras de
> `audit` são as listadas aqui; adicionar é decisão registrada.

## 1. Três camadas

| Camada | Pergunta | Exemplos | Onde fecha |
|---|---|---|---|
| construção | "esta declaração existe, e é a única forma de dizê-la?" | par de cor, token, unidade, camada | compilação |
| montagem | "esta folha, com este documento, é coerente?" | regra morta, classe sem regra, lista sem semântica, alvo declarado | `audit` offline |
| pintura | "como o navegador pintou?" | contraste composto, oclusão, alvo medido, reflow, foco obscurecido | `sniff`, gate do consumidor |

**Nada da terceira linha vira tipo.** A exceção é o contraste de um par declarado: o par é um valor,
a conta é exata e o resultado é `const`.

## 2. Baseline `a11y`

A camada é emitida por `StyleSheet::new()` e não é sobrescrevível pelo tema do consumidor. Ela contém
apenas regras que mapeiam para um critério WCAG; defaults de design moram em `reset`/`base`.

| Conteúdo | Regra | Critério |
|---|---|---|
| `:focus-visible` | `outline: <ring> solid <token>; outline-offset: <token>` | 2.4.7 / 2.4.11 |
| `@media (forced-colors: active)` | bordas e outlines com cores de sistema; `forced-color-adjust: none` só onde o token for comprovadamente seguro | 1.4.3 / 1.4.6 |
| `@media (prefers-contrast: more)` | espessura de borda e de `outline` sobem um passo | 1.4.6 |
| `@media (prefers-reduced-motion: reduce)` | `scroll-behavior: auto`, `animation-duration: 0s`, `transition-duration: 0s` | 2.3.3 |

`[hidden] { display: none }`, `color-scheme` e `line-height` default saem da baseline: são reset ou
tema. `color-scheme` vira knob tipado; `line-height` mínimo é default de `base`, não de a11y.
`prefers-reduced-data` e `prefers-reduced-transparency` são preferências de custo/conforto: ficam
em `base`/`reset` do consumidor, não na `a11y`. `@media print` (link `href`, `@page`) vive na camada
`print`, não na `a11y`; regra de `print` é envolvida em `@media print` pelo emissor.

Dois pontos justificam a arquitetura:

1. **Não precisa de `!important`.** A ordem de camadas vence especificidade; `LayerOrder` garante que
   a `a11y` é a última camada estética, então uma regra universal (`*`, especificidade 0) nela vence
   qualquer regra de camada anterior. `!important` só seria necessário se o consumidor escrevesse
   CSS **fora de camada** — e é por isso que `audit::file` recusa declaração sem camada.
2. **A camada é valor tipado, não string.** Entra na folha pelo mesmo emissor, com os mesmos testes de
   byte. Um `a11y` vazio não compila porque `StyleSheet::new()` já a contém e `without_a11y()` não
   existe.

A baseline é autossuficiente: `A11yTheme` fornece cores de sistema e tokens reservados (`--auy-*`)
com `@property`; `StyleSheet::new()` usa o default e `with_a11y_theme` customiza sem remover a
camada.

## 3. `TextPair`

O contraste de um par declarado é o único caso de regra pintada que vira valor:

- `TextPair::new(fg, bg)` exige **AAA** (7:1) em `const fn`;
- `TextPair::aa` desce para 4.5:1 de forma explícita e auditável;
- `TextPair::large(fg, bg, size, weight)` usa 3:1 e exige `FontSize`/`Weight` que satisfaçam o
  critério WCAG de texto grande (≥ 24px normal ou ≥ 18,66px negrito);
- alfa só no primeiro plano; fundo do par é opaco por tipo;
- APCA fica fora: usa expoente fracionário, não cabe em `const fn` e não é o critério legal. É campo
  de diagnóstico do `sniff`.

O que o `TextPair` não faz: contraste composto sobre ancestral, opacidade, imagem de fundo, gradiente
ou sobreposição. Isso é pintura.

## 4. `audit`

### 4.1 `StyleSheet::audit()` — estrutural, sempre disponível

| id | Regra |
|---|---|
| `token_unused` | token declarado e não referenciado |
| `token_untyped` | token sem `@property` |
| `layer_rule_mismatch` | propriedade usada fora do escopo da camada |
| `component_without_text_pair` | classe que declara `color` sem `TextPair` |
| `state_without_base` | regra em `state` sem a regra base da mesma classe |
| `custom_property_outside_tokens` | regra que declara `--*` fora da camada `tokens` |

### 4.2 `audit::file(&str)` — CSS de terceiros

Scanner com `cssparser` sobre um subconjunto declarado: regras, at-rules e blocos de declaração;
construção não suportada é erro de parse com span. Aplica as proibições de
[`02-limites`](02-limites.md) §2 e do contrato de CSS emitido:

`no_important`, `no_import`, `no_unlayered`, `no_reverse_order`, `no_list_style_none`,
`no_table_display_override`, `no_outline_removal_without_focus_visible`, `no_transition_all`,
`no_fixed_px_outside_print`, `no_content_visibility_without_intrinsic_size`.

Este nível é o que impede a promessa de determinismo de virar ficção quando o consumidor concatena
um arquivo antigo.

### 4.3 `audit::document(&StyleSheet, DocumentContext)` — folha × documento

Só existe porque as duas pontas são tipadas. Todas as regras são "por declaração", nunca "por
pintura".

O contexto carrega as classes Tailwind conhecidas (parseadas do `tw.css` compilado) ou um prefixo de
namespace; sem isso, toda classe Tailwind vira falso positivo.

| id | Regra |
|---|---|
| `class_without_rule` | classe usada no documento e ausente na folha |
| `rule_without_class` | regra na folha sem uso no documento |
| `table_layout_broken` | `<table>` com classe cujo `display` é `grid`/`flex` |
| `list_semantics_lost` | `<ul>`/`<ol>` com classe que zera marcador |
| `focusable_without_indicator` | focável cuja classe não declara indicador em `:focus-visible` e cujo ancestral também não |
| `text_pair_conflict` | `TextPair` cujo fundo difere do par declarado no ancestral mais próximo |
| `target_below_min` | classe interativa com `min-inline-size`/`min-block-size` < 24px (2.5.8) |

Mensagem de uma linha, `rule` + `message`, ordem determinística: pré-ordem do documento e, dentro
dele, a ordem fixa do array de regras.

## 5. O que a baseline não promete

Contraste real, alvo mínimo medido, foco não obscurecido, reflow, ordem de tabulação, animação
respeitada de fato. Isso é `sniff`; a tabela do §1 continua valendo e nenhum documento pode dizer o
contrário.

## 6. Tailwind

- **Preflight desligado ou substituído** pelo reset do `css-auy`. O preflight zera marcadores de
  lista e mexe em elementos semânticos; isso viola `no_list_style_none` e a semântica nativa.
- **Ordem de camadas vem de `LayerOrder`**, declarada uma vez, com `a11y` e `print` depois das
  camadas do Tailwind.
- **Foco**: `outline-none` só com substituto em `:focus-visible`; a baseline já fornece um, então não
  remova o dela.
- **Listas e tabelas**: `list-none` em `ul`/`ol` e `grid`/`flex` em `<table>` são danos de documento;
  o `audit::document` não os vê quando a regra está no CSS do Tailwind. Ficam no `audit::file` e no
  `sniff`.
- **Contraste**: `text-zinc-500` sobre `bg-zinc-50` é decisão de pintura; o `TextPair` não vê cores do
  Tailwind. O `sniff`/axe é o gate.

## 7. Matriz de responsabilidade

| Regra | Tipo | Macro | `audit` | `sniff` |
|---|---|---|---|---|
| contraste de par declarado | sim | sim | — | confirma |
| contraste composto | não | não | não | sim |
| alvo mínimo | não | não | declarado | medido |
| foco visível | baseline | baseline | indicador declarado | obscurecido |
| semântica de lista/tabela | não | não | sim (folha tipada) | sim (pintado) |
| reflow | não | não | não | sim |
| ordem de tabulação | não | não | não | sim |
