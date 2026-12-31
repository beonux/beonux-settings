#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Check that every file names the version that Cargo.toml names.

Looked at are README.md, CITATION.cff, CHANGELOG.md, the manual pages and the
packages in `pkg/`, as far as a repository has them. Without a Cargo.toml the
first version in CHANGELOG.md counts.

    scripts/check_versions.py            compare them
    scripts/check_versions.py --print    print the version, for other scripts

`--readme TEXT` is for a README that names its version in a sentence and not in
the badge: `{}` stands for the version. An empty TEXT leaves the README out.
"""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NUMBER = r"(\d+\.\d+\.\d+)"
CHANGES = rf"^## \[?v?{NUMBER}"
PLACES = {
    "CITATION.cff": rf"^version: \"?{NUMBER}",
    "man/*.[1-8]": rf"^\.TH \S+ \d \S+ \"[^\"]*?{NUMBER}\"",
    "pkg/arch/PKGBUILD": rf"^pkgver={NUMBER}$",
    "pkg/debian/changelog": rf"^\S+ \({NUMBER}-",
}


def version_of_cargo() -> str:
    """The version of the package, or that of the workspace."""
    file = ROOT / "Cargo.toml"
    if not file.is_file():
        return re.search(CHANGES, (ROOT / "CHANGELOG.md").read_text(encoding="utf-8"), re.M)[1]
    cargo = tomllib.loads(file.read_text(encoding="utf-8"))
    version = cargo.get("package", {}).get("version")
    return version if isinstance(version, str) else cargo["workspace"]["package"]["version"]


def fault_in(path: Path, pattern: str, version: str) -> list[str]:
    """What a file says that is not so."""
    found = re.search(pattern, path.read_text(encoding="utf-8"), re.M)
    name = path.relative_to(ROOT)
    if not found:
        return [f"{name} names no version"]
    return [] if found[1] == version else [f"{name} names {found[1]}, and Cargo.toml {version}"]


def main() -> int:
    """Compare each file with the version, and say what differs."""
    parser = argparse.ArgumentParser(description="Check that every file names the same version.")
    parser.add_argument("--print", action="store_true", help="print the version only")
    parser.add_argument("--readme", default="badge/source-v{}-", metavar="TEXT")
    chosen = parser.parse_args()
    version = version_of_cargo()
    if chosen.print:
        print(version)
        return 0
    readme = re.escape(chosen.readme).replace(r"\{\}", NUMBER)
    places = [(ROOT / "README.md", readme)] if chosen.readme else []
    places += [(path, pattern) for name, pattern in PLACES.items() for path in sorted(ROOT.glob(name))]
    faults = [fault for path, pattern in places for fault in fault_in(path, pattern, version)]
    changes = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    first = re.search(CHANGES, changes, re.M)
    if "## [Unreleased]" not in changes and first and first[1] != version:
        faults.append(f"CHANGELOG.md begins with {first[1]}, and Cargo.toml says {version}")
    print("\n".join(faults) if faults else f"versions: {len(places) + 1} files name {version}")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
