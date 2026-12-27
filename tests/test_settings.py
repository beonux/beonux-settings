# SPDX-License-Identifier: MIT
"""Unit and integration tests for beonux-settings."""

from __future__ import annotations

import json
import os
import re
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


class TestBeonuxSettings(unittest.TestCase):
    """Class `TestBeonuxSettings`."""
    def test_nobody_says_yes_for_a_person(self):
        """The file for a new account must not allow the assistant to read files."""
        saved = json.loads((ROOT / "usr/share/beonux/ai/ai-policy.json").read_text(encoding="utf-8"))
        self.assertNotIn("allow_file_read", saved)
        self.assertIs(saved["allow_settings_write"], False)

    def test_first_login_seeds_and_preserves_user_edits(self) -> None:
        """Function `test_first_login_seeds_and_preserves_user_edits`."""
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp) / "home"
            home.mkdir()
            env = {
                **os.environ,
                "HOME": str(home),
                "BEONUX_SHARE_DIR": str(ROOT / "usr/share/beonux"),
                "BEONUX_ETC_DIR": str(ROOT / "etc"),
            }
            res = subprocess.run(
                ["bash", str(ROOT / "usr/libexec/beonux-first-login")],
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res.returncode, 0, res.stderr)

            expected = [
                home / "Applications",
                home / ".local/share/beonux/models",
                home / ".config/niri/config.kdl",
                home / ".config/dms/settings.json",
                home / ".local/state/dms/session.json",
                home / ".config/kitty/kitty.conf",
                home / ".config/yazi/theme.toml",
                home / ".config/starship.toml",
                home / ".config/mise/config.toml",
                home / ".config/fontconfig/conf.d/60-beonux.conf",
                home / ".config/gtk-4.0/gtk.css",
                home / ".config/gtk-4.0/settings.ini",
                home / ".config/gtk-3.0/settings.ini",
                home / ".config/beonux/ai-policy.json",
                home / ".aiignore",
                home / ".zshrc",
            ]
            for path in expected:
                self.assertTrue(path.exists(), f"Missing seeded path: {path}")

            css = (home / ".config/gtk-4.0/gtk.css").read_text(encoding="utf-8")
            named = css.partition('url("file://')[2].partition('")')[0]
            self.assertTrue(Path(named).is_file(), css)

            # Customize a user file and verify a second sign-in does not overwrite it
            custom_niri = home / ".config/niri/config.kdl"
            custom_niri.write_text("// user customization\n", encoding="utf-8")
            res2 = subprocess.run(
                ["bash", str(ROOT / "usr/libexec/beonux-first-login")],
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res2.returncode, 0, res2.stderr)
            self.assertEqual(custom_niri.read_text(encoding="utf-8"), "// user customization\n")

    def test_only_the_shell_blurs_its_panels(self) -> None:
        """A compositor rule would blur whole surfaces and cover window edges."""
        share = ROOT / "usr/share/beonux"
        niri = (share / "niri/config.kdl").read_text(encoding="utf-8")
        rules = re.findall(r"^layer-rule \{\n(.*?)^\}", niri, re.DOTALL | re.MULTILINE)
        self.assertTrue(rules)
        self.assertEqual([rule for rule in rules if "blur true" in rule], [])
        settings = json.loads((share / "dms/settings.json").read_text(encoding="utf-8"))
        self.assertIs(settings["blurEnabled"], True)

    def test_the_dock_is_one_of_the_sizes_on_the_page(self) -> None:
        """Any other size shows as "Other"."""
        settings = json.loads((ROOT / "usr/share/beonux/dms/settings.json").read_text(encoding="utf-8"))
        page = (ROOT / "src/core/src/cards/dock.rs").read_text(encoding="utf-8")
        sizes = re.search(r"const SIZES: Choices = &\[(.*?)\];", page, re.DOTALL)
        self.assertIsNotNone(sizes)
        self.assertIn(str(settings["dockConfigs"][0]["iconSize"]), re.findall(r'\("(\d+)"', sizes[1]))

    def test_beonux_sans_is_the_default_font(self) -> None:
        """The shell, GTK, the tokens and fontconfig agree on one face."""
        share = ROOT / "usr/share/beonux"
        settings = json.loads((share / "dms/settings.json").read_text(encoding="utf-8"))
        tokens = json.loads((share / "theme/tokens.json").read_text(encoding="utf-8"))["typography"]
        gtk = (share / "theme/gtk-4.0/settings.ini").read_text(encoding="utf-8")
        fonts = (ROOT / "etc/fonts/conf.d/60-beonux.conf").read_text(encoding="utf-8")
        for name in (settings["displayFontFamily"], tokens["display"]):
            self.assertEqual(name, "Beonux Display")
        for name in (settings["fontFamily"], tokens["ui_sans"]):
            self.assertEqual(name, "Beonux Sans")
        self.assertIn("gtk-font-name=Beonux Sans ", gtk)
        kitty = (share / "kitty/kitty.conf").read_text(encoding="utf-8")
        self.assertRegex(kitty, r"(?m)^font_family +Beonux Sans Mono$")
        self.assertRegex(fonts, r"<family>monospace</family>\s*<prefer>\s*<family>Beonux Sans Mono</family>")
        for name in (settings["monoFontFamily"], tokens["mono"]):
            self.assertEqual(name, "Beonux Sans Mono")
        self.assertRegex(fonts, r"<family>sans-serif</family>\s*<prefer>\s*<family>Beonux Sans</family>")

    def test_search_fts5_and_aiignore(self) -> None:
        """Function `test_search_fts5_and_aiignore`."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "home"
            cfg = Path(tmp) / "config"
            data = Path(tmp) / "data"
            root.mkdir()
            (root / "notes.md").write_text("Beonux immutable EROFS guide", encoding="utf-8")
            (root / "secret.key").write_text("Beonux private key material", encoding="utf-8")
            (root / "private_dir").mkdir()
            (root / "private_dir" / "plan.md").write_text("Beonux hidden draft", encoding="utf-8")
            (root / ".aiignore").write_text("private_dir/\n", encoding="utf-8")

            env = {
                **os.environ,
                "HOME": str(root),
                "XDG_CONFIG_HOME": str(cfg),
                "XDG_DATA_HOME": str(data),
            }
            res = subprocess.run(
                [
                    "python3",
                    str(ROOT / "usr/bin/beonux-search"),
                    "Beonux",
                    "--scope",
                    "files",
                    "--root",
                    str(root),
                    "--reindex",
                    "--json",
                ],
                env=env,
                capture_output=True,
                text=True,
                check=True,
            )
            payload = json.loads(res.stdout)
            titles = [item["title"] for item in payload["results"]]
            self.assertIn("notes.md", titles)
            self.assertNotIn("secret.key", titles)
            self.assertNotIn("plan.md", titles)
            self.assertTrue((data / "beonux/search.db").exists())

    def test_settings_validator_passes(self) -> None:
        """Function `test_settings_validator_passes`."""
        res = subprocess.run(
            ["python3", str(ROOT / "scripts/check-settings.py")],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
            check=True,
        )
        self.assertIn("[check-settings] OK:", res.stdout)


if __name__ == "__main__":
    unittest.main()
