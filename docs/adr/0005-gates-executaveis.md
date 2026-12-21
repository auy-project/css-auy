# AIOA-05 — Gates medem execução; derivados são comparados byte a byte

## Gatilho
A auditoria encontrou gates que só procuravam strings em código, `gen.only_path` que não
comparava golden/sidecar, `verify.only_gate` que não lia o diff, `measure` com `tests:1`
sintético, `run.sh golden` que devolvia envelope em vez do payload e `commands.test`
apontando para `--all-features`, quebrado por dependência externa.

## População afetada
Quem confia em `verify --strict` como sinal de pronto, quem consome `run.sh golden` como
dado, quem mede custo por decisão correta e quem precisa que ADR e efeito consequente
estejam no mesmo diff.

## Alternativa real
Manter varredura textual e números fixos: mais barato por execução, mas aceita remoção de
gate, golden editado à mão e teste que nunca rodou.

## Escolha:
`commands.live`, `errors.structured`, `dispatch.fail_loud`, `semantic.contract` e
`semantic.exhaustive` executam comandos reais com saída capturada. `gen.only_path`
reconstrói índice, golden e sidecar e compara bytes. `verify.only_gate` consulta
`git diff`, arquivos em stage, último commit e não rastreados. `ctx --brief` declara
cada corte com meio e população. `measure` executa quatro lotes de teste e conta casos
aprovados; `assertions` conta gates avaliados. `run.sh golden` e `run.sh demo` emitem
apenas o dado. `commands.test` usa a árvore local que compila; a fronteira `document`
depende de `html-auy` externo e fica fora do comando declarado até esse crate compilar.

## Consequência
`verify --all --strict` fica mais lento, mas falha quando a regra é removida. Todo

derivado editado à mão é detectado; todo corte de `ctx` nomeia meio e população. O
limite `document`/`--all-features` não é selo de pronto e permanece ligado ao dono do
crate externo.

Divergência: `verify` ficava verde com gates removidos e `measure` declarava um teste nunca executado; a divergência foi corrigida por testes reais e comparação byte a byte.

Prova: `./run.sh verify --all --strict` executado duas vezes com saída idêntica, `./run.sh measure` e injeções em clone isolado: padrão proibido, e-mail em `ctx`, golden editado, `pub fn reproduce` renomeado, ADR removida, campo obrigatório enfraquecido, token de projeção divergente, sidecar/índice alterados e remoção de gate do catálogo. Cada injeção virou pelo menos um `fail`; o estado restaurado voltou a `failed:0`.

## Gatilho de reavaliação
`html-auy` voltar a compilar com `--all-features`, ou um gate passar a custar mais que o
erro que evita. Nesse caso, trocar o sinal e anexar nova ADR ao mesmo diff.

## Revisão de release 0.2.0 (2026-12-16)
Escolha: manter gates medidos e derivados comparados byte a byte.
Divergência: nenhuma nova; o limite `document` continua ligado ao dono do crate externo.
Prova: `./run.sh verify module=css-auy --strict`.
Licença: D14 decidida por `MIT OR Apache-2.0`; textos em `LICENSE-MIT`/`LICENSE-APACHE`.
Diff de toolchain (1.100) + A/B do bench: mantido; prova `cargo bench -p css-auy --bench render --no-run`.
