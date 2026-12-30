#!/usr/bin/env python3
"""The dependency limit refuses what it should."""

from __future__ import annotations

import importlib.util
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("check_deps", ROOT / "scripts/check-deps.py")
check_deps = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check_deps)


def lock(*others: str, core: list[str] | None = None) -> dict:
    """Make a lockfile with our core and some packages from elsewhere."""
    ours = {"name": check_deps.CORE, "dependencies": core or []}
    return {"package": [ours, *({"name": name, "source": "registry"} for name in others)]}


class TestDependencies(unittest.TestCase):
    """More, fewer, or any in the core: each is refused."""

    def test_our_own_libraries_are_not_counted(self):
        """They come from a repository of Beonux. The same address of somebody else counts."""
        own = {"name": "look", "source": "git+https://github.com/beonux/beonux-common?rev=1#1"}
        other = {"name": "look", "source": "git+https://github.com/beonux-fake/beonux-common?rev=1#1"}
        self.assertEqual(check_deps.third_party({"package": [own, other, {"name": "here"}]}), ["look"])

    def test_the_same_number_passes(self):
        """Nothing changed."""
        self.assertEqual(check_deps.faults(lock("a", "b"), 2), [])

    def test_more_and_fewer_are_refused(self):
        """The baseline always says the real number."""
        self.assertIn("approval", check_deps.faults(lock("a", "b"), 1)[0])
        self.assertIn("lower", check_deps.faults(lock("a"), 2)[0])

    def test_the_core_stays_free_of_dependencies(self):
        """The part that is proved depends on nothing."""
        self.assertIn("no dependency", check_deps.faults(lock("a", core=["a"]), 1)[0])


if __name__ == "__main__":
    unittest.main()
