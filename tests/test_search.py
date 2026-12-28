"""Search finds apps and files, and leaves out what a person closed, also afterwards."""

import contextlib
import importlib.machinery
import importlib.util
import io
import json
import os
import runpy
import sqlite3
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

TOOL = Path(__file__).resolve().parents[1] / "usr/bin/beonux-search"
sys.dont_write_bytecode = True


def load():
    """The program as a module."""
    loader = importlib.machinery.SourceFileLoader("beonux_search", str(TOOL))
    module = importlib.util.module_from_spec(importlib.util.spec_from_loader("beonux_search", loader))
    loader.exec_module(module)
    return module


class TestSearch(unittest.TestCase):
    """Each test has a home folder of its own, with a clipboard program that answers."""

    def setUp(self) -> None:
        """Make the home folder, one app and three files."""
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.home = Path(folder.name).resolve()
        self.write(".local/share/applications/notes.desktop", "[Desktop Entry]\nType=Application\nName=Kite Notes\n")
        self.write("plans/kite.md", "the red kite flies\n")
        self.write("private/kite-secret.md", "a secret kite\n")
        self.write("kite.key", "a key\n")
        self.write("bin/cliphist", "#!/bin/sh\necho '1 a kite in the clipboard'\necho '2 nothing'\n").chmod(0o755)
        env = {"HOME": str(self.home), "XDG_CONFIG_HOME": str(self.home / ".config"),
               "XDG_DATA_HOME": str(self.home / ".local/share"),
               "PATH": f"{self.home}/bin{os.pathsep}{os.environ['PATH']}"}
        patched = mock.patch.dict(os.environ, env)
        patched.start()
        self.addCleanup(patched.stop)
        self.tool = load()
        self.allow({"allow_file_read": True})

    def write(self, name: str, text: str) -> Path:
        """Write a file in the home folder."""
        path = self.home / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        return path

    def allow(self, policy: object) -> None:
        """Save the permissions."""
        self.write(".config/beonux/ai-policy.json", json.dumps(policy))

    def run_tool(self, *args: str) -> str:
        """Run it as a program, and return what it prints."""
        out = io.StringIO()
        with (mock.patch.object(sys, "argv", ["beonux-search", *args]), contextlib.redirect_stdout(out),
              self.assertRaises(SystemExit) as end):
            runpy.run_path(str(TOOL), run_name="__main__")
        self.assertEqual(end.exception.code, 0)
        return out.getvalue()

    def titles(self, *args: str) -> set[str]:
        """The names of what is found."""
        return {item["title"] for item in json.loads(self.run_tool("kite", "--json", *args))["results"]}

    def test_finds_apps_files_and_the_clipboard(self) -> None:
        """Each kind alone, and all together."""
        self.assertEqual(self.titles("--scope", "apps"), {"Kite Notes"})
        self.assertLessEqual({"kite.md", "kite-secret.md"}, self.titles("--scope", "files"))
        self.assertEqual(self.titles("--scope", "clipboard", "--limit", "1", "--reindex").__len__(), 1)
        self.assertIn("1 a kite in the clipboard", self.titles())
        self.assertIn("[app] Kite Notes — ", self.run_tool("kite", "--scope", "apps"))
        self.assertEqual(len(self.titles("--limit", "1")), 1)
        self.assertEqual(json.loads(self.run_tool("--json"))["count"], 0)

    def test_an_index_that_another_search_is_making_has_no_results_yet(self) -> None:
        """The file is there and empty for a moment."""
        policy = self.tool.load_policy()
        self.tool.build_index(self.home, policy)
        with contextlib.closing(sqlite3.connect(self.tool.db_path())) as index:
            index.execute("DROP TABLE items_fts")
        self.assertEqual(self.tool.query_fts("kite", "files", self.home, 5, policy, False), [])

    def test_stops_at_the_limit(self) -> None:
        """The clipboard adds no more than there is room for."""
        self.write("bin/cliphist", "#!/bin/sh\nseq -f 'kite %g' 9\n").chmod(0o755)
        self.assertEqual(len(self.titles("--scope", "clipboard", "--limit", "2")), 2)

    def test_leaves_out_what_was_closed_after_the_search_list_was_made(self) -> None:
        """A person closes a folder, or all files. The list on the disk still knows them."""
        self.assertIn("kite-secret.md", self.titles("--scope", "files", "--reindex"))
        self.allow({"allow_file_read": True, "excluded_paths": [str(self.home / "private")]})
        self.assertEqual(self.titles("--scope", "files"), {"kite.md"})
        self.write(".aiignore", "# mine\nplans/\n")
        self.assertNotIn("kite.md", self.titles("--scope", "files"))
        self.allow({"allow_file_read": False})
        self.assertEqual(self.titles("--scope", "files"), set())
        kept = self.tool.db_path()
        self.assertNotIn(b"red kite", kept.read_bytes())
        self.assertEqual(kept.stat().st_mode & 0o777, 0o600)

    def test_leaves_out_names_and_patterns(self) -> None:
        """By name, by pattern, by ending, and by the list of the folder itself."""
        policy = {"excluded_extensions": [".key"], "excluded_paths": ["*-secret.md"]}
        for name, ignore, closed in (("kite.key", [], True), ("private/kite-secret.md", [], True),
                                     ("plans/kite.md", [], False), ("plans/kite.md", ["plans/"], True)):
            found = self.tool.is_excluded(self.home / name, self.home, policy, ignore)
            self.assertEqual(found, closed, name)

    def test_unreadable_things_do_not_stop_it(self) -> None:
        """A file that cannot be read keeps its name, a broken index is made again, and an odd question finds nothing."""
        (self.home / "kite-lost.md").symlink_to(self.home / "nowhere")
        self.assertIn("kite-lost.md", self.titles("--scope", "files"))
        self.assertIn("Indexed: ", self.run_tool("--reindex"))
        self.tool.db_path().write_bytes(b"not a database, and long enough to be refused" * 40)
        self.assertIn("kite.md", self.titles("--scope", "files"))
        (self.home / "bin/cliphist").unlink()
        with mock.patch.dict(os.environ, {"PATH": str(self.home / "bin")}):
            self.assertEqual(json.loads(self.run_tool(' " ', "--json"))["count"], 0)
        self.write(".config/beonux/ai-policy.json", '{"allow_file_read": true,}')
        self.assertEqual(self.titles("--scope", "files"), set())


if __name__ == "__main__":
    unittest.main()
