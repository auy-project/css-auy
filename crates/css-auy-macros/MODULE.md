---
id: css-auy-macros
token: macro-surface
name: Superfície de macros
owner: st-all-one
context:
  token: css-auy-macros.macro-surface
summary: Expõe css!, palette!, classes!, css_static! e tw! como ponte fina sobre o core de codegen.
public:
  contracts:
    - crates/css-auy-macros/src/lib.rs
  operations:
    - css-expand
    - palette-expand
    - classes-expand
    - tw-validate
  events: []
roles:
  contract:
    - crates/css-auy-macros/src/lib.rs
  use_case:
    - crates/css-auy-macros/src/lib.rs
  world: []
  proof:
    - crates/css-auy/tests/macro.rs
    - crates/css-auy/tests/macro_fail.rs
    - crates/css-auy/tests/tw.rs
errors:
  - crates/css-auy-macros-core/src/lib.rs
data:
  tables: []
commands:
  test: cargo test -p css-auy --locked --test macro --test macro_fail --test tw
  verify: ./run.sh verify module=css-auy-macros --strict
  context: ./run.sh ctx module=css-auy-macros --brief
read_first:
  - MODULE.md
  - crates/css-auy-macros/src/lib.rs
  - crates/css-auy/tests/macro.rs
  - crates/css-auy/tests/macro_fail.rs
golden:
  - macro-surface
dependencies:
  - css-auy-macros-core@contract
decisions:
    - AIOA-01
    - AIOA-03
    - AIOA-04
    - AIOA-05
invariants:
  - id: macros.thin-bridge
    rule: "A ponte de proc_macro não contém regra de domínio; delega ao core e emite compile_error determinístico."
    test: crates/css-auy/tests/macro_fail.rs
  - id: macros.explicit-feature
    rule: "Macros entram só sob features explícitas; a árvore normal permanece no_std + alloc."
    test: crates/css-auy/tests/budget.rs
  - id: macros.byte-parity
    rule: "Toda saída de macro é byte-idêntica ao builder equivalente."
    test: crates/css-auy/tests/golden.rs
---

# Superfície de macros

Esta unidade contém apenas a ponte `proc_macro`. Toda decisão de sintaxe, validação e
geração de código mora em `css-auy-macros-core`; aqui não há regra de negócio nem I/O.

## Como mudar

- Nova macro: contrato no core, ponte mínima aqui, teste de paridade byte a byte.
- Nova mensagem de erro: `compile_error!` com código, mensagem e próximo passo; snapshot em `trybuild`.
- Nova feature: atualizar `Cargo.toml`, este manifesto e a matriz do README.

## Não fazer

- Não duplicar parser, tabela ou regra de domínio nesta ponte.
- Não puxar `proc_macro2` ou `quote` para a árvore normal do `css-auy`.
- Não aceitar `shell`, URL livre, caminho livre ou credencial do chamador.
- Não esconder erro de compilação em fallback silencioso.
