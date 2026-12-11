"""Testes das ferramentas de spec: gerador, validador e checagem de links."""

from __future__ import annotations

import copy
import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOOLS = ROOT / "tools"


def _load(name: str):
    module_spec = importlib.util.spec_from_file_location(name, TOOLS / f"{name}.py")
    if module_spec is None or module_spec.loader is None:
        raise AssertionError(f"não foi possível importar {name}")
    module = importlib.util.module_from_spec(module_spec)
    sys.modules[name] = module
    module_spec.loader.exec_module(module)
    return module


gen = _load("gen_css_spec")
validator = _load("validate_css_spec")
links = _load("check_links")


class GeneratedSpecTests(unittest.TestCase):
    def test_committed_outputs_match_generation(self) -> None:
        outputs = gen.build_outputs(gen.load_spec())
        self.assertEqual(len(outputs), 4)
        self.assertEqual(
            outputs[gen.TABLE_REL], outputs[gen.TABLE_COPY_REL], "copias divergentes"
        )
        for relative, expected in outputs.items():
            path = ROOT / relative
            self.assertTrue(path.is_file(), f"arquivo ausente: {relative}")
            self.assertEqual(
                path.read_text(encoding="utf-8"), expected, f"divergente: {relative}"
            )

    def test_linear_and_grey_contrast_edges(self) -> None:
        linear = gen.linear_values()
        self.assertEqual(len(linear), 256)
        self.assertEqual(linear[0], 0)
        self.assertEqual(linear[255], 1_000_000)
        grey = gen.grey_contrast(linear)
        self.assertEqual(len(grey), 65_536)
        self.assertEqual(grey[0], 100)
        self.assertEqual(grey[128 * 256 + 128], 100)
        self.assertEqual(grey[255 * 256], 2_100)


class ValidatorTests(unittest.TestCase):
    def test_committed_spec_is_valid(self) -> None:
        self.assertEqual(validator.validate_spec(gen.load_spec()), [])

    def test_forbidden_property_is_rejected(self) -> None:
        spec = copy.deepcopy(gen.load_spec())
        spec["properties"]["width"] = {"kind": "Length", "scopes": ["base"]}
        errors = validator.validate_spec(spec)
        self.assertTrue(any("width" in message for message in errors), errors)

    def test_a11y_before_aesthetic_layer_is_rejected(self) -> None:
        spec = copy.deepcopy(gen.load_spec())
        spec["layers"]["default"] = [
            "tokens",
            "a11y",
            "reset",
            "base",
            "components",
            "state",
            "utilities",
            "print",
        ]
        errors = validator.validate_spec(spec)
        self.assertTrue(any("a11y" in message for message in errors), errors)


class CheckLinksTests(unittest.TestCase):
    def test_broken_relative_link_is_reported(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            docs = root / "docs"
            docs.mkdir()
            (docs / "ok.md").write_text("# Ok\n\n[voltar](../README.md)\n", encoding="utf-8")
            (root / "README.md").write_text(
                "# Raiz\n\n[ok](docs/ok.md)\n[bad](missing.md)\n", encoding="utf-8"
            )
            errors = links.check_links(root)
        self.assertTrue(any("missing.md" in message for message in errors), errors)
        self.assertFalse(any("docs/ok.md" in message for message in errors), errors)


if __name__ == "__main__":
    unittest.main()
