#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Print the licence texts of the crates that are inside our programs.

Most licences ask that their text goes along with the program. This names each
crate from outside that is part of a program on this kind of computer, and each
text once, with the crates that bring it. Crates that only build or test are
left out. A crate without a file of its own is named with its licence and its
authors.

    scripts/crate_licences.py [--manifest-path Cargo.toml] > crates.txt

It asks Cargo, and needs no network where the crates are there already.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILE = re.compile(r"(licen[cs]e|copying|copyright|notice|unlicense)", re.IGNORECASE)
LINE = "=" * 78


def metadata(manifest: str) -> dict:
    """What Cargo says of these programs and their crates, for the computer that builds."""
    host = re.search(r"^host: (\S+)$", subprocess.run(["rustc", "-vV"], capture_output=True, text=True, check=True).stdout, re.M)[1]
    call = ["cargo", "metadata", "--locked", "--format-version=1", f"--filter-platform={host}", f"--manifest-path={manifest}"]
    return json.loads(subprocess.run(call, cwd=ROOT, capture_output=True, text=True, check=True).stdout)


def inside(told: dict) -> list[dict]:
    """The crates from outside that are in our programs, by name."""
    nodes = {node["id"]: node["deps"] for node in told["resolve"]["nodes"]}
    waiting, seen = list(told["workspace_members"]), set()
    while waiting:
        crate = waiting.pop()
        if crate not in seen:
            seen.add(crate)
            waiting += [other["pkg"] for other in nodes[crate] if any(kind["kind"] is None for kind in other["dep_kinds"])]
    found = [crate for crate in told["packages"] if crate["id"] in seen and crate["source"]]
    return sorted(found, key=lambda crate: (crate["name"], crate["version"]))


def texts_of(crate: dict) -> list[str]:
    """The licence files that lie beside its Cargo.toml."""
    files = sorted(path for path in Path(crate["manifest_path"]).parent.iterdir() if path.is_file() and FILE.match(path.name))
    return [path.read_text(encoding="utf-8", errors="replace").strip() for path in files]


def title(crate: dict) -> str:
    """Its name, version and licence."""
    return f"{crate['name']} {crate['version']} ({crate['license'] or 'see its text'})"


def document(crates: list[dict]) -> str:
    """The whole text."""
    texts, bare = {}, []
    for crate in crates:
        for text in texts_of(crate):
            # The same licence with other line breaks is the same text.
            texts.setdefault(" ".join(text.split()), (text, []))[1].append(title(crate))
        if not texts_of(crate):
            bare.append(f"{title(crate)}, by {', '.join(re.sub(r' *<.*?>', '', name) for name in crate['authors']) or 'the authors of ' + str(crate['repository'])}")
    parts = [f"These {len(crates)} crates of others are inside the programs. Thank you to everybody who wrote them."]
    parts += ["\n".join(dict.fromkeys(names)) + "\n\n" + text for text, names in texts.values()]
    if bare:
        parts.append("These bring no file with their licence:\n\n" + "\n".join(bare))
    return f"\n\n{LINE}\n\n".join(parts) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Print the licence texts of the crates inside our programs.")
    parser.add_argument("--manifest-path", default="Cargo.toml")
    print(document(inside(metadata(parser.parse_args().manifest_path))), end="")
