#!/usr/bin/env python3
"""Hold the third-party Rust packages to dependency-baseline.json.

The count may only go down: more packages than the baseline fails, and so does
fewer, until the baseline records the improvement. The core never has any.
"""

from __future__ import annotations

import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CORE = "beonux-settings-core"
OURS = "git+https://github.com/beonux/"


def third_party(lock: dict) -> list[str]:
    """Return the names of the packages that other people write. Our own come from a repository of Beonux, by commit."""
    return sorted(p["name"] for p in lock["package"] if not p.get("source", OURS).startswith(OURS))


def faults(lock: dict, allowed: int) -> list[str]:
    """Compare a lockfile with the baseline and return what is wrong."""
    out = []
    count = len(third_party(lock))
    if count > allowed:
        out.append(f"{count} packages, baseline {allowed}: a new one needs approval by name")
    if count < allowed:
        out.append(f"{count} packages, baseline {allowed}: lower the baseline to {count}")
    core = next(p for p in lock["package"] if p["name"] == CORE)
    if core.get("dependencies"):
        out.append(f"{CORE} must have no dependency, and has {core['dependencies']}")
    return out


def main() -> int:
    """Check the committed lockfile."""
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    allowed = json.loads((ROOT / "dependency-baseline.json").read_text(encoding="utf-8"))["rust"]
    wrong = faults(lock, allowed)
    for fault in wrong:
        print(f"[check-deps] ERROR: {fault}", file=sys.stderr)
    if not wrong:
        print(f"[check-deps] OK: {allowed} third-party packages, none in the core.")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
