# Uso do css-auy

O crate monta CSS como artefato tipado: o builder é o contrato e as macros são açúcar
de compilação. O padrão é `no_std + alloc`; features ampliam a superfície.

## Exemplo mínimo

```rust
use css_auy::{CssIdent, LayerId, LayerOrder};

let ident = CssIdent::new("card").expect("identificador válido");
assert_eq!(ident.as_str(), "card");
let order = LayerOrder::default();
assert!(order.contains(LayerId::A11Y));
```

## Folha e auditoria

- `StyleSheet::new().rule(...)` constrói regras em camadas; `render()` devolve o CSS canônico.
- `audit` (feature `audit`) lê CSS de terceiros e devolve `AuditReport`.
- `document` (feature `document`) cruza folha e markup de `html-auy`; é unidirecional
  (`css-auy` conhece `html-auy`, nunca o contrário).
- `tailwind` (feature `tailwind`) valida classes do consumidor com `tw!`; utilities não
  entram no `StyleSheet`.

## Projeções semânticas

`SemanticNode` é a base única. `project(ProjectionKind::..., &node)` oferece `semantic`, `json`,
`summary`, `cli`, `voice`, `trace`, `visual` e `telemetry`. `telemetry` só carrega escalares
(`id`, `nature`, `lang`, `status`) e nunca `value`/`name`.

## Operação e prova

```bash
./run.sh gen --check
./run.sh ctx module=css-auy --brief
./run.sh verify module=css-auy --strict
./run.sh measure
```

Leia [`../../MODULE.md`](../../MODULE.md) para contratos e invariantes, e
[`../design/03-api.md`](../design/03-api.md) para o domínio.
