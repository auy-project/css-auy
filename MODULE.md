---
id: css-auy
token: stylesheet
name: Folha tipada determinística
owner: st-all-one
adoption: critical
waivers: []
context:
  token: css-auy.stylesheet
summary: CSS como artefato tipado, canônico e determinístico, com baseline de acessibilidade por construção.
public:
  contracts:
    - audit
    - color
    - composition
    - document
    - element
    - expr
    - ident
    - layer
    - length
    - semantic
    - sheet
    - spec
    - token
    - value
    - tw
    - AuditError
    - AuditErrorKind
    - AuditFinding
    - AuditPolicy
    - AuditReport
    - RuleId
    - Span
    - Color
    - ContrastError
    - FontSize
    - TextPair
    - Weight
    - Composition
    - CompositionError
    - DocumentContext
    - DocumentError
    - DocumentErrorKind
    - DocumentFinding
    - DocumentReport
    - DocumentRuleId
    - Element
    - IdentError
    - LayerOrderError
    - StructuredError
    - CalcValue
    - Expr
    - Class
    - CssIdent
    - TokenName
    - LayerId
    - LayerOrder
    - Ch
    - Dvh
    - Em
    - Fr
    - Len
    - Length
    - Pct
    - Rem
    - Unit
    - CalcExpr
    - CalcProperty
    - Css
    - Decl
    - Finding
    - RenderError
    - Selector
    - SheetRule
    - StyleSheet
    - Initial
    - Syntax
    - Token
    - TokenError
    - Var
    - ClassToken
    - TwClass
    - classes
    - css
    - css_static
    - palette
    - tw
    - Alternative
    - Nature
    - OPERATIONS
    - Operation
    - PROJECTORS
    - ProjectionKind
    - SemanticError
    - SemanticNode
    - Status
    - find_operation
    - project
    - StaticSheet
    - AlignItems
    - Display
    - Duration
    - FlexWrap
    - JustifyContent
    - Ratio
    - Scalar
    - State
    - TextAlign
    - TypeScale
    - WhiteSpace
    - ParseError
    - validate_name
    - validate_ident
    - emit_ident
    - contrast_bp
    - oklch_to_srgb
    - parse_millionths
    - parse_oklch
    - ClassDecl
    - parse_classes
    - parse_visibility
    - TwDiagnostic
    - expand
    - expand_css
    - parse_css
    - expand_palette
    - parse_palette
    - render_static
    - CssDecl
    - DeclSpec
    - RuleDecl
    - SelectorDecl
    - ValueSpec
    - PaletteDecl
    - PaletteEntry
    - PaletteValue
    - NAMESPACE
    - DEFAULT_LAYERS
    - AESTHETIC_LAYERS
    - REQUIRED_LAYERS
    - MEDIA_LAYERS
    - ALLOWED_UNITS
    - PRINT_ONLY_UNITS
    - AAA_BP
    - AA_BP
    - LARGE_BP
    - LARGE_NORMAL_CENTIPX
    - LARGE_BOLD_CENTIPX
    - BOLD_WEIGHT
    - FONT_WEIGHTS
    - TYPE_SCALES
    - PROPERTIES
    - ELEMENTS
    - TOKENS
    - A11Y_RULES
    - PropertySpec
    - ElementSpec
    - TokenSpec
    - A11yRule
  operations:
    - render
    - audit-file
    - audit-document
    - compose
    - project
    - spec-generate
    - css-expand
    - palette-expand
    - classes-expand
    - tw-validate
    - macro-surface
  events: []
roles:
  contract:
    - crates/css-auy/src/lib.rs
    - crates/css-auy/src/semantic.rs
    - crates/css-auy/src/error.rs
    - crates/css-auy-macros-core/src/lib.rs
    - crates/css-auy-macros/src/lib.rs
  use_case:
    - crates/css-auy/src/sheet.rs
    - crates/css-auy/src/audit.rs
    - crates/css-auy/src/document.rs
    - crates/css-auy/src/composition.rs
    - crates/css-auy-macros-core/src/css.rs
    - crates/css-auy-macros-core/src/palette.rs
    - crates/css-auy-macros-core/src/tw.rs
  world:
    - crates/css-auy/src/document.rs
    - crates/css-auy-macros/src/lib.rs
  proof:
    - crates/css-auy/tests/golden.rs
    - crates/css-auy/tests/aioa.rs
    - crates/css-auy/tests/audit.rs
    - crates/css-auy/tests/document.rs
    - crates/css-auy/tests/macro.rs
    - crates/css-auy/tests/macro_fail.rs
    - crates/css-auy/tests/tw.rs
    - crates/css-auy/tests/budget.rs
    - crates/css-auy-macros-core/tests/oklch.rs
errors:
  - crates/css-auy/src/error.rs
  - crates/css-auy/src/semantic.rs
  - crates/css-auy-macros-core/src/lib.rs
data:
  tables: []
commands:
  test: cargo test --workspace --locked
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
  - compose
  - project
  - spec-generate
  - css-expand
  - palette-expand
  - classes-expand
  - tw-validate
  - macro-surface
dependencies:
  - html-auy@contract
  - css-auy-macros@contract
  - css-auy-macros-core@contract
decisions:
  - 0001-governanca-aditiva
  - 0002-semanticnode-sem-projecao-a11y
  - 0003-repo-caminho-unico
  - 0004-projecoes-erros-unicos
  - 0005-gates-executaveis
  - 0006-sri-fora-do-crate
  - 0007-adequacao-maia-e-repo-local
  - 0008-excecao-tamanho-arquivos-legados
  - 0009-html-auy-registry
  - 0010-comprimento-decimal-em-rem
  - 0011-gate-adr-e-sidecars
invariants:
  - id: stylesheet.a11y-always-last
    rule: "A camada a11y é sempre emitida e vem depois de toda camada estética."
    test: crates/css-auy/tests/golden.rs
    oracle: derived
    counterexample: "A camada a11y é omitida ou emitida antes de uma camada estética."
  - id: stylesheet.byte-canonical
    rule: "A mesma entrada produz os mesmos bytes; nenhum HashMap, float ou relógio entra no emissor."
    test: crates/css-auy/tests/golden.rs
    oracle: derived
    counterexample: "Duas execuções com a mesma entrada divergem em bytes ou ordenação."
  - id: stylesheet.no-raw-string
    rule: "StyleSheet não aceita String crua nem From<&str>; calc só por Expr<T>."
    test: crates/css-auy/tests/macro_fail.rs
    oracle: derived
    counterexample: "StyleSheet::from(\"a{color:red}\") ou calc(&str) compila."
  - id: stylesheet.semantic-single-source
    rule: "SemanticNode é a base; json, summary, cli, voice, trace, visual e telemetry derivam do mesmo nó."
    test: crates/css-auy/tests/aioa.rs
    oracle: derived
    counterexample: "ProjectionKind novo tem template próprio e diverge do nó."
  - id: stylesheet.errors-actionable
    rule: "Todo erro público expõe code, message, reproduce e hint sem repetir valores sensíveis."
    test: crates/css-auy/src/error.rs
    oracle: derived
    counterexample: "Erro público omite reproduce ou ecoa o identificador rejeitado."
  - id: core.no-proc-macro
    rule: "O core não depende de proc_macro; é testável isoladamente e não lê toolchain."
    test: crates/css-auy-macros-core/tests/oklch.rs
    oracle: derived
    counterexample: "css-auy-macros-core importa proc_macro ou lê arquivo em tempo de compilação."
  - id: core.table-derived
    rule: "Tabelas em src/table.rs e src/tw_tables.rs são derivadas da spec e nunca editadas à mão."
    test: tools/tests/test_spec_tools.py
    oracle: derived
    counterexample: "Tabela gerada diverge de spec/css.toml e --check ainda passa."
  - id: core.oklch-integer
    rule: "OKLCH→sRGB usa ponto fixo inteiro; nenhum float cruza a fronteira."
    test: crates/css-auy-macros-core/tests/oklch.rs
    oracle: derived
    counterexample: "Conversão de cor retorna f32/f64 ou diverge dos vetores inteiros."
  - id: core.errors-actionable
    rule: "ParseError expõe code, message, reproduce e hint sem ecoar o identificador recebido."
    test: crates/css-auy-macros-core/src/lib.rs
    oracle: derived
    counterexample: "ParseError omite reproduce ou inclui o identificador rejeitado."
  - id: macros.thin-bridge
    rule: "A ponte de proc_macro não contém regra de domínio; delega ao core e emite compile_error determinístico."
    test: crates/css-auy/tests/macro_fail.rs
    oracle: derived
    counterexample: "css-auy-macros duplica parser ou tabela do core."
  - id: macros.explicit-feature
    rule: "Macros entram só sob features explícitas; a árvore normal permanece no_std + alloc."
    test: crates/css-auy/tests/budget.rs
    oracle: derived
    counterexample: "cargo tree -p css-auy -e normal puxa proc-macro2/quote/cssparser."
  - id: macros.byte-parity
    rule: "Toda saída de macro é byte-idêntica ao builder equivalente."
    test: crates/css-auy/tests/golden.rs
    oracle: derived
    counterexample: "css! e builder emitem bytes diferentes para a mesma entrada."
  - id: semantic.exhaustive
    rule: "ProjectionKind e PROJECTORS são fechados; todo kind tem projetor derivado de semantic."
    test: crates/css-auy/tests/aioa.rs
    oracle: derived
    counterexample: "ProjectionKind::ALL contém kind sem ramo em project()."
  - id: semantic.telemetry
    rule: "telemetry contém apenas escalares: id, nature, lang e status opcional, sem value ou nome."
    test: crates/css-auy/tests/aioa.rs
    oracle: derived
    counterexample: "telemetry inclui value/name ou objeto aninhado."
  - id: errors.structured.tools
    rule: "Ferramentas emitem envelope JSON com success, command, data, error e warnings."
    test: tools/tests/test_spec_tools.py
    oracle: derived
    counterexample: "CLI falha com texto solto em stderr sem envelope JSON."
  - id: index.derived
    rule: "index.json, golden e sidecars derivam de MODULE.md e são comparados byte a byte."
    test: tools/repo/src/main.rs
    oracle: derived
    counterexample: "Manifesto muda e index.json ou golden desatualizado ainda passa."
  - id: evidence.semantic
    rule: "Evidência exclusion-evidence/1 é validada; ausência de amostragem real é not_verified, nunca pass."
    test: docs/evidence/semantic/css-library.json
    oracle: derived
    counterexample: "Registro sem amostragem recebe status pass automaticamente."
  - id: size.file_length
    rule: "Arquivo editável de texto fica em até 500 linhas ou exceção registrada em ADR."
    test: docs/adr/0008-excecao-tamanho-arquivos-legados.md
    oracle: derived
    counterexample: "Arquivo editável novo acima de 500 linhas passa sem ADR."
  - id: supply-chain.policy
    rule: "Dependências respeitam allowlist de licenças, advisories, bans e fontes em deny.toml."
    test: deny.toml
    oracle: derived
    counterexample: "Dependência com licença fora da allowlist ou fonte desconhecida passa."
  - id: obs.no-runtime-telemetry
    rule: "Crate público não emite telemetria de runtime; telemetry é projeção escalar derivada de SemanticNode."
    test: crates/css-auy/Cargo.toml
    oracle: derived
    counterexample: "Crate no_std adiciona cliente de telemetria ou log de runtime."
  - id: api.snapshot
    rule: "Superfície pública é comparada ao snapshot versionado em docs/ref/api.txt."
    test: docs/ref/api.txt
    oracle: derived
    counterexample: "Símbolo público é adicionado ou removido sem atualizar api.txt."
---

# CSS AUY — Folha tipada determinística

Um único módulo no repositório: três crates publicáveis em papéis internos
(`css-auy-macros-core`, `css-auy-macros`, `css-auy`), um dono, um token e uma fronteira.
A folha é um artefato tipado, canônico byte a byte e com baseline `a11y` por construção.
O consumidor é dono de I/O, rotas, documento e gate de pintura (`sniff`).

## Como mudar

- Nova declaração CSS: `spec/css.toml` → `tools/gen_css_spec.py` → `docs/design/03-api.md` → golden.
- Nova operação: `crates/css-auy/src/semantic.rs`, `MODULE.md`, golden e teste no mesmo diff.
- Nova projeção: `ProjectionKind`, `PROJECTORS`, `project()` e prova em `tests/aioa.rs`.
- Novo erro: `StructuredError`/`ParseError`, com `reproduce` que existe e dica sem valor sensível.
- Novo gate ou contrato de fronteira: ADR em `docs/adr/`, `tools/repo` e prova de remoção.
- Derivados: rode `./run.sh gen`; nunca edite `index.json`, `golden/**`, `api.txt` ou
  `docs/ref/boundary-contracts.jsonl` à mão.
- Dependência opcional: `html-auy = "0.2.3"` vem do crates.io; a árvore normal do `css-auy`
  continua sem dependência e a integração permanece sob a feature `document`.

## Não fazer

- Não importar implementação de outro módulo; use apenas o contrato publicado.
- Não aceitar `String` crua como nome CSS, `calc` como string ou `!important`.
- Não criar `StyleSheet::without_a11y()` nem modo acessível paralelo.
- Não mover contraste composto, alvo medido, reflow ou foco obscurecido para o tipo.
- Não abrir `shell`, URL livre, caminho livre ou credencial nomeada pelo chamador.
- Não representar estado apenas por cor, ícone ou posição.
- Não duplicar metadata de módulo em README, SKILL ou crate `MODULE.md`.
