# Decisões

> **Status: registro vivo.** Cada decisão tem contexto, alternativas e gatilho de revisão. Mudar uma
> decisão significa escrever uma nova entrada que a substitui, não editar a antiga.

Formato: **D**ecisão, **C**ontexto, **A**lternativas, **C**onsequências, **R**evisitar.

---

## D1 — Repositório separado do html-auy

- **Status:** aceita.
- **Decisão:** `css-auy` vive em repositório próprio; a integração é por dependência opcional e versão publicada.
- **Contexto:** modelo de valores, dependências e público diferentes do `html-auy`; a equipe quer um produto CSS independente.
- **Alternativas:** workspace compartilhado (integração mais direta, menos overhead de release); crate dentro do `html-auy` (rejeitado: inverteria a dependência).
- **Consequências:** release e MSRV independentes; CI de integração precisa de checkout duplo; skew de versão é risco declarado.
- **Revisitar:** se o skew quebrar integração repetidamente ou o CI combinado for necessário em toda mudança.

## D2 — Três crates na forma do html-auy

- **Status:** aceita.
- **Decisão:** `css-auy-macros-core` → `css-auy-macros` → `css-auy`.
- **Contexto:** parser e codegen precisam ser testáveis sem `proc_macro`; a superfície da macro deve ser mínima.
- **Alternativas:** um crate só (rejeitado: mistura `proc_macro` com o núcleo); dois crates (possível, mas a macro fica grande).
- **Consequências:** três publicações em ordem; testes do core sem toolchain de macro.
- **Revisitar:** se o core não justificar a separação depois do M4.

## D3 — Invariantes antes de vocabulário

- **Status:** aceita.
- **Decisão:** preferir restrições de valor (contraste, alvo, faixa, entrelinha) a listas fechadas de propriedades.
- **Contexto:** liberdade criativa com validação; o `TextPair` já prova o modelo.
- **Alternativas:** vocabulário fechado (mais simples de implementar, limita demais); escape cru (perde a garantia).
- **Consequências:** o esforço migra da tabela para a álgebra de valores e os tipos de prova.
- **Revisitar:** se uma invariante não for decidível em nenhuma camada; nesse caso ela desce para gate ou não existe.

## D4 — Baseline a11y sempre presente

- **Status:** aceita.
- **Decisão:** `StyleSheet::new()` inclui a camada `a11y`; `without_a11y()` não existe; overlay de spec não a remove.
- **Contexto:** acessibilidade é a última camada de tela e não pode ser tema.
- **Alternativas:** opt-in (rejeitada: vira opcional na prática); feature (rejeitada: duas folhas diferentes no mesmo tipo).
- **Consequências:** toda folha carrega a baseline; o custo de bytes é fixo e pequeno.
- **Revisitar:** nunca para remover; só para ampliar o conteúdo da baseline.

## D5 — Tailwind na fronteira do consumidor

- **Status:** aceita.
- **Decisão:** Tailwind é autoria do consumidor; utilities não entram no `StyleSheet`.
- **Contexto:** equipe expert em Tailwind 4; o modelo da folha tipada é incompatível com string aberta de utilities.
- **Alternativas:** forçar o vocabulário tipado (perde produtividade e expertise); Tailwind dentro do crate (perde o contrato de bytes).
- **Consequências:** o `css-auy` fornece tokens/baseline/auditoria; o consumidor é dono das utilities.
- **Revisitar:** se o design system mudar de linguagem ou se o Tailwind deixar de ser o pipeline do consumidor.

## D6 — `tw!` valida classes em compilação

- **Status:** aceita.
- **Decisão:** a feature `tailwind` oferece `tw!` (literal), que valida variante, allowlist e política, e produz `TwClass`.
- **Contexto:** Tailwind ignora classe desconhecida em silêncio; a equipe quer erro de compilação sem abandonar Tailwind.
- **Alternativas:** lint de CI (tarde demais); enum de utilities (explosão combinatória); nenhum (o status quo).
- **Consequências:** uma proc-macro pequena, uma spec `tailwind.toml`, um teste de drift com o CSS compilado.
- **Revisitar:** se a allowlist divergir do CSS emitido ou se a manutenção superar o ganho.

## D7 — Sem utilities no StyleSheet

- **Status:** aceita.
- **Decisão:** o núcleo tipado não representa classes Tailwind; `tw!` não é `Decl`.
- **Contexto:** manter o contrato de determinismo e a fronteira de decidibilidade.
- **Alternativas:** converter utilities em declarações tipadas (exigiria um parser de CSS e perderia a natureza aberta).
- **Consequências:** dois artefatos (folha tipada e CSS do consumidor) com uma ordem global de camadas.
- **Revisitar:** só com uma mudança de produto registrada; não é detalhe de implementação.

## D8 — Sem `raw` no núcleo

- **Status:** aceita.
- **Decisão:** o exótico vai para CSS do consumidor, fora da folha tipada. `raw!` dentro da folha só com decisão nova e orçamento.
- **Contexto:** preservar "CSS artefato" e determinismo; ao mesmo tempo, criatividade ilimitada.
- **Alternativas:** `raw!` aberto (rejeitada: esvazia o contrato); nenhum escape (rejeitada: engessa o consumidor).
- **Consequências:** o `audit::file` cobre o CSS do consumidor; `audit::document` não o vê.
- **Revisitar:** se houver requisito de artefato único; nesse caso, com orçamento e sítio embutido.

## D9 — Spec aberta do consumidor adiada

- **Status:** adiada.
- **Decisão:** o consumidor não define o próprio vocabulário no MVP; a spec base é a única.
- **Contexto:** custo alto (monomorphização, erros, testes gerados) sem consumidor externo ainda.
- **Alternativas:** trait `Spec` desde o início (poderoso, caro); overlay de TOML (meio-termo).
- **Consequências:** extensões passam por PR na spec base ou pelo escape do consumidor.
- **Revisitar:** quando houver consumidor externo com vocabulário próprio.

## D10 — Gramática literal é subconjunto da spec

- **Status:** aceita como direção; forma aberta.
- **Decisão:** `css_literal!` (separado do `css!`) pode parsear sintaxe CSS-like em compilação, mas só o que a spec declara; o resto é erro com span.
- **Contexto:** flexibilidade ergonômica sem reabrir o parser de CSS arbitrário em runtime.
- **Alternativas:** nunca aceitar literal (menos ergonômico); parser completo (rejeitado: vira outro projeto).
- **Consequências:** o parser é parte do `macros-core` e tem `trybuild` extensivo.
- **Revisitar:** se o subconjunto não cobrir os casos de uso reais ou se o custo de manutenção crescer.

## D11 — A auditoria abre junto com o vocabulário

- **Status:** aceita.
- **Decisão:** se o vocabulário/gramática abrir, o consumidor pode registrar regras de auditoria; as regras de `a11y` permanecem fixas.
- **Contexto:** flexibilidade sem perder o gate de montagem.
- **Alternativas:** auditoria fechada (o vocabulário novo ficaria sem check); auditoria totalmente aberta (a baseline poderia desaparecer).
- **Consequências:** trait de regra no `audit`; a baseline é um conjunto fixo que sempre roda.
- **Revisitar:** se as regras do consumidor conflitarem com as fixas; a precedência é das fixas.

## D12 — Integração unidirecional com o html-auy

- **Status:** aceita.
- **Decisão:** `css-auy` pode depender de `html-auy` sob `document`; o contrário nunca.
- **Contexto:** preservar a árvore limpa e a missão do `html-auy`.
- **Alternativas:** dependência mútua (rejeitada: ciclo e vazamento de CSS no crate HTML).
- **Consequências:** a feature `document` puxa `html-auy` com `audit`; a versão mínima é declarada.
- **Revisitar:** nunca para inverter; só para ajustar a versão mínima.

## D13 — Uma fonte de tokens

- **Status:** aceita.
- **Decisão:** tokens têm uma única fonte (TOML neutro ou `@theme`), e o outro lado é gerado.
- **Contexto:** evitar dois sistemas de `--var` divergentes entre Tailwind e `css-auy`.
- **Alternativas:** manter os dois (rejeitada: drift garantido).
- **Consequências:** um gerador a mais; o `@property` e os enums Rust saem da mesma fonte.
- **Revisitar:** se o Tailwind passar a ter um formato de tokens incompatível com a geração.

## D14 — Licença a alinhar

- **Status:** aberta.
- **Decisão:** o seed tem Apache-2.0; a paridade com o `html-auy` (MIT OR Apache-2.0) será decidida antes do primeiro release.
- **Contexto:** o ecossistema usa dual; o repositório novo nasceu com Apache-2.0.
- **Alternativas:** manter Apache-2.0; adotar dual.
- **Consequências:** afeta arquivos de licença e metadados dos três crates.
- **Revisitar:** antes do `0.1.0`.

## D15 — Ordem de camadas explícita e configurável

- **Status:** aceita.
- **Decisão:** o consumidor declara a ordem em `LayerOrder`; o default é
  `tokens, reset, base, components, state, utilities, a11y, print`; `a11y` é obrigatória e vem
  depois de toda camada estética; `print` é camada de mídia e sua posição relativa a `a11y` é
  escolha documentada; regra em camada fora da ordem é erro.
- **Contexto:** a ordem de `@layer` é fixada pela primeira ocorrência; Tailwind e camadas do
  consumidor exigem composição explícita.
- **Alternativas:** enum fechado (rejeitado: não acomoda Tailwind); ordem fixa no crate (rejeitada:
  a composição quebra); `!important` (proibido).
- **Consequências:** `LayerId` validado; `StyleSheet::rule` retorna `Result`; `@layer` emitido uma
  vez; teste da ordem resolvida.
- **Revisitar:** se o Tailwind exigir subcamadas ou a ordem relativa de `print` mudar.

## D16 — `calc` tipado como `Expr<T>`

- **Status:** aceita.
- **Decisão:** `calc` existe só via `Expr<T>` com `Value`, `Var`, `Add`, `Sub`, `Mul(Scalar)`,
  `Div(NonZeroI32)`, `Min`, `Max` e `Clamp`; AST normalizada e emissão canônica.
- **Contexto:** `03-api` já previa `Expr`; `02-limites` proibia `calc` arbitrário. A composição com
  `Var` exige matemática em runtime.
- **Alternativas:** proibir `calc` (rejeitada: perde composição com `var()`); parsear string de
  `calc` (rejeitada: injeção e falta de tipo).
- **Consequências:** trait `CalcValue` selado; unidades verificadas; `0rem` dentro de `calc`;
  `proptest` e golden.
- **Revisitar:** se `%`/`fr` ou funções novas exigirem gramática maior.

## D17 — Identificadores CSS validados (`CssIdent`)

- **Status:** aceita.
- **Decisão:** classe, token, camada, animação e família de fonte passam por `CssIdent`; não existe
  porta pública de `String` crua para CSS.
- **Contexto:** o `html-auy` escapa HTML, não CSS; um nome vindo de dado pode quebrar seletor ou
  declaração.
- **Alternativas:** só enums fechados (rejeitada: não cobre camadas do consumidor); escape
  automático (complexo e imprevisível).
- **Consequências:** `Class::new` valida; testes de rejeição; nomes de camada são `'static`.
- **Revisitar:** se um caso legítimo exigir escape CSS explícito e auditado.

## D18 — Unidades como tipos distintos (`Length<U>`)

- **Status:** aceita.
- **Decisão:** `Length<U>` com `Unit` selado; `Len = Length<Rem>`; `Em`, `Ch`, `Pct`, `Fr` e `Dvh`
  são tipos distintos; `Expr<T>` é genérico sobre a unidade.
- **Contexto:** `Len(i32)` em centésimos de rem não distingue unidades e permitiria somar `rem` com
  `em`.
- **Alternativas:** tag de unidade em runtime (rejeitada: erro em runtime); enum único de valores
  (rejeitada: combinatória).
- **Consequências:** mais tipos e bounds; `CalcValue` define quem entra em `calc`.
- **Revisitar:** se a ergonomia dos genéricos pesar mais que a segurança.

## D19 — Determinismo numérico de cor e `calc`

- **Status:** aceita.
- **Decisão:** OKLCH→sRGB em ponto fixo inteiro no `macros-core`, com vetores de referência
  inteiros; dobramento de constantes saturante; zero dentro de `calc` carrega unidade.
- **Contexto:** `powf`/`cbrt` em `f64` vêm da `libm` da plataforma e podem mudar bytes e `ETag`.
- **Alternativas:** `f64` (rejeitada: não é bit-estável); LUT pré-gerada (possível se a paleta vier
  de TOML).
- **Consequências:** implementação maior; paridade testada sem `f64`.
- **Revisitar:** se a paleta passar a ser sempre gerada de TOML.

## D20 — Baseline `a11y` mínima e tematizável

- **Status:** aceita.
- **Decisão:** a camada `a11y` só contém regra mapeada a critério WCAG; `[hidden]`, `color-scheme` e
  `line-height` default vão para `reset`/`base`; `A11yTheme` fornece tokens e cores de sistema;
  `color-scheme` é knob tipado.
- **Contexto:** `a11y` é a última camada e não é sobrescrevível; misturar design com acessibilidade
  vira prisão.
- **Alternativas:** baseline atual (rejeitada: overreach); a11y opt-in (rejeitada).
- **Consequências:** tabela de baseline reescrita; cada regra cita o critério; testes por regra.
- **Revisitar:** ao adicionar regra, sempre com critério WCAG.

## D21 — `TextPair::large` por tamanho e peso

- **Status:** aceita.
- **Decisão:** `TextPair::large(fg, bg, size, weight)` exige `FontSize`/`Weight` e um predicado
  `is_large`; nada de “root ≥ 16px”.
- **Contexto:** WCAG considera texto grande ≥ 24px normal ou ≥ 18,66px negrito.
- **Alternativas:** manter a escala (rejeitada: não prova o critério).
- **Consequências:** tipos novos e `trybuild` para o caso pequeno.
- **Revisitar:** se a escala tipográfica ganhar mais metadados.

## D22 — Representação da folha: `render` e `StaticSheet`

- **Status:** aceita.
- **Decisão:** `StyleSheet::render(&self) -> Result<Css, RenderError>` (ou `String`) e
  `StaticSheet(&'static str)` para a macro; sem `as_str()` com cache e sem `String` no construtor
  público.
- **Contexto:** regras são agrupadas por camada; `no_std` não tem interior mutabilidade barata e
  inserir em `String` no meio é O(n²).
- **Alternativas:** `as_str` com `OnceCell` (rejeitada: `Sync` e custo); buffer único com inserção
  (rejeitada).
- **Consequências:** API muda; golden compara `render`.
- **Revisitar:** se um `Css` emprestado sem alocação for necessário.

## D23 — Auditoria com contexto e limites

- **Status:** aceita.
- **Decisão:** `audit::document` recebe `DocumentContext` com as classes Tailwind conhecidas (ou
  prefixo); `audit::file` tem limites de tamanho/profundidade e `AuditPolicy` versionada; findings
  têm id estável.
- **Contexto:** `class` é string plana no HTML; CSS de terceiros é entrada não confiável.
- **Alternativas:** ignorar Tailwind (rejeitada: falso positivo em massa); auditoria aberta
  (rejeitada: allowlist cresce em silêncio).
- **Consequências:** API nova; fuzz; política revisável.
- **Revisitar:** se o Tailwind mudar a forma de namespace.

## D24 — Integração de classes sem blanket impl

- **Status:** aceita.
- **Decisão:** `TwClass` implementa `html_auy::ClassToken` sob `document`; `css-auy` define o
  próprio trait de mesma forma; `classes!` pode gerar o enum compartilhado.
- **Contexto:** blanket impl mais impl específica tende a conflitar por coerência.
- **Alternativas:** blanket (rejeitada: risco de coerência); adaptador manual (rejeitada: atrito).
- **Consequências:** `Class::of(&[tw!(...)])` funciona sem adaptador.
- **Revisitar:** se a coerência permitir o blanket com segurança.

## D25 — Features opcionais podem exigir `std`

- **Status:** aceita.
- **Decisão:** a árvore normal é `no_std + alloc`; `audit`/`document` declaram `std` se
  `cssparser`/`html5ever` exigirem; `tailwind` não puxa runtime.
- **Contexto:** prometer `no_std` em features que usam parsers `std` é mentira que aparece no
  linker.
- **Alternativas:** forçar parsers `no_std` (rejeitada: depende de terceiros); remover features
  (rejeitada: perde auditoria).
- **Consequências:** documentação de features e CI por combinação.
- **Revisitar:** se os parsers ganharem `no_std` real.

## D26 — Namespace de tokens e gramática de `CssIdent`

- **Status:** aceita.
- **Decisão:** `CssIdent` aceita `[-_a-zA-Z0-9]`, não começa por dígito nem por `--`; `Var` emite
  `--<namespace>-<nome>` com namespace default `auy` (`--auy-surface`). `palette!` aceita namespace
  explícito. O `@theme` do Tailwind, quando gerado, usa os mesmos nomes.
- **Contexto:** colisão com `--tw-*`/`--color-*` e injeção por nome.
- **Alternativas:** sem prefixo (rejeitada: colisão); prefixo obrigatório no consumidor (rejeitada:
  atrito).
- **Consequências:** nomes mais longos; o gerador de tokens conhece o namespace.
- **Revisitar:** se o Tailwind mudar o namespace de tema.

## D27 — Política de `@property` e emissão por uso

- **Status:** aceita.
- **Decisão:** `inherits` é `true` para cor/tema e `false` para espaçamento, raio, duração e opacidade;
  `initial-value` é obrigatório, válido para a `syntax`, com unidade (`0s` para tempo) e sem `var()`.
  `.palette(Var::ALL)` emite todos; `.token(Var::X)` emite um; o emissor também emite os tokens
  referenciados por regras e pela baseline.
- **Contexto:** `@property` sem `initial-value` válido é ignorado; token não usado infla o CSS.
- **Alternativas:** emitir sempre todos (rejeitada: bytes); emitir só por uso (rejeitada: o consumidor
  não controla o conjunto).
- **Consequências:** API com dois modos; o audit `token_unused` só vale no modo explícito.
- **Revisitar:** se o navegador mudar a regra de `initial-value`.

## D28 — `classes!` e exaustividade de `css!`

- **Status:** aceita.
- **Decisão:** `css!` aceita `classes Class { Card, Button }`, gera o enum e usa `match` exaustivo em
  `components`; sem `classes`, as chaves são paths (`Class::Card`) e não há promessa de
  exaustividade. `classes!` é o macro compartilhado que gera o enum e implementa `ClassToken` (e
  `html_auy::ClassToken` sob `document`).
- **Contexto:** a macro não conhece o enum do consumidor; a exaustividade é garantia barata.
- **Alternativas:** só paths (rejeitada: variante sem regra passa); exigir `classes` sempre
  (rejeitada: quebra o uso de enum existente).
- **Consequências:** dois modos documentados; `trybuild` para variante sem braço.
- **Revisitar:** se o enum do consumidor vier de outra crate sem o macro.

## D29 — Vocabulário de elementos

- **Status:** aceita.
- **Decisão:** `Element` é gerado de `spec/css.toml` com apenas os elementos que a folha pode
  estilizar; o CI de integração compara a lista com `spec/elements.toml` do `html-auy` e falha em
  divergência.
- **Contexto:** copiar o vocabulário do `html-auy` cria drift entre repositórios.
- **Alternativas:** reexportar de `html-auy` sob `document` (rejeitada: dependência no caminho
  normal); lista manual (rejeitada: drift).
- **Consequências:** uma tabela pequena e um teste de integração.
- **Revisitar:** se os elementos estilizáveis coincidirem com todos os do HTML.

## D30 — Camada `Print` e ordem de `@media`

- **Status:** aceita.
- **Decisão:** regra registrada em `LayerId::PRINT` é envolvida em `@media print` pelo emissor; a
  baseline de impressão (link `href`, `@page`) mora em `Print`, não em `a11y`. Blocos `@media` de
  mesma camada preservam a ordem de registro.
- **Contexto:** a baseline `a11y` não pode conter regra fora de WCAG; `Print` já existe na ordem.
- **Alternativas:** manter print em `a11y` (rejeitada: contradiz D20); exigir `@media` do consumidor
  (rejeitada: duplicação).
- **Consequências:** `Print` deixa de ser opcional na baseline; a ordem `a11y < print` não conflita.
- **Revisitar:** se `@page` exigir regra fora de `@media print`.

## D31 — Semântica e limites de `Expr<T>`

- **Status:** aceita.
- **Decisão:** `clamp(MIN, VAL, MAX)` segue a semântica CSS (`max(MIN, min(VAL, MAX))`, inclusive
  `MIN > MAX`); `Fr` não implementa `CalcValue`; `Mul` usa `Scalar` e `Div` usa `NonZeroI32`; a
  representação é uma arena postfixada de uma alocação, se a medição do M1 confirmar o ganho.
- **Contexto:** a normalização precisa ser igual ao navegador; `fr` não é comprimento em `calc`.
- **Alternativas:** `Box` por nó (aceitável, mais alocações); `clamp` matemático (rejeitada: diverge
  do CSS).
- **Consequências:** testes de dobramento com `MIN > MAX`; benchmark de expansão.
- **Revisitar:** no M1, com a medição de alocação.

## D32 — Limites e saída de `audit`

- **Status:** aceita.
- **Decisão:** `AuditPolicy` versionada define `max_input = 1 MiB`, `max_depth = 64` e
  `max_tokens = 100_000` por default; exceder é erro com span, nunca `panic`. `AuditReport` tem ids
  estáveis e saída JSON/SARIF determinística escrita à mão (sem `serde`).
- **Contexto:** CSS de terceiros é entrada não confiável; a allowlist em prosa cresce em silêncio.
- **Alternativas:** limites fixos no código (rejeitada: não auditável); `serde_json` (rejeitada:
  dependência no crate público).
- **Consequências:** testes de entrada gigante/profunda; o consumidor pode ajustar a política.
- **Revisitar:** se os limites padrão rejeitarem CSS real do Tailwind.

## D33 — Orçamentos de bytes e de compilação

- **Status:** aceita.
- **Decisão:** bytes de CSS por fixture (portal, documentação, formulário) e tempo de expansão da
  macro são gates versionados em arquivo; um aumento exige justificativa no PR e release minor se
  mudar a forma canônica. Os valores iniciais são medidos no M1.
- **Contexto:** “N%” sem número não é gate; o `html-auy` já mede HTML.
- **Alternativas:** nenhum orçamento (rejeitada: regressão silenciosa); orçamento por benchmark
  (rejeitada: tempo de parede é ruidoso demais).
- **Consequências:** um arquivo de baseline e um teste que o compara.
- **Revisitar:** quando o CSS real estabilizar.

## D34 — Composição de camadas e folha sem declaração

- **Status:** aceita.
- **Decisão:** `LayerOrder::manifest()` emite a declaração global;
  `StyleSheet::render_without_layer_declaration()` emite só as regras; `Composition` recebe folhas
  e emite uma única declaração na ordem resolvida. O caminho padrão (`render()`) continua
  autossuficiente.
- **Contexto:** a ordem de `@layer` é fixada pela primeira ocorrência; duas folhas com declarações
  próprias competem.
- **Alternativas:** uma folha só (rejeitada: Tailwind é artefato do consumidor); ordem fixa
  (rejeitada).
- **Consequências:** API a mais; teste da ordem resolvida.
- **Revisitar:** se o navegador mudar a regra de primeira ocorrência.
