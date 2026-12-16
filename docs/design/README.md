# docs/design

M0–M5 estão implementados: spec e geradores, núcleo tipado, emissor canônico, baseline `a11y`,
`audit::file`, `TwClass`/`tw!`, `css!`/`palette!`/`classes!`/`css_static!`, `StaticSheet`,
`audit::document`, `Composition`, fuzz, portal e suíte e2e de usabilidade (D39). As features são
explícitas por D38: o default continua sem dependências. A revisão de flexibilidade e suas pendências
com gatilho estão em [`07-flexibilidade-e-rigor`](07-flexibilidade-e-rigor.md) §13.

## Ordem de leitura

| # | Documento | Assunto |
|---|---|---|
| 00 | [princípios](00-principios.md) | tese, pilares, invariantes antes de vocabulário, não-objetivos |
| 01 | [arquitetura](01-arquitetura.md) | crates, árvore, dependências, fronteiras com html-auy/Tailwind/sniff |
| 02 | [limites](02-limites.md) | fronteira de decidibilidade, proibições, o que não existe |
| 03 | [api](03-api.md) | tipos, builder, macros, `tw!`, auditores |
| 04 | [determinismo](04-determinismo.md) | contrato de bytes |
| 05 | [acessibilidade](05-acessibilidade.md) | baseline `a11y`, níveis de audit, o que não promete |
| 06 | [tailwind](06-tailwind.md) | modos de integração, `tw!`, allowlist, política |
| 07 | [flexibilidade e rigor](07-flexibilidade-e-rigor.md) | alavancas, mecanismos Rust, onde cada garantia mora |
| 08 | [testes](08-testes.md) | pirâmide, matriz, CI |
| 09 | [roadmap](09-roadmap.md) | marcos, riscos, estabilidade |
| 10 | [integrações](10-integracoes.md) | html-auy, sniff, consumidor e ponte com `template-auy` |
| 11 | [skills](11-skills.md) | inventário, conflitos e governança das skills do projeto |
| 12 | [AIOA no css-auy](12-aioa.md) | camada aditiva de contexto, gates, semântica e proveniência |
| — | [decisões](decisoes.md) | registro D1… com alternativas e gatilhos de revisão |

A ordem recomendada é a da tabela. `decisoes.md` é consultado sempre que um documento afirma algo
que parece arbitrário.

## Status dos documentos

- **Contrato:** o que está afirmado aqui só muda por decisão nova registrada.
- **Proposta:** marcado explicitamente no topo do documento.
- **Aberto:** pergunta com default proposto, listada no documento e em `decisoes.md`.

## Convenções

- Texto em português; identificadores de código em inglês.
- Exemplos Rust podem ser ilustrativos e não compiláveis enquanto a implementação não existir.
- Toda contagem (propriedades, regras, invariantes) é derivada da spec e verificada por ferramenta;
  número em prosa é cópia, não fonte.
