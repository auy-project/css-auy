# 11 — Skills do projeto

> **Status: contrato de método.** As skills são conhecimento auxiliar; `AGENTS.md` e este documento
> definem precedência. Skill genérica não amplia nem relaxa uma regra do projeto.

## 1. Inventário

| Skill | Relevância | Uso |
|---|---|---|
| `css-moderno` | alta | semântica CSS, camadas, `@property`, acessibilidade, print |
| `html-moderno` | média | integração `document`, semântica de `class` |
| `rust` | alta | linguagem, `no_std`, macros, testes |
| `web-accessibility` | alta | WCAG/ARIA; a parte CSS complementa a baseline |
| `web-performance` | alta | orçamento de bytes, critical CSS, custo de `@property` |
| `web-security-review` | alta | injeção CSS, CSP, `url()`/`@import`/`attr()` |
| `pwa` | baixa | consumo, não núcleo |

## 2. Precedência

1. `AGENTS.md` e `docs/design/*.md`.
2. Skill de projeto (`SKILL.md`, quando existir).
3. Skill genérica.

Exemplo: `css-moderno` ensina `!important` em `prefers-reduced-motion`; o `css-auy` proíbe
`!important` por ausência de API. A skill genérica não muda a regra.

## 3. Conflitos conhecidos

| Skill | Exemplo | Regra do projeto |
|---|---|---|
| `css-moderno` | `!important`, `position:absolute`, `z-index` no skip link | `!important`/`position`/`z-index` não existem |
| `css-moderno` | `@import ... layer()` | `@import` proibido; composição por `LayerOrder` |
| `css-moderno` | `px` e hex/rgb em exemplos | `Length<U>`; cor por `Var`; `px` só em print |
| `rust` | `tokio`, `axum`, `serde`, `anyhow` em `16-project-practical` | sem dependência normal; `core`/`alloc` |
| `html-moderno` | `<style>`/`style=` inline | CSS externo; `class` é a ponte |
| `web-security-review` | nonce/inline | `style-src 'self'`; sem CSS inline no caminho normal |

## 4. Lacunas e ações

- Criar `SKILL.md` do `css-auy` e `llms.txt`/`llms-full.txt` quando a API estabilizar.
- Manter um lock de proveniência das skills copiadas (upstream, versão, licença, data).
- Incluir links das skills no `check_links.py`.
- Carregar só o arquivo relevante da skill (progressive disclosure).
- Acrescentar à `css-moderno` um perfil do projeto ou uma skill de projeto com: ordem de `@layer`
  pela primeira ocorrência, `@property` (`inherits`/`initial-value`), serialização canônica,
  `calc` tipado e injeção de identificadores.
- Acrescentar à `web-security-review` os vetores de CSS: seletor/valor, `url()` e exfiltração,
  `@import`, `attr()`, custom properties, `@property initial-value`, valores arbitrários do
  Tailwind e CSP `style-src`.
