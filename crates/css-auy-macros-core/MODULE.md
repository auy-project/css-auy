---
id: css-auy-macros-core
token: spec-codegen
name: Spec e codegen
owner: st-all-one
context:
  token: css-auy-macros-core.spec-codegen
summary: Parseia a gramática das macros, valida contra a spec e gera tokens determinísticos sem proc_macro.
public:
  contracts:
    - crates/css-auy-macros-core/src/lib.rs
    - crates/css-auy-macros-core/src/classes.rs
    - crates/css-auy-macros-core/src/color.rs
    - crates/css-auy-macros-core/src/css.rs
    - crates/css-auy-macros-core/src/palette.rs
    - crates/css-auy-macros-core/src/parser.rs
    - crates/css-auy-macros-core/src/table.rs
    - crates/css-auy-macros-core/src/tw.rs
  operations:
    - spec-generate
    - css-expand
    - palette-expand
    - tw-validate
  events: []
roles:
  contract:
    - crates/css-auy-macros-core/src/lib.rs
  use_case:
    - crates/css-auy-macros-core/src/css.rs
    - crates/css-auy-macros-core/src/palette.rs
    - crates/css-auy-macros-core/src/tw.rs
  world: []
  proof:
    - crates/css-auy-macros-core/tests/oklch.rs
    - crates/css-auy/tests/macro.rs
    - crates/css-auy/tests/tw.rs
errors:
  - crates/css-auy-macros-core/src/lib.rs
data:
  tables: []
commands:
  test: cargo test -p css-auy-macros-core --locked
  verify: ./run.sh verify module=css-auy-macros-core --strict
  context: ./run.sh ctx module=css-auy-macros-core --brief
read_first:
  - MODULE.md
  - crates/css-auy-macros-core/src/lib.rs
  - crates/css-auy-macros-core/src/parser.rs
  - crates/css-auy-macros-core/tests/oklch.rs
golden:
  - spec-generate
  - css-expand
  - palette-expand
  - tw-validate
dependencies: []
decisions:
    - AIOA-01
    - AIOA-02
    - AIOA-03
    - AIOA-04
    - AIOA-05
invariants:
  - id: core.no-proc-macro
    rule: "O core não depende de proc_macro; é testável isoladamente e não lê toolchain."
    test: crates/css-auy-macros-core/tests/oklch.rs
  - id: core.table-derived
    rule: "Tabelas em src/table.rs e src/tw_tables.rs são derivadas da spec e nunca editadas à mão."
    test: tools/tests/test_spec_tools.py
  - id: core.oklch-integer
    rule: "OKLCH→sRGB usa ponto fixo inteiro; nenhum float cruza a fronteira."
    test: crates/css-auy-macros-core/tests/oklch.rs
  - id: core.errors-actionable
    rule: "ParseError expõe code, message, reproduce e hint sem ecoar o identificador recebido."
    test: crates/css-auy-macros-core/src/lib.rs
---

# Spec e codegen

Esta unidade é a fonte executável da gramática aceita pelas macros. Ela não conhece
`proc_macro`, não lê arquivos em tempo de compilação e não decide efeito fora do
vocabulário da spec. Tabelas geradas são derivados, não verdade.

## Como mudar

- Nova propriedade ou utility: editar `spec/*.toml`, rodar o gerador e atualizar a documentação.
- Nova regra de validação: teste primeiro em `parser.rs` ou `tw.rs`, depois codegen.
- Novo erro: manter `ParseError` com `code`, `message`, `reproduce` e `hint`.

## Não fazer

- Não editar tabelas geradas à mão.
- Não introduzir `HashMap`, relógio, aleatoriedade ou float na emissão.
- Não aceitar caminho, URL, credencial ou comando escolhido pelo chamador.
- Não transformar regra de pintura do navegador em tipo.
