# ADR 0010 — Comprimento decimal em `rem` na paleta

- Status: aceito
- Data: 2026-12-22
- Dono: st-all-one

## Gatilho

A demonstração de upload declarou `palette Var { sm = 0.5rem, ... }` e falhou com “comprimento
inválido na paleta”. `split_length` separava número e unidade parando no primeiro caractere não
numérico, e o ponto decimal era tratado como início de unidade; o próprio comentário de
`parse_length_text` prometia `1.25rem`. `parse_length_text` também truncava a fração para
centésimos sem avisar, aceitando `1.125rem` como `1.12rem`.

## Pedido

Aceitar a gramática decimal documentada (`0.5rem`, `1.25rem`, `-0.75rem`) em centésimos de `rem`,
sem ponto flutuante e sem arredondamento silencioso; recusar resolução abaixo de `0.01rem`.

## População afetada

Consumidores de `palette!` e do bloco `palette` de `css!` que definem tokens de espaçamento
fracionários. Tokens inteiros (`1rem`), cores OKLCH e demais unidades da paleta mantêm o contrato
(só `rem` é aceito).

## Oráculo

`derived`: `palette::tests::palette_length_accepts_fractional_rem_in_hundredths` cobre
`1rem`, `1.25rem`, `0.5rem`, `1.2rem`, `-0.75rem` e recusa `1.125rem`, `1.234rem` e `1.25em`;
`tests/macro.rs::fractional_palette_lengths_keep_contract_precision` compila a macro e confere o
token gerado (`1.25rem`/`0.5rem`).

## Contraexemplo

Restaurar `split_length` sem `.` na classe numérica deve fazer `0.5rem` falhar; remover a
checagem de resolução deve aceitar `1.125rem` e arredondar o valor.

## Alternativa real

Usar `f32`/`f64` no parser e converter para centésimos. Rejeitada: introduz ponto flutuante em
parser determinístico e aceita arredondamento dependente de plataforma. Aceitar qualquer
resolução e arredondar: rejeitada; o valor emitido diverge do token declarado.

## Escolha

`split_length` inclui `.` na parte numérica; `parse_length_text` exige que os milionésimos sejam
múltiplos de `10_000` (resolução de `0.01rem`) antes de dividir para centésimos. A unidade
continua restrita a `rem` na paleta.

## Consequência

Paletas com `0.5rem`/`1.25rem` compilam e emitem o valor exato; entradas com mais de duas casas
decimais falham em compilação com mensagem explícita. Nenhuma mudança no emissor de folha ou no
formato canônico dos tokens.

## Não provado

Nenhum teste de navegador é necessário para o valor de token; a validação de contraste/cascade
continua coberta pelos testes existentes do crate.

## Gatilho de reavaliação

Necessidade de unidade diferente de `rem` na paleta ou de resolução mais fina que centésimos.
