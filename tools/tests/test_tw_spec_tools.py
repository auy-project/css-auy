"""Testes das ferramentas da spec Tailwind: geração determinística e drift."""

from __future__ import annotations

import copy
import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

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


gen = _load("gen_tw_spec")
validator = _load("validate_tw_spec")


class GenerationTests(unittest.TestCase):
    def test_same_spec_gives_identical_bytes(self) -> None:
        spec = gen.load_spec()
        first = gen.build_outputs(spec)
        second = gen.build_outputs(copy.deepcopy(spec))
        self.assertEqual(len(first), len(gen.OUTPUT_RELS))
        self.assertEqual(first, second)
        self.assertEqual(set(first), set(gen.OUTPUT_RELS))

    def test_committed_outputs_match_generation(self) -> None:
        outputs = gen.build_outputs(gen.load_spec())
        for relative, expected in outputs.items():
            path = ROOT / relative
            self.assertTrue(path.is_file(), f"arquivo ausente: {relative}")
            self.assertEqual(
                path.read_text(encoding="utf-8"), expected, f"divergente: {relative}"
            )

    def _temp_tree(self, hash_value: str | None = None) -> tuple[tempfile.TemporaryDirectory, Path, Path]:
        directory = tempfile.TemporaryDirectory()
        root = Path(directory.name)
        (root / "spec").mkdir()
        spec_path = root / "spec" / "tailwind.toml"
        text = (ROOT / "spec" / "tailwind.toml").read_text(encoding="utf-8")
        if hash_value is not None:
            lines = [
                f"spec_sha256 = {gen.rust_str(hash_value)}"
                if line.strip().startswith("spec_sha256")
                else line
                for line in text.splitlines(keepends=True)
            ]
            text = "".join(lines)
        spec_path.write_text(text, encoding="utf-8")
        return directory, root, spec_path

    def _write_outputs(self, root: Path) -> None:
        outputs = gen.build_outputs(gen.load_spec(root / "spec" / "tailwind.toml"))
        for relative, content in outputs.items():
            path = root / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")

    def test_check_detects_drift_and_accepts_regenerated_files(self) -> None:
        directory, root, spec_path = self._temp_tree()
        with directory, mock.patch.object(gen, "ROOT", root), mock.patch.object(
            gen, "SPEC_PATH", spec_path
        ):
            self._write_outputs(root)
            self.assertEqual(gen.main(["--check"]), 0)

            drifted = root / gen.ALLOWLIST_REL
            drifted.write_text(drifted.read_text(encoding="utf-8") + "\n", encoding="utf-8")
            self.assertEqual(gen.main(["--check"]), 1)

            self._write_outputs(root)
            self.assertEqual(gen.main(["--check"]), 0)

    def test_check_detects_wrong_spec_hash(self) -> None:
        directory, root, spec_path = self._temp_tree(hash_value="0" * 64)
        with directory, mock.patch.object(gen, "ROOT", root), mock.patch.object(
            gen, "SPEC_PATH", spec_path
        ):
            self._write_outputs(root)
            self.assertEqual(gen.main(["--check"]), 1)


class ValidatorTests(unittest.TestCase):
    def test_committed_spec_is_valid(self) -> None:
        self.assertEqual(validator.validate_spec(gen.load_spec()), [])

    def test_family_without_theme_is_rejected(self) -> None:
        spec = copy.deepcopy(gen.load_spec())
        spec["groups"]["spacing"].append("z-*")
        errors = validator.validate_spec(spec)
        self.assertTrue(any("z-*" in message for message in errors), errors)

    def test_policy_must_have_all_booleans(self) -> None:
        spec = copy.deepcopy(gen.load_spec())
        del spec["policy"]["no_arbitrary"]
        errors = validator.validate_spec(spec)
        self.assertTrue(any("policy" in message for message in errors), errors)

    def test_hash_convention_ignores_only_hash_line(self) -> None:
        spec_path = ROOT / "spec" / "tailwind.toml"
        original = spec_path.read_text(encoding="utf-8")
        digest = gen.spec_digest(spec_path)
        changed = original.replace(
            f'spec_sha256 = "{gen.load_spec()["meta"]["spec_sha256"]}"',
            'spec_sha256 = "' + "0" * 64 + '"',
        )
        self.assertEqual(changed.count("spec_sha256"), original.count("spec_sha256"))
        self.assertNotEqual(changed, original)
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "tailwind.toml"
            path.write_text(changed, encoding="utf-8")
            self.assertEqual(gen.spec_digest(path), digest)


if __name__ == "__main__":
    unittest.main()
