# ADR 0008 — Exceção registrada de tamanho para arquivos legados

- Status: aceito
- Data: 2026-12-21
- Dono: st-all-one

## Gatilho

A revisão encontrou arquivos editáveis acima de 500 linhas herdados da implementação
M0–M5, antes da adoção do limite do `project-guidelines`. Separar todos de uma vez
misturaria refatoração estrutural com a adequação de contrato, arriscando o golden
byte a byte da folha.

## Pedido

Registrar exceção explícita, com lista fechada, dono e gatilho de reavaliação, para os
arquivos legados; o gate continua falhando em qualquer arquivo novo acima do limite.

## População afetada

Mantenedores que editam os crates do núcleo; consumidores não pagam custo direto, mas
revisões nesses arquivos ficam mais caras até a separação.

## Oráculo

`python3 tools/check_file_length.py .` e `size.file_length` em `./run.sh verify`.

## Contraexemplo

Adicionar um arquivo `.rs` ou `.md` novo com mais de 500 linhas sem constar nesta ADR
deve fazer `size.file_length` falhar.

## Alternativa real

Separar `sheet.rs`, `css.rs`, `audit.rs`, `document.rs`, `expr.rs` e `semantic.rs` no
mesmo diff. Rejeitada agora porque exige reorganizar impls privados e revalidar todos os
goldens/trybuild, sem relação com o bloqueio de CI/CD que originou a adequação.

## Escolha

Lista fechada de exceção: `crates/css-auy/src/sheet.rs`, `crates/css-auy/src/audit.rs`,
`crates/css-auy/src/document.rs`, `crates/css-auy/src/expr.rs`,
`crates/css-auy/src/semantic.rs`, `crates/css-auy-macros-core/src/css.rs`,
`docs/design/decisoes.md`. Gerados com `@generated` e `tools/repo` dividido em partes
não entram na exceção. Qualquer outro arquivo acima de 500 linhas falha.

## Consequência

O débito permanece visível na ADR e no gate; novas mudanças nesses arquivos não podem
aumentar o limite sem atualizar esta decisão. A separação por responsabilidade ocorre
na próxima refatoração estrutural, arquivo a arquivo.

## Não provado

Que os arquivos legados sejam coesos ou fáceis de revisar; a exceção mede apenas o limite
de linhas, não a qualidade da separação de responsabilidades.

## Gatilho de reavaliação

Qualquer mudança de contrato em um dos arquivos listados, ou a próxima release depois de
0.2.1, quando a separação por responsabilidade deve ser feita e esta exceção removida.
