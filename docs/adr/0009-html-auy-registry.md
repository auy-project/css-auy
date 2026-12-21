# ADR 0009 — Consumo de `html-auy 0.2.3` pelo registry

- Status: aceito
- Data: 2026-12-21
- Dono: st-all-one

## Gatilho

O gatilho de reavaliação da ADR 0007 foi satisfeito: `html-auy 0.2.3` está publicado no
crates.io. O `css-auy` ainda resolvia `html-auy` pelo path local `../html-auy` e o CI e o
release precisavam clonar o checkout irmão.

## Pedido

Consumir `html-auy 0.2.3` diretamente do crates.io, sem path local nem checkout irmão no
CI, mantendo a integração opcional e unidirecional sob a feature `document`.

## População afetada

Mantenedores e operadores de CI/CD, que passam a ter um repositório autocontido; consumidores
do `css-auy` continuam com a mesma API pública e a feature `document` continua opt-in.

## Oráculo

`cargo check --workspace --all-targets --all-features --locked`,
`cargo test --workspace --all-features --locked`, `./run.sh gen --check` e
`./run.sh verify --all --strict`. O `Cargo.lock` deve registrar `html-auy 0.2.3` com origem
`registry+https://github.com/rust-lang/crates.io-index`, e `Cargo.toml` não deve conter path
para `../html-auy`.

## Contraexemplo

Restaurar `html-auy = { version = "0.2.3", path = "../html-auy/crates/html-auy" }` em um
ambiente sem o checkout irmão deve fazer o build falhar por ausência do path; remover o
checkout do CI mantendo o path também deve falhar no job `check`.

## Alternativa real

Manter o path local mesmo após a publicação. Custo imediato zero, mas o CI continua acoplado
ao checkout irmão e o consumidor não exercita o pacote publicado; rejeitada porque o gatilho
da ADR 0007 foi cumprido.

## Escolha

O workspace declara `html-auy = "0.2.3"` e os exemplos `portal` e `e2e` usam a mesma versão
do registry. Os passos de checkout irmão são removidos de `.github/workflows/ci.yml` e
`.github/workflows/release.yml`; o `Cargo.lock` fixa a origem e o checksum do pacote
publicado. A ADR 0007 fica superada por esta decisão; o cross-check opcional de
`tools/validate_css_spec.py` contra `../html-auy/spec/elements.toml` continua disponível
quando o checkout local existe e é ignorado no CI.

## Consequência

O CI fica autocontido e prova o artefato que os consumidores recebem; a atualização futura
do `html-auy` exige mudança explícita de versão em `Cargo.toml` e regeneração do lock. Não
há mudança na API pública, no golden nem na árvore normal `no_std + alloc`.

## Não provado

A publicação do próprio `css-auy` no crates.io, a estabilidade de versões futuras do
`html-auy` e a validação de pintura no navegador continuam fora desta decisão.

## Gatilho de reavaliação

Nova versão estável do `html-auy`, publicação do `css-auy` que exija ordenação de dependências
ou mudança no contrato da feature `document`.
