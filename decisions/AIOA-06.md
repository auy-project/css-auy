# AIOA-06 — SRI é derivado dos bytes canônicos, fora do crate

## Gatilho
A frente CDN do `auy` exige `integrity` verificável em origem cruzada. O hash no nome do asset tem outro escopo e o `css-auy` não possui dependência de hash; calcular o digest dentro do crate exigiria dependência normal em árvore `no_std` e mudaria a pré-condição `stylesheet.byte-canonical`.

## População afetada
Quem serve a folha por CDN, quem usa hardware antigo ou rede lenta e precisa que o navegador rejeite bytes trocados, quem mantém golden e budget byte a byte, e quem integra `css-auy` com `html-auy` sem escrever markup cru.

## Alternativa real
Calcular sha384 dentro do crate: daria o digest sem pipeline externo, mas adicionaria dependência de cripto ao caminho normal e criaria uma segunda verdade sobre os bytes. Usar o hash do nome como `integrity` foi rejeitado: o navegador verificaria outro valor.

## Escolha
`Css::as_str()` continua sendo a única saída canônica. O gerador do framework calcula `sha384` sobre esses bytes finais e entrega o valor ao `html-auy` como `Integrity` + `CrossOrigin`. O crate não contém digest próprio, não emite `<link>` e não ganha dependência.

## Consequência
Nenhum golden, budget ou sidecar muda. O manifesto gerado passa a carregar `integrity` por artefato; até o gerador existir, a constante de build é responsabilidade do consumidor e deve ser atualizada com o artefato. Digest desatualizado falha no navegador, não na compilação.

## Gatilho de reavaliação
O gerador deixar de existir, o consumidor precisar de SRI sem pipeline de build, ou medição mostrar que derivar fora do gerador custa mais voltas do que a dependência no crate.
