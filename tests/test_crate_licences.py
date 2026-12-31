# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""scripts/crate_licences.py: every crate inside a program is named, with its licence."""

import contextlib
import importlib.util
import io
import json
import runpy
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

SCRIPT = Path(__file__).resolve().parents[1] / "scripts/crate_licences.py"
SPEC = importlib.util.spec_from_file_location("crate_licences", SCRIPT)
crate_licences = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(crate_licences)


class CrateLicenceTests(unittest.TestCase):
    """Made-up crates in a folder."""

    def setUp(self):
        """Ours needs `used`, which needs `deep`; `builds` only builds, and `tests` only tests."""
        place = tempfile.TemporaryDirectory()
        self.addCleanup(place.cleanup)
        self.folder = Path(place.name)
        kinds = {"used": None, "builds": "build", "tests": "dev"}
        nodes = [{"id": "ours", "deps": [{"pkg": name, "dep_kinds": [{"kind": kind}]} for name, kind in kinds.items()]}]
        nodes += [{"id": "used", "deps": [{"pkg": "deep", "dep_kinds": [{"kind": "build"}, {"kind": None}]}]}]
        nodes += [{"id": name, "deps": []} for name in ("builds", "tests", "deep")]
        packages = [self.crate("ours", None), *(self.crate(name) for name in ("used", "builds", "tests", "deep"))]
        self.told = {"workspace_members": ["ours"], "resolve": {"nodes": nodes}, "packages": packages}

    def crate(self, name, source="registry", **files):
        """A crate with these files beside its Cargo.toml."""
        folder = self.folder / name
        folder.mkdir(exist_ok=True)
        for file, text in files.items():
            (folder / file).write_text(text, encoding="utf-8")
        who = {"authors": [f"The author of {name} <somebody@example.org>"], "repository": "https://example.org"}
        return {"id": name, "name": name, "version": "1.0.0", "license": "MIT", "source": source, **who, "manifest_path": str(folder / "Cargo.toml")}

    def test_only_crates_from_outside_that_are_in_the_program_count(self):
        """What builds or tests it is not in it."""
        self.assertEqual([crate["name"] for crate in crate_licences.inside(self.told)], ["deep", "used"])

    def test_one_text_stands_once_with_all_that_bring_it(self):
        """Other line breaks make no other text, and other files are no licence."""
        crates = [self.crate("one", LICENSE="Do what\nyou like"), self.crate("two", COPYING="Do what you like\n", README="Hello")]
        said = crate_licences.document(crates)
        self.assertIn("one 1.0.0 (MIT)\ntwo 1.0.0 (MIT)\n\nDo what\nyou like", said)
        self.assertEqual((said.count("you like"), said.count("Hello"), said.count("bring no file")), (1, 0, 0))

    def test_a_crate_without_a_text_is_named_with_its_author_and_no_address(self):
        """So it is not forgotten, and nobody gets post for it."""
        said = crate_licences.document([self.crate("bare")])
        self.assertIn("bare 1.0.0 (MIT), by The author of bare\n", said)
        self.assertNotIn("@", said)

    def test_the_command_asks_cargo_about_this_kind_of_computer(self):
        """Cargo and the compiler answer from here, and the text goes to the standard output."""
        asked = []

        def answer(call, **_):
            """What the two programs would say, without starting them."""
            asked.append(call)
            said = "rustc 1.92.0\nhost: x86_64-unknown-linux-gnu\n" if call[0] == "rustc" else json.dumps(self.told)
            return subprocess.CompletedProcess(call, 0, stdout=said)

        shown = io.StringIO()
        with mock.patch.object(subprocess, "run", answer), mock.patch("sys.argv", [str(SCRIPT)]), contextlib.redirect_stdout(shown):
            runpy.run_path(str(SCRIPT), run_name="__main__")
        self.assertIn("These 2 crates of others", shown.getvalue())
        self.assertIn("--filter-platform=x86_64-unknown-linux-gnu", asked[1])
        self.assertIn("--locked", asked[1])


if __name__ == "__main__":
    unittest.main()
