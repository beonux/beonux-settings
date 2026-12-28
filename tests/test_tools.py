"""The scripts of this repository: each names the fault it is there for, and the test page is drawn whole."""

import contextlib
import importlib.util
import io
import json
import runpy
import shutil
import sys
import tempfile
import types
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
SYSCTL = "usr/lib/sysctl.d/99-new.conf"
FAULTS = (  # a file, its new text, and what the check says
    ("usr/share/beonux/new.json", "{", "Invalid JSON"),
    ("etc/new.toml", "a = ", "Invalid TOML"),
    (SYSCTL, "vm.swappiness", "missing '='"),
    (SYSCTL, "vm swappiness = 1", "malformed sysctl"),
    (SYSCTL, "; a note\nvm.swappiness = 1", "Duplicate sysctl"),
    ("usr/share/applications/new.desktop", "[Other]\n", "missing [Desktop Entry]"),
    ("usr/share/applications/new.desktop", "[Desktop Entry]\nType=Application\nName=New\n", "field 'Exec'"),
    ("usr/lib/systemd/system/new.service", "Exec\n", "Invalid systemd INI"),
    ("usr/lib/systemd/system/new.service", "# nothing\n", "no INI sections"),
    ("usr/lib/udev/rules.d/99-new.rules", "# nothing\n", "empty udev"),
    ("usr/lib/udev/rules.d/99-new.rules", "ACTION\n", "malformed udev"),
    ("usr/lib/tmpfiles.d/new.conf", "# a note\nx /tmp\n", "invalid tmpfiles"),
    ("usr/lib/modprobe.d/new.conf", "# a note\nload x\n", "invalid modprobe"),
    ("etc/nftables.conf", "", "default-deny"),
    ("etc/ssh/ssh_config.d/10-beonux-pqc.conf", "", "must prefer"),
    ("usr/lib/systemd/system-preset/10-beonux.preset", "", "must disable sshd"),
)
EMPTY = (("usr/**/*.json", "No JSON"), ("**/*.toml", "No TOML"), ("usr/lib/sysctl.d/*", "No sysctl"),
         ("usr/share/applications/*.desktop", "No .desktop"), ("usr/lib/udev/rules.d/*", "No udev"),
         ("**/systemd/**/*.*", "No systemd"))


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


class TestCheckSettings(unittest.TestCase):
    """Each fault is made in a copy of the settings."""

    def setUp(self) -> None:
        """Copy the settings, and point the check at the copy."""
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.copy = Path(folder.name)
        for name in ("etc", "usr"):
            shutil.copytree(ROOT / name, self.copy / name, symlinks=True)
        self.check = load("check-settings")
        self.check.ROOT = self.copy

    def test_every_fault_is_named(self) -> None:
        """One file at a time."""
        self.assertEqual(said(self.check.main)[0], 0)
        for name, text, words in FAULTS:
            path = self.copy / name
            before = path.read_bytes() if path.exists() else None
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
            with self.subTest(words):
                status, output = said(self.check.main)
                self.assertEqual(status, 1)
                self.assertIn(words, output)
            path.unlink() if before is None else path.write_bytes(before)

    def test_missing_files_are_named(self) -> None:
        """A folder that lost all its files, and a rule that nobody sets any more."""
        for path in (self.copy / "usr/lib/sysctl.d").glob("*.conf"):
            text = path.read_text(encoding="utf-8")
            path.write_text(text.replace("vm.swappiness", "vm.other"), encoding="utf-8")
        self.assertIn("Missing required sysctl", said(self.check.main)[1])
        for pattern, words in EMPTY:
            for path in [p for p in self.copy.glob(pattern) if p.is_file()]:
                path.unlink()
        checks = (self.check.check_json_files, self.check.check_toml_files, self.check.check_sysctl,
                  self.check.check_desktop_files, self.check.check_udev_rules, self.check.check_systemd_units)
        for check, (_, words) in zip(checks, EMPTY, strict=True):
            self.assertIn(words, said(check)[1])


class TestCheckDeps(unittest.TestCase):
    """The count of packages from elsewhere may only go down."""

    def test_the_lock_file(self) -> None:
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
