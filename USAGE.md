# USAGE — css-auy

`css-auy` declara CSS como artefato tipado e determinístico. O padrão é `no_std + alloc`; as
features ampliam a superfície sem mudar o emissor canônico. Contrato normativo: [`MODULE.md`](MODULE.md).
Guia detalhado: [`docs/usage/README.md`](docs/usage/README.md).

## Instalar

```toml
[dependencies]
css-auy = { version = "0.2.3", features = ["macros"] }
```

Features: `audit` (parser de CSS de terceiros), `macros` (`css!`, `css_static!`, `palette!`,
`classes!`), `tailwind` (`tw!`) e `document` (`audit::document` e `Composition` com `html-auy`).
`default = []`; `html-auy` é consumido do crates.io na versão `0.2.3` apenas sob `document`.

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

`1rem` vira `100` centésimos, `1.25rem` vira `125` e `0.5rem` vira `50`; valores com resolução
menor que `0.01rem` (por exemplo `1.125rem`) falham em compilação.

## Folha, auditoria e semântica

- `StyleSheet::new().rule(...)` constrói regras em camadas; `render()` devolve os bytes canônicos.
- A camada `a11y` é sempre emitida e é a última; não existe `without_a11y()`.
- `audit` lê CSS de terceiros e devolve `AuditReport`; `document` cruza folha e markup de
  `html-auy` de forma unidirecional.
- `SemanticNode` é a base única; `project(ProjectionKind::..., &node)` oferece `semantic`, `json`,
  `summary`, `cli`, `voice`, `trace`, `visual` e `telemetry`. `telemetry` só carrega escalares
  (`id`, `nature`, `lang`, `status`) e nunca `value`/`name`.

## Limites

O crate garante estrutura, contraste declarado, baseline `a11y` e determinismo de bytes.
Contraste composto, alvo, foco obscurecido, reflow, leitor de tela e pintura pertencem ao
`sniff`/navegador e ao consumidor; não virem tipo nem promessa do crate.

## Operação e prova

```bash
./run.sh gen --check
./run.sh ctx module=css-auy --brief
./run.sh verify --self-test
./run.sh verify module=css-auy --strict
./run.sh measure
```

`./run.sh verify module=css-auy --strict` é o único critério de pronto. `stdout` é dado JSON;
`stderr` é log. Falhas públicas expõem `code`, `message`, `reproduce`, `hint` e `retryable` sem
ecoar valor rejeitado.

Leia [`MODULE.md`](MODULE.md) para contrato e invariantes, [`docs/design/03-api.md`](docs/design/03-api.md)
para o domínio e [`docs/ops/release.md`](docs/ops/release.md) para publicação.
