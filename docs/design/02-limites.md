# 02 — Limites

> **Status: contrato.** A lista de proibições deste documento é vinculante. Cada item só sai daqui
> por decisão registrada em [`decisoes.md`](decisoes.md).

## 1. A fronteira

O `css-auy` decide três coisas e só três:

1. **construção** — a declaração existe e é a única forma de dizê-la;
2. **montagem** — a folha e o documento são coerentes entre si;
3. **nada além disso** — pintura é do navegador e do `sniff` do consumidor.

A tabela completa de decidibilidade está em [`00-principios`](00-principios.md) §4. Este documento
aplica a fronteira ao vocabulário concreto.

## 2. Proibições por ausência de API

Não é lint: é a tabela que não tem a linha, o enum que não tem a variante ou o `Selector` que não
tem o construtor. Cada linha aparece no código gerado como ausência provada por teste.

| Proibido | Motivo | Onde é impedido |
|---|---|---|
| `!important` | a ordem de camadas resolve; `!important` quebra a previsão | `Decl` não tem construtor |
| `float`, `clear` | layout legado; ordem visual imprevisível | tipo |
| `position`, `z-index`, `inset`, `top/right/bottom/left` | ordem visual, oclusão, stacking fora do modelo | tipo |
| `order`, `flex-direction: *-reverse` | ordem visual ≠ ordem do DOM (WCAG 1.3.2/2.4.3) | tipo |
| `list-style` | destrói semântica de lista | tipo |
| `content` | conteúdo gerado sem alternativa textual | tipo |
| `display: contents` | remove a caixa de foco/estrutura | tipo |
| `visibility` | use `display` | tipo |
| `height`/`width` físicos | o modelo é lógico | tipo |
| `margin-left`, `padding-top` e irmãos físicos | idem | tipo |
| `text-overflow` sem o par `overflow: hidden` + `nowrap` | sem o par não funciona; existe `Ellipsis::new` composto | tipo |
| `direction` | o shell emite `dir`; não é estilo de componente | tipo |
| qualquer `px` fora de `@media print` | unidade física; o modelo é `rem`/`ch`/`%`/`fr`/`dvh` | tipo e spec |
| `@import` | CSP, determinismo e ordem de camadas | tipo |
| seletor de `#id` | especificidade e escopo imprevisíveis | `Selector` |
| seletor descendente | cascata imprevisível | `Selector` |
| seletor de atributo fora de `reset`/`base` | escopo de componente | `Selector` |
| `:has`, `@container`, nesting | cascata incalculável para o auditor | `Selector` |
| `user-select: none` em conteúdo textual | cópia e leitura assistiva | tipo/política |
| `outline: none` sem substituto em `:focus-visible` | WCAG 2.4.7/2.4.11 | política e `audit` |
| `transition: all` | custo imprevisível | tipo/política |
| `appearance: none` sem substituto acessível | controle sem aparência nativa precisa repor tudo | tipo/política |
| `@supports` | sem uso no MVP; degradação não é o modelo | tipo |
| nome de classe/token/camada como `String` crua | injeção de seletor/declaração | `CssIdent` validado |
| `calc` com valor arbitrário | gramática aberta, injeção e não determinística | só `Expr<T>` fechado |

O seletor universal `*` existe **apenas** na camada `a11y` emitida pelo crate. O consumidor não o
constrói.

## 3. Unidades e números

- Comprimento é `Length<U>` com unidade no tipo: `Len = Length<Rem>`; `Em`, `Ch`, `Pct`, `Fr` e
  `Dvh` são tipos distintos. Somar unidades diferentes não compila.
- Nenhum `f32`/`f64` atravessa a API pública. A conversão OKLCH→sRGB acontece na macro em ponto
  fixo inteiro determinístico; a paleta pode vir pré-computada do gerador.
- Zero é emitido sem unidade no topo da declaração. Dentro de `calc`, o zero carrega a unidade
  (`0rem`, `0%`), porque `calc(0 + 1rem)` é número + comprimento e é inválido.
- `calc` existe apenas como `Expr<T>`: gramática fechada (`Value`, `Var`, `Add`, `Sub`, `Mul`,
  `Div`, `Min`, `Max`, `Clamp`), normalização canônica e tipos de unidade verificados. Não há
  string de `calc` nem valor arbitrário.
- Sem notação científica e sem função de math fora da gramática de `Expr`.

## 4. Cores

- Cor de regra é referência a token (`Var`), não string.
- `TextPair` exige AAA (7:1) por padrão; `aa()` desce para 4.5:1 de forma explícita; `large()` usa
  3:1 e só aceita escala cuja pré-condição de corpo grande está documentada.
- Alfa só é aceito em primeiro plano; o fundo do par é opaco por tipo.
- Hex vindo de dado externo é rejeitado no schema do consumidor; o crate não recebe string de cor.
- Nomes de token são `CssIdent` e usam prefixo reservado (`--auy-*`) por padrão, para não colidir
  com `--tw-*`/`--color-*` do Tailwind.

## 5. O que Tailwind pode fazer fora da folha

A proibição vale para a **folha tipada**. O CSS do consumidor pode usar `position`, valores
arbitrários, `peer`, animações e o que o design exigir, desde que:

- seja auditado por `audit::file` quando o crate estiver disponível;
- seja medido pelo `sniff`/axe;
- não seja concatenado à folha tipada e passado por `StyleSheet::audit` (os achados seriam falsos);
- a camada `a11y` continue por último na ordem global.

A diferença não é de permissão, é de **artefato**: a folha tipada carrega a promessa de determinismo e
vocabulário; o CSS do consumidor carrega a promessa de gate.

## 6. O que o `audit` não prova

`audit` não substitui `sniff`, `axe`, teste de contraste, alvo, foco visível, reflow, ordem de
tabulação, oclusão ou animação. Ele vê estrutura, não pintura. Também não é sanitizador: CSS de
terceiros é lido como entrada não confiável, não como folha a ser executada.

## 7. Sem camada advisory

Não existe `warning` de contrato. Uma regra é:

- erro de compilação;
- teste que falha;
- gate do consumidor.

Se um check novo não cabe em nenhuma das três, ele não entra.

## 8. Mudar um limite

Remover uma linha da tabela do §2, aceitar uma unidade nova ou abrir uma camada exige:

1. decisão em [`decisoes.md`](decisoes.md) com motivo (WCAG, determinismo ou CSP);
2. entrada na spec;
3. teste que prova a presença/ausência no código gerado;
4. atualização deste documento e das contagens afetadas.
