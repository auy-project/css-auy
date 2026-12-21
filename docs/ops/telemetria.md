# Telemetria e observabilidade

O crate público é `no_std + alloc` e não possui cliente de telemetria, relógio ou I/O.
`SemanticNode::to_telemetry()` é a única projeção de telemetria: JSON escalar com `id`,
`nature`, `lang` e `status` opcional; nunca inclui `value`, `name`, PII ou objeto aninhado.

Instrumentação de runtime, quando existir, pertence ao consumidor/adaptador e deve ser
ligada por feature explícita com ADR. O gate `obs.no-runtime-telemetry` verifica que o
`Cargo.toml` público não puxa runtime de observabilidade.

O contrato de telemetria é provado por `semantic.telemetry` em `./run.sh verify` e pelo
teste `crates/css-auy/tests/aioa.rs`.
