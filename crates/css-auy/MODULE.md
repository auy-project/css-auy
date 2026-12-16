---
id: css-auy
token: stylesheet
name: Folha tipada determinística
owner: st-all-one
context:
  token: css-auy.stylesheet
summary: Constrói CSS como artefato tipado, canônico e com baseline de acessibilidade por construção.
public:
  contracts:
    - crates/css-auy/src/lib.rs
    - crates/css-auy/src/audit.rs
    - crates/css-auy/src/class_token.rs
    - crates/css-auy/src/color.rs
    - crates/css-auy/src/composition.rs
    - crates/css-auy/src/document.rs
    - crates/css-auy/src/error.rs
    - crates/css-auy/src/element.rs
    - crates/css-auy/src/expr.rs
    - crates/css-auy/src/ident.rs
    - crates/css-auy/src/layer.rs
    - crates/css-auy/src/length.rs
    - crates/css-auy/src/semantic.rs
    - crates/css-auy/src/sheet.rs
    - crates/css-auy/src/spec/contrast_grey.rs
    - crates/css-auy/src/spec/luminance.rs
    - crates/css-auy/src/spec/mod.rs
    - crates/css-auy/src/spec/table.rs
    - crates/css-auy/src/static_sheet.rs
    - crates/css-auy/src/token.rs
    - crates/css-auy/src/tw.rs
    - crates/css-auy/src/tw/allowlist.rs
    - crates/css-auy/src/tw/policy.rs
    - crates/css-auy/src/value.rs
  operations:
    - render
    - audit-file
    - audit-document
    - compose
    - project
  events: []
roles:
  contract:
    - crates/css-auy/src/lib.rs
    - crates/css-auy/src/semantic.rs
    - crates/css-auy/src/error.rs
  use_case:
    - crates/css-auy/src/sheet.rs
    - crates/css-auy/src/audit.rs
    - crates/css-auy/src/document.rs
    - crates/css-auy/src/composition.rs
  world:
    - crates/css-auy/src/document.rs
  proof:
    - crates/css-auy/tests/golden.rs
    - crates/css-auy/tests/aioa.rs
    - crates/css-auy/tests/audit.rs
    - crates/css-auy/tests/document.rs
errors:
  - crates/css-auy/src/error.rs
  - crates/css-auy/src/semantic.rs
data:
  tables: []
commands:
  test: cargo test -p css-auy --locked
  verify: ./run.sh verify module=css-auy --strict
  context: ./run.sh ctx module=css-auy --brief
read_first:
  - MODULE.md
  - crates/css-auy/src/lib.rs
  - crates/css-auy/src/semantic.rs
  - crates/css-auy/src/error.rs
  - crates/css-auy/tests/aioa.rs
golden:
  - render
  - audit-file
  - audit-document
dependencies:
  - css-auy-macros@contract
decisions:
    - AIOA-01
    - AIOA-02
    - AIOA-03
    - AIOA-04
    - AIOA-05
invariants:
  - id: stylesheet.a11y-always-last
    rule: "A camada a11y é sempre emitida e vem depois de toda camada estética."
    test: crates/css-auy/tests/golden.rs
  - id: stylesheet.byte-canonical
    rule: "A mesma entrada produz os mesmos bytes; nenhum HashMap, float ou relógio entra no emissor."
    test: crates/css-auy/tests/golden.rs
  - id: stylesheet.no-raw-string
    rule: "StyleSheet não aceita String crua nem From<&str>; calc só por Expr<T>."
    test: crates/css-auy/tests/macro_fail.rs
  - id: stylesheet.semantic-single-source
    rule: "SemanticNode é a base; json, summary, cli e voice derivam do mesmo nó."
    test: crates/css-auy/tests/aioa.rs
  - id: stylesheet.errors-actionable
    rule: "Todo erro público expõe code, message, reproduce e hint sem repetir valores sensíveis."
    test: crates/css-auy/src/error.rs
---

# Folha tipada determinística

Este é o módulo público do `css-auy`. Os três crates do workspace são papéis internos:
`css-auy-macros-core` guarda a spec e o codegen, `css-auy-macros` é a ponte de
`proc_macro`, e este crate publica o builder, o emissor, os auditores e o contrato
semântico. `docs/design/` continua sendo a fonte de verdade do domínio CSS; este
manifesto é a fonte de verdade da unidade de trabalho AIOA.

## Como mudar

- Nova declaração CSS: `spec/css.toml` → gerador → `docs/design/03-api.md` → teste de golden.
- Nova regra de acessibilidade: só se mapear a critério WCAG; nunca transformar pintura em tipo.
- Token ou regra pedida por `template-auy`: muda `spec/css.toml` e o golden aqui; a template só passa `CssIdent`/`TwClass` ou `AssetKey`.
- Nova operação: acrescentar ao registro fechado em `semantic.rs`, ao manifesto e ao golden.
- Novo erro: usar `StructuredError`, com `reproduce` que exista e dica sem valor sensível.
- Nova costura além de relógio/id, integração e uma adicional: ADR ligada ao diff antes do código.

## Não fazer

- Não importar implementação de outro módulo; use apenas o contrato publicado.
- Não aceitar `String` crua como nome CSS, `calc` como string ou `!important`.
- Não criar `StyleSheet::without_a11y()` nem modo acessível paralelo.
- Não mover contraste composto, alvo medido, reflow ou foco obscurecido para o tipo.
- Não abrir `shell`, URL livre, caminho livre ou credencial nomeada pelo chamador.
- Não representar estado apenas por cor, ícone ou posição.
