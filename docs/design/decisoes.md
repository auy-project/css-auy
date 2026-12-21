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

## D14 — Licença dual MIT OR Apache-2.0

- **Status:** aceita.
- **Decisão:** adotar `MIT OR Apache-2.0` em todos os crates do `auy`, por paridade com `html-auy`; os textos ficam em `LICENSE-MIT` e `LICENSE-APACHE`.
- **Contexto:** o ecossistema usa dual; o repositório novo nasceu com Apache-2.0.
- **Alternativas:** manter Apache-2.0 (rejeitada); adotar dual (escolhida).
- **Consequências:** afeta arquivos de licença e metadados dos três crates.
- **Revisitar:** só com decisão nova registrada; a paridade foi fechada no release `0.2.0`.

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

## D35 — Toolchain de desenvolvimento 1.100

- **Status:** aceita.
- **Decisão:** `rust-toolchain.toml` fixa 1.100; `rust-version` (MSRV) permanece 1.92 e o código da
  biblioteca não usa API 1.100-only. `.stderr` de `trybuild`, quando existirem, são artefatos de 1.100.
- **Contexto:** a skill `rust` e o ambiente de implementação são 1.100; o pin anterior (1.99) não
  agregava valor e forçaria duas toolchains no mesmo repositório.
- **Alternativas:** manter 1.99 (rejeitada: diverge do ambiente); seguir `stable` (rejeitada:
  reprodutibilidade de diagnóstico).
- **Consequências:** CI instala 1.100; MSRV continua testada em job separado; a lint `msrv` do clippy
  continua em 1.92.
- **Revisitar:** se a 1.100 deixar de ser a toolchain do ambiente de desenvolvimento.

## D36 — Serialização numérica e escala tipográfica

- **Status:** aceita.
- **Decisão:** comprimentos e números são inteiros em centésimos; a fração é impressa com uma ou
  duas casas e zeros à direita removidos (`1.25rem`, `1.2rem`, `1rem`). Zero não tem unidade fora de
  `calc` e tem unidade dentro. Duração é `u32` milissegundos impressa em segundos. Valores como
  `0.875rem`, que não cabem em centésimos, moram em tokens (`--auy-font-sm`), não em `float`.
- **Contexto:** `float` transcendental e notação científica mudam bytes entre plataformas e
  desestabilizam o `ETag`.
- **Alternativas:** `f32`/`f64` na API (rejeitada); arredondar a escala para `0.88rem` (rejeitada:
  muda o valor).
- **Consequências:** `Length<U>` é `i32` em centésimos; a escala tipográfica da spec gera tokens;
  teste de serialização cobre zero, inteiro, uma e duas casas.
- **Revisitar:** se uma propriedade exigir mais de duas casas decimais.

## D37 — Indentação de blocos aninhados

- **Status:** aceita.
- **Decisão:** regras dentro de `@media` (baseline `a11y` e camada `print`) têm o seletor
  indentado por 2 espaços e as declarações por 4; o fechamento do seletor usa 2 espaços. Fora de
  `@media`, seletor começa na coluna 1 e declarações usam 2 espaços.
- **Contexto:** a regra “uma declaração por linha, indentação de 2 espaços” não dizia como tratar
  aninhamento; sem isso, dois editores podem produzir bytes diferentes para a mesma folha.
- **Alternativas:** manter tudo na coluna 1 (rejeitada: ilegível); indentação variável por tipo de
  at-rule (rejeitada: quebra determinismo).
- **Consequências:** emissor recebe um nível de indentação; golden cobre `@media` de baseline e
  de `print`.
- **Revisitar:** se um at-rule aninhado exigir mais de um nível.

## D38 — Macros como features explícitas

- **Status:** aceita.
- **Decisão:** `css!`, `palette!`, `classes!` e `tw!` são reexportados por `css-auy` sob as
  features `macros` e `tailwind` (`tailwind` implica `macros`). O default continua sem
  dependências: builder, tokens, emissor e baseline funcionam sem `proc-macro`; `document`
  implica `audit`.
- **Contexto:** D2 exige o crate `css-auy-macros`, mas a promessa de árvore normal sem
  dependências (M0/MSRV e CI) continua valendo. Uma feature explícita mantém as duas coisas
  verdadeiras: a conveniência existe e o caminho padrão não puxa `proc-macro2`/`quote`.
- **Alternativas:** macros sempre ativas (quebra a árvore limpa); macros só no crate de macros
  (aumenta atrito e contradiz D2); `build.rs` (proibido).
- **Consequências:** o portal de exemplo habilita `macros`/`tailwind`; a documentação de
  features passa a ser parte do contrato; `trybuild` roda com as features correspondentes.
- **Revisitar:** se a árvore normal puder incluir `proc-macro` sem custo e sem quebrar o
  consumidor `no_std`.

## D39 — Alcance da revisão de flexibilidade (2026-12-11)

- **Status:** aceita.
- **Decisão:** fechar agora os desvios que impedem o consumidor de compor valores sem sair da API
  (`Expr<T>` em regra de `calc`, `LayerOrder::with_layer` antes de `a11y`, validação de `TextPair`
  contra o token emitido e de `Syntax` contra a propriedade), acrescentar propriedades determinísticas
  e uma suíte e2e com quatro consumidores reais: `html-auy`, `askama`, nem um, e `tw!` junto com
  `css!` no mesmo escopo. `askama` entra **somente** como dependência de exemplo standalone; a árvore
  normal do `css-auy` continua `no_std + alloc`.
- **Contexto:** a auditoria de `07-flexibilidade-e-rigor` mostrou que parte da álgebra existia fora da
  folha e que garantias prometidas por tipo não eram verificadas no emissor. A revisão não pode
  trocar essas invariantes por listas fechadas nem transformar regra de pintura em tipo.
- **Alternativas:** adiar tudo para a spec aberta (rejeitada: o custo da spec não é pré-requisito
  para compor valores); abrir `Var` genérico e `raw!` agora (rejeitados: quebra de API e do artefato
  único sem necessidade); usar `|safe` no template Askama (rejeitado: o CSS auditado já vem de
  `StaticSheet`, a segurança é explícita no wrapper do lado Rust).
- **Consequências:** `calc_rule` é uma forma nova de declarar comprimento sem aumentar o
  vocabulário; o emissor passa a rejeitar token de cor com `TextPair` divergente e token de sintaxe
  incompatível; o exemplo e2e é construído em CI com e sem features, provando a árvore limpa.
- **Adiados com gatilho explícito (não são bugs):** `css_literal!` (D10: quando a fuga para
  `app.css` dominar três páginas ou o consumidor pedir gramática CSS-like), `Var<T>` genérico (o
  mesmo resultado é obtido validando `Syntax` no emissor; só vale uma quebra de API se a checagem
  em compilação valer o custo), `mix`/`alpha` de cor (quando a paleta precisar derivar cores),
  trait extensível de regra de auditoria (D11: quando o vocabulário do consumidor abrir), `Span`
  em todos os diagnósticos (quando um erro normativo for ambíguo na prática) e crate de design
  system separado (quando houver mais de um application consumer). `raw!` continua como em D8.
- **Revisitar:** se a suíte e2e revelar que algum cenário exige listar manualmente o que o tipo
  deveria provar, ou se o custo de compilação das macros passar a dominar o CI.

## D40 — Camada de governança AIOA aditiva (2026-12-11)

- **Status:** aceita.
- **Decisão:** acrescentar `MODULE.md` por crate publicado, CLI `repo`, `index.json`, golden
  com sidecar e ADRs em `decisions/AIOA-*.md`, sem reescrever o emissor nem renomear a API.
- **Contexto:** o repositório já provava determinismo e acessibilidade estrutural, mas não
  tinha dono/token por unidade, pacote de contexto orçado nem único sinal de pronto. ADR
  completa: [`../adr/0001-governanca-aditiva.md`](../adr/0001-governanca-aditiva.md).
- **Alternativas:** reorganizar os crates em papéis AIOA literais e renomear a API
  (rejeitada: quebra 19.511 linhas de golden, `trybuild` e e2e sem reduzir erro).
- **Consequências:** três manifestos passam a fazer parte do contrato de mudança; a tese
  AIOA governa processo, `docs/design/` continua governando o domínio CSS.
- **Revisitar:** se `ctx --brief` estourar o orçamento em dois lotes ou o agente precisar
  de mais de cinco arquivos para responder as oito perguntas.

## D41 — `SemanticNode` aditivo, sem projeção `a11y`

- **Status:** aceita.
- **Decisão:** `semantic.rs` publica `SemanticNode`, enums fechados, projeções
  `semantic/json/summary/cli/voice` e registro de operações; `a11y` permanece camada CSS.
- **Contexto:** a tese exige nome, natureza, valor, idioma, estado e alternativa no contrato,
  não no adaptador. ADR completa: [`../adr/0002-semanticnode-sem-projecao-a11y.md`](../adr/0002-semanticnode-sem-projecao-a11y.md).
- **Alternativas:** criar `a11y.capabilities` e projeção paralela (rejeitado: duas verdades
  e proibição explícita da tese); transformar pintura em tipo (rejeitado: D3).
- **Consequências:** nova superfície pública aditiva, `no_std + alloc` preservado; nenhuma
  assinatura existente muda.
- **Revisitar:** quando amostragem com tecnologia assistiva mostrar divergência entre as
  projeções; a divergência volta ao contrato e ao golden no mesmo diff.

## D42 — `repo` como único caminho de pronto

- **Status:** aceita.
- **Decisão:** `tools/repo` implementa as sete superfícies canônicas e `verify` acumula
  14 gates de base mais `secrets.absent`; `run.sh` é a única porta de shell.
- **Contexto:** a CI tinha 20 comandos esparcidos, nenhum envelope, nenhum sidecar e
  nenhum teste de remoção de gate. ADR completa:
  [`../adr/0003-repo-caminho-unico.md`](../adr/0003-repo-caminho-unico.md).
- **Alternativas:** manter apenas a CI atual e documentar a ordem (rejeitada: não produz
  erro acionável nem impede edição manual de derivado).
- **Consequências:** novo binário no workspace; `verify --strict` passa a ser o sinal de
  pronto em `AGENTS.md` e na CI; os comandos antigos continuam como prova de domínio.
- **Revisitar:** se um gate desligado não mudar diff, erro, custo ou uso, ele sai da matriz
  com ADR ligada ao diff.

## D43 — Projeções e erros com uma única verdade

- **Status:** aceita.
- **Decisão:** `repo` importa `css_auy::semantic` e deriva `run`, `demo` e golden de
  `SemanticNode`, `OPERATIONS`, `PROJECTORS` e `project()`. `Nature::Action` passa a
  descrever operações; `--projection <kind>` e `--projection=<kind>` são equivalentes.
  Mensagens convertidas para `StructuredError`/`SemanticError` não repetem o valor
  rejeitado, e `retryable` é declarado pelo chamador.
- **Contexto:** auditoria AIOA encontrou `format!` duplicado no CLI, `trace` aceito sem
  projetor e conversão de erro que ecoava identificadores. ADR completa:
  [`../adr/0004-projecoes-erros-unicos.md`](../adr/0004-projecoes-erros-unicos.md).
- **Alternativas:** manter os `format!` do CLI e o alias `trace` (rejeitado: duas verdades
  e projeção sem contrato).
- **Consequências:** saída das projeções de operação muda de `text` para `action`, coberta
  por golden e `tests/aioa.rs`. Nenhuma assinatura de CSS muda.
- **Revisitar:** surgir superfície que não possa derivar de `SemanticNode`.

## D44 — Gates executáveis e medição honesta

- **Status:** aceita.
- **Decisão:** `verify` executa testes reais nos gates `commands.live`,
  `errors.structured`, `dispatch.fail_loud`, `semantic.contract` e `semantic.exhaustive`;
  compara derivados byte a byte e lê o diff para ADRs. `measure` executa quatro lotes de
  teste. `run.sh golden/demo` emitem só dado. `commands.test` usa a árvore local.
- **Contexto:** a primeira camada AIOA tinha gates por varredura de string e `tests:1`
  sintético. ADR completa: [`../adr/0005-gates-executaveis.md`](../adr/0005-gates-executaveis.md).
- **Alternativas:** manter varredura e números fixos (rejeitado: gate removido passaria).
- **Consequências:** `verify --all --strict` fica mais lento; golden editado à mão falha.
  `document`/`--all-features` fica fora do pronto até `html-auy` externo compilar.
- **Revisitar:** um gate custar mais que o erro que evita, ou `html-auy` voltar a compilar.

## D45 — SRI derivado fora do crate

- **Status:** aceita.
- **Decisão:** o digest `sha384` de `Css::as_str()` é calculado pelo gerador do framework e entregue ao `html-auy` como `Integrity` + `CrossOrigin`. O `css-auy` continua sem dependência de hash e sem digest nos bytes da folha.
- **Contexto:** a frente CDN exige SRI verificável em origem cruzada; o hash no nome do asset tem escopo diferente do SRI. A pergunta aberta em `09-roadmap.md` e o contrato em `10-integracoes.md` são fechados por esta decisão.
- **Alternativas:** calcular sha384 dentro do crate (rejeitada: dependência normal em árvore `no_std` e quebra de `stylesheet.byte-canonical`); confundir hash do nome com `integrity` (rejeitada: o navegador verificaria outro valor).
- **Consequências:** nenhuma golden, budget ou sidecar muda; o manifesto gerado passa a carregar `integrity` por artefato. A prova é `auy gen --check` mais o teste de emissão do `html-auy`.
- **Revisitar:** se o gerador deixar de existir ou o consumidor precisar de SRI sem pipeline de build.
- **ADR de processo:** [`../adr/0006-sri-fora-do-crate.md`](../adr/0006-sri-fora-do-crate.md).
