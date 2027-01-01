# SPDX-License-Identifier: MIT OR Apache-2.0
"""The check that every region of the Rust code runs: what it counts, what it names, and when it fails."""

import contextlib
import importlib.util
import io
import json
import runpy
import subprocess
import sys
import unittest
from pathlib import Path
from unittest import mock

PROGRAM = Path(__file__).resolve().parents[1] / "scripts/coverage_rust.py"
SPEC = importlib.util.spec_from_file_location("coverage_rust", PROGRAM)
tool = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(tool)
HERE = f"{tool.ROOT}/one/src/"


def ran(count: int, line: int, kind: int = 0, file: int = 0) -> list[int]:
    """A region of one line, as llvm-cov writes it."""
    return [line, 1, line, 9, count, file, 0, kind]


def function(*regions: list[int], file: str = f"{HERE}lib.rs") -> dict:
    """A function with these regions."""
    return {"filenames": [file, "/elsewhere/lib.rs"], "regions": list(regions)}


class TestRustCoverage(unittest.TestCase):
    """Without a compiler: what other programs answer is made up here."""

    def said(self, *functions: dict) -> tuple[bool, str]:
        """What the report says of these functions."""
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            good = tool.report(tool.regions({"functions": functions}, [HERE]))
        return good, out.getvalue()

    def test_two_programs_reach_a_function_together(self) -> None:
        """Each reaches another half."""
        good, text = self.said(function(ran(1, 5), ran(0, 6)), function(ran(0, 5), ran(2, 6)))
        self.assertTrue(good, text)
        self.assertIn("100.00% of 2 regions", text)

    def test_a_region_that_never_ran_is_named_with_its_place(self) -> None:
        """And the check fails."""
        good, text = self.said(function(ran(1, 5), ran(0, 6)))
        self.assertFalse(good)
        self.assertIn("one/src/lib.rs:6:1 to 6:9 never runs", text)
        self.assertIn("50.00% of 2 regions", text)

    def test_gaps_and_tests_and_other_packages_do_not_count(self) -> None:
        """Only the code of the named packages does. Nothing at all to measure is a fault."""
        others = function(ran(0, 1, kind=3), ran(0, 2, file=1)), function(ran(0, 3), file=f"{HERE}tests.rs")
        self.assertEqual(self.said(function(ran(1, 5)), *others)[0], True)
        self.assertEqual(self.said(*others)[0], False)

    def test_only_the_start_of_the_helper_may_stay_without_a_test(self) -> None:
        """It names the real computer. Any other function of that file, and any other start, counts."""
        helper = f"{HERE}{tool.NOT_RUN[0]}"
        start = function(ran(0, 7), file=helper) | {"name": "_RNvCs1_6helper4main"}
        other = function(ran(0, 8), file=helper) | {"name": "_RNvCs1_6helper3run"}
        self.assertTrue(self.said(function(ran(1, 5)), start)[0])
        good, text = self.said(function(ran(1, 5)), start, other)
        self.assertFalse(good)
        self.assertIn("main.rs:8:1", text)
        self.assertNotIn("main.rs:7:1", text)

    def test_every_program_that_was_tested_is_measured(self) -> None:
        """The words that cargo, rustc and llvm-cov get, from the first to the last."""
        asked = []

        def answer(words, **_):
            """Each program answers as it does in life."""
            asked.append(words := list(words))
            answers = {
                "-vV": "rustc 1\nhost: some-host\n",
                "sysroot": "/rust\n",
                "metadata": json.dumps({"packages": [{"name": "one", "manifest_path": f"{tool.ROOT}/one/Cargo.toml"}, {"name": "two"}]}),
                "--no-run": '{"executable": "/target/one-1"}\n{"reason": "other"}\n{"executable": "/target/one-2"}\n',
                "export": json.dumps({"data": [{"functions": [function(ran(1, 5))]}]}),
            }
            return subprocess.CompletedProcess(words, 0, next((text for word, text in answers.items() if word in words), ""))

        with (
            mock.patch.object(subprocess, "run", answer),
            mock.patch.object(sys, "argv", ["coverage_rust.py", "one"]),
            contextlib.redirect_stdout(io.StringIO()),
        ):
            with self.assertRaises(SystemExit) as done:
                runpy.run_path(str(PROGRAM), run_name="__main__")
        self.assertEqual(done.exception.code, 0)
        export = next(words for words in asked if "export" in words)
        self.assertEqual(export[:5], ["/rust/lib/rustlib/some-host/bin/llvm-cov", "export", "/target/one-1", "--object", "/target/one-2"])


if __name__ == "__main__":
    unittest.main()
