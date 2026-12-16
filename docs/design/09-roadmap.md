# 09 — Roadmap, riscos e estabilidade

> **Status: proposta.** Cada marco é uma entrega parcial que ainda vale a pena; nenhum bloqueia o
> anterior.

## 1. Princípios dos marcos

- Cada marco tem critério numérico, não impressão.
- Cada marco tem plano B explícito.
- A integração vem por último porque depende das duas pontas tipadas.
- A validação Tailwind pode começar cedo porque depende da spec e do parser de classes, não da
  folha completa.

## 2. Marcos

| Marco | Entrega | Semanas | Critério numérico | Se falhar |
|---|---|---|---|---|
| **M0** fundação | spec v1, gerador, LUT, `const fn`, `CssIdent`, `LayerOrder`, lints e CI | 1 | `gen --check` verde; contraste bate com a referência inteira em 65 536 cinzas; `LayerOrder` inválido não compila; um consumidor `no_std` de teste compila | reduzir a spec a 20 propriedades antes de escrever API |
| **M1** tokens + emissor | `Length<U>`, `Color`, `TextPair`, `Var<T>`, `Expr<T>` com `calc`, `LayerOrder`, `StyleSheet::render`, `StaticSheet` | 2 | 3 fixtures byte-exact; zero float no crate público; `calc` normalizado e golden; a paleta do portal é expressa em 100% das cores | publicar só tokens + contraste + emissor (é o núcleo de valor) |
| **M2** a11y + audit de folha | baseline `a11y`, `StyleSheet::audit`, `audit::file` | 1–2 | `examples/portal.css` (365 linhas à mão) gera ≤ 3 achados, todos corrigíveis; cada item da baseline tem teste de byte | manter só a baseline e adiar `audit::file` |
| **M3** Tailwind | `spec/tailwind.toml`, `gen_tw_spec.py`, `tw!`, `TwClass`, política | 1 | a matriz `trybuild` inteira passa; zero utility fora da allowlist no código do portal; `audit::file` do `tw.css` com achados justificados e sem crescimento | manter só a política (sem allowlist) e o CSS do consumidor auditado |
| **M4** macro | `css!`, `palette!`, exaustividade, `trybuild` | 2–3 | portal reescrito com a macro, zero CSS à mão; toda mensagem normativa em `trybuild` lida por alguém que não o autor; macro == builder em bytes | macro vira backlog; o builder já entrega a garantia |
| **M5** integração | `document`, `ClassToken`, contrato com `sniff` | 1–2 | `audit::document` acha ≥ 3 defeitos reais no portal; doc de integração escrita; nenhum check duplicado com o `sniff` | integração fica fora do 0.1.0 |

D26–D34 entram no marco em que o item aparece pela primeira vez: `CssIdent`/`LayerOrder`/`Element` no
M0; `Expr<T>`/`@property`/`render` no M1; `Print`/baseline no M2; `AuditPolicy` no M3; `classes!` no
M4; `Composition`/`DocumentContext` no M5.

Total: **8–11 semanas** de uma pessoa com agentes. A ordem sugerida é M0 → M1 → M2 → M3 → M4 → M5; M3
pode rodar em paralelo com M2 depois de M0.

## 3. Riscos

| Risco | Sintoma | Mitigação |
|---|---|---|
| explosão do vocabulário | cada página pede 5 propriedades novas | orçamento: +1 propriedade por PR, com spec, doc, teste e justificativa WCAG/determinismo |
| promessa falsa de acessibilidade | marketing diz "contraste garantido" | a fronteira é normativa; o README diz o que a baseline **não** cobre; `sniff` continua obrigatório |
| vazamento de determinismo | consumidor concatena CSS legado | `audit::file` no CI do consumidor; CSP `style-src 'self'`; doc de integração |
| atrito com as restriction lints | gerado não passa no clippy | `#[expect]` documentado só no módulo gerado; teste que garante que o resto não tem exceção |
| `@layer` indisponível | browser antigo | requisito de plataforma explícito (evergreen); o crate recusa degradar, não emite fallback |
| deriva da spec CSS | propriedade muda de semântica | spec versionada, sem auto-update; mudança é PR + release |
| ergonomia da macro | classe declarada duas vezes | chave = variante do enum; exaustividade por `match`; teste de que não há string de classe na macro |
| preflight do Tailwind | listas/tabelas perdem semântica | preflight desligado/substituído; teste no CSS compilado |
| ordem de camadas errada | `a11y` sobrescrita por utility | declaração global única; teste da ordem resolvida |
| drift da allowlist | `tw!` aceita o que o Tailwind não emite | cruzamento token × `tw.css` no CI |
| dois sistemas de tokens | `@theme` e `palette!` divergem | fonte única (TOML) e geração para os dois lados |
| skew entre repositórios | `css-auy` exige versão de `html-auy` quebrada | feature `document` com versão mínima; CI de integração por checkout; revisitar a separação se recorrente |

| `f64` transcendental na cor | bytes diferentes entre plataformas | ponto fixo inteiro e vetores de referência |
| ordem de `@layer` pela primeira ocorrência | Tailwind vence `a11y` | `LayerOrder` explícito e teste da ordem resolvida |
| injeção por identificador CSS | seletor/declaração quebrada | `CssIdent` em toda porta |
| colisão de custom properties | `--tw-*`/`--color-*` sobrescritos | prefixo reservado e fonte única de tokens |
| falso positivo do `audit::document` com Tailwind | auditor inutilizável em página mista | `DocumentContext` com `tw.css` ou prefixo |

## 4. Estabilidade e release

- Versão inicial `0.1.0`; três crates publicados em ordem de dependência.
- **Contrato**: ordem de camadas, conjunto de propriedades, forma canônica dos bytes e semântica de
  `TextPair` são contrato. Mudança de forma canônica é **minor** com nota de changelog (muda `ETag`);
  remoção de propriedade ou tipo é **major**; adição é **minor**.
- MSRV 1.92, edition 2024, pin 1.100 (D35).
- Sem `build.rs`, sem `unsafe`, sem dependência no caminho normal.
- Licença do seed: Apache-2.0. Paridade com `html-auy` (MIT OR Apache-2.0) é decisão aberta antes do
  primeiro release.

## 5. Perguntas abertas (com default proposto)

| Pergunta | Default proposto |
|---|---|
| A macro aceita literal de CSS (`"1.5rem"`)? | não no `css!`; `css_literal!` separado, e `calc` só se parsear para `Expr<T>` |
| `@media` no MVP? | sim, conjunto fechado: `prefers-*`, `forced-colors`, `print` e largura por `Breakpoint` em `em` |
| `@supports`? | não no MVP; degradação não é o modelo |
| `@container`, `:has`, nesting? | não no MVP; `:has` torna a cascata incalculável para o auditor |
| `position`/`z-index` como escape hatch? | não no núcleo; CSS do consumidor pode, com `sniff` |
| Folha como `const` ou builder? | ambos; a macro emite `&'static str` via `concat!`, o builder usa `alloc` |
| Binário `cssfmt`? | não; a saída é canônica por construção |
| Ordem de camadas? | `LayerOrder` explícito; default `tokens, reset, base, components, state, utilities, a11y, print` |
| Features opcionais em `no_std`? | a árvore normal é `no_std`; `audit`/`document` declaram `std` se os parsers exigirem |
| Onde mora o sha384 para `Integrity`? | no gerador/framework, sobre os bytes canônicos da folha; o crate não ganha dependência de hash |
| Fonte da allowlist Tailwind? | `spec/tailwind.toml` curada + cruzamento com o `tw.css` no CI |
| Fonte dos tokens? | um TOML neutro que gera `@theme` e os enums Rust |
| `raw!` dentro da folha? | não por padrão; CSS do consumidor; `raw!` só com decisão e orçamento |
| Spec aberta do consumidor? | adiada até consumidor externo |
| Licença? | alinhar com `html-auy` antes do 0.1.0 |

## 6. Gatilhos de revisão

Revisar uma decisão quando:

- um consumidor pedir algo que a spec não expressa em três páginas seguidas (vocabulário);
- o escape do consumidor dominar um arquivo (gramática literal ou spec aberta);
- o skew entre os repositórios quebrar integração repetidamente (repositório);
- o `tw!` aceitar algo que o Tailwind não emite, ou vice-versa (allowlist);
- a baseline `a11y` for sobrescrita no CSS final (camadas);
- um check de pintura for proposto como tipo (fronteira).
