# 12 — Camada AIOA no css-auy

> **Status: contrato de processo.** A tese AIOA em `../AIOA-thesis/tese/` governa contexto,
> decisão, verificação e fronteira de confiança. `docs/design/00..11` continua sendo a fonte
> de verdade do domínio CSS. Onde as duas se tocam, este documento e `decisions/AIOA-*.md`
> dizem qual camada vence. Nenhuma regra de pintura virou tipo por causa da tese.

## 1. As duas camadas

| Camada | Fonte de verdade | Pergunta que responde | Não responde |
|---|---|---|---|
| Domínio CSS | `docs/design/*.md`, `spec/*.toml`, `decisoes.md` D1–D39 | O que é uma folha válida, canônica e auditável | Quem é o dono da unidade de trabalho ou como provar o pronto em um comando |
| Processo AIOA | `crates/*/MODULE.md`, `index.json`, `golden/**`, `run.sh`, `decisions/AIOA-*.md` | Onde está, qual comando prova, quem é excluído, quem pode agir | Contraste composto, alvo medido, reflow, foco obscurecido, ordem de tabulação |

Conflito de hierarquia: para mudar sintaxe CSS, ordem de camadas, tokens, `TextPair` ou
`audit`, `docs/design/` vence. Para mudar manifesto, gates, ctx, golden, envelope ou
proveniência, esta camada vence. Uma mudança que toca as duas exige ADR nova no mesmo diff;
as decisões `AIOA-01..05` são as que introduziram e endureceram esta camada.

## 2. Unidade, dono e fronteira

Há três unidades, uma por crate publicado:

| Módulo | Token | Fronteira publicada | Prova |
|---|---|---|---|
| `css-auy` | `stylesheet` | builder, emissor, auditores, `SemanticNode`, `StructuredError` | `crates/css-auy/tests/golden.rs`, `tests/aioa.rs` |
| `css-auy-macros` | `macro-surface` | `css!`, `palette!`, `classes!`, `css_static!`, `tw!` | `tests/macro.rs`, `tests/macro_fail.rs`, `tests/tw.rs` |
| `css-auy-macros-core` | `spec-codegen` | parser, tabelas geradas, codegen sem `proc_macro` | `tests/oklch.rs`, `tools/tests/test_spec_tools.py` |

`owner` é o papel `css-auy-maintainers`, não uma pessoa: não há `CODEOWNERS` versionado.
Gatilho de reavaliação: aparecer um `CODEOWNERS` ou um time responsável por release; nesse
momento o campo muda no manifesto e o índice é regenerado.

## 3. As três perguntas antes da primeira edição

**Custo.** Antes: um agente abria `AGENTS.md`, `docs/design/README.md`, 12 documentos e
vários testes; não havia `repo ctx`, e os 20 comandos da CI não produziam um relatório
comparável. Depois: `./run.sh ctx module=css-auy --brief` devolve um pacote orçado que
termina em `repo verify module=css-auy --strict`, e `./run.sh verify --all --strict`
acumula 18 gates em ordem fixa. Se `ctx` estourar 12.288 bytes em dois lotes, o corte
volta ao diff com `dropped` e `reason` nomeando meio e população.

**Exclusão.** A resposta está em `semantic.rs` e nos geradores, não em relatório final:
`SemanticNode` exige `id`, `name`, `nature`, `value` e `lang`; `status` e `alternative`
viajam no mesmo evento; `cli` e `voice` derivam do mesmo nó que `json` e `summary`. A
camada CSS `a11y` continua emitida por último, mas não é projeção nem modo paralelo. Quem
usa leitor de tela, teclado alternativo, ampliador, terminal antigo ou outro idioma não
recebe uma segunda folha: recebe a mesma verdade projetada. O que nenhum gate prova —
uso real por NVDA, VoiceOver, TalkBack, Braille e pessoas interseccionais — continua com
dono e próximo comando na tabela do §7.

**Autoridade.** Contrato nomeia a operação (`OPERATIONS` e `public.operations`),
adaptador valida (`CssIdent`, `Expr<T>`, `AuditPolicy`, `DocumentContext`), destino
autoriza por requisição (o consumidor e o navegador). Nenhuma ferramenta aberta aparece
no registro de funções: `repo` não aceita `shell`, URL livre, caminho livre, credencial
nem destino escolhidos pelo chamador; `safe_path` recusa absoluto e `..`. Efeitos
consequentes não existem neste crate; `--check` e `--dry-run` são freios. Texto lido —
CSS de terceiros, markup, spec, descrição de ferramenta — é dado, nunca autoridade.

## 4. Oito perguntas do agente sem memória

1. **Entrada pública:** `crates/<módulo>/MODULE.md` → `public.contracts`; para o crate
   público, `crates/css-auy/src/lib.rs`.
2. **Operação principal:** `public.operations` no manifesto e `OPERATIONS` em `semantic.rs`.
3. **Testes:** `roles.proof` no manifesto, colocalizados em `crates/css-auy/tests/`.
4. **Comando que verifica:** `commands.verify` → `./run.sh verify module=<id> --strict`.
5. **Dependências:** `dependencies` no manifesto e a matriz de `01-arquitetura.md`; a
   árvore normal do `css-auy` não puxa dependência externa.
6. **Meios da mesma verdade:** `semantic` é base; `json`, `summary`, `cli` e `voice` vêm
   de `project()`; a folha CSS vem de `StyleSheet::render()`.
7. **Quem fica de fora:** a resposta alterou `SemanticNode`, `OPERATIONS` e o gerador de
   golden; está em `../adr/0002-semanticnode-sem-projecao-a11y.md`, não só neste texto.
8. **Fronteira de confiança:** `invariants[]` no manifesto, `safe_path` no CLI,
   `AuditPolicy` e `DocumentContext` na biblioteca; prompt, documento e descritor
   externo são dados.

Essas oito cabem em cinco arquivos: `MODULE.md`, `lib.rs`, `semantic.rs`, `error.rs` e
`tests/aioa.rs`. `index.json`, golden e sidecars são derivados e não entram em `ctx`.

## 5. Caminho único e derivados

```text
MODULE.md (manifesto) ──▶ repo index ──▶ index.json (marker + manifestsHash)
        │
        ├──▶ repo gen ──▶ golden/<módulo>/<verbo>.json + .meta.json (8 chaves)
        ├──▶ repo ctx ──▶ pacote orçado, terminando em repo verify
        ├──▶ repo test ──▶ comando declarado, stdout dado / stderr log
        └──▶ repo verify ──▶ 14 gates + secrets.absent, semantic.contract, semantic.exhaustive, evidence.semantic
```

`repo gen --check` compara bytes e não escreve. `repo index --check` compara o índice.
`repo replay` lê o sidecar selado: `ast.version` para formato desconhecido,
`ast.signature` para hash divergente, `policy.mismatch` para trilha ausente. Nenhum
derivado é editado à mão. O sidecar tem exatamente `format`, `generator`, `module`,
`verb`, `contract_schema`, `input_fingerprint`, `marker` e `golden_sha256`, nesta ordem.

## 6. Gates e teste de remoção

`verify` roda, nesta ordem: `manifest.valid`, `token.unique`, `surface.exports`,
`boundary.imports`, `boundary.data`, `test.located`, `commands.live`,
`verify.only_gate`, `ctx.always_verifies`, `index.fresh`, `gen.only_path`,
`determinism.injected`, `errors.structured`, `dispatch.fail_loud`, `secrets.absent`,
`semantic.contract`, `semantic.exhaustive` e `evidence.semantic`. Os três últimos entram
porque o módulo entrega superfície semântica com ADR de divergência. `commands.live`
executa o comando declarado, `errors.structured` exige símbolos do contrato e testes,
`dispatch.fail_loud` executa a prova de erro fechado e recusa operação ambígua sem
`module=`, `semantic.contract` executa `semantic::tests`, `semantic.exhaustive` executa a
prova de projeções em `tests/aioa.rs`, e `evidence.semantic` exige `Escolha`,
`Divergência` e `Prova` na ADR do diff. `gen.only_path` reconstrói derivados e compara
bytes; `verify.only_gate` confere o manifesto contra o diretório de ADRs e a existência dos sidecars (ADR 0011).

`secrets.absent` casa forma de valor, não nome legítimo de domínio, em `ctx` e golden:
`css-auy.render` passa; e-mail, token, caminho absoluto e UUID falham com
`value_echoed:false` e dica fixa. Golden não contém ator, timestamp gerado ou segredo.

Teste de remoção executado em clone isolado: injetar padrão proibido, e-mail em `ctx`,
espaço extra no golden, renomear `pub fn reproduce`, apagar ADR, enfraquecer campo
obrigatório, divergir token de projeção e alterar índice/sidecar faz `verify` falhar no
gate correspondente; remover um gate do catálogo faz `cargo test -p css-auy-repo` falhar.
O estado restaurado volta a `failed:0`. A prova está em `../adr/0005-gates-executaveis.md`.

## 7. Limites não provados — dono e próximo comando

| Limite | Dono | Próximo comando |
|---|---|---|
| Contraste composto, alvo medido, reflow, foco obscurecido e ordem de tabulação | dono do produto do consumidor; `css-auy` garante só o estrutural | `sniff capture` + `sniff check` no navegador, fora do repo |
| Uso real por NVDA, VoiceOver, TalkBack, Braille, teclado alternativo e ampliador | dono da população afetada em cada produto | amostragem com pessoas; divergência volta a `semantic.rs` e a uma ADR no diff |
| Resistência a ataque real, conformidade e segurança de implantação | operador/destino, não o crate | revisão de permissões e plano adversarial do destino |
| `owner` como papel, sem pessoa nomeada | `css-auy-maintainers` | criar `CODEOWNERS` e atualizar os três manifestos |
| `document` e `--all-features` | dono do `html-auy 0.2.3` no crates.io | `cargo check --workspace --all-targets --all-features --locked` |

Gate verde prova forma e conteúdo, não resultado humano. A tese não concede selo de
universalidade, segurança real ou correção de domínio.

## 8. O que não mudou

Nenhuma assinatura pública de CSS mudou. `StyleSheet` continua sem construtor de
`String`, `!important` não existe por ausência de API, `LayerOrder` mantém `a11y` por
último, `TextPair` continua exato em `const fn`, Tailwind permanece no consumidor e
`html-auy` nunca depende de `css-auy`. As novidades são aditivas: `semantic.rs`,
`StructuredError`, `ParseError::code/message/reproduce/hint/retryable`, manifestos,
CLI, golden com sidecar e esta documentação. Operações são `Nature::Action`, e
`run op=<id> --projection <kind>` e `--projection=<kind>` são equivalentes. `run.sh golden`
emite só o payload; `run.sh demo`, só a projeção `semantic`.
