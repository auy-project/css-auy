#!/usr/bin/env python3
"""Gera as tabelas Rust derivadas de spec/tailwind.toml (apenas stdlib).

Convenção do hash: `spec_sha256` é o SHA-256 dos bytes do TOML com a linha cujo
texto começa por `spec_sha256` removida. Comentários, ordem das chaves e quebras
de linha fazem parte do corpo; apenas o valor do hash é excluído. Assim o gerador
pode verificar a spec sem ambiguidade e a edição do valor não altera o digest.
"""

from __future__ import annotations

import argparse
import difflib
import hashlib
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC_PATH = ROOT / "spec" / "tailwind.toml"

HEADER = "//! Gerado por `tools/gen_tw_spec.py`. Não editar."
ALLOW_MISSING_DOCS = "\n".join(
    (
        "#![allow(",
        "    missing_docs,",
        '    reason = "tabela derivada da spec; a documentação vive em spec/tailwind.toml"',
        ")]",
    )
)

CORE_ALLOW = "\n".join(
    (
        "#![allow(",
        "    dead_code,",
        "    clippy::redundant_pub_crate,",
        '    reason = "cópia das tabelas públicas em módulo privado"',
        ")]",
    )
)
ALLOWLIST_REL = "crates/css-auy/src/tw/allowlist.rs"
POLICY_REL = "crates/css-auy/src/tw/policy.rs"
CORE_TABLES_REL = "crates/css-auy-macros-core/src/tw_tables.rs"
GENERATED_TEST_REL = "crates/css-auy/tests/tw_generated.rs"
OUTPUT_RELS = (ALLOWLIST_REL, POLICY_REL, CORE_TABLES_REL, GENERATED_TEST_REL)


def load_spec(path: Path = SPEC_PATH) -> dict:
    with Path(path).open("rb") as handle:
        return tomllib.load(handle)


def spec_body(path: Path = SPEC_PATH) -> bytes:
    """Bytes da spec sem a linha que declara `spec_sha256`."""
    lines = Path(path).read_bytes().splitlines(keepends=True)
    return b"".join(
        line for line in lines if not line.lstrip().startswith(b"spec_sha256")
    )


def spec_digest(path: Path = SPEC_PATH) -> str:
    return hashlib.sha256(spec_body(path)).hexdigest()


def rust_str(value: object) -> str:
    """Literal Rust com escapes determinísticos e UTF-8 preservado."""
    out = ['"']
    for char in str(value):
        code = ord(char)
        if char == "\\":
            out.append("\\\\")
        elif char == '"':
            out.append('\\"')
        elif char == "\n":
            out.append("\\n")
        elif char == "\r":
            out.append("\\r")
        elif char == "\t":
            out.append("\\t")
        elif code < 0x20 or code == 0x7F:
            out.append(f"\\u{{{code:x}}}")
        else:
            out.append(char)
    out.append('"')
    return "".join(out)


def expand_utilities(spec: dict) -> list[str]:
    """Expande `*` contra `[theme]`; devolve a allowlist concreta e ordenada."""
    utilities: set[str] = set()
    for entries in spec["groups"].values():
        for entry in entries:
            if entry.endswith("*"):
                family = entry[:-1]
                for value in spec["theme"][family]:
                    utilities.add(f"{family}{value}")
            else:
                utilities.add(entry)
    return sorted(utilities)


def allowed_variants(spec: dict) -> list[str]:
    return sorted(set(spec["variants"]["allowed"]))


def _array(name: str, values: list[str], width: int = 96) -> str:
    rows: list[str] = []
    row = "    "
    for value in values:
        piece = f"{rust_str(value)}, "
        if len(row) + len(piece) > width and row.strip():
            rows.append(row.rstrip())
            row = "    "
        row += piece
    if row.strip():
        rows.append(row.rstrip())
    body = "\n".join(rows)
    return f"#[rustfmt::skip]\npub const {name}: &[&str] = &[\n{body}\n];"


def _module(body: str) -> str:
    return "\n".join((HEADER, ALLOW_MISSING_DOCS, "", body)) + "\n"


def allowlist_body(spec: dict) -> str:
    return "\n\n".join(
        (
            _array("UTILITIES", expand_utilities(spec)),
            _array("VARIANTS", allowed_variants(spec)),
            """const MAX_DISTANCE: usize = 64;

const fn same_text(left: &str, right: &str) -> bool {
    let mut left_bytes = left.as_bytes();
    let mut right_bytes = right.as_bytes();
    loop {
        match (left_bytes.split_first(), right_bytes.split_first()) {
            (None, None) => return true,
            (Some((left_head, left_tail)), Some((right_head, right_tail)))
                if *left_head == *right_head =>
            {
                left_bytes = left_tail;
                right_bytes = right_tail;
            }
            _ => return false,
        }
    }
}

pub const fn is_allowed(candidate: &str) -> bool {
    let mut rest = UTILITIES;
    while let Some((head, tail)) = rest.split_first() {
        if same_text(head, candidate) {
            return true;
        }
        rest = tail;
    }
    false
}

pub const fn is_variant(candidate: &str) -> bool {
    let mut rest = VARIANTS;
    while let Some((head, tail)) = rest.split_first() {
        if same_text(head, candidate) {
            return true;
        }
        rest = tail;
    }
    false
}

/// Distância de edição limitada, sem alocação: empates são resolvidos pela ordem
/// léxica em `nearest`, não por ordem de iteração.
fn bounded_distance(left: &str, right: &str) -> usize {
    if left.len() >= MAX_DISTANCE || right.len() >= MAX_DISTANCE {
        return MAX_DISTANCE;
    }
    let mut previous = [0usize; MAX_DISTANCE];
    let mut current = [0usize; MAX_DISTANCE];
    let right_len = right.len();
    let mut column = 0;
    while column <= right_len {
        if let Some(slot) = previous.get_mut(column) {
            *slot = column;
        }
        column = column.saturating_add(1);
    }
    let mut row = 1;
    while row <= left.len() {
        if let Some(slot) = current.get_mut(0) {
            *slot = row;
        }
        column = 1;
        while column <= right_len {
            let left_byte = left.as_bytes().get(row.saturating_sub(1));
            let right_byte = right.as_bytes().get(column.saturating_sub(1));
            let substitute = previous
                .get(column.saturating_sub(1))
                .copied()
                .unwrap_or(MAX_DISTANCE)
                .saturating_add(usize::from(left_byte != right_byte));
            let delete = previous
                .get(column)
                .copied()
                .unwrap_or(MAX_DISTANCE)
                .saturating_add(1);
            let insert = current
                .get(column.saturating_sub(1))
                .copied()
                .unwrap_or(MAX_DISTANCE)
                .saturating_add(1);
            let value = substitute.min(delete).min(insert);
            if let Some(slot) = current.get_mut(column) {
                *slot = value;
            }
            column = column.saturating_add(1);
        }
        core::mem::swap(&mut previous, &mut current);
        row = row.saturating_add(1);
    }
    previous.get(right_len).copied().unwrap_or(MAX_DISTANCE)
}

/// Sugestão determinística: menor distância de edição, desempate lexicográfico.
pub fn nearest(candidate: &str, choices: &[&'static str]) -> Option<&'static str> {
    let mut best: Option<(&'static str, usize)> = None;
    for &choice in choices {
        let distance = bounded_distance(candidate, choice);
        let improve = match best {
            None => true,
            Some((current, current_distance)) => {
                distance < current_distance || (distance == current_distance && choice < current)
            }
        };
        if improve {
            best = Some((choice, distance));
        }
    }
    best.map(|(choice, _)| choice)
}

pub fn nearest_utility(candidate: &str) -> Option<&'static str> {
    nearest(candidate, UTILITIES)
}

pub fn nearest_variant(candidate: &str) -> Option<&'static str> {
    nearest(candidate, VARIANTS)
}""",
        )
    )


def policy_body(spec: dict) -> str:
    policy = spec["policy"]
    names = spec["names"]
    bool_names = (
        "NO_IMPORTANT",
        "NO_ARBITRARY",
        "NO_TRANSITION_ALL",
        "OUTLINE_NONE_REQUIRES_FOCUS_VISIBLE",
        "NO_LIST_NONE",
        "NO_USER_SELECT_NONE",
        "PREFER_FOCUS_VISIBLE",
    )
    keys = (
        "no_important",
        "no_arbitrary",
        "no_transition_all",
        "outline_none_requires_focus_visible",
        "no_list_none",
        "no_user_select_none",
        "prefer_focus_visible",
    )
    lines = [f'pub const SPEC_SHA256: &str = {rust_str(spec["meta"]["spec_sha256"])};']
    for constant, key in zip(bool_names, keys):
        lines.append(f"pub const {constant}: bool = {str(policy[key]).lower()};")
    name_constants = (
        ("TRANSITION_ALL", "transition_all"),
        ("LIST_NONE", "list_none"),
        ("USER_SELECT_NONE", "user_select_none"),
        ("OUTLINE_NONE", "outline_none"),
        ("OUTLINE_PREFIX", "outline_prefix"),
        ("FOCUS_VARIANT", "focus_variant"),
        ("FOCUS_VISIBLE_VARIANT", "focus_visible_variant"),
        ("BASE_FOR_VARIANTS", "base_for_variants"),
    )
    for constant, key in name_constants:
        lines.append(f"pub const {constant}: &str = {rust_str(names[key])};")
    return "\n".join(lines)


def tests_body(spec: dict) -> str:
    base = spec["names"]["base_for_variants"]
    names = spec["names"]
    policy = spec["policy"]
    forbidden: set[str] = set()
    for enabled, key in (
        (policy["no_transition_all"], "transition_all"),
        (policy["no_list_none"], "list_none"),
        (policy["no_user_select_none"], "user_select_none"),
        (policy["outline_none_requires_focus_visible"], "outline_none"),
    ):
        if enabled:
            forbidden.add(names[key])
    utility_lines = "\n".join(
        f"    assert_eq!(tw!({rust_str(item)}).as_str(), {rust_str(item)});"
        for item in expand_utilities(spec)
        if item not in forbidden
    )
    variant_lines = "\n".join(
        f"    assert_eq!(tw!({rust_str(f'{variant}:{base}')}).as_str(), "
        f"{rust_str(f'{variant}:{base}')});"
        for variant in allowed_variants(spec)
    )
    return "\n\n".join(
        (
            "use css_auy::tw::tw;",
            "#[test]\nfn accepts_every_generated_utility() {\n"
            f"{utility_lines}\n}}",
            "#[test]\nfn accepts_every_generated_variant() {\n"
            f"{variant_lines}\n}}",
        )
    )


def build_outputs(spec: dict) -> dict[str, str]:
    return {
        ALLOWLIST_REL: _module(allowlist_body(spec)),
        POLICY_REL: _module(policy_body(spec)),
        CORE_TABLES_REL: "\n".join(
            (
                HEADER,
                ALLOW_MISSING_DOCS,
                CORE_ALLOW,
                "",
                f"{allowlist_body(spec)}\n\n{policy_body(spec)}"
                .replace("pub const ", "pub(crate) const ")
                .replace("pub fn ", "pub(crate) fn ")
                .replace(
                    f'pub(crate) const SPEC_SHA256: &str = {rust_str(spec["meta"]["spec_sha256"])};',
                    f'pub(crate) const SPEC_SHA256: &str =\n    {rust_str(spec["meta"]["spec_sha256"])};',
                ),
            )
        )
        + "\n",
        GENERATED_TEST_REL: "\n".join(
            (
                HEADER,
                ALLOW_MISSING_DOCS,
                '#![cfg(feature = "tailwind")]',
                '#![allow(clippy::too_many_lines, reason = "uma asserção por utility da spec")]',
                "",
                tests_body(spec),
            )
        )
        + "\n",
    }


def _diff(expected: str, actual: str | None, rel: str) -> list[str]:
    return list(
        difflib.unified_diff(
            (actual or "").splitlines(keepends=True),
            expected.splitlines(keepends=True),
            fromfile=rel,
            tofile=f"gerado/{rel}",
        )
    )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="compara sem escrever")
    mode.add_argument("--stdout", action="store_true", help="imprime allowlist.rs")
    args = parser.parse_args(argv)

    spec = load_spec()
    outputs = build_outputs(spec)

    if args.stdout:
        sys.stdout.write(outputs[ALLOWLIST_REL])
        return 0

    problems: list[str] = []
    expected_hash = spec_digest()
    actual_hash = spec.get("meta", {}).get("spec_sha256")
    if actual_hash != expected_hash:
        problems.append(
            f"spec/tailwind.toml: spec_sha256={actual_hash!r}, esperado {expected_hash!r}"
        )

    if args.check:
        for rel, expected in outputs.items():
            path = ROOT / rel
            actual = path.read_text(encoding="utf-8") if path.is_file() else None
            if actual != expected:
                problems.append(f"divergente: {rel}")
                sys.stdout.writelines(_diff(expected, actual, rel))
        if problems:
            for problem in problems:
                print(problem)
            print(f"{len(problems)} divergência(s)")
            return 1
        print("spec e tabelas geradas consistentes")
        return 0

    if problems:
        for problem in problems:
            print(problem)
        return 1

    for rel, content in outputs.items():
        path = ROOT / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
    print(f"wrote {len(outputs)} arquivos gerados")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
