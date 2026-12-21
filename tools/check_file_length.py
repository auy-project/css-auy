#!/usr/bin/env python3
"""Gate `size.file_length`: editable text <= 500 lines, with recorded ADR exception."""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LIMIT = 500
SUFFIXES = {".rs", ".md", ".sh", ".toml", ".yml", ".yaml", ".txt"}
SKIP_DIRS = {"target", ".git", "_ref", "draft", "__pycache__", ".agents"}
EXCEPTIONS = {
    "crates/css-auy/src/sheet.rs",
    "crates/css-auy/src/audit.rs",
    "crates/css-auy/src/document.rs",
    "crates/css-auy/src/expr.rs",
    "crates/css-auy/src/semantic.rs",
    "crates/css-auy-macros-core/src/css.rs",
    "docs/design/decisoes.md",
}


def generated(path: Path) -> bool:
    try:
        head = "".join(path.read_text(encoding="utf-8").splitlines(keepends=True)[:5])
    except UnicodeDecodeError:
        return False
    return "@generated" in head


def check(root: Path) -> list[str]:
    problems: list[str] = []
    for path in sorted(root.rglob("*")):
        if not path.is_file():
            continue
        if any(part in SKIP_DIRS for part in path.parts):
            continue
        if path.suffix not in SUFFIXES or path.name.endswith(".lock"):
            continue
        if path.name == "llms-full.txt" or generated(path):
            continue
        rel = path.relative_to(root).as_posix()
        if rel in EXCEPTIONS:
            continue
        lines = len(path.read_text(encoding="utf-8", errors="replace").splitlines())
        if lines > LIMIT:
            problems.append(f"{rel}: {lines} linhas (limite {LIMIT})")
    return problems


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("roots", nargs="*", default=["."])
    args = parser.parse_args(argv)
    problems: list[str] = []
    for raw in args.roots:
        base = Path(raw).resolve()
        problems.extend(check(base))
    for item in problems:
        print(f"ERROR {item}", file=sys.stderr)
    if problems:
        return 1
    print("file-length: ok (limite 500; exceção ADR 0008 registrada)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
