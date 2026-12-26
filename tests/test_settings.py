# SPDX-License-Identifier: MIT
"""Unit and integration tests for beonux-settings."""

from __future__ import annotations

import hashlib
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
            ]
            for path in expected:
                self.assertTrue(path.exists(), f"Missing seeded path: {path}")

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

    def test_beonux_sans_is_the_default_font(self) -> None:
        """The shell, GTK, the tokens and fontconfig agree on one face."""
        share = ROOT / "usr/share/beonux"
        settings = json.loads((share / "dms/settings.json").read_text(encoding="utf-8"))
        tokens = json.loads((share / "theme/tokens.json").read_text(encoding="utf-8"))["typography"]
        gtk = (share / "theme/gtk-4.0/settings.ini").read_text(encoding="utf-8")
        fonts = (ROOT / "etc/fonts/conf.d/60-beonux.conf").read_text(encoding="utf-8")
        for name in (settings["fontFamily"], settings["displayFontFamily"], tokens["ui_sans"], tokens["display"]):
            self.assertEqual(name, "Beonux Sans")
        self.assertIn("gtk-font-name=Beonux Sans ", gtk)
        kitty = (share / "kitty/kitty.conf").read_text(encoding="utf-8")
        self.assertRegex(kitty, r"(?m)^font_family +Beonux Sans Mono$")
        self.assertRegex(fonts, r"<family>monospace</family>\s*<prefer>\s*<family>Beonux Sans Mono</family>")
        for name in (settings["monoFontFamily"], tokens["mono"]):
            self.assertEqual(name, "Beonux Sans Mono")
        self.assertRegex(fonts, r"<family>sans-serif</family>\s*<prefer>\s*<family>Beonux Sans</family>")

    def test_create_account_helpers(self) -> None:
        """Function `test_create_account_helpers`."""
        script = str(ROOT / "usr/libexec/beonux-create-account")
        cmd = (
            f'source "{script}"; '
            'echo "$(derive_account_name "Élodie Moreau")"; '
            'valid_account_name "elodie" && echo OK; '
            'valid_account_name "9invalid" || echo REJECT'
        )
        res = subprocess.run(["bash", "-c", cmd], capture_output=True, text=True, check=True)
        lines = [line.strip() for line in res.stdout.splitlines() if line.strip()]
        self.assertEqual(lines, ["elodie", "OK", "REJECT"])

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

    def test_assist_ask_suggest_policy(self) -> None:
        """Function `test_assist_ask_suggest_policy`."""
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp) / "home"
            cfg = Path(tmp) / "config"
            data = Path(tmp) / "data"
            home.mkdir()
            env = {
                **os.environ,
                "HOME": str(home),
                "XDG_CONFIG_HOME": str(cfg),
                "XDG_DATA_HOME": str(data),
            }

            # Policy update
            pol = subprocess.run(
                [
                    "python3",
                    str(ROOT / "usr/bin/beonux-assist"),
                    "policy",
                    "--allow-read",
                    "false",
                    "--exclude",
                    "~/Private",
                ],
                env=env,
                capture_output=True,
                text=True,
                check=True,
            )
            pdata = json.loads(pol.stdout)
            self.assertFalse(pdata["allow_file_read"])
            self.assertIn("~/Private", pdata["excluded_paths"])

            # Suggest
            sug = subprocess.run(
                ["python3", str(ROOT / "usr/bin/beonux-assist"), "suggest", "distrobox", "--json"],
                env=env,
                capture_output=True,
                text=True,
                check=True,
            )
            sdata = json.loads(sug.stdout)
            self.assertTrue(any("distrobox" in item["command"] for item in sdata["suggestions"]))

            # Ask offline KB
            ask = subprocess.run(
                ["python3", str(ROOT / "usr/bin/beonux-assist"), "ask", "verity", "--json"],
                env=env,
                capture_output=True,
                text=True,
                check=True,
            )
            adata = json.loads(ask.stdout)
            self.assertIn("dm-verity", adata["answer"])
            self.assertEqual(adata["related"], [])

    def test_assist_setup_verifies_sha256(self) -> None:
        """Function `test_assist_setup_verifies_sha256`."""
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            home = tmp_path / "home"
            data = tmp_path / "data"
            home.mkdir()
            sample = tmp_path / "sample.gguf"
            sample.write_bytes(b"GGUF-beonux-test-payload")
            good_sha = hashlib.sha256(sample.read_bytes()).hexdigest()
            bad_sha = "0" * 64

            env = {
                **os.environ,
                "HOME": str(home),
                "XDG_DATA_HOME": str(data),
            }

            # Never enable a real user service from a fixture download.
            manager = tmp_path / "systemctl"
            manager.write_text('#!/bin/sh\necho "$@" >> "$HOME/activation"\n')
            manager.chmod(0o755)
            env["PATH"] = str(tmp_path) + os.pathsep + os.environ["PATH"]

            # Bad SHA-256 must fail and leave no partial/target file behind
            bad = subprocess.run(
                [
                    "python3",
                    str(ROOT / "usr/bin/beonux-assist"),
                    "setup",
                    "--url",
                    sample.as_uri(),
                    "--sha256",
                    bad_sha,
                ],
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(bad.returncode, 0)
            self.assertFalse((data / "beonux/models/default.gguf").exists())

            self.assertFalse((home / "activation").exists())

            # Good SHA-256 succeeds and installs default.gguf
            good = subprocess.run(
                [
                    "python3",
                    str(ROOT / "usr/bin/beonux-assist"),
                    "setup",
                    "--url",
                    sample.as_uri(),
                    "--sha256",
                    good_sha,
                ],
                env=env,
                capture_output=True,
                text=True,
                check=True,
            )
            self.assertIn("SHA-256 verified", good.stdout)
            self.assertEqual(
                (home / "activation").read_text().splitlines(),
                ["--user enable --now beonux-ai.service"],
            )
            self.assertEqual(
                (data / "beonux/models/default.gguf").read_bytes(),
                b"GGUF-beonux-test-payload",
            )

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
