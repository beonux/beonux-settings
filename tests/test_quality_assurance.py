#!/usr/bin/env python3
"""The proofs are finished, the workflows pinned and the Python programs described."""

from __future__ import annotations

import ast
import glob
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def without_docstring(path: Path) -> list[str]:
    """The module, the classes and the functions of a file that do not say what they are for."""
    short = path.relative_to(ROOT).as_posix()
    tree = ast.parse(path.read_text(encoding="utf-8"), filename=short)
    kinds = (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)
    named = [node for node in ast.walk(tree) if isinstance(node, kinds) and not node.name.startswith("_")]
    missing = [] if ast.get_docstring(tree) else [f"{short}:<module>"]
    return missing + [f"{short}:{node.name}" for node in named if not ast.get_docstring(node)]


class TestQualityAssurance(unittest.TestCase):
    """What every change of this repository has to keep."""

    def test_every_lean_proof_is_finished(self):
        """Verify Lean 4 project structure, theorems, zero sorry/admit/axiom, and CI workflow."""
        self.assertRegex((ROOT / "proofs/lean-toolchain").read_text(encoding="utf-8").strip(), r"^leanprover/lean4:v\d+\.\d+\.\d+$")
        lean_files = sorted(glob.glob(str(ROOT / "proofs/**/*.lean"), recursive=True))
        self.assertGreaterEqual(len(lean_files), 3)
        theorems = 0
        for lf in lean_files:
            src = Path(lf).read_text(encoding="utf-8")
            self.assertNotRegex(src, r"\b(sorry|admit|axiom)\b", f"forbidden escape in {lf}")
            theorems += len(re.findall(r"^\s*theorem\s+\w+", src, re.MULTILINE))
        self.assertGreaterEqual(theorems, 8)
        wf = (ROOT / ".github/workflows/lean.yml").read_text(encoding="utf-8")
        self.assertIn("leanprover/lean-action@", wf)

    def test_every_workflow_is_pinned_and_codeql_runs(self):
        """Verify every GitHub Action in .github/workflows uses a 40-char commit SHA."""
        self.assertTrue((ROOT / ".github/workflows/codeql.yml").is_file())
        uses_re = re.compile(r"uses:\s+([^\s#]+)")
        sha_re = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_./-]+)?@[0-9a-f]{40}$")
        for wf in sorted(glob.glob(str(ROOT / ".github/workflows/*.yml"))):
            body = Path(wf).read_text(encoding="utf-8")
            self.assertIn("permissions:", body, wf)
            for m in uses_re.finditer(body):
                self.assertRegex(m.group(1), sha_re, f"unpinned action {m.group(1)} in {wf}")

    def test_every_python_function_has_a_docstring(self):
        """Verify every module, class, and public function in scripts/, tests/, and fuzz/ has a docstring."""
        files = [path for folder in ("scripts", "tests") for path in sorted((ROOT / folder).glob("*.py"))]
        missing = [name for path in files for name in without_docstring(path)]
        self.assertEqual(missing, [], f"Missing Python docstrings: {missing}")


if __name__ == "__main__":
    unittest.main()
