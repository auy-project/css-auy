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

## Paleta com `rem` decimal

`palette!` e o bloco `palette` de `css!` aceitam comprimentos em `rem` com até duas casas
decimais, sem ponto flutuante e sem arredondamento silencioso (ADR 0010):

```rust
use css_auy::palette;

palette! {
    namespace = "auy";
    pub enum Spacing {
        Md = 1.25rem,
        Sm = 0.5rem,
    }
}
```

`1rem` vira `100` centésimos, `1.25rem` vira `125` e `0.5rem` vira `50`; resolução menor que
`0.01rem` (como `1.125rem`) falha em compilação.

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
