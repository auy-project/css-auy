# 08 — Testes

> **Status: contrato de método.** A promessa de compilação e o determinismo são testados, não
> presumidos. A forma das suítes acompanha a do `html-auy`.

## 1. Pirâmide

```text
gate de browser (sniff)                  ← contrato de integração, fora do repo
audit document (folha × documento)       ← coerência
golden byte-exact (include_str! + assert_eq!)          ← o artefato
property / fuzz (scanner, ordem)         ← invariantes
trybuild + const assert                 ← a promessa de compilação
```

Quanto mais alto, mais caro e mais próximo da pintura; quanto mais baixo, mais barato e mais próximo
do tipo.

## 2. Matriz mínima

| Alvo | O que cobre |
|---|---|
| `trybuild` | par de cor abaixo de AA, token inexistente, propriedade fora da spec, seletor composto, `!important`, variante de classe sem regra, `TextPair::large` com escala pequena, `tw!` com utility inexistente/proibida |
| `const` assert | `TextPair` válidos e inválidos em posição de constante (falha de compilação, não de teste) |
| unidade | `luminance`/`meets` contra referência `f64` (cinzas exaustivos + amostras RGB) |
| paridade | `oklch_vectors.json` Python ↔ Rust, 4096 vetores, igualdade exata de `u8` |
| `proptest` | determinismo da emissão; ida e volta de `Len`/`Pct`/`Fr`; ordem de token irrelevante |
| golden | 3 fixtures (portal, documentação, formulário denso); macro == builder; `a11y` presente em toda folha |
| fuzz | scanner de `audit::file`: nunca `panic`, sempre erro com span |
| spec | `gen --check`, `validate_css_spec.py`, contagens, proibições com teste |
| `LayerOrder` | `trybuild` para `a11y` fora de último; golden da ordem resolvida com Tailwind |
| `Expr` | `proptest` de normalização, comutatividade e idempotência; golden de `calc` |
| cor determinística | vetores inteiros de OKLCH→sRGB; nenhum `f64` na saída |
| injeção de identificador | `trybuild`/unidade para `CssIdent` inválido em classe, token e camada |
| limites de audit | entrada gigante/profunda nunca dá `panic`; `AuditPolicy` versionada |
| orçamento | bytes de CSS por fixture e tempo de expansão da macro comparados a um baseline versionado; aumento exige justificativa |

## 3. Tailwind

| Alvo | O que cobre |
|---|---|
| `tw!` aceita | cada variante e utility da allowlist em um caso positivo |
| `tw!` rejeita | `!`, `[...]`, `transition-all`, `outline-none` sem foco, `list-none`, `user-select-none`, variante fora da lista, utility fora da allowlist |
| drift | todo token usado no código aparece no `tw.css` compilado; nenhum token morto |
| política | cada linha de [`06-tailwind`](06-tailwind.md) §5 tem um caso de rejeição ou um gate declarado |
| camadas | a ordem resolvida vem de `LayerOrder` e tem `a11y` depois das camadas do Tailwind |
| preflight | o reset do Tailwind está desligado/substituído (teste no CSS compilado) |
| audit | `audit::file` sobre o `tw.css` com allowlist de achados justificados, sem crescimento silencioso |

O `tw!` não testa pintura. Contraste, alvo, foco obscurecido e reflow continuam no `sniff`.

## 4. CI

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --locked
cargo test -p css-auy --features audit --locked
cargo test -p css-auy --features document --locked
cargo test -p css-auy --features tailwind --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
python3 tools/gen_css_spec.py --check
python3 tools/gen_tw_spec.py --check
python3 tools/validate_css_spec.py
python3 tools/check_links.py
python3 -m unittest discover -s tools/tests
cargo +1.92 test --workspace --lib --locked


# Caminho único AIOA
./run.sh gen --check
./run.sh verify --all --strict
./run.sh measure
python3 tools/gen_oklch_vectors.py --check
python3 tools/validate_tw_spec.py
cargo check --manifest-path fuzz/Cargo.toml
cargo check --manifest-path examples/portal/Cargo.toml
cargo test --manifest-path examples/e2e/Cargo.toml
cargo test --manifest-path examples/e2e/Cargo.toml --no-default-features
cargo clippy --manifest-path examples/e2e/Cargo.toml --all-targets --all-features -- -D warnings
cargo tree --manifest-path examples/e2e/Cargo.toml --no-default-features -e normal
cargo deny check && cargo audit && cargo machete
cargo package -p css-auy-macros-core --locked
```

Mais Miri no `const`/emissor e o job de fuzz.

## 5. MSRV

O alvo do CI roda `cargo +1.92 test --workspace --lib --locked`. Os `.stderr` de `trybuild` são
artefatos do rustc 1.100 (D35) e não são comparados na MSRV. Não os regenere para "consertar" diferença de
compilador sem intenção.

## 6. Regras de qualidade dos testes

- Novo teste só a pedido ou para caso de borda; não testar wiring, eco, texto de fonte, default
  incidental ou tautologia.
- O teste precisa pegar um bug plausível para o consumidor.
- Determinístico, isolado e seguro na suíte inteira.
- Teste que fixa contrato mutável é atualizado; nunca re-fixado no valor antigo.

## 7. Documentação e links

`python3 tools/check_links.py` valida links relativos dos documentos. A documentação de projeto é
parte do contrato: link quebrado é CI vermelho.
