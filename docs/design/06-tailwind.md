# 06 — Tailwind

> **Status: decisão.** Tailwind é autoria do consumidor, não modelo da folha tipada. O `css-auy`
> valida e audita; não representa utilities no `StyleSheet`.

## 1. Posição

Uma equipe expert em Tailwind 4 não deve ser forçada a reescrever utilities como 60 propriedades
tipadas. Mas uma string de classe também não pode ser o único contrato. A divisão:

- **HTML** — `html-auy` garante estrutura, atributos e invariantes de acessibilidade em compilação.
- **Classes Tailwind** — `tw!` valida vocabulário e política em compilação.
- **CSS compilado** — `audit::file` aplica as proibições de folha.
- **Pintura** — `sniff`/axe mede o que só o navegador sabe.

O `StyleSheet` tipado não é o lugar das utilities. Ele é o lugar dos tokens, da baseline `a11y`, do
reset e de componentes que o projeto quer governar.

## 2. Quatro modos de incorporação

| Modo | HTML | CSS | Preserva | Perde |
|---|---|---|---|---|
| 1. Utilitários no markup | enum do consumidor com utilities curadas | Tailwind JIT | vocabulário fechado e typo seguro | `audit::document` perde classe→regra; conflitos; explosão combinatória |
| 2. `@apply` atrás de classe semântica | `Class::Card`, `Class::Button` | Tailwind no build, em componentes | o markup inteiro e o mapeamento semântico | o fluxo “utilitário direto” |
| 3. Duas folhas lado a lado | semântico | `app.css` do `css-auy` + `tw.css` | independência dos artefatos | ordem de camadas, preflight, auditoria documental |
| 4. Tailwind como fonte de tokens | semântico | `@theme` alimenta `spec/css.toml`; folha final é `css-auy` | todos os contratos | é migração, não uso em produção |

A combinação recomendada para uma equipe Tailwind é **2 + 1 validado + 3**:

- receitas de componente em `@apply`/`@utility` atrás de classes semânticas;
- utilitários de layout no markup, sempre dentro de `tw!`;
- baseline `a11y` e tokens no `css-auy`, compostos com o CSS do Tailwind na ordem global.

## 3. `tw!`

```rust
tw!("inline-flex items-center gap-2 rounded-sm px-4 py-2.5 text-sm transition-colors hover:bg-zinc-800");
```

Contrato:

1. **Só literal.** A entrada é `&'static str` literal; string de runtime não entra. Isso preserva o
   determinismo e permite o erro apontar o token exato.
2. **Parse.** Tokens separados por espaço; variantes por `:` (`hover:bg-…`, `md:flex`); prefixo
   negativo `-mt-2`; valores arbitrários `[...]` são detectados e rejeitados.
3. **Validação.** A variante precisa estar na lista permitida; a utility base precisa estar na
   allowlist gerada; a política do §5 é aplicada ao conjunto inteiro (não só ao token).
4. **Saída.** `TwClass`, newtype com construtor privado, implementando `ClassToken`. Sem alocação e
   sem custo em runtime: o valor é a própria string literal.
5. **Erro.** Mensagem com token, posição, motivo e sugestão mais próxima:

```text
error: `py-2.5x` não existe na allowlist
  = nota: tokens próximos: py-2.5, py-2
  = nota: para adicionar, edite spec/tailwind.toml
```

`tw!` não reordena a string. A ordem das classes no atributo não altera a cascata do Tailwind; a
ordem dentro do `tw!` é preservada para leitura e para o caso de `@apply` no CSS.

## 4. `spec/tailwind.toml`

Fonte normativa da allowlist e da política. Esboço:

```toml
[meta]
version = "1"
tailwind = "4"

[variants]
allowed = ["hover", "focus-visible", "active", "disabled", "checked",
           "motion-reduce", "motion-safe", "print", "md", "lg", "xl"]

[policy]
no_important = true
no_arbitrary = true
no_transition_all = true
outline_none_requires_focus_visible = true
no_list_none = true
no_user_select_none = true
prefer_focus_visible = true

[groups]
layout   = ["block", "inline", "inline-flex", "flex", "grid", "hidden"]
spacing  = ["p-*", "px-*", "py-*", "gap-*", "m-*"]
typography = ["text-sm", "text-base", "font-semibold", "leading-*"]
color    = ["bg-*", "text-*", "border-*"]   # resolvidas contra o tema do consumidor
```

O `*` é padrão de família, não glob de runtime: o gerador expande contra o tema declarado e produz a
allowlist concreta. Uma utility fora da spec não existe.

## 5. Política

| Constructo | Decisão | Onde é impedido |
|---|---|---|
| `!` (important) | rejeitar | `tw!` |
| valor arbitrário `[...]` | rejeitar | `tw!` |
| `transition-all` | rejeitar | `tw!` |
| `outline-none` sem `focus-visible:outline-*` no mesmo conjunto | rejeitar | `tw!` |
| `focus:*` quando o design quer teclado | preferir `focus-visible:*` | `tw!` |
| `list-none` | rejeitar por padrão | `tw!`; semântica final no `sniff` |
| `user-select-none` | rejeitar por padrão | `tw!` |
| `peer`/`group` fora de receita de componente | rejeitar | `tw!` (política de contexto) |
| `dark:` sem tema declarado | rejeitar | `tw!` |
| `z-[…]`, `shadow-[…]`, `w-[…]` | rejeitar | `tw!` |
| `absolute`/`fixed` sem inset | não é erro de compilação | `sniff` (`absolute-without-insets`) |
| `grid`/`flex` em `<table>` | erro de documento | `audit::document`/`sniff` |
| contraste de `text-*` sobre `bg-*` | não é decidível pelo `tw!` | `sniff` |
| `pointer-events-none` em interativo | não é decidível no contexto | `sniff` |

Regra: o `tw!` cobre o que é local ao conjunto de classes. O que depende do elemento, do documento ou
da pintura fica no gate seguinte.

## 6. Geração e drift

`tools/gen_tw_spec.py` lê `spec/tailwind.toml` e emite:

- `allowlist.rs` — utilities e variantes válidas;
- `policy.rs` — regras de conjunto;
- `tests/generated.rs` — aceitações e rejeições normativas.

O CI roda `--check`. Um teste cruza cada token usado no código-fonte com o `tw.css` compilado: token
que o Tailwind não emitiu é token morto ou typo. Versão do Tailwind pinada; saída commitada com hash.

## 7. Camadas e preflight

- A ordem global de `@layer` vem de `LayerOrder`, declarada **uma vez**; as camadas do Tailwind entram antes de `a11y` e `print`.
- O preflight é desligado ou substituído pelo reset do `css-auy`. Ele zera marcadores de lista e mexe em elementos semânticos.
- A ordem resolvida é verificada por teste no CSS final, não presumida da documentação do Tailwind.
- `a11y` é a última camada de tela. Nenhum tema de tenant ou utility pode vir depois dela.

## 8. Tokens: uma fonte de verdade

Duas opções válidas, nunca as duas ao mesmo tempo:

1. `spec/tokens.toml` (ou o `css.toml`) é a fonte; o gerador emite o `@theme` do Tailwind e os enums Rust.
2. O `@theme` do Tailwind é a fonte; o gerador emite os tokens Rust.

Dois sistemas de `--var` no mesmo documento é dívida imediata. Também não se declara custom property fora da camada de tokens sem justificativa.

Nomes de token usam `CssIdent` e prefixo reservado (`--auy-*`) por padrão, para não colidir com
`--tw-*`/`--color-*` do Tailwind.

## 9. `@apply`

`@apply` é aceitável para receitas de componente atrás de uma classe semântica, não para reescrever a folha inteira. O resultado continua sendo CSS do Tailwind e é auditado como terceiro; não é concatenado à folha tipada nem passado por `StyleSheet::audit`.

## 10. Component-first (daisyUI, Bootstrap)

Valem as mesmas regras, com dois cuidados extras:

- essas bibliotecas trazem o próprio sistema de tokens e o próprio reset; mapeie o tema para uma fonte única e não deixe o reset delas sobrescrever a semântica;
- o CSS delas é terceiro: `audit::file` + `sniff`, nunca `audit::document`.

## 11. O que continua fora

`audit::document` só distingue classes Tailwind se receber `DocumentContext` com o `tw.css` compilado
(ou um prefixo de namespace). Para Tailwind, os gates são `tw!` (compilação), `audit::file` (folha
compilada) e `sniff`/axe (pintura). Nenhum substitui o outro.

## 12. Caminho de migração

1. Inventariar as utilities usadas e agrupar em componentes semânticos.
2. Definir tokens em uma fonte única e gerar `@theme`.
3. Desligar/substituir o preflight; declarar a ordem global de camadas.
4. Ligar `tw!` com a allowlist inicial e a política.
5. Compilar, auditar o CSS e rodar `sniff` no portal de exemplo.
6. Migrar página por página, sem misturar `Class::new` cru com `TwClass`.
