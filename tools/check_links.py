#!/usr/bin/env python3
"""Verifica links relativos em README.md, AGENTS.md e docs/**/*.md."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parent.parent

LINK_RE = re.compile(
    r"!?\[[^\]\n]*\]\(\s*(<[^>\n]+>|[^)\s]+)(?:\s+(?:\"[^\"]*\"|'[^']*'))?\s*\)"
)
HEADING_RE = re.compile(r"^ {0,3}(#{1,6})\s+(.+?)\s*#*\s*$")
FENCE_RE = re.compile(r"^\s*(```|~~~)")
INLINE_CODE_RE = re.compile(r"`([^`\n]*)`")
SCHEME_RE = re.compile(r"^[A-Za-z][A-Za-z0-9+.-]*:")
SKIP_PREFIXES = ("http://", "https://", "mailto:", "tel:", "data:")
MARKDOWN_SUFFIXES = frozenset({".md", ".markdown"})


def slugify(heading: str) -> str:
    """Slug de cabeçalho no estilo GitHub, preservando letras acentuadas."""
    text = INLINE_CODE_RE.sub(r"\1", heading)
    text = re.sub(r"!?\[([^\]]*)\]\([^)]*\)", r"\1", text)
    text = text.strip().lower()
    text = "".join(char for char in text if char.isalnum() or char in " -_")
    return re.sub(r"\s", "-", text.strip())


def markdown_files(root: Path) -> list[Path]:
    files: list[Path] = []
    for name in ("README.md", "AGENTS.md", "MODULE.md", "SKILL.md", "llms.txt"):
        path = root / name
        if path.is_file():
            files.append(path)
    docs = root / "docs"
    if docs.is_dir():
        files.extend(
            sorted(
                (path for path in docs.rglob("*.md") if path.is_file()),
                key=lambda path: path.as_posix(),
            )
        )
    return files


def _anchors(path: Path, cache: dict[Path, set[str]]) -> set[str]:
    resolved = path.resolve()
    if resolved in cache:
        return cache[resolved]
    anchors: set[str] = set()
    counts: dict[str, int] = {}
    in_fence = False
    for line in resolved.read_text(encoding="utf-8").splitlines():
        if FENCE_RE.match(line):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        match = HEADING_RE.match(line)
        if match is None:
            continue
        base = slugify(match.group(2))
        if not base:
            continue
        seen = counts.get(base, 0)
        counts[base] = seen + 1
        anchors.add(base if seen == 0 else f"{base}-{seen}")
    cache[resolved] = anchors
    return anchors


def check_links(root: Path = ROOT) -> list[str]:
    """Devolve 'arquivo:linha: problema' para cada link relativo quebrado."""
    errors: list[str] = []
    anchors: dict[Path, set[str]] = {}
    for path in markdown_files(root):
        in_fence = False
        for line_number, line in enumerate(
            path.read_text(encoding="utf-8").splitlines(), 1
        ):
            if FENCE_RE.match(line):
                in_fence = not in_fence
                continue
            if in_fence:
                continue
            location = f"{path.relative_to(root)}:{line_number}"
            for match in LINK_RE.finditer(INLINE_CODE_RE.sub(r"\1", line)):
                target = match.group(1).strip()
                if target.startswith("<") and target.endswith(">"):
                    target = target[1:-1].strip()
                if not target:
                    continue
                if target.lower().startswith(SKIP_PREFIXES) or target.startswith("//"):
                    continue
                path_part, has_fragment, fragment = target.partition("#")
                path_part = unquote(path_part)
                if path_part and SCHEME_RE.match(path_part):
                    continue
                if not path_part:
                    if has_fragment:
                        wanted = slugify(unquote(fragment))
                        if wanted and wanted not in _anchors(path, anchors):
                            errors.append(f"{location}: âncora ausente #{fragment}")
                    continue
                resolved = (path.parent / path_part).resolve()
                if not resolved.exists():
                    errors.append(f"{location}: link ausente {target}")
                    continue
                if (
                    has_fragment
                    and fragment
                    and resolved.suffix.lower() in MARKDOWN_SUFFIXES
                ):
                    wanted = slugify(unquote(fragment))
                    if wanted and wanted not in _anchors(resolved, anchors):
                        errors.append(f"{location}: âncora ausente {target}")
    return errors


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args(argv)

    errors = check_links(args.root)
    for message in errors:
        print(message)
    if errors:
        print(f"{len(errors)} link(s) quebrado(s)")
        return 1
    print("links ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
