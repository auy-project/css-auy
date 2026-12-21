# 01 — Defesa e desempenho (rascunho)

> **Status: rascunho.** Não cria contrato, gate, ADR, licença, tipo nem dependência. Em conflito,
> valem os três `crates/*/MODULE.md`, `docs/design/*.md` — em especial `12-aioa.md` e
> `02-limites.md` — e `decisions/AIOA-*.md`. Critério de referência:
> `../AIOA-thesis/AGENTS.md:172-193` e `docs/design/00-plano-aioa.md`.

Este documento levanta ameaças, superfícies, mecanismos já possuídos e medidas para `css-auy`.
Ele separa o que a folha tipada pode garantir do que só o navegador, o gerador `auy` ou o adaptador
podem provar.

## 1. Ameaças e superfícies específicas deste crate

O crate decide apenas construção e montagem da folha; pintura é do navegador
(`AGENTS.md:9-12`, `docs/design/02-limites.md:5-10`).

| Superfície | Ameaça concreta | O que o crate enxerga |
|---|---|---|
| Nome de classe/token/camada/animação/família | `card;color:red`, `--evil`, `1card` injetados como identificador | `CssIdent` validado; não existe porta de `String` crua (`AGENTS.md:78-79`). |
| `calc` e valores | gramática aberta usada como vetor de injeção; unidades somadas erradas | `Expr<T>` fechado e `Length<U>` com unidade no tipo (`AGENTS.md:79-80`, `02-limites.md:34-40`). |
| Cascata | camada estética depois de `a11y` sobrescreve foco/contraste; `!important` quebra a previsão | `LayerOrder::new` rejeita ordem sem `a11y` ou com camada estética depois dela; `!important` não existe por ausência de API. |
| Bytes da folha | drift por `HashMap`, `float`, locale, relógio, comentários ou indentação variável → `ETag`/SRI instáveis | emissor canônico com ordem declarada; golden e orçamento versionado comparam bytes (`04-determinismo.md:3-20`). |
| CSS de terceiros / Tailwind | CSS hostil ou fora da política colado na folha; classes arbitrárias | `audit::file` lê como entrada não confiável e reporta; `tw!` valida classe no consumidor, não amplia `StyleSheet` (`AGENTS.md:69-71`, `02-limites.md:69-80`). |
| Tokens/tema | fonte duplicada ou envenenada: `@theme`, TOML e Rust divergem; prefixo colide com `--tw-*` | uma fonte neutra por token, prefixo reservado `--auy-*`, gerador versionado; **a fonte em si ainda está em discussão (F4)** (`docs/design/00-plano-aioa.md:27`, `:103`). |
| SRI/CDN | `sha384` trocado por hash do nome, digest desatualizado, `integrity` escrito na folha | nenhum digest no crate; `Css::as_str()` é a entrada do gerador (`../adr/0006-sri-fora-do-crate.md:4-16`). |
| CSP | CSS inline, `@import`, `url()` de terceiro enfraquecendo `style-src 'self'` | folha tipada não emite inline nem `@import`; cabeçalho CSP é do adaptador (`docs/design/10-integracoes.md:106-114`). |
| Pintura | contraste composto, oclusão, alvo, reflow, foco obscurecido, ordem de tabulação | **não enxerga**; nenhuma regra de pintura virou tipo (`AGENTS.md:68-69`, `12-aioa.md:122-128`). |
| Query/URL/GET/formulário/request/headers | envenenamento por parâmetro de requisição, token CSRF, método HTTP, header forjado | **nenhuma superfície no crate**: ele não faz I/O, roteamento, sessão nem transporte (`AGENTS.md:9-12`, `AGENTS.md:57-63`). |

Duas ameaças merecem nome explícito:

- **Poisoning de token/tema.** O perigo não é um valor ímpar, e sim duas verdades: se um tema externo
  reescreve `--auy-*` ou se Tailwind e `css-auy` declaram o mesmo token com valores diferentes, a
  folha continua canônica, mas o significado mudou. O prefixo reservado e a fonte única reduzem o
  risco; a seleção de tema por requisição e o formato da fonte neutra continuam pendentes
  (`docs/design/00-plano-aioa.md:27`, `:60`, `:103`; `docs/design/02-limites.md:74-85`). CSS de
  terceiros entra apenas como entrada de `audit::file`, nunca como folha a executar
  (`02-limites.md:83-85`).
- **Drift de bytes.** `ETag`, orçamento, golden e SRI compartilham a mesma pré-condição:
  `Css::as_str()` byte a byte. Uma mudança silenciosa de ordem, número, cor ou comentário altera o
  digest e invalida cache; um digest escrito à mão pode divergir da folha sem o crate perceber
  (`04-determinismo.md:3-20`, `:78-86`, `../adr/0006-sri-fora-do-crate.md:16`).

## 2. Invariantes já possuídos (com caminho:linha)

| Invariante | Fonte normativa | Onde se materializa |
|---|---|---|
| `StyleSheet` canônico, sem `HashMap`/float/relógio | `crates/css-auy/MODULE.md:88-90`, `AGENTS.md:72-73`, `README.md:28-32` | `crates/css-auy/src/sheet.rs:735-740`; `tests/golden.rs`; `docs/design/04-determinismo.md:3-20`. |
| `a11y` sempre emitida e por último; sem `without_a11y()` | `crates/css-auy/MODULE.md:85-87`, `MODULE.md:122`, `AGENTS.md:67`, `AGENTS.md:81-84` | `crates/css-auy/src/layer.rs:57-82`, `sheet.rs:519-553`; `tests/golden.rs`. |
| Sem `From<&str>`/`String` crua, sem `!important`, `calc` só via `Expr<T>` | `crates/css-auy/MODULE.md:91-93`, `MODULE.md:121`, `AGENTS.md:65-66`, `AGENTS.md:78-79` | `crates/css-auy/src/ident.rs:1-25`, `:129-138`; `tests/macro_fail.rs`; `docs/design/02-limites.md:13-44`. |
| `CssIdent` fecha nome de classe/token/camada/animação/família | `AGENTS.md:78-79`, `MODULE.md:125` | `ident.rs:25-61`; `docs/design/04-determinismo.md:9`. |
| Golden e orçamento derivados/versionados; derivado nunca editado à mão | `AGENTS.md:34-36`, `crates/css-auy/MODULE.md:72-75`, `docs/design/12-aioa.md:88-95` | `golden/**`, `tests/budgets.json`, `crates/css-auy/tests/budget.rs:1-23`; `./run.sh gen --check`. |
| Sem `build.rs`; sem dependência de hash; SRI fora do crate | `AGENTS.md:62-64`, `../adr/0006-sri-fora-do-crate.md:4`, `:10`, `:13`, `docs/design/04-determinismo.md:78` | `Css::as_str()` como saída única; `docs/design/10-integracoes.md:106-114`. |
| Erro estruturado; stdout dado, stderr log; único sinal de pronto | `AGENTS.md:35-42`, `crates/css-auy/MODULE.md:97-99` | `crates/css-auy/src/error.rs:62-70`; `./run.sh verify --all --strict`. |
| Nenhuma regra de pintura promovida a tipo; `a11y` é cascata, não projeção | `AGENTS.md:25-31`, `AGENTS.md:68-69`, `AGENTS.md:82`, `README.md:141-145` | `docs/design/12-aioa.md:122-128`; `crates/css-auy/src/semantic.rs`; `02-limites.md:87-95`. |
| Fronteira unidirecional `css-auy → html-auy` sob `document`; sem inversão | `AGENTS.md:46-55`, `docs/design/00-plano-aioa.md:38` | `../adr/0005-gates-executaveis.md:25-26`, `:39-41`. |
| Gate novo exige custo/exclusão/autoridade no diff, remoção e medição | `AGENTS.md:37-42`, `crates/css-auy/MODULE.md:116`, `docs/design/00-plano-aioa.md:41`, `:96` | regra do `../AIOA-thesis/AGENTS.md:37`; prova anterior em `../adr/0005-gates-executaveis.md:37`. |

## 3. Divisão framework/adaptador vs crate

**O crate garante a forma da folha.** Ele decide quais declarações existem, como os nomes são
validados, a ordem canônica de `@layer`/`@property`/regras, a presença da camada `a11y` por último e
o que a folha tipada ou um CSS de terceiros viola estruturalmente (`AGENTS.md:9-12`,
`02-limites.md:5-10`).

**O adaptador decide o mundo.** São dele: favorecer `style-src 'self'`, emitir headers, servir
assets com `Cache-Control` imutável e `ETag`, calcular `sha384` no gerador `auy` e entregá-lo como
`Integrity` + `CrossOrigin` ao `html-auy`, escolher e versionar a fonte de tokens/tema, compilar
Tailwind pinado, declarar a ordem global de camadas uma vez, abrir navegador e rodar `sniff`/axe/e2e.
O adaptador também é dono de query, URL, `GET`, formulário, CSRF, sessão e envio de requisição —
o `css-auy` não participa dessas superfícies.

O crate **não deve**:

- escrever `integrity`, `ETag` ou digest próprio na folha; não adicionar dependência de hash
  (`../adr/0006-sri-fora-do-crate.md:10-16`, `04-determinismo.md:78`);
- abrir navegador, calcular layout, medir contraste composto, alvo, reflow, foco obscurecido ou
  ordem de tabulação, nem transformar isso em tipo (`AGENTS.md:55`, `AGENTS.md:68-69`);
- aceitar `String` crua como nome CSS, `calc` arbitrário ou `!important`
  (`crates/css-auy/MODULE.md:121`, `AGENTS.md:65-66`, `:78-79`);
- criar `StyleSheet::without_a11y()`, projeção `a11y` ou modo acessível paralelo
  (`AGENTS.md:67`, `AGENTS.md:25-31`, `README.md:141-145`);
- gerar utilitários Tailwind dentro da folha tipada, nem inverter a dependência com `html-auy`
  (`AGENTS.md:54-55`, `AGENTS.md:46-53`);
- abrir `shell`, URL livre, caminho livre ou credencial nomeada pelo chamador
  (`crates/css-auy/MODULE.md:124`);
- editar `golden/**`, `index.json` ou tabelas geradas à mão (`AGENTS.md:36`,
  `crates/css-auy/MODULE.md:110-116`).

## 4. Superfície → mecanismo → prova

| Superfície | Mecanismo existente | Prova executável / artefato |
|---|---|---|
| Identificadores CSS | `CssIdent::new` recusa vazio, início inválido, prefixo `--` e caracteres fora `[-_a-zA-Z0-9]`; nomes de token usam `--auy-*`. | `crates/css-auy/src/ident.rs:25-61`, `:129-138`; `cargo test -p css-auy --locked`; `tests/macro_fail.rs`. |
| `calc` e unidades | `Expr<T>` com gramática fechada; `Length<U>` distingue `Rem`/`Em`/`Ch`/`Pct`/`Fr`/`Dvh`; soma de unidades diferentes não compila. | `AGENTS.md:79-80`; `crates/css-auy/src/expr.rs`, `length.rs`; `docs/design/02-limites.md:29-40`. |
| `!important`, `@import`, seletor `#id` | Ausência construtiva: `Decl` não tem construtor, `Selector` não tem a variante; não é lint. | `docs/design/02-limites.md:13-44`; `crates/css-auy/src/audit.rs` (`RuleId::NoImportant` para CSS de terceiros); `tests/audit.rs`. |
| Cascata e `a11y` por último | `LayerOrder::new` exige `a11y`, rejeita duplicata, vazia e camada estética depois de `a11y`; `StyleSheet::new()` já contém a baseline. | `crates/css-auy/src/layer.rs:57-82`, `:168-201`; `tests/golden.rs`; `AGENTS.md:81-84`. |
| Bytes canônicos | `@layer` uma vez na ordem declarada; `@property` por nome (`BTreeMap`); regras na ordem de registro; `\n`, 2 espaços, sem comentário/BOM; números inteiros em centésimos. | `docs/design/04-determinismo.md:3-20`; `cargo test -p css-auy --locked --test golden`; `crates/css-auy/MODULE.md:88-90`. |
| Golden e orçamento | `golden/css-auy/*.json` + sidecar de oito chaves derivados por `repo gen`; `tests/budgets.json` fixa 1576/1187/1196/2152 bytes. | `./run.sh gen --check`; `cargo test -p css-auy --locked --test budget`; `crates/css-auy/tests/budget.rs:1-23`. |
| `build.rs` / hash dependency | Não há `build.rs`; spec versionada e gerada por ferramenta; nenhum cripto/hash na árvore normal. | `AGENTS.md:62-64`; `../adr/0006-sri-fora-do-crate.md:4-16`; `docs/design/04-determinismo.md:78`; `cargo machete`/`cargo deny`. |
| SRI derivado dos bytes | `Css::as_str()` é a única saída; o gerador `auy` calcula `sha384` e entrega `Integrity` + `CrossOrigin`; o hash do nome foi rejeitado. | `../adr/0006-sri-fora-do-crate.md:9-16`; `docs/design/10-integracoes.md:106-114`; pendência C4 em `00-plano-aioa.md:51`. |
| CSS de terceiros/Tailwind | `audit::file` com política versionada (`max_input`, `max_depth`, `max_tokens`) e erros com `Span`, nunca `panic`; `tw!` valida classe no consumidor. | `crates/css-auy/src/audit.rs:1-58`; `cargo test -p css-auy --features audit --locked`; `cargo test -p css-auy --features tailwind --locked`; `02-limites.md:69-80`. |
| `style-src 'self'` | Folha tipada não emite inline nem `@import`; política de header é do adaptador; `style=` de `html-auy` é escape hatch que exige decisão de `style-src-attr`. | `docs/design/10-integracoes.md:106-107`; `docs/design/02-limites.md:29`; verificação no adaptador, fora deste repo. |
| Regra de pintura | Não existe tipo para contraste composto, oclusão, alvo, reflow ou foco obscurecido; `audit` cobre só o estrutural. | `AGENTS.md:68-69`, `:87-99`; `docs/design/12-aioa.md:122-128`; `crates/css-auy/src/audit.rs:1-13`. |
| Token/tema | Prefixo reservado, uma fonte de verdade por token, `@property` ordenado por nome; Tailwind em camada própria declarada antes de `a11y`. | `docs/design/02-limites.md:74-85`; `docs/design/04-determinismo.md:9`, `:60-70`; F4 pendente (`00-plano-aioa.md:27`, `:49`). |
| Query/URL/GET/formulário/request/headers | Nenhuma superfície no crate: sem I/O, roteador, sessão ou transporte; camada AIOA não cria ferramenta aberta. | `AGENTS.md:9-12`, `:57-63`, `:40-42`; `../adr/0002-semanticnode-sem-projecao-a11y.md`; verificação no adaptador. |
| Erro e segredo | `StructuredError` com `code`, `message`, `reproduce`, `hint` sem repetir valor sensível; golden sem ator/timestamp/UUID/caminho absoluto. | `crates/css-auy/src/error.rs:62-70`; `docs/design/12-aioa.md:93-95`; `./run.sh verify --all --strict`. |

## 5. Gates — nenhum específico ativo

Nenhum gate específico deste crate entra em `verify` por padrão. Valem os gates base do catálogo AIOA e os condicionais já declarados. Um rótulo novo só vira gate se o sinal **não** estiver coberto pelos testes da §4, com linha de base, ADR ligada ao diff e teste de remoção; se desligá-lo não muda diff, erro ou custo, ele sai. Regra canônica em [`00-plano-aioa.md`](00-plano-aioa.md).

## 6. Limites honestos

- **Pintura e pessoas:** nenhum gate interno prova contraste composto, alvo, reflow, foco
  obscurecido, ordem de tabulação ou uso real por NVDA/VoiceOver/TalkBack/Braille/teclado
  alternativo (`docs/design/12-aioa.md:122-128`, `../adr/0002-semanticnode-sem-projecao-a11y.md:13`). Dono e próximo comando
  estão em `12-aioa.md:118-121`.
- **SRI:** D45/AIOA-06 decidiu que o digest é derivado fora do crate; até `auy gen` existir, a
  constante de build do consumidor pode ficar desatualizada e falhar no navegador, não na
  compilação (`../adr/0006-sri-fora-do-crate.md:16`, `00-plano-aioa.md:100`). Nenhum selo de SRI é concedido aqui.
- **Fonte de tokens/tema (F4):** formato e gerador não fechados; `build.rs` permanece proibido
  (`00-plano-aioa.md:103`, `AGENTS.md:64`). O risco de poisoning por dupla fonte é nomeado, não
  resolvido por este rascunho.
- **Fronteira `document`:** depende de `html-auy` externo; `document`/`--all-features` ficam fora do
  sinal de pronto até o crate externo compilar (`AGENTS.md:107`, `../adr/0005-gates-executaveis.md:25-26`,
  `:39-41`). Não há workaround que inverta a seta (`AGENTS.md:46-55`).
- **A3 (licença) decidida:** `MIT OR Apache-2.0` nos três crates, com textos em `LICENSE-MIT` e
  `LICENSE-APACHE`; a paridade com `html-auy` foi fechada (`docs/design/decisoes.md:127-134`).
- **Query/URL/GET/formulário/request/headers:** não são superfícies do `css-auy`; este documento
  não atribui ao crate defesa que só o adaptador pode exercer.
- **`verify < 60 s` e duas execuções verdes** são critério da tese, não medição publicada neste
  rascunho (`00-plano-aioa.md:106`).
- **Camada paralela proibida:** nenhum campo `a11y.*` ou `security.*` é proposto; `a11y` em CSS é
  cascata emitida por último e segurança é condição que impede o caminho barato de ser inseguro
  (`AGENTS.md:25-31`, `:40-42`, `README.md:141-145`).

## 7. Próximo comando

```bash
./run.sh verify --all --strict
```

Duas execuções consecutivas com golden idêntico e envelope acumulado, `./run.sh gen --check`
byte-idêntico e `verify < 60 s` medido definem o pronto (`docs/design/00-plano-aioa.md:111-112`).
Ativar qualquer gate da seção 5 exige decisão em `docs/design/decisoes.md` e `decisions/AIOA-*.md`
no mesmo diff, com gatilho medível, população, alternativa real, escolha, consequência e gatilho de
reavaliação (`AGENTS.md:37-42`), além do teste de remoção e da medição reais.
