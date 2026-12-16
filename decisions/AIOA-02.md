# AIOA-02 — `SemanticNode` como contrato, sem projeção `a11y`

Gatilho: 2026-12-11. O checklist da tese exigia `id`, `name`, `nature`, `value` e `lang` para todo nó com significado, mas `rg 'SemanticNode|nature|lang' crates/css-auy/src` não encontrava contrato. A biblioteca emitia CSS e relatórios determinísticos, porém não declarava a mesma verdade para CLI, voz e resumo.

População afetada: integradores que consomem diagnósticos, operadores que leem saída de terminal sem cor e pessoas que usam leitor de tela ou comando por voz. Não se cria "versão acessível" da folha: a camada CSS `a11y` continua sendo uma camada de cascata, não projeção nem modo paralelo. Quem usa navegador continua dependente de `sniff` e de tecnologia assistiva.

Alternativa real: criar campos `a11y.capabilities` e uma projeção `a11y` ao lado de `semantic`, com defaults por preferência. Custo de manutenção estimado em duas verdades a sincronizar por mudança de contrato; rejeitada porque a tese proíbe projeção `a11y`, `a11y.capabilities` e modo acessível paralelo. Também foi rejeitado transformar contraste composto, alvo medido, reflow ou foco obscurecido em tipo: isso viola D3 e a fronteira de decidibilidade de `docs/design/05-acessibilidade.md`.

Escolha: módulo `crates/css-auy/src/semantic.rs` com enums fechados (`Nature` com 15 valores e `Status` com 10), `SemanticNode` com os cinco campos obrigatórios, `status` e `alternative` opcionais, registro `PROJECTORS` com cinco entradas e tabela `OPERATIONS` com cinco operações. `semantic` é a base; `json`, `summary`, `cli` e `voice` derivam do mesmo nó. `trace` foi removido: fora do registro, falha com `semantic.exhaustive`.

Consequência: nova superfície pública aditiva em `css-auy`; nenhuma assinatura existente muda. A prova é `cargo test -p css-auy --locked` e `cargo test -p css-auy --test aioa`. O módulo `no_std + alloc` continua sem dependência normal. Estado de domínio (`issued`, `cancelled`) e estado de AST (`sealed`, `draft`) ficam fora de `Status`.

Gatilho de reavaliação: nova população, novo meio ou evidência de amostragem com NVDA, VoiceOver, TalkBack, Braille, teclado alternativo ou ampliador que mostre divergência entre as projeções. Nesse caso, o achado volta a `semantic.rs`, ao manifesto e ao golden no mesmo diff; um relatório separado não é suficiente.

Divergência: nenhuma amostragem com tecnologia assistiva foi executada neste repositório; a tese não converte o registro fechado em selo de uso real. A divergência conhecida e corrigida foi a projeção fora do registro (`trace`), ligada a AIOA-04.

Prova: `cargo test -p css-auy --test aioa --locked` e `cargo test -p css-auy --lib --locked semantic::tests`, repetidos pelo gate `semantic.exhaustive` em `./run.sh verify --all --strict`.

## Revisão de release 0.2.0 (2026-12-16)
Escolha: manter o registro de projeções; nenhuma projeção nova entra no release.
Divergência: nenhuma nova; a amostragem com tecnologia assistiva continua não executada.
Prova: `cargo test -p css-auy --test aioa --locked`.
Licença: D14 decidida por `MIT OR Apache-2.0`; textos em `LICENSE-MIT`/`LICENSE-APACHE`.
Diff de toolchain (1.100) + A/B do bench: mantido; prova `cargo bench -p css-auy --bench render --no-run`.
