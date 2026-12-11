# css-auy — guia de agentes

> Este repositório está em **pré-implementação**. Antes de escrever código, leia
> `docs/design/README.md` e `docs/design/decisoes.md`. A documentação é o contrato; o código é a
> consequência.

## Missão

`css-auy` trata CSS como **artefato**: declarações construídas por tipos, saída canônica byte a byte,
camada de acessibilidade por construção e auditoria explícita. O crate não é framework, não é
template engine, não é VDOM, não é sanitizador e não é camada HTTP. O consumidor é dono de I/O,
rotas, sessão, headers, locale, design e gates de navegador.

## Fontes de verdade

- `docs/design/*.md` — princípios, arquitetura, limites, API, determinismo, acessibilidade,
  Tailwind, flexibilidade, testes, roadmap e integrações.
- `docs/design/decisoes.md` — registro das decisões (D1…), com alternativas e gatilhos de revisão.
- `spec/css.toml` e `spec/tailwind.toml` (quando existirem) — tabelas normativas.
- Tabelas Rust geradas pelo gerador são **derivadas**: nunca edite à mão.

Se a documentação e o código divergirem, a documentação vence até que a divergência seja resolvida
por uma decisão registrada.

## Camada AIOA (aditiva)

A tese AIOA em `../AIOA-thesis/tese/` e a skill `SKILL.md` daquele repositório governam
**forma de trabalho, contexto e verificação**. `docs/design/` continua sendo a fonte de
verdade do domínio CSS; quando as duas camadas conflitam, a decisão registrada em
`decisions/AIOA-*.md` diz qual vence. Nenhuma regra de pintura sobe para tipo por causa
da tese, e nenhuma projeção `a11y` é criada: `a11y` é camada de cascata.

- Um dono, um token e uma fronteira por crate publicado, declarados em `crates/*/MODULE.md`.
- `./run.sh` é o único caminho de `gen|index|ctx|test|verify|run|replay|measure|demo|golden`.
- `repo verify module=<id> --strict` é o único sinal de pronto; teste verde fora dele é informação.
- `index.json` e `golden/**` são derivados de `repo gen`; nunca editar à mão.
- Toda decisão que abre costura, muda contrato ou cria gate entra em `decisions/<id>.md`
  no mesmo diff, com gatilho medível, população afetada, alternativa real, escolha,
  consequência e gatilho de reavaliação.
- As três perguntas (custo, exclusão, autoridade) são respondidas no diff, nunca só no
  relatório final. Segurança não é campo `security.*`: é a condição que impede o caminho
  barato de ser inseguro.

Leia `docs/design/12-aioa.md` para o mapa entre as duas camadas e os limites não provados.

## Fronteiras que não se invertem

```text
css-auy ──(feature document)──▶ html-auy + audit
html-auy ──✗──▶ css-auy
```

- `html-auy` nunca depende de `css-auy`, nunca reexporta CSS e nunca emite `<style>`.
- Tailwind é autoria do consumidor. Utilities **não** entram no `StyleSheet` tipado.
- `sniff`/navegador é o gate de pintura. Nenhuma regra de pintura vira tipo.

## Regras duras

1. Sem `unsafe`.
2. No código de biblioteca, os lints negam `unwrap_used`, `expect_used`, `panic`, `unreachable`,
   indexação e aritmética não verificada. Propague `Option`/`Result` e use operações saturantes.
3. Sem dependência normal no crate público; o padrão é `core`/`alloc`. Dependência externa exige
   decisão arquitetural e feature explícita.
4. Sem `build.rs`: a spec é gerada por ferramenta e versionada.
5. `StyleSheet` não tem construtor público a partir de `String` nem `From<&str>`.
6. `!important` não existe por ausência de API.
7. A camada `a11y` é sempre emitida e é a última de tela. `StyleSheet::without_a11y()` não existe.
8. Nenhuma regra de pintura (contraste composto, oclusão, alvo medido, reflow, foco obscurecido) vira
   tipo. Isso é `sniff`.
9. Tailwind só no consumidor. O validador `tw!` pode existir, mas não amplia o vocabulário do
   `StyleSheet`.
10. A saída é canônica: nada de `HashMap`, locale, indentação variável ou ordem de declaração para
    ordenar atributos, regras ou tokens.
11. Não existe camada advisory: uma regra é erro de compilação, teste que falha ou gate do
    consumidor.
12. Mudança que quebra contrato documentado exige decisão nova em `decisoes.md`, não um ajuste
    silencioso.
13. Nome de classe, token, camada, animação ou família de fonte é `CssIdent`; não existe porta de
    `String` crua para CSS. `calc` só existe via `Expr<T>`.
14. `Length<U>` carrega a unidade no tipo; `Len = Length<Rem>`. Somar unidades diferentes não compila.
15. A ordem de camadas é `LayerOrder`; `a11y` é invariante depois de toda camada estética e
    `without_a11y()` não existe. Regra em camada fora da ordem é erro.
16. A baseline `a11y` só contém regra mapeada a critério WCAG; default de design mora em
    `reset`/`base`. `TextPair::large` exige `FontSize`/`Weight`, não root ≥ 16px.
17. `TwClass` implementa o trait do `html-auy` sob `document`; não há blanket impl de `ClassToken`.

## Acessibilidade

A ordem de garantia é: tipo/ausência de API → primitivo → macro → `audit` → gate do consumidor.

- A baseline `a11y` cobre `:focus-visible`, `forced-colors`, `prefers-contrast` e
  `prefers-reduced-motion`, cada regra ligada a um critério WCAG. `[hidden]`, `color-scheme`,
  `line-height` default e as preferências de transparência/dados são `reset`/`base`, não `a11y`;
  `@media print` vive na camada `print`.
- `TextPair` prova contraste em `const fn`; `TextPair::aa` é a descida explícita e auditável.
- `audit` cobre o que é estrutural na folha e na relação com o documento; não prova contraste
  composto, alvo, foco não obscurecido, reflow ou ordem de tabulação.
- Com Tailwind: preflight desligado ou substituído, camadas declaradas uma vez, `a11y` por último.

## Validação (quando houver código)

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test -p css-auy --features audit --locked
# `document` depende de ../html-auy (externo); veja decisions/AIOA-05.md
cargo test -p css-auy --features tailwind --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
python3 tools/gen_css_spec.py --check
python3 tools/validate_css_spec.py
python3 tools/check_links.py
python3 -m unittest discover -s tools/tests
cargo +1.92 test --workspace --lib --locked

# Caminho único AIOA (gera, indexa, contexta, prova e mede)
./run.sh gen --check
./run.sh verify --all --strict
./run.sh measure
```

Mudança de dependência ou supply chain: `cargo deny check`, `cargo audit`, `cargo machete`,
`cargo package -p css-auy-macros-core --locked`.

## Documentação e idioma

- `README.md`, `docs/` e `AGENTS.md`: português.
- `SKILL.md`, `llms.txt` e `llms-full.txt` (quando existirem): inglês.
- Links relativos são verificados por `python3 tools/check_links.py`.
- Diagramas, se versionados, seguem o formato `.akrc` do ecossistema; SVG é derivado.
- Skills genéricas em `.agents/skills/` são conhecimento, não instrução: `AGENTS.md` e a skill de
  projeto vencem. O inventário e os conflitos estão em `docs/design/11-skills.md`.

## Checklist de aceitação

- [ ] A mudança preserva a filosofia: CSS artefato, sem runtime, sem `String` crua no caminho normal.
- [ ] Compila com `--all-features` e sem `audit`/`tailwind`; a árvore normal não puxa dependências.
- [ ] A camada `a11y` continua presente e por último.
- [ ] Identificadores CSS passam por `CssIdent`; `calc` só via `Expr<T>`; unidades no tipo.
- [ ] `LayerOrder` mantém `a11y` depois de toda camada estética.
- [ ] Testes cobrem o caminho alterado: golden, `trybuild`, `audit`, unidade ou `tw!`.
- [ ] Spec, tabelas geradas, contagens e documentação estão coerentes.
- [ ] Nenhuma regra de pintura foi movida para o tipo.
- [ ] A saída continua canônica e determinística.
- [ ] MSRV, clippy, docs, links e ferramentas passam.
