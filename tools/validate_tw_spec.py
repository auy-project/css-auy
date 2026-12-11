#!/usr/bin/env python3
"""Valida spec/tailwind.toml e imprime as contagens derivadas (apenas stdlib)."""

from __future__ import annotations

import argparse
import re
import tomllib
from pathlib import Path

from gen_tw_spec import expand_utilities, spec_digest

ROOT = Path(__file__).resolve().parent.parent
SPEC_PATH = ROOT / "spec" / "tailwind.toml"

TOKEN = re.compile(r"^[a-z][a-z0-9./-]*$")
SHA256 = re.compile(r"^[0-9a-f]{64}$")
POLICY_KEYS = frozenset(
    {
        "no_important",
        "no_arbitrary",
        "no_transition_all",
        "outline_none_requires_focus_visible",
        "no_list_none",
        "no_user_select_none",
        "prefer_focus_visible",
    }
)
NAME_KEYS = frozenset(
    {
        "transition_all",
        "list_none",
        "user_select_none",
        "outline_none",
        "outline_prefix",
        "focus_variant",
        "focus_visible_variant",
        "base_for_variants",
    }
)


def _string_list(value: object, label: str, errors: list[str]) -> list[str]:
    if not isinstance(value, list) or not value:
        errors.append(f"{label} deve ser uma lista não vazia")
        return []
    result: list[str] = []
    for item in value:
        if not isinstance(item, str) or not item:
            errors.append(f"{label} contém item inválido: {item!r}")
            continue
        if item in result:
            errors.append(f"{label} repete {item!r}")
        result.append(item)
    return result


def validate_spec(spec: dict, spec_path: Path = SPEC_PATH) -> list[str]:
    """Devolve os erros; lista vazia significa spec coerente."""
    errors: list[str] = []

    meta = spec.get("meta")
    if not isinstance(meta, dict):
        errors.append("[meta] ausente")
        meta = {}
    if meta.get("version") != "1":
        errors.append("[meta].version deve ser \"1\"")
    if meta.get("tailwind") != "4":
        errors.append("Tailwind deve estar pinado em \"4\"")
    declared_hash = meta.get("spec_sha256")
    if not isinstance(declared_hash, str) or SHA256.fullmatch(declared_hash) is None:
        errors.append("[meta].spec_sha256 deve ser SHA-256 minúsculo (64 hex)")
    elif spec_path.is_file() and declared_hash != spec_digest(spec_path):
        errors.append("[meta].spec_sha256 não confere com o corpo do TOML")

    policy = spec.get("policy")
    if not isinstance(policy, dict):
        errors.append("[policy] ausente")
        policy = {}
    if set(policy) != POLICY_KEYS:
        errors.append(
            "[policy] deve conter exatamente as sete chaves booleanas da política: "
            f"{sorted(POLICY_KEYS)}; encontradas {sorted(policy)}"
        )
    for key in sorted(POLICY_KEYS & set(policy)):
        if not isinstance(policy[key], bool):
            errors.append(f"[policy].{key} deve ser booleano")

    theme = spec.get("theme")
    if not isinstance(theme, dict):
        errors.append("[theme] ausente")
        theme = {}
    for key, values in sorted(theme.items()):
        if not key.endswith("-"):
            errors.append(f"[theme].{key}: chave de família deve terminar em '-'")
        _string_list(values, f"[theme].{key}", errors)

    groups = spec.get("groups")
    if not isinstance(groups, dict) or not groups:
        errors.append("[groups] ausente ou vazio")
        groups = {}

    utilities: set[str] = set()
    for group, entries in sorted(groups.items()):
        for entry in _string_list(entries, f"[groups].{group}", errors):
            if entry.endswith("*"):
                family = entry[:-1]
                if family not in theme:
                    errors.append(f"[groups].{group}: família {entry!r} sem [theme]")
                continue
            if TOKEN.fullmatch(entry) is None:
                errors.append(f"[groups].{group}: utility inválida {entry!r}")
            if entry in utilities:
                errors.append(f"utility duplicada: {entry!r}")
            utilities.add(entry)

    for family, values in sorted(theme.items()):
        for value in values:
            utility = f"{family}{value}"
            if TOKEN.fullmatch(utility) is None:
                errors.append(f"utility expandida inválida: {utility!r}")
            if utility in utilities:
                errors.append(f"utility duplicada: {utility!r}")
            utilities.add(utility)

    variants = _string_list(
        (spec.get("variants") or {}).get("allowed"), "[variants].allowed", errors
    )
    for variant in variants:
        if TOKEN.fullmatch(variant) is None:
            errors.append(f"variante inválida: {variant!r}")

    names = spec.get("names")
    if not isinstance(names, dict):
        errors.append("[names] ausente")
        names = {}
    if set(names) != NAME_KEYS:
        errors.append(
            f"[names] deve conter exatamente {sorted(NAME_KEYS)}; encontradas {sorted(names)}"
        )
    for key, value in sorted(names.items()):
        if not isinstance(value, str) or TOKEN.fullmatch(value) is None:
            errors.append(f"[names].{key} inválido: {value!r}")
    for key in ("transition_all", "list_none", "user_select_none", "outline_none"):
        if key in names and names[key] not in utilities:
            errors.append(f"[names].{key} ({names[key]!r}) ausente da allowlist")
    if "base_for_variants" in names and names["base_for_variants"] not in utilities:
        errors.append("base_for_variants ausente da allowlist")
    if "outline_prefix" in names and not any(
        item.startswith(names["outline_prefix"]) for item in utilities
    ):
        errors.append("nenhuma utility outline-* na allowlist")
    if policy.get("prefer_focus_visible") is True:
        if names.get("focus_variant") in variants:
            errors.append("prefer_focus_visible exige remover `focus` de [variants]")
        if names.get("focus_visible_variant") not in variants:
            errors.append("prefer_focus_visible exige `focus-visible` em [variants]")

    if not utilities:
        errors.append("allowlist vazia")
    if not variants:
        errors.append("nenhuma variante permitida")

    return errors


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--spec", type=Path, default=SPEC_PATH)
    args = parser.parse_args(argv)

    with args.spec.open("rb") as handle:
        spec = tomllib.load(handle)

    errors = validate_spec(spec, args.spec)

    print(f"utilities: {len(expand_utilities(spec))}")
    print(f"variants: {len(set((spec.get('variants') or {}).get('allowed') or []))}")
    print(f"groups: {len(spec.get('groups') or {})}")
    print(f"theme families: {len(spec.get('theme') or {})}")

    if errors:
        for message in errors:
            print(f"error: {message}")
        print("spec inválida")
        return 1
    print("spec válida")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
