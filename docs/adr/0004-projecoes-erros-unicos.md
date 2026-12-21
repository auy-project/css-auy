# AIOA-04 — Projeções derivam de um único nó e erros não ecoam valores

## Gatilho
O CLI do `repo` reconstruía `SemanticNode` com `format!` próprio e aceitava `trace` como
projeção sem projetor registrado. A conversão de `IdentError`/`LayerOrderError` para
`StructuredError` copiava a mensagem original, que inclui o identificador rejeitado.

## População afetada
Integradores que consomem `run`, agentes sem memória que leem `ctx`, pessoas que dependem
de leitor de tela, teclado e voz para perceber o mesmo estado, e qualquer pessoa cujo
valor rejeitado não deve reaparecer em log ou erro.

## Alternativa real
Manter os `format!` do CLI e aceitar `trace` como alias de JSON. Isso preservaria a saída
antiga, mas criaria duas verdades para o mesmo nó e uma projeção sem contrato.

## Escolha:
`repo` passa a depender do contrato público `css_auy::semantic`: `find_operation`,
`SemanticNode`, `ProjectionKind`, `PROJECTORS` e `project`. `Nature::Action` passa a ser a
natureza das operações. O registro de projeções é o da biblioteca; `--projection <kind>` e
`--projection=<kind>` são equivalentes e falham fora do conjunto. Mensagens convertidas
para `StructuredError` usam texto fixo por variante; `retryable` é campo declarado com
valor padrão `false`.

## Consequência
Nenhuma projeção pode existir sem projetor registrado; novo `kind` exige edição em
`semantic.rs` e prova em `tests/aioa.rs`. Um valor rejeitado não é reemitido na mensagem.
A saída das projeções muda de `text` para `action` em operações — contrato novo, coberto
por golden e pelos testes de projeção.

Divergência: a CLI e a biblioteca projetavam o mesmo nó com templates diferentes; a saída divergente foi substituída por `project()` e coberta por golden.

Prova: `cargo test -p css-auy --test aioa --locked` e `./run.sh golden module=css-auy trace=render`.

## Gatilho de reavaliação
Surgir uma superfície que não possa derivar de `SemanticNode`, ou um erro cuja causa
só seja compreensível com o valor original — nesse caso, redadir antes de projetar e
revisar esta decisão com ADR ligada ao diff.

## Revisão de release 0.2.0 (2026-12-16)
Escolha: manter `project()` como único projetor e o erro sem eco de valor.
Divergência: nenhuma nova além da já corrigida entre CLI e biblioteca.
Prova: `cargo test -p css-auy --test aioa --locked`.
Licença: D14 decidida por `MIT OR Apache-2.0`; textos em `LICENSE-MIT`/`LICENSE-APACHE`.
Diff de toolchain (1.100) + A/B do bench: mantido; prova `cargo bench -p css-auy --bench render --no-run`.
