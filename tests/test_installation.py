# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""The checks of an installation and of the manual page: each names the fault it is there for."""

import contextlib
import io
import runpy
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
HELPER = "/usr/local/libexec/beonux-settings-helper"


def told(script: str, *words: str) -> tuple[object, str]:
    """How a script ends that is started with these words, and what it prints."""
    out = io.StringIO()
    path = str(ROOT / "scripts" / script)
    with mock.patch("sys.argv", [path, *words]), contextlib.redirect_stdout(out):
        try:
            runpy.run_path(path, run_name="__main__")
        except SystemExit as end:
            return end.code, out.getvalue()
    raise AssertionError("a check ends with a status")


class TestInstallation(unittest.TestCase):
    """What `make install` puts on a computer."""

    def setUp(self) -> None:
        """An installation under /usr/local without a fault."""
        self.stage = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.home = self.stage / "usr/local"
        self.wanted = runpy.run_path(str(ROOT / "scripts/check_install.py"))["WANTED"]
        for name in self.wanted:
            (self.home / name).parent.mkdir(parents=True, exist_ok=True)
            (self.home / name).write_text(f'exec.path">{HELPER}<', encoding="utf-8")

    def look(self) -> tuple[object, str]:
        """What the check says of it."""
        return told("check_install.py", str(self.stage), "/usr/local")

    def test_a_whole_installation_passes(self) -> None:
        """All files, and the same helper for polkit and the app."""
        self.assertEqual(self.look(), (0, "installation in /usr/local: 13 files, one place for the helper\n"))

    def test_a_missing_and_a_strange_file_are_named(self) -> None:
        """Both in one line."""
        page = self.home / "share/man/man1/beonux-system-settings.1"
        page.rename(page.with_suffix(".2"))
        status, said = self.look()
        self.assertEqual(status, 1)
        self.assertRegex(said, r"missing .*settings\.1'\], not expected .*settings\.2'\]")

    def test_another_helper_is_a_fault(self) -> None:
        """Nobody but the app may be started as the administrator, and the app has to find it."""
        for name in ("share/polkit-1/actions/org.beonux.settings.policy", "bin/beonux-system-settings"):
            (self.home / name).write_text('exec.path">/tmp/helper<', encoding="utf-8")
        status, said = self.look()
        self.assertEqual(status, 1)
        self.assertIn(f"polkit allows ['/tmp/helper'], not {HELPER}", said)
        self.assertIn(f"the app does not know its helper at {HELPER}", said)


class TestManual(unittest.TestCase):
    """The manual page says what the program says of itself."""

    def setUp(self) -> None:
        """A program with one option and one command, and its page."""
        folder = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.program, self.page = folder / "tool", folder / "tool.1"
        self.answer("Usage: tool run [--fast]", 0)
        self.page.write_text('.TH TOOL 1\n.\\" --hidden\nrun \\fB\\-\\-fast\\fR\n', encoding="utf-8")

    def answer(self, text: str, status: int) -> None:
        """Let the program say this when it is asked."""
        self.program.write_text(f"#!/bin/sh\necho '{text}'\nexit {status}\n", encoding="utf-8")
        self.program.chmod(0o755)

    def look(self, *words: str) -> tuple[object, str]:
        """What the check says, on a computer without groff."""
        with mock.patch("shutil.which", return_value=None):
            return told("check_manual.py", str(self.page), str(self.program), *words)

    def test_a_page_like_the_help_passes(self) -> None:
        """It also says that nobody looked at the layout."""
        status, said = self.look("--help")
        self.assertEqual(status, 0)
        self.assertIn("the layout was not checked", said)
        self.assertIn("1 options and 1 commands", said)

    def test_each_difference_is_named(self) -> None:
        """An option only here, one only there, and a command."""
        self.answer("Usage: tool walk [--slow]", 0)
        status, said = self.look()
        self.assertEqual(status, 1)
        for fault in ("the help has --slow", "the page has --fast", "does not name the command walk"):
            self.assertIn(fault, said)

    def test_a_program_that_fails_has_no_help(self) -> None:
        """The check stops and says so."""
        self.answer("no", 3)
        self.assertIn("ends with 3", str(self.look()[0]))

    def test_what_groff_complains_about_is_a_fault(self) -> None:
        """One line of groff is one fault."""
        gone = mock.Mock(stderr="bad macro\n")
        script = runpy.run_path(str(ROOT / "scripts/check_manual.py"))
        with mock.patch("shutil.which", return_value="groff"), mock.patch("subprocess.run", return_value=gone):
            self.assertEqual(script["complaints_about"](self.page), ["bad macro"])
