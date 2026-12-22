# ADRs — decisões técnicas

Um ADR registra decisão que muda contrato público, formato canônico, fronteira, gate, dependência,
toolchain ou organização da documentação. O arquivo `NNNN-slug.md` nasce aceito e não é reescrito;
mudança posterior vira outro ADR com `Status: superado por ADR-XXXX`.

O registro histórico anterior à migração está em
[`../design/decisoes.md`](../design/decisoes.md) e as decisões de governança migradas em
`0001`–`0006`.

## Quando criar

- Nova API pública, tipo, projeção, operação ou mudança de saída canônica.
- Mudança de gate, verificação, CI, release, dependência, licença ou toolchain.
- Exceção de lint, tamanho, evidência ou waiver que afete o sinal de pronto.

## Formato mínimo

Use [`TEMPLATE.md`](TEMPLATE.md), com dez seções: `Gatilho`, `Pedido`, `População afetada`,
`Oráculo`, `Contraexemplo`, `Alternativa real`, `Escolha`, `Consequência`, `Não provado` e
`Gatilho de reavaliação`.

## ADRs

| ADR | Decisão | Status |
|---|---|---|
| [0001](0001-governanca-aditiva.md) | Camada de governança aditiva, sem reescrita do emissor | aceito |
| [0002](0002-semanticnode-sem-projecao-a11y.md) | `SemanticNode` como contrato, sem projeção `a11y` | aceito |
| [0003](0003-repo-caminho-unico.md) | `repo` como único caminho de pronto | aceito |
| [0004](0004-projecoes-erros-unicos.md) | Projeções derivam de um único nó; erros não ecoam valores | aceito |
| [0005](0005-gates-executaveis.md) | Gates medem execução; derivados comparados byte a byte | aceito |
| [0006](0006-sri-fora-do-crate.md) | SRI derivado dos bytes canônicos, fora do crate | aceito |
| [0007](0007-adequacao-maia-e-repo-local.md) | Adequação ao MAIA/guidelines e `html-auy` local 0.2.3 | superado por ADR-0009 |
| [0008](0008-excecao-tamanho-arquivos-legados.md) | Exceção registrada de tamanho para arquivos legados | aceito |
| [0009](0009-html-auy-registry.md) | Consumo de `html-auy 0.2.3` pelo registry | aceito |
| [0010](0010-comprimento-decimal-em-rem.md) | Comprimento decimal em `rem` na paleta, sem ponto flutuante e sem arredondamento | aceito |
| [0011](0011-gate-adr-e-sidecars.md) | Gate de ADR/sidecars valida manifesto × diretório, sem exigir diff histórico | aceito |
