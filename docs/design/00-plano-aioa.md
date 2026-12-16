# 00 — Plano AIOA (rascunho)

> Status: rascunho, não é contrato; `MODULE.md` e `docs/design/` existentes continuam sendo fonte normativa.

Este arquivo levanta, investiga e propõe decisões para a adesão de `css-auy` à filosofia AIOA.
Ele não cria contrato, gate, ADR, licença ou tipo novo. Em conflito, valem os três
`crates/*/MODULE.md`, `docs/design/*.md` — em especial `docs/design/12-aioa.md:1-144` — e
`decisions/AIOA-*.md`. Critério de referência: `../AIOA-thesis/AGENTS.md:172-193`.

## 1. Estado atual frente ao critério de pronto AIOA

| Item | O que já passa / existe | O que ainda não é selo de pronto |
|---|---|---|
| Unidade, dono, token e fronteira | Um manifesto por crate publicado, com `id`, `token`, `owner`, `roles`, `public.operations`, `invariants[]` e comandos (`crates/css-auy/MODULE.md:1-100`, `docs/design/12-aioa.md:20-32`). | `owner` é o papel `css-auy-maintainers`, sem pessoa ou `CODEOWNERS` versionado; gatilho de reavaliação em `docs/design/12-aioa.md:30-32`. |
| Contrato, caso de uso, mundo e prova | Papéis declarados no manifesto: contrato, uso, mundo e prova (`crates/css-auy/MODULE.md:40-56`); as oito perguntas e os cinco arquivos cabem em `docs/design/12-aioa.md:60-78`. | Fronteira `document` depende de crate externo em mutação (`docs/design/12-aioa.md:130`, `decisions/AIOA-05.md:25-26`); não há selo de pronto para `--all-features`. |
| Gates e único sinal de pronto | `./run.sh verify --all --strict` é o único sinal (`AGENTS.md:25-44`, `README.md:123-138`); 14 gates de base mais `secrets.absent`, `semantic.contract`, `semantic.exhaustive` e `evidence.semantic`, em ordem fixa (`docs/design/12-aioa.md:97-110`); erro com `code/message/reproduce/hint/retryable` (`README.md:134-138`). | Duas execuções verdes com o mesmo golden são critério da tese (`../AIOA-thesis/AGENTS.md:176`, `186-187`); a prova registrada em `decisions/AIOA-05.md:37` não é uma execução deste rascunho. |
| Golden e derivação | `index.json` e `golden/<módulo>/<verbo>.json` são derivados de `repo gen` e comparados byte a byte, com sidecar de oito chaves (`AGENTS.md:34-39`, `README.md:134-138`, `docs/design/12-aioa.md:80-95`). | `Css::as_str()` é a saída canônica, mas a cadeia `integrity` espera gerador `auy gen` externo (`decisions/AIOA-06.md:12-16`). |
| Determinismo | Ordem explícita, sem `HashMap`, `float`, relógio ou indentação variável; `stylesheet.byte-canonical` tem teste no golden (`README.md:28-32`, `crates/css-auy/MODULE.md:88-90`, `docs/design/04-determinismo.md:47-59`). | Determinismo de bytes não prova pintura, contraste composto ou uso por pessoas (`docs/design/12-aioa.md:122-133`). |
| Orçamentos | `ctx --brief` orçado a 12.288 bytes com `included`/`dropped`/`reason` (`docs/design/12-aioa.md:38-41`, `decisions/AIOA-01.md:13`, `decisions/AIOA-03.md:11`); `measure` reporta `elapsed_ms` de índice/gates/asserções, não da suíte completa (`decisions/AIOA-03.md:11`). | `verify < 60 s` é limite da tese (`../AIOA-thesis/AGENTS.md:174-180`), não medição publicada aqui. |
| Três perguntas e costuras | Custo, exclusão e autoridade respondidas no diff e em `docs/design/12-aioa.md:34-58`; orçamento de três costuras em `crates/css-auy/MODULE.md:116` (relógio/id, integração e uma adicional). | A costura adicional (gerador de SRI) ainda não está nomeada com `swap|fake|failure`, dono e gatilho (`../AIOA-thesis/AGENTS.md:70`). |
| ADR ligada ao diff | `AIOA-01..06` registram manifesto, exclusão, gates, semântica, execução de gates e SRI (`docs/design/12-aioa.md:15-18`, `README.md:146-149`); D45/AIOA-06 já estão registrados (`docs/design/decisoes.md:543-551`, `decisions/AIOA-06.md:1-19`). | A paridade de licença A3 segue aberta (`../FRAMEWORK/docs/design/00-rascunho-de-decisoes.md:102`, `docs/design/decisoes.md:127-134`). |
| Regras duras | Nenhuma regra de pintura virou tipo; `a11y` é camada de cascata emitida por último, não projeção paralela (`AGENTS.md:25-31`, `57-85`, `README.md:140-144`). | Nenhum gate interno prova alvo, reflow, foco obscurecido, ordem de tabulação ou uso real (`docs/design/12-aioa.md:122-128`). |

## 2. O que ainda precisa ser LEVANTADO

1. **Licença (A3).** Levantar a paridade entre `Apache-2.0` do `css-auy` e `MIT OR Apache-2.0` do `html-auy`; D14 está aberta e pede decisão antes do `0.1.0` (`README.md:119-121`, `docs/design/decisoes.md:127-134`, `../FRAMEWORK/docs/design/00-rascunho-de-decisoes.md:102`). Levantar os três `Cargo.toml` e os arquivos de licença afetados.
2. **Fonte neutra de tokens/tema (F4).** Levantar o formato da fonte e o gerador: uma fonte neutra de tokens/tema gerada por ferramenta com marcador, sem `build.rs`, seleção de tema por requisição no root (`../FRAMEWORK/docs/design/00-rascunho-de-decisoes.md:171`). Hoje D13 diz que a fonte é TOML neutro ou `@theme`, com a outra lado gerado, mas o formato segue em discussão (`docs/design/decisoes.md:118-125`, `AGENTS.md:62-64`).
3. **Fronteira `document`.** Levantar o estado real de `../html-auy` com `--all-features`, porque `commands.test` usa a árvore local que compila e deixa `document` fora do comando declarado (`decisions/AIOA-05.md:25-26`, `32-33`, `docs/design/12-aioa.md:130`).
4. **Cadeia SRI (D45/AIOA-06).** Levantar onde `auy gen` vai calcular `sha384` sobre `Css::as_str()`, como entrega `Integrity` + `CrossOrigin` ao `html-auy` e o que acontece com a constante de build até o gerador existir (`docs/design/decisoes.md:543-551`, `decisions/AIOA-06.md:4-19`).
5. **Ownership e populações.** Levantar a passagem de `css-auy-maintainers` como papel para pessoa ou time responsável por release, e as populações de cada limite não provado: navegador, tecnologia assistiva e destino (`docs/design/12-aioa.md:30-32`, `122-130`, `decisions/AIOA-02.md:13`).
6. **Janela do agente e orçamentos.** Levantar as oito perguntas em cinco arquivos e o tamanho real de `ctx --brief`, além do tempo de duas execuções de `verify --strict` (`docs/design/12-aioa.md:60-78`, `../AIOA-thesis/AGENTS.md:172-187`).
7. **Pintura fora do tipo.** Levantar a matriz do que `sniff`/navegador mede e do que a folha tipada promete, para que nenhuma decisão AIOA reclassifique contraste, oclusão, alvo ou reflow como tipo (`AGENTS.md:57-69`, `87-99`, `docs/design/12-aioa.md:10-18`).

## 3. O que precisa ser INVESTIGADO

- **A3 em aberto:** investigar se adotar `MIT OR Apache-2.0` exige apenas metadados e arquivos de licença ou se muda alguma obrigação dos três crates publicados; a consequência está registrada em `docs/design/decisoes.md:133` e a recomendação do FRAMEWORK é dual por paridade (`../FRAMEWORK/docs/design/00-rascunho-de-decisoes.md:102`).
- **F4 sem `build.rs`:** investigar se um TOML versionado com marcador e gerador pode ser a única fonte para `@property`, enums Rust e Tailwind sem criar segunda verdade (`docs/design/decisoes.md:118-125`, `AGENTS.md:62-64`, `../FRAMEWORK/docs/design/00-rascunho-de-decisoes.md:171`). Regra dura: `build.rs` é proibido (`AGENTS.md:64`).
- **Fronteira externa:** investigar se `cargo check --workspace --all-targets --all-features --locked` volta a passar quando `../html-auy` compilar, e só então reincorporar `document`/`--all-features` ao comando declarado (`docs/design/12-aioa.md:130`, `decisions/AIOA-05.md:39-41`). Não inverter a seta: `html-auy` nunca depende de `css-auy` (`AGENTS.md:46-55`).
- **SRI sem dependência:** investigar se o digest fora do crate continua satisfazendo `stylesheet.byte-canonical` e se `auy gen --check` consegue provar `integrity` sem mudar golden, budget ou sidecar (`decisions/AIOA-06.md:9-19`, `docs/design/decisoes.md:549-551`).
- **Evidência e custo:** investigar se `./run.sh measure` e duas execuções de `./run.sh verify --all --strict` produzem números comparáveis com `ctx < 1 s` e `verify < 60 s`, com `elapsed_ms` e `assertions` reais (`decisions/AIOA-03.md:11`, `decisions/AIOA-05.md:23-24`, `../AIOA-thesis/AGENTS.md:174-180`).
- **Teste de remoção:** revisar a prova de injeções em clone isolado (`decisions/AIOA-05.md:37`, `docs/design/12-aioa.md:116-120`) e investigar se cada costura nova acrescenta sinal observável, erro acionável, população e medição antes de virar gate (`../AIOA-thesis/AGENTS.md:37`).
- **Pintura versus tipo:** investigar se algum pedido legítimo de inclusão de regra de pintura foi satisfeito por tipo; se sim, é regressão de `AGENTS.md:68-69` e volta para `sniff`/consumidor (`docs/design/12-aioa.md:122-127`).

## 4. O que precisa ser DECIDIDO

| ID | Decisão | Opções | Recomendação (rascunho) | Dono | Gatilho | ADR |
|---|---|---|---|---|---|---|
| C1 | Licença (A3) | (a) manter Apache-2.0; (b) adotar MIT OR Apache-2.0; (c) MIT exclusivo | (b), por paridade com `../html-auy/README.md:175-177` e recomendação do FRAMEWORK (`../FRAMEWORK/docs/design/00-rascunho-de-decisoes.md:102`) | mantenedores de `css-auy` com dono do `html-auy` | antes do `0.1.0` (`docs/design/decisoes.md:134`) | fechar D14 com decisão nova em `docs/design/decisoes.md` e ADR no mesmo diff |
| C2 | Fonte neutra de tokens/tema (F4) | (a) Rust como fonte; (b) TOML versionado gerado em tipos com marcador; (c) `@theme` como fonte única | (b), sem `build.rs`; `@theme` pode ser gerado, não segunda verdade (`docs/design/decisoes.md:118-125`) | mantenedores de `css-auy` + gerador do FRAMEWORK | primeiro tema externo consumido por dois meios, ou drift entre Tailwind e `css-auy` | nova ADR, anexada ao diff que mudar a fonte |
| C3 | Fronteira `document` | (a) manter feature externa fora de `commands.test`; (b) incluir `--all-features` agora; (c) inverter dependência | (a), até `../html-auy` compilar; (c) é proibida (`AGENTS.md:46-55`) | dono de `../html-auy`, crate externo | `cargo check --workspace --all-targets --all-features --locked` passar no crate externo | AIOA-05 (`decisions/AIOA-05.md:39-41`) pede nova ADR ao trocar o sinal |
| C4 | Prova de `integrity` | (a) gerador `auy gen` deriva `sha384`; (b) hash dentro do crate; (c) hash do nome como SRI | (a), já decidida em D45/AIOA-06; (b) e (c) rejeitadas (`docs/design/decisoes.md:548`, `decisions/AIOA-06.md:9-10`) | dono do gerador `auy` | gerador existir e `auy gen --check` cobrir `integrity` | D45 + AIOA-06 já registrados; nova ADR só se a origem mudar |
| C5 | Regras de pintura | (a) promover a tipo; (b) manter no `sniff`/consumidor | (b); nenhuma regra de contraste composto, oclusão, alvo, reflow ou foco obscurecido vira tipo (`AGENTS.md:68-69`) | dono do produto do consumidor | evidência de que o estrutural não basta e medição no navegador | nova ADR se a fronteira mudar; `docs/design/02-limites.md` continua normativo |
| C6 | `owner` como papel ou pessoa | (a) manter `css-auy-maintainers`; (b) criar `CODEOWNERS` e atualizar manifestos | (b) quando houver time de release; (a) é o estado atual e é honesto (`docs/design/12-aioa.md:30-32`) | mantenedores de `css-auy` | primeiro release ou time nomeado | atualizar manifestos/índice no diff; ADR se gate mudar |
| C7 | Evidência humana | (a) marcar gate aprovado por inspeção; (b) amostragem com populações reais e divergência no diff | (b); (a) é verde falso (`docs/design/12-aioa.md:126-128`, `decisions/AIOA-02.md:13`) | população afetada em cada produto | amostragem com NVDA, VoiceOver, TalkBack, Braille, teclado alternativo ou ampliador | AIOA-02; nova ADR se a projeção divergir |
| C8 | Tempo de verificação | (a) aceitar `verify` lento porque é mais forte; (b) medir e dividir por módulo antes de relaxar | (b), com `./run.sh measure` e duas execuções idênticas (`decisions/AIOA-03.md:11`, `decisions/AIOA-05.md:37`) | mantenedores de `css-auy` | `verify --all --strict` estourar 60 s ou flutuar | nova ADR se um gate sair da matriz |

## 5. Rascunho do que falta para ser membro pleno (contratos pendentes, não código)

- **`contract/license/A3`:** qual a licença dos três crates e dos arquivos de metadados, com a paridade explicitamente decidida antes do `0.1.0` (`docs/design/decisoes.md:127-134`). Não altera API.
- **`contract/tokens/F4`:** fonte única, formato versionado, marcador do gerador, regra de seleção por requisição no root e proibição explícita de `build.rs` (`../FRAMEWORK/docs/design/00-rascunho-de-decisoes.md:171`, `AGENTS.md:62-64`). A fonte é contrato; a tabela gerada é derivado.
- **`contract/seam/document`:** direção `css-auy → html-auy`, o que a feature `document` promete, o que fica fora de `commands.test`, quem corrige o crate externo e o comando que reincorpora a costura (`AGENTS.md:46-55`, `docs/design/12-aioa.md:130`).
- **`contract/seam/sri`:** `Css::as_str()` como entrada, `sha384` calculado fora do crate, entrega como `Integrity` + `CrossOrigin`, e o comportamento honesto até `auy gen` existir (`decisions/AIOA-06.md:12-19`).
- **`contract/seams/three`:** relógio/id (ausência no núcleo), integração (`document`/html-auy) e costura adicional (gerador de SRI), cada uma com `swap|fake|failure`, dono e gatilho observado (`crates/css-auy/MODULE.md:116`, `../AIOA-thesis/AGENTS.md:70`).
- **`contract/owner`:** papel responsável por release, com pessoa ou time nomeado quando existir, sem mudar quem valida o efeito (`docs/design/12-aioa.md:30-32`).
- **`contract/paint-boundary`:** reafirmar que pintura medida pertence ao `sniff`/navegador e que a camada `a11y` é cascata, não modo paralelo nem projeção (`AGENTS.md:25-31`, `57-85`, `docs/design/12-aioa.md:43-50`). Já está em `docs/design/02-limites.md`; o rascunho só nomeia o que falta explicitar como contrato AIOA.

Nada aqui é código. Ao sair do rascunho, cada contrato entra em `docs/design/` ou no manifesto apropriado, com decisão registrada e ADR no mesmo diff quando mudar fronteira, gate ou licença (`AGENTS.md:37-42`).

## 6. Prova (comandos do `AGENTS.md` e teste de remoção)

Comandos canônicos em `AGENTS.md:100-123`; a única superfície de shell é `run.sh` (`AGENTS.md:34`, `run.sh:1-25`), e o único sinal de pronto é `./run.sh verify --all --strict` (`AGENTS.md:35`).

```bash
# prova de domínio
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test -p css-auy --features audit --locked
cargo test -p css-auy --features tailwind --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
python3 tools/gen_css_spec.py --check
python3 tools/validate_css_spec.py
python3 tools/check_links.py
python3 -m unittest discover -s tools/tests
cargo +1.92 test --workspace --lib --locked

# caminho único AIOA
./run.sh gen --check
./run.sh ctx module=css-auy --brief
./run.sh verify --all --strict
./run.sh measure
```

`document`/`--all-features` dependem de `../html-auy` externo (`AGENTS.md:107`, `decisions/AIOA-05.md:25-26`) e não entram no sinal de pronto enquanto o crate externo não compilar. `./run.sh gen --check` compara derivados byte a byte; `./run.sh measure` mede índice, gates e asserções, não a suíte inteira (`docs/design/12-aioa.md:91-95`, `decisions/AIOA-03.md:11`).

Teste de remoção: a prova registrada em `decisions/AIOA-05.md:37` cobre padrão proibido, e-mail em `ctx`, golden editado, `pub fn reproduce` renomeado, ADR removida, campo obrigatório enfraquecido, token de projeção divergente, sidecar/índice alterados e remoção de gate do catálogo; cada injeção virou `fail` e o estado restaurado voltou a `failed:0` (`docs/design/12-aioa.md:116-120`). Para C1–C8, o teste de remoção é pendente de execução: desligar o mecanismo em clone isolado e medir diff, erro e custo; se nada mudar, o gate sai (`../AIOA-thesis/AGENTS.md:37`).

## 7. Limites honestos

- **D45/AIOA-06 já registrados:** a decisão de SRI fora do crate está tomada e não reabre a discussão neste rascunho (`docs/design/decisoes.md:543-551`, `decisions/AIOA-06.md:1-19`). A prova real ainda depende de `auy gen`; até lá, a constante de build pode ficar desatualizada e falhar no navegador, não na compilação (`decisions/AIOA-06.md:16`).
- **A3 (paridade de licença) em aberto:** `README.md:119-121` e D14 (`docs/design/decisoes.md:127-134`) mantêm Apache-2.0 no seed; a dualidade com `html-auy` é recomendação do FRAMEWORK, não decisão tomada aqui.
- **Fronteira `document`:** depende de `html-auy` externo; `commands.test` usa a árvore local que compila e `document`/`--all-features` ficam fora do pronto (`decisions/AIOA-05.md:25-26`, `32-33`, `docs/design/12-aioa.md:130`). Não há workaround que inverta a dependência (`AGENTS.md:46-55`).
- **F4:** a fonte neutra de tokens/tema não está fechada; hoje D13 admite TOML neutro ou `@theme` e `AGENTS.md:64` proíbe `build.rs` (`docs/design/decisoes.md:118-125`, `../FRAMEWORK/docs/design/00-rascunho-de-decisoes.md:171`).
- **Nenhuma regra de pintura promovida a tipo:** `sniff`/navegador continua sendo o gate de pintura; `audit` cobre só o estrutural (`AGENTS.md:57-69`, `87-99`, `docs/design/12-aioa.md:122-127`).
- **Evidência humana:** uso real por NVDA, VoiceOver, TalkBack, Braille, teclado alternativo e ampliador segue com dono e próximo comando, fora do repositório (`docs/design/12-aioa.md:126-128`, `decisions/AIOA-02.md:13`). Gate verde prova forma e conteúdo, não resultado humano (`docs/design/12-aioa.md:132-133`).
- **Orçamentos:** `ctx` é orçado e cortes são declarados (`decisions/AIOA-01.md:13`, `decisions/AIOA-05.md:22-24`); `verify < 60 s` é limite normativo da tese, sem medição publicada aqui (`../AIOA-thesis/AGENTS.md:174-180`).
- **Camada paralela proibida:** nenhum campo `a11y.*` ou `security.*` é proposto; `a11y` em CSS é camada de cascata emitida por último e segurança é condição que impede o caminho barato de ser inseguro (`AGENTS.md:25-31`, `40-42`, `README.md:140-144`).

## 8. Próximo comando e definição de pronto

Próximo comando: `./run.sh verify --all --strict`.

Definição de pronto para este plano: duas execuções consecutivas do comando acima com o mesmo golden e envelope idêntico, `./run.sh gen --check` byte-idêntico, `ctx --brief` dentro de 12.288 bytes com cortes declarados, `verify < 60 s` medido, oito perguntas em até cinco arquivos, três costuras nomeadas com `swap|fake|failure`, cada gate tocado aprovado no teste de remoção, e C1–C8 decididos com ADR no mesmo diff (`../AIOA-thesis/AGENTS.md:172-193`, `docs/design/12-aioa.md:97-120`). A pendência `document` e a evidência humana são pendências com dono: verificado o que é verificável, nenhum selo de universalidade, segurança real ou correção de domínio é concedido (`docs/design/12-aioa.md:122-133`, `../AIOA-thesis/AGENTS.md:202`).
