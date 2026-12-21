#!/usr/bin/env python3
"""Valida spec/css.toml e imprime as contagens derivadas (apenas stdlib)."""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC_PATH = ROOT / "spec" / "css.toml"

CSS_IDENT = re.compile(r"^-?[A-Za-z_][-_A-Za-z0-9]*$")
UNIT_INITIAL = re.compile(r"^[+-]?(?:\d+(?:\.\d+)?|\.\d+)[A-Za-z%]+$")
TOKEN_SYNTAXES = frozenset({"<color>", "<length>", "<time>"})
FORBIDDEN_PROPERTIES = frozenset(
    {
        "position",
        "z-index",
        "float",
        "clear",
        "inset",
        "top",
        "right",
        "bottom",
        "left",
        "order",
        "list-style",
        "content",
        "visibility",
        "direction",
        "width",
        "height",
        "margin-left",
        "padding-top",
    }
)


def is_css_ident(value: object) -> bool:
    if not isinstance(value, str) or CSS_IDENT.fullmatch(value) is None:
        return False
    return not value.startswith("--") and not value[:1].isdigit()


def cross_check_path(spec_path: Path = SPEC_PATH) -> Path:
    """spec/css.toml -> ../html-auy/spec/elements.toml (cross-check opcional local)."""
    return spec_path.parent.parent.parent / "html-auy" / "spec" / "elements.toml"


def validate_spec(spec: dict, spec_path: Path = SPEC_PATH) -> list[str]:
    """Devolve a lista de erros; uma lista vazia significa spec válida."""
    errors: list[str] = []

    def error(message: str) -> None:
        errors.append(message)

    meta = spec.get("meta") or {}
    if str(meta.get("version")) != "1":
        error("meta.version deve ser 1")
    namespace = meta.get("namespace")
    if not is_css_ident(namespace):
        error(f"namespace inválido: {namespace!r}")

    layers = spec.get("layers") or {}
    default = layers.get("default") or []
    required = layers.get("required") or []
    aesthetic = layers.get("aesthetic") or []
    media = layers.get("media") or []
    if not isinstance(default, list) or not default:
        error("layers.default deve ser uma lista não vazia")
    else:
        if len(set(default)) != len(default):
            error("layers.default contém duplicatas")
        positions = {name: index for index, name in enumerate(default)}
        for name in required:
            if name not in positions:
                error(f"camada obrigatória {name!r} ausente em layers.default")
        for name in aesthetic:
            if name not in positions:
                error(f"camada estética {name!r} ausente em layers.default")
        if "a11y" not in positions:
            error("layers.default não contém a11y")
        if "print" not in positions:
            error("layers.default não contém print")
        a11y_index = positions.get("a11y", -1)
        for name in aesthetic:
            if a11y_index < positions.get(name, -1):
                error(f"a11y deve vir depois da camada estética {name!r}")
    if not isinstance(media, list) or "print" not in media:
        error("layers.media não contém print")

    units = spec.get("units") or {}
    allowed_units = units.get("allowed") or []
    print_only_units = units.get("print_only") or []
    if not isinstance(allowed_units, list) or not isinstance(print_only_units, list):
        error("units.allowed e units.print_only devem ser listas")
    else:
        overlap = sorted(set(allowed_units) & set(print_only_units))
        if overlap:
            error(f"units allowed/print_only se sobrepõem: {', '.join(overlap)}")

    properties = spec.get("properties") or {}
    if not isinstance(properties, dict) or not properties:
        error("properties deve conter ao menos uma propriedade")
    else:
        seen_properties: set[str] = set()
        for name, config in properties.items():
            raw = name if isinstance(name, str) else str(name)
            normalized = raw.strip().lower()
            if "!important" in normalized:
                error(f"propriedade proibida (!important): {raw}")
                continue
            if not is_css_ident(normalized):
                error(f"nome de propriedade inválido: {raw}")
            if normalized in seen_properties:
                error(f"propriedade duplicada: {raw}")
            seen_properties.add(normalized)
            if normalized in FORBIDDEN_PROPERTIES:
                error(f"propriedade proibida: {raw}")
            scopes = config.get("scopes") if isinstance(config, dict) else None
            if not isinstance(scopes, list) or not scopes:
                error(f"propriedade {raw}: scopes deve ser não vazio")
            elif isinstance(default, list):
                for scope in scopes:
                    if scope not in default:
                        error(f"propriedade {raw}: escopo {scope!r} fora de layers.default")

    rules = (spec.get("a11y") or {}).get("rule") or []
    if not isinstance(rules, list) or not rules:
        error("a11y.rule deve conter ao menos uma regra")
    else:
        for index, rule in enumerate(rules, 1):
            label = f"a11y.rule[{index}]"
            if not isinstance(rule, dict):
                error(f"{label} deve ser uma tabela")
                continue
            identifier = rule.get("id")
            if not isinstance(identifier, str) or not identifier.strip():
                error(f"{label}: id vazio")
            if "media" not in rule or not isinstance(rule["media"], str):
                error(f"{label}: media deve ser string (use '' quando não houver @media)")
            selector = rule.get("selector")
            if not isinstance(selector, str) or not selector.strip():
                error(f"{label}: selector vazio")
            criteria = rule.get("criteria")
            if not isinstance(criteria, list) or not criteria:
                error(f"{label}: criteria deve ser não vazio")
            else:
                for criterion in criteria:
                    if not isinstance(criterion, str) or not criterion.strip():
                        error(f"{label}: critério WCAG vazio")
            declarations = rule.get("declarations")
            if not isinstance(declarations, list) or not declarations:
                error(f"{label}: declarations deve ser não vazio")
            else:
                for pair in declarations:
                    if (
                        not isinstance(pair, (list, tuple))
                        or len(pair) != 2
                        or not all(
                            isinstance(value, str) and value.strip() for value in pair
                        )
                    ):
                        error(f"{label}: declaração inválida {pair!r}")

    tokens = spec.get("token") or []
    if not isinstance(tokens, list) or not tokens:
        error("token deve conter ao menos um token")
    else:
        for index, token in enumerate(tokens, 1):
            label = f"token[{index}]"
            if not isinstance(token, dict):
                error(f"{label} deve ser uma tabela")
                continue
            name = token.get("name")
            if not is_css_ident(name):
                error(f"{label}: nome de token inválido {name!r}")
            syntax = token.get("syntax")
            if syntax not in TOKEN_SYNTAXES:
                error(f"{label}: syntax inválida {syntax!r}")
            initial = token.get("initial")
            if not isinstance(initial, str) or not initial.strip():
                error(f"{label}: initial vazio")
            else:
                if "var(" in initial.lower():
                    error(f"{label}: initial não pode conter var()")
                if syntax in {"<length>", "<time>"} and not UNIT_INITIAL.fullmatch(
                    initial
                ):
                    error(f"{label}: initial {initial!r} sem unidade válida")

    elements = (spec.get("elements") or {}).get("stylizable") or []
    if not isinstance(elements, list) or not elements:
        error("elements.stylizable deve ser uma lista não vazia")
    else:
        seen_elements: set[str] = set()
        for tag in elements:
            if not is_css_ident(tag):
                error(f"tag de elemento inválida: {tag!r}")
                continue
            if tag in seen_elements:
                error(f"elemento duplicado: {tag}")
            seen_elements.add(tag)
        html_spec = cross_check_path(spec_path)
        if html_spec.is_file():
            try:
                with html_spec.open("rb") as handle:
                    known = set((tomllib.load(handle).get("element") or {}).keys())
            except (OSError, tomllib.TOMLDecodeError) as exc:
                error(f"falha ao ler {html_spec}: {exc}")
            else:
                for tag in sorted(seen_elements - known):
                    error(f"elemento {tag!r} ausente em {html_spec}")

    return errors


def _count(value: object) -> int:
    if isinstance(value, (list, dict)):
        return len(value)
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--spec", type=Path, default=SPEC_PATH)
    args = parser.parse_args(argv)

    with args.spec.open("rb") as handle:
        spec = tomllib.load(handle)

    html_spec = cross_check_path(args.spec)
    if not html_spec.is_file():
        print(f"skip: {html_spec} ausente; cross-check de elementos ignorado")

    errors = validate_spec(spec, args.spec)

    units = spec.get("units") or {}
    print(f"properties: {_count(spec.get('properties'))}")
    print(f"elements: {_count((spec.get('elements') or {}).get('stylizable'))}")
    print(f"tokens: {_count(spec.get('token'))}")
    print(f"a11y rules: {_count((spec.get('a11y') or {}).get('rule'))}")
    print(
        f"units: {_count(units.get('allowed')) + _count(units.get('print_only'))}"
    )

    if errors:
        for message in errors:
            print(f"error: {message}")
        print("spec invalid")
        return 1
    print("spec valid")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
