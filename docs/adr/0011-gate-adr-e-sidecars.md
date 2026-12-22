# ADR 0011 — Gate de ADR e sidecars sem depender de diff histórico

- Status: aceito
- Data: 2026-12-22
- Dono: st-all-one

## Gatilho

`./run.sh verify module=stylesheet --strict` falhava em `verify.only_gate` mesmo com ADR 0010
novo e todos os gates verdes. O gate exigia que **todo** id em `MODULE.md#decisions` aparecesse
em `git diff`, stage, último commit ou arquivo não rastreado; os ADRs históricos 0001–0007 não
aparecem mais nesses conjuntos, então o gate ficava vermelho permanentemente após o commit de
release.

## Pedido

Manter o sinal de que decisão e artefato estão declarados sem exigir que ADRs antigos voltem ao
diff; continuar detectando ADR removido do disco, ADR novo fora do manifesto e sidecar ausente.

## População afetada

Quem usa `./run.sh verify --strict` como sinal de pronto e quem adiciona ou remove ADRs em
`docs/adr/`.

## Oráculo

`derived`: `verify.only_gate` verifica em ambas as direções que cada id em
`MODULE.md#decisions` tem `docs/adr/<id>.md` e que todo `<NNNN-slug>.md` em `docs/adr/`
(exceto `README.md` e `TEMPLATE.md`) está em `MODULE.md#decisions`; depois confere a existência
de todos os sidecars de `golden`.

## Contraexemplo

Apagar `docs/adr/0008-excecao-tamanho-arquivos-legados.md` ou criar `docs/adr/0012-x.md` sem
listá-lo em `MODULE.md#decisions` deve fazer `verify.only_gate` falhar; a remoção de um sidecar
de `golden` também.

## Alternativa real

Manter a leitura do diff e listar apenas ADRs do release atual no manifesto. Rejeitada: remove
do contrato o histórico de decisões e continua falhando quando o commit de release só altera CI
ou documentação.

## Escolha

O gate compara o manifesto com o diretório de ADRs (bidirecional) e mantém a checagem dos
sidecars; o helper de diff sem uso é removido. O manifesto passa a listar 0008, 0009, 0010 e
0011.

## Consequência

`verify --strict` fica verde em árvore limpa e em mudanças de release sem tocar ADRs antigos;
novos ADRs exigem registro no manifesto e arquivos removidos são detectados.

## Não provado

O gate não prova que cada mudança de comportamento teve ADR no mesmo commit; essa revisão
permanece humana e ligada ao processo de release.

## Gatilho de reavaliação

Se o MAIA/C3 passar a exigir correlação automática entre diff de código e ADR, reintroduzir uma
verificação baseada em metadados de ADR sem exigir histórico inteiro no diff.
