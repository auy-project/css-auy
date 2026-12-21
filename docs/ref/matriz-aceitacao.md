# Matriz de aceitação

| Critério | Prova | Limite |
|---|---|---|
| CSS como artefato tipado | `cargo test -p css-auy --locked`, `tests/golden.rs` | não prova intenção de design |
| `a11y` sempre presente e por último | `tests/golden.rs`, `LayerOrder` | não prova pintura nem leitor de tela |
| Determinismo byte a byte | `golden/css-auy/*.json`, `gen.only_path` | não cobre entradas fora dos fixtures |
| Sem `String` crua e sem `!important` | `tests/macro_fail.rs` | não substitui revisão de API |
| Projeções derivadas do nó | `tests/aioa.rs`, `semantic.exhaustive` | não prova semântica correta |
| Telemetria sem PII | `semantic.telemetry`, `ProjectionKind::Telemetry` | não cobre logs do consumidor |
| Erro acionável | `tests/aioa.rs`, `errors.structured` | não mede clareza para pessoa |
| Derivados frescos | `./run.sh gen --check` | não mede qualidade do golden |
| Evidência humana | `docs/evidence/semantic/css-library.json` | `not_verified`; biblioteca sem interface direta |
| Supply chain | `deny.toml`, `cargo deny check` quando disponível | CI executa em job próprio |

## Comandos

```bash
./run.sh gen --check
./run.sh verify module=css-auy --strict
./run.sh verify --self-test
./run.sh measure
```

Duas execuções de `verify --strict` devem ser verdes e idênticas em golden.
