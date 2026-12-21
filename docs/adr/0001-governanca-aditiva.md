# AIOA-01 — Camada de governança aditiva, sem reescrita do emissor

Gatilho: 2026-12-11. Antes da mudança, `find crates -name MODULE.md | wc -l` devolvia `0`; um agente em contexto limpo precisava abrir `AGENTS.md`, `docs/design/README.md`, 12 documentos de design e vários testes para responder entrada, operação, prova, comando e dono. `rg 'repo verify|SemanticNode|manifest.valid' .` não encontrava artefato executável.

População afetada: mantenedores e agentes em contexto limpo (descoberta e decisão), integradores que precisam de um contrato público estável (não leem implementação), operadores de CI que precisam de um único sinal de pronto. Quem usa a biblioteca não muda de API e não paga adaptação: nenhuma regra de pintura virou tipo.

Alternativa real: reorganizar os três crates em papéis AIOA literais — um arquivo por verbo, `contract/`, `use-case/`, `world/`, `proof/` — e renomear a API pública. Custo medido por inspeção: 19.511 linhas de Rust, 7 arquivos `trybuild` com `.stderr` pinados, golden byte a byte de três folhas e uma suíte e2e com quatro consumidores; qualquer renomeação exigiria regenerar esses artefatos e quebraria `docs/design/decisoes.md` D2, D22, D28 e D38. Rejeitada porque o custo é pago por quem consome sem reduzir o erro que a tese quer evitar.

Escolha: acrescentar `MODULE.md` por crate publicado com `owner`, `token`, `roles`, `commands`, `read_first` e `invariants[]`. `docs/design/` continua sendo a fonte de verdade do domínio CSS; o manifesto é a fonte de verdade da unidade de trabalho AIOA. A emenda está em `AGENTS.md` e em `docs/design/12-aioa.md`, na mesma mudança.

Consequência: três manifestos passam a existir e precisam ser atualizados junto com contrato, teste e gerador. O custo é pago por quem muda o módulo, não por quem o usa. A árvore normal permanece `no_std + alloc`; nenhum golden de CSS muda de byte.

Gatilho de reavaliação: se `repo ctx module=css-auy --brief` ultrapassar 12.288 bytes em dois lotes consecutivos, ou se um agente precisar abrir mais de cinco arquivos para responder as oito perguntas, o manifesto volta ao diff com corte nomeado em `dropped`/`reason`. Comando de prova: `./run.sh ctx module=css-auy --brief`.

## Revisão de release 0.2.0 (2026-12-16)
Escolha: manter a camada aditiva; nenhum contrato de API muda neste release.
Divergência: nenhuma nova; o `ctx` continua dentro do orçamento declarado.
Prova: `./run.sh ctx module=css-auy --brief` e `./run.sh verify module=css-auy --strict`.
Licença: D14 decidida por `MIT OR Apache-2.0`; textos em `LICENSE-MIT`/`LICENSE-APACHE`.
Diff de toolchain (1.100) + A/B do bench: mantido; prova `cargo bench -p css-auy --bench render --no-run`.
