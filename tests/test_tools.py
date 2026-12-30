"""The scripts of this repository: each names the fault it is there for, and the test page is drawn whole."""

import contextlib
import importlib.util
import io
import json
import runpy
import sys
import tempfile
import types
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]


def load(name: str):
    """A script as a module."""
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), ROOT / f"scripts/{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def said(run) -> tuple[object, str]:
    """What a check returns or stops with, and what it prints."""
    out = io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
        try:
            status = run()
        except SystemExit as end:
            status = end.code
    return status, out.getvalue()


class TestCheckDeps(unittest.TestCase):
    """The count of packages from elsewhere may only go down."""

    def test_the_count_of_packages_must_be_the_baseline(self) -> None:
        """More, fewer, and a core that is not alone."""
        check = load("check-deps")
        self.assertEqual(said(check.main)[0], 0)
        lock = {"package": [{"name": "far", "source": "registry"}, {"name": check.CORE, "dependencies": ["far"]}]}
        self.assertIn("needs approval by name", check.faults(lock, 0)[0])
        self.assertIn("lower the baseline to 1", check.faults(lock, 2)[0])
        self.assertIn("must have no dependency", check.faults(lock, 1)[0])
        with mock.patch.object(check, "faults", return_value=["one"]):
            self.assertEqual(said(check.main), (1, "[check-deps] ERROR: one\n"))
        path = str(ROOT / "scripts/check-deps.py")
        self.assertEqual(said(lambda: runpy.run_path(path, run_name="__main__"))[0], 0)


class TestDrawing(unittest.TestCase):
    """The printer test page, with stand-ins for the font tools and the browser."""

    def test_the_page_is_drawn_and_written(self) -> None:
        """Every part is on it, and the browser gets the page with all fonts."""
        class Font:
            """A font that only has a name."""

            def __init__(self, path: Path) -> None:
                self.path = path

            def save(self, path: str) -> None:
                """Write the name down."""
                Path(path).write_text(str(self.path), encoding="utf-8")

        cut = []
        stand_ins = {name: types.ModuleType(name) for name in
                     ("fontTools", "fontTools.ttLib", "fontTools.varLib", "fontTools.varLib.instancer")}
        stand_ins["fontTools.ttLib"].TTFont = Font
        stand_ins["fontTools.varLib.instancer"].instantiateVariableFont = lambda font, axes: (cut.append(axes), font)[1]
        with tempfile.TemporaryDirectory() as folder, mock.patch.dict(sys.modules, stand_ins):
            work = Path(folder)
            symbol = work / "symbol.svg"
            symbol.write_text('<svg viewBox="0 0 10 20"><path d="M0 0h10v20z"/></svg>', encoding="utf-8")
            browser = work / "browser"
            browser.write_text(f'#!{sys.executable}\nimport shutil, sys\nfrom urllib.request import url2pathname\n'
                               'out = next(a for a in sys.argv if a.startswith("--print-to-pdf="))\n'
                               'shutil.copy(url2pathname(sys.argv[-1].removeprefix("file://")), out.split("=", 1)[1])\n',
                               encoding="utf-8")
            browser.chmod(0o755)
            page = work / "page.pdf"
            arguments = ["draw", str(work), str(symbol), str(page), "--chrome", str(browser)]
            with mock.patch.object(sys, "argv", arguments):
                runpy.run_path(str(ROOT / "scripts/draw_test_page.py"), run_name="__main__")
            text = page.read_text(encoding="utf-8")
        for words in ("Printer Test Page", "Beonux at a glance", "Letters", "Greys", "Colours", "Look for", "10 cm at full size"):
            self.assertIn(words, text)
        self.assertEqual(text.count("@font-face"), len(cut))
        self.assertGreaterEqual(json.dumps(cut).count("wght"), 13)


if __name__ == "__main__":
    unittest.main()
