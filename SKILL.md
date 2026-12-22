# css-auy — agent skill

> `css-auy` is a typed CSS artifact library for Rust: compile-time identifiers and units,
> canonical bytes, accessibility-by-construction baseline, and a single semantic tree.
> Canonical contract: [`MODULE.md`](MODULE.md). If this file and `MODULE.md` disagree,
> `MODULE.md` wins.

## When to use

Use `css-auy` when a Rust consumer needs deterministic CSS built from typed values, audited
CSS, or a CSS/document composition with `html-auy`. Do not use it as a template engine, HTTP
layer, sanitizer or browser paint checker.

## Import surface

- Public crate: `css-auy` (`css_auy`).
- Default build: `no_std + alloc`, no normal dependency.
- Features: `audit` (`cssparser`), `macros` (`css-auy-macros`), `tailwind` (`tw!`),
  `document` (`audit` + `html-auy` + `html5ever`).
- `html-auy` 0.2.3 is consumed from crates.io under the optional `document` feature;
  `css-auy` may depend on `html-auy`, never the reverse.

## Contract facts

- `StyleSheet` has no public `From<String>`/`From<&str>`; `calc` only through `Expr<T>`;
  `!important` has no API.
- `LayerOrder` always emits `a11y` last; there is no `without_a11y()`.
- Identifiers use `CssIdent`; lengths carry their unit in `Length<U>`.
- `palette!`/`css!` accept fractional `rem` lengths in hundredths (`0.5rem`, `1.25rem`,
  `-0.75rem`); finer resolution than `0.01rem` fails at compile time (ADR 0010).
- Output is byte-deterministic: no `HashMap`, float, clock, locale or implicit order.
- `SemanticNode` is the single source of meaning. `ProjectionKind` has exactly eight
  projections: `semantic`, `json`, `summary`, `cli`, `voice`, `trace`, `visual`, `telemetry`.
  `telemetry` carries only scalar fields (`id`, `nature`, `lang`, optional `status`), never
  `value` or `name`.
- `Operation` registry: `render`, `audit-file`, `audit-document`, `compose`, `project`.
- Structured errors expose `code`, `message`, `reproduce`, `hint`, `retryable`; never echo a
  rejected value.
- Paint checks (composite contrast, focus obscuring, reflow, target size, screen readers) are
  outside the library; they belong to `sniff` and human sampling.

## Commands

```bash
./run.sh gen --check
./run.sh ctx module=css-auy --brief
./run.sh verify --self-test
./run.sh verify module=css-auy --strict
./run.sh measure
```

`stdout` is JSON data, `stderr` is logs. `./run.sh verify --strict` is the only ready signal;
a green test outside it is information. Generated files (`golden/**`, `index.json`,
`docs/ref/api.txt`, `docs/ref/boundary-contracts.jsonl`) must never be hand-edited.

## Boundaries

- do not add I/O, clock, randomness or `unsafe` to the public crate;
- do not create a parallel `a11y` mode, projection or `a11y.capabilities`;
- do not move Tailwind utilities into `StyleSheet`;
- do not change contract, gate, dependency or exception without a new ADR in `docs/adr/`.
