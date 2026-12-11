# 00 — Princípios

> **Status: contrato.** Este documento fixa a tese do projeto. Mudanças exigem decisão registrada em
> [`decisoes.md`](decisoes.md).

## 1. Tese

**CSS é um artefato, não um texto.** A folha é construída por tipos que só conseguem expressar
declarações válidas, a saída é canônica byte a byte, e o que não é decidível estaticamente **não é
prometido** — é medido pelo navegador.

A tese tem três consequências imediatas:

1. Não existe construtor de `StyleSheet` a partir de `String`. O mesmo corte que o `html-auy` faz com
   `Markup`.
2. O determinismo não é um teste, é uma propriedade do emissor: ordem explícita, nenhum `HashMap`,
   nenhum `float` no crate público.
3. Acessibilidade não é tema: é a última camada de tela, emitida por construção.

## 2. Três pilares

Cada pilar tem um mecanismo, não uma intenção.

| Pilar | Mecanismo | Garantia |
|---|---|---|
| falha em compilação | vocabulário + valores tipados + `const` assert | declaração inválida, token inexistente e par de cor ilegível não compilam |
| determinismo | ordem explícita, zero `HashMap`, zero `float` no crate público, emissor canônico | mesma entrada → mesmos bytes; `ETag` estável |
| acessibilidade | camada `a11y` emitida pelo crate + pares verificados + `audit` folha × documento | o estrutural está garantido; o pintado continua no `sniff` |

Um quarto pilar, de método: **a garantia mora na camada mais barata que a consegue provar**. Tipo
antes de macro, macro antes de `audit`, `audit` antes de navegador. Nunca o contrário.

## 3. Invariantes antes de vocabulário

Um vocabulário fechado responde "quais propriedades existem?". Uma invariante responde "quais
combinações são válidas?". A primeira limita a criatividade; a segunda a canaliza.

O `TextPair` é o modelo: qualquer cor é aceita, desde que o par prove contraste. O mesmo raciocínio
se generaliza:

| Em vez de… | Use… |
|---|---|
| paleta fechada de cores | cor livre + contraste provado em `const fn` |
| `font-size` como enum | faixa de comprimento + piso de entrelinha para corpo |
| lista fechada de `transition-property` | conjunto tipado de propriedades, sem `all` |
| proibir botão pequeno | tipo `Target` que exige ≥ 24 px |
| proibir `position` por lint | camada e escopo que não oferecem a propriedade |

Uma restrição de valor preserva a liberdade criativa; uma lista fechada a substitui. Onde a
invariante não é decidível em compilação, ela desce para `audit` ou para o gate de pintura — nunca
some.

## 4. A fronteira de decidibilidade

| Camada | Pergunta | Exemplos | Onde fecha |
|---|---|---|---|
| construção | "esta declaração existe, e é a única forma de dizê-la?" | propriedade, unidade, token, camada, seletor, par de cor | compilação |
| montagem | "esta folha, com este documento, é coerente?" | regra morta, classe sem regra, `<ul>` sem lista, `<table>` em `grid`, focável sem indicador | `audit` offline |
| pintura | "como o navegador pintou?" | contraste composto, oclusão, alvo medido, reflow, foco obscurecido | `sniff`, gate do consumidor |

Regra dura: **nada da terceira linha vira tipo**. A única exceção é o contraste de um par declarado:
ali o par é um valor, não dois, e a conta é exata.

## 5. Não-objetivos (vinculantes)

1. **Não é framework.** Nenhum componente estilizado, nenhuma classe de aparência, nenhum reset de
   gosto. O crate entrega invariantes; o consumidor entrega design.
2. **Não gera utilitários** no núcleo tipado. `tw!` valida Tailwind do consumidor; não o transforma
   em `StyleSheet`.
3. **Não parseia CSS arbitrário em runtime.** O caminho normal é tokens Rust. Uma gramática literal
   em tempo de compilação, se existir, é um subconjunto da spec e falha no que não conhece.
4. **Não calcula layout**, não abre browser, não mede contraste composto, não detecta oclusão.
5. **Não faz escopo por hash.** Classes são vocabulário do consumidor; colisão se resolve por
   prefixo literal.
6. **Não tem runtime.** Sem `style` inline, sem injeção em `<head>`, sem JS. A saída é um arquivo.
7. **Não aceita `!important`.** Não é disciplina de lint: não existe API que o produza, porque a
   ordem de camadas o torna desnecessário.

## 6. Princípios de projeto

- **P1 — o tipo carrega a prova.** `TextPair`, `Target`, `Len`: se o valor é válido, o tipo sabe por quê.
- **P2 — o que não é decidível não vira tipo.** A tabela do §4 é a única autoridade para mover uma regra.
- **P3 — ordem é semântica.** Em CSS, reordenar muda o resultado. A saída preserva a ordem de registro;
  só tokens são ordenados.
- **P4 — acessibilidade é baseline, não tema.** `StyleSheet::new()` já inclui a camada `a11y`;
  `without_a11y()` não existe e `LayerOrder` garante que ela é a última camada estética.
- **P5 — uma fonte de verdade por conceito.** A spec gera as tabelas; a documentação não duplica contagem
  sem verificação; o token tem um dono.
- **P6 — extensão por composição antes de vocabulário.** Álgebra de valores, variáveis tipadas e
  gramática validada antes de uma lista maior de propriedades.
- **P7 — sem camada advisory.** Uma regra é erro de compilação, teste que falha ou gate do consumidor.
- **P8 — integração unidirecional.** `css-auy` pode conhecer `html-auy`; o contrário nunca.
- **P9 — composição é tipada, não textual.** `calc` é `Expr<T>`, nomes CSS são `CssIdent`,
  unidades são tipos. Nenhuma string de CSS no caminho normal.

## 7. O que este projeto recusa

- Recusa prometer acessibilidade pintada a partir de tipos.
- Recusa aceitar string de CSS no caminho normal.
- Recusa trocar determinismo por conveniência de `HashMap` ou `float`.
- Recusa duplicar o gate de navegador do consumidor.
- Recusa transformar Tailwind no modelo da folha tipada.
- Recusa uma camada de avisos: se importa, falha.

## 8. Decisões relacionadas

O registro completo está em [`decisoes.md`](decisoes.md): D3 (invariantes antes de vocabulário), D4
(baseline a11y sempre presente), D5 (Tailwind na fronteira), D8 (sem raw no núcleo).
