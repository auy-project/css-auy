#!/usr/bin/env python3
"""Gera as tabelas Rust derivadas de spec/css.toml (apenas stdlib)."""

from __future__ import annotations

import argparse
import difflib
import json
import sys
import tomllib
from decimal import Decimal, ROUND_HALF_UP, localcontext
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC_PATH = ROOT / "spec" / "css.toml"

HEADER = "//! Gerado por `tools/gen_css_spec.py`. Não editar."
ALLOW_MISSING_DOCS = (
    '#![allow(missing_docs, reason = "tabela derivada da spec; '
    'a documentação vive em spec/css.toml")]'
)

TABLE_REL = "crates/css-auy/src/spec/table.rs"
TABLE_COPY_REL = "crates/css-auy-macros-core/src/table.rs"
LUMINANCE_REL = "crates/css-auy/src/spec/luminance.rs"
CONTRAST_REL = "crates/css-auy/src/spec/contrast_grey.rs"


def load_spec(path: Path = SPEC_PATH) -> dict:
    with Path(path).open("rb") as handle:
        return tomllib.load(handle)


def rust_str(value: object) -> str:
    """String literal Rust com escapes compatíveis e UTF-8 preservado."""
    return json.dumps(str(value), ensure_ascii=False)


def linear_values() -> list[int]:
    """Luz linear sRGB em millionésimos, arredondada com ROUND_HALF_UP."""
    with localcontext() as context:
        context.prec = 50
        hundred_percent = Decimal(1_000_000)
        maximum = Decimal(255)
        threshold = Decimal("0.03928")
        divisor = Decimal("12.92")
        offset = Decimal("0.055")
        base = Decimal("1.055")
        exponent = Decimal("2.4")
        values: list[int] = []
        for channel in range(256):
            v = Decimal(channel) / maximum
            if v <= threshold:
                linear = v / divisor
            else:
                linear = ((v + offset) / base) ** exponent
            scaled = linear * hundred_percent
            values.append(int(scaled.quantize(Decimal(1), rounding=ROUND_HALF_UP)))
        return values


def luminance(grey: int, linear: list[int]) -> int:
    value = linear[grey]
    return (value * 2126 + value * 7152 + value * 722) // 10000


def grey_contrast(linear: list[int]) -> list[int]:
    """Contraste em pontos base, indexado por g1*256+g2."""
    luminances = [luminance(grey, linear) for grey in range(256)]
    values: list[int] = []
    for first in luminances:
        for second in luminances:
            high = first if first >= second else second
            low = second if first >= second else first
            values.append(((high + 50_000) * 100) // (low + 50_000))
    return values


def _array_literal(items: list[str], width: int = 96, indent: int = 4) -> str:
    """Array Rust empacotado, determinístico e dentro de max_width."""
    if not items:
        return "[]"
    lines: list[str] = []
    current: list[str] = []
    current_width = indent
    padding = " " * indent
    for item in items:
        token = f"{item},"
        if current and current_width + 1 + len(token) > width:
            lines.append(padding + " ".join(current))
            current = [token]
            current_width = indent + len(token)
        else:
            current_width += len(token) + (1 if current else 0)
            current.append(token)
    if current:
        lines.append(padding + " ".join(current))
    return "[\n" + "\n".join(lines) + "\n]"


def _const_array(
    name: str, rust_type: str, items: list[str], extra_attr: str = ""
) -> str:
    reference = "&" if rust_type.startswith("&[") else ""
    extra = f"{extra_attr}\n" if extra_attr else ""
    return (
        "#[rustfmt::skip]\n"
        f"{extra}"
        f"pub const {name}: {rust_type} = {reference}{_array_literal(items)};"
    )


def _block_array(name: str, rust_type: str, blocks: list[str]) -> str:
    body = "".join(f"{block},\n" for block in blocks)
    return f"#[rustfmt::skip]\npub const {name}: {rust_type} = &[\n{body}];"


def _struct_decl(name: str, fields: list[str]) -> str:
    return "\n".join([f"pub struct {name} {{", *(f"    {field}" for field in fields), "}"])


def element_ident(tag: str) -> str:
    """CamelCase ASCII de uma tag HTML ('h1' -> 'H1')."""
    return "".join(part[:1].upper() + part[1:] for part in tag.split("-") if part)


def _property_block(name: str, config: dict) -> str:
    scopes = ", ".join(rust_str(scope) for scope in config.get("scopes", []))
    return (
        "    PropertySpec {\n"
        f"        name: {rust_str(name)},\n"
        f"        kind: {rust_str(config.get('kind', ''))},\n"
        f"        scopes: &[{scopes}],\n"
        "    }"
    )


def _token_block(token: dict, namespace: str) -> str:
    inherits = "true" if token.get("inherits") else "false"
    var_name = f"--{namespace}-{token.get('name', '')}"
    return (
        "    TokenSpec {\n"
        f"        name: {rust_str(token.get('name', ''))},\n"
        f"        var_name: {rust_str(var_name)},\n"
        f"        syntax: {rust_str(token.get('syntax', ''))},\n"
        f"        inherits: {inherits},\n"
        f"        initial: {rust_str(token.get('initial', ''))},\n"
        "    }"
    )


def _a11y_block(rule: dict) -> str:
    criteria = ", ".join(rust_str(item) for item in rule.get("criteria", []))
    declarations = rule.get("declarations", [])
    if declarations:
        decls = ",\n".join(
            f"            ({rust_str(pair[0])}, {rust_str(pair[1])})"
            for pair in declarations
        )
        declaration_field = f"&[\n{decls},\n        ]"
    else:
        declaration_field = "&[]"
    return (
        "    A11yRule {\n"
        f"        id: {rust_str(rule.get('id', ''))},\n"
        f"        media: {rust_str(rule.get('media', ''))},\n"
        f"        selector: {rust_str(rule.get('selector', ''))},\n"
        f"        criteria: &[{criteria}],\n"
        f"        declarations: {declaration_field},\n"
        "    }"
    )


def render_table(spec: dict) -> str:
    layers = spec["layers"]
    units = spec["units"]
    contrast = spec["contrast"]
    font = spec["font"]
    namespace = spec["meta"]["namespace"]

    out: list[str] = [HEADER, ALLOW_MISSING_DOCS, ""]
    out.append(f"pub const NAMESPACE: &str = {rust_str(namespace)};")
    out.append(
        _const_array(
            "DEFAULT_LAYERS", "&[&str]", [rust_str(v) for v in layers["default"]]
        )
    )
    out.append(
        _const_array(
            "AESTHETIC_LAYERS", "&[&str]", [rust_str(v) for v in layers["aesthetic"]]
        )
    )
    out.append(
        _const_array(
            "REQUIRED_LAYERS", "&[&str]", [rust_str(v) for v in layers["required"]]
        )
    )
    out.append(
        _const_array("MEDIA_LAYERS", "&[&str]", [rust_str(v) for v in layers["media"]])
    )
    out.append(
        _const_array(
            "ALLOWED_UNITS", "&[&str]", [rust_str(v) for v in units["allowed"]]
        )
    )
    out.append(
        _const_array(
            "PRINT_ONLY_UNITS", "&[&str]", [rust_str(v) for v in units["print_only"]]
        )
    )
    for key, name in (
        ("aaa_bp", "AAA_BP"),
        ("aa_bp", "AA_BP"),
        ("large_bp", "LARGE_BP"),
        ("large_normal_centipx", "LARGE_NORMAL_CENTIPX"),
        ("large_bold_centipx", "LARGE_BOLD_CENTIPX"),
        ("bold_weight", "BOLD_WEIGHT"),
    ):
        out.append(f"pub const {name}: u32 = {int(contrast[key])};")
    out.append(
        _const_array(
            "FONT_WEIGHTS", "&[&str]", [rust_str(v) for v in font["weights"]]
        )
    )
    out.append(
        _const_array("TYPE_SCALES", "&[&str]", [rust_str(v) for v in font["scales"]])
    )

    out.extend(
        [
            "",
            _struct_decl(
                "PropertySpec",
                [
                    "pub name: &'static str,",
                    "pub kind: &'static str,",
                    "pub scopes: &'static [&'static str],",
                ],
            ),
            "",
            _block_array(
                "PROPERTIES",
                "&[PropertySpec]",
                [
                    _property_block(name, config)
                    for name, config in sorted(spec["properties"].items())
                ],
            ),
            "",
            _struct_decl(
                "ElementSpec",
                ["pub ident: &'static str,", "pub tag: &'static str,"],
            ),
            "",
            _block_array(
                "ELEMENTS",
                "&[ElementSpec]",
                [
                    f"    ElementSpec {{ ident: {rust_str(element_ident(tag))}, "
                    f"tag: {rust_str(tag)} }}"
                    for tag in sorted(spec["elements"]["stylizable"])
                ],
            ),
            "",
            _struct_decl(
                "TokenSpec",
                [
                    "pub name: &'static str,",
                    "pub var_name: &'static str,",
                    "pub syntax: &'static str,",
                    "pub inherits: bool,",
                    "pub initial: &'static str,",
                ],
            ),
            "",
            _block_array(
                "TOKENS",
                "&[TokenSpec]",
                [_token_block(token, namespace) for token in spec["token"]],
            ),
            "",
            _struct_decl(
                "A11yRule",
                [
                    "pub id: &'static str,",
                    "pub media: &'static str,",
                    "pub selector: &'static str,",
                    "pub criteria: &'static [&'static str],",
                    "pub declarations: &'static [(&'static str, &'static str)],",
                ],
            ),
            "",
            _block_array(
                "A11Y_RULES",
                "&[A11yRule]",
                [_a11y_block(rule) for rule in spec["a11y"]["rule"]],
            ),
        ]
    )
    return "\n".join(out) + "\n"


def render_luminance(linear: list[int]) -> str:
    return "\n".join(
        [
            HEADER,
            ALLOW_MISSING_DOCS,
            "",
            _const_array("LINEAR", "[u32; 256]", [f"{v:_}" for v in linear]),
            "",
            '#[expect(clippy::indexing_slicing, reason = "tabela LUT gerada: índice é sempre u8")]',
            '#[expect(clippy::as_conversions, reason = "u8 -> usize é const-stable e sempre seguro")]',
            "#[must_use]",
            "pub const fn linear(channel: u8) -> u32 {",
            "    LINEAR[channel as usize]",
            "}",
        ]
    ) + "\n"


def render_contrast_grey(linear: list[int]) -> str:
    return "\n".join(
        [
            HEADER,
            ALLOW_MISSING_DOCS,
            "",
            _const_array(
                "GREY_CONTRAST",
                "[u16; 65536]",
                [str(v) for v in grey_contrast(linear)],
                '#[expect(clippy::large_const_arrays, reason = "vetor de referência de contraste gerado pela spec")]',
            ),
        ]
    ) + "\n"


def build_outputs(spec: dict) -> dict[str, str]:
    linear = linear_values()
    table = render_table(spec)
    return {
        TABLE_REL: table,
        TABLE_COPY_REL: table,
        LUMINANCE_REL: render_luminance(linear),
        CONTRAST_REL: render_contrast_grey(linear),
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
    mode.add_argument("--stdout", action="store_true", help="imprime table.rs")
    args = parser.parse_args(argv)

    outputs = build_outputs(load_spec())

    if args.stdout:
        sys.stdout.write(outputs[TABLE_REL])
        return 0

    if args.check:
        divergent: list[tuple[str, list[str]]] = []
        for rel, expected in outputs.items():
            path = ROOT / rel
            actual = path.read_text(encoding="utf-8") if path.is_file() else None
            if actual != expected:
                divergent.append((rel, _diff(expected, actual, rel)))
        if divergent:
            for rel, diff in divergent:
                print(f"divergente: {rel}")
                sys.stdout.writelines(diff)
            print(f"{len(divergent)} arquivo(s) divergente(s)")
            return 1
        print("tabelas geradas consistentes")
        return 0

    for rel, content in outputs.items():
        path = ROOT / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
    print(f"wrote {len(outputs)} arquivos gerados")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
