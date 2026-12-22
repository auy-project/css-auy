# Documentação do css-auy

Mapa canônico da documentação. O contrato executável está em [`../MODULE.md`](../MODULE.md);
`./run.sh verify module=css-auy --strict` é o único sinal de pronto.

| Caminho | Conteúdo |
|---|---|
| [`design/`](design/README.md) | Domínio CSS, limites, API, determinismo, acessibilidade, Tailwind e testes |
| [`adr/`](adr/README.md) | Decisões arquiteturais migradas e novas (0001–0011) |
| [`usage/`](usage/README.md) | Como usar o crate em consumidores |
| [`ref/`](ref/README.md) | Referências verificáveis, divergências e snapshot de API |
| [`ops/`](ops/runbook.md) | Operação, release, rollback e telemetria |
| [`evidence/`](evidence/README.md) | Registros `exclusion-evidence/1` e limites humanos |

## Ordem de leitura para agente

1. [`../MODULE.md`](../MODULE.md) — identidade, contratos, operações, invariantes e comandos.
2. [`../README.md`](../README.md) — visão do produto e features.
3. [`usage/README.md`](usage/README.md) — uso real e exemplos.
4. [`ref/divergencias.md`](ref/divergencias.md) — o que diverge e o que foi corrigido.
5. [`ops/runbook.md`](ops/runbook.md) — operação local e CI.

`./run.sh ctx module=css-auy --brief` reúne o pacote mínimo dentro de 12.288 bytes e termina
com o comando de verificação.
