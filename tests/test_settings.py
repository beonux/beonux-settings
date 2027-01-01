# SPDX-License-Identifier: MIT
"""What System Settings brings to the system, and what its pages expect of the image."""

import json
import os
import re
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CORE = Path(os.environ.get("BEONUX_CORE", ROOT.parent / "beonux-core"))


class SettingsTests(unittest.TestCase):
    """The entry in the launcher, the question for a password, and the Dock."""

    def test_the_app_does_not_stand_before_its_own_pages(self):
        """The launcher finds the pages itself. With their names as keywords the app came first, and opened on another page."""
        entry = (ROOT / "usr/share/applications/org.beonux.Settings.desktop").read_text(encoding="utf-8")
        said = dict(line.split("=", 1) for line in entry.splitlines() if "=" in line)
        self.assertEqual({key: said[key] for key in said if key.startswith("Keywords")},
                         {"Keywords": "Settings;", "Keywords[fr]": "Réglages;Paramètres;"})
        self.assertEqual([key for key in ("Type", "Name", "Exec") if not said.get(key)], [])

    def test_only_an_administrator_changes_the_system(self):
        """Nobody does from another computer. Here a VPN that is there already goes on without a password, and
        a person switches it off and changes their own security keys with their own. An answer for the people or the version counts
        once: kept for some minutes, one for a guest would also do for a new administrator."""
        policy = ET.parse(ROOT / "usr/share/polkit-1/actions/org.beonux.settings.policy")
        actions = policy.findall("action")
        self.assertTrue(actions)
        other = {}
        for action in actions:
            answers = {answer.tag: answer.text for answer in action.find("defaults")}
            self.assertEqual((answers["allow_any"], answers["allow_inactive"]), ("no", "no"), action.get("id"))
            if answers["allow_active"] != "auth_admin_keep":
                other[action.get("id").rpartition(".")[2]] = answers["allow_active"]
        self.assertEqual(other, {"vpn-switch": "yes", "vpn-off": "auth_self", "security-key": "auth_self", "people": "auth_admin",
                                 "administrator": "auth_admin", "people-remove": "auth_admin", "version": "auth_admin"})

    def test_the_proofs_are_about_these_actions(self):
        """An action that is new here has to be in the rule that is proven."""
        policy = ET.parse(ROOT / "usr/share/polkit-1/actions/org.beonux.settings.policy")
        names = {action.get("id").rpartition(".")[2] for action in policy.findall("action")}
        proof = (ROOT / "proofs/BeonuxSettingsProofs/Permission.lean").read_text(encoding="utf-8")
        listed = re.findall(r"^  \| (\w+)$", proof.partition("inductive Action where")[2].partition("deriving")[0], re.MULTILINE)
        self.assertEqual({re.sub("[A-Z]", lambda capital: "-" + capital[0].lower(), name) for name in listed}, names)

    def test_the_dock_is_one_of_the_sizes_on_the_page(self):
        """Any other size shows as "Other"."""
        settings = json.loads((CORE / "mkosi.extra/usr/share/beonux/dms/settings.json").read_text(encoding="utf-8"))
        page = (ROOT / "src/core/src/cards/dock.rs").read_text(encoding="utf-8")
        sizes = re.search(r"const SIZES: Choices = &\[(.*?)\];", page, re.DOTALL)
        self.assertIsNotNone(sizes)
        self.assertIn(str(settings["dockConfigs"][0]["iconSize"]), re.findall(r'\("(\d+)"', sizes[1]))


if __name__ == "__main__":
    unittest.main()
