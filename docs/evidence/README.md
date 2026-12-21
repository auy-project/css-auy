# Evidência de exclusão e amostragem

A biblioteca não entrega interface direta a pessoas: entrega tipos, folha e relatórios para
consumidores (ex.: `html-auy`, `template-auy`, portal). Ainda assim, o contrato
`exclusion-evidence/1` é versionado para que qualquer superfície futura não declare
`pass` sem amostragem real.

- Regra: sem participante/facilitador/consentimento reais, `status` é `not_verified`.
- Validador: `python3 tools/semantic_evidence.py validate` (envelope JSON; sem PII).
- Registro atual: [`semantic/css-library.json`](semantic/css-library.json), `level: E0`,
  `status: not_verified`, dono `st-all-one`, próximo comando de validação.
- População excluída do gate automático: pessoas em navegador/leitor de tela; pertence aos
  consumidores e a `sniff`/amostragem manual.

O gate `evidence.semantic` em `./run.sh verify` é `not_run` para este módulo de biblioteca
(e não `pass`), com motivo explícito; o registro continua validado por ferramenta própria.
