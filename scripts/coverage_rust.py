#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Fail unless the tests reach every line and every region of these Rust packages.

Use: coverage_rust.py PACKAGE...

A region is a piece of code that runs as a whole, such as one arm of a match or the way out of a `?`. A line can
have several, so a line that ran may still hide one that never did. A region counts as reached when any test program
reaches it. Tests, fuzz targets and other packages are not measured.

Needs the llvm-tools of Rust (rustup component add llvm-tools) and nothing else.
"""

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# The one function that no test runs: it names the real computer, and its words would change that one.
NOT_RUN = ("src/helper/src/main.rs", "4main")
CODE = 0  # The kind of a region that is code. Others are gaps, or files that another file takes in.


def output(*words: str, **more) -> str:
    """What a program answers. When it fails, so does this."""
    return subprocess.run(words, check=True, text=True, stdout=subprocess.PIPE, cwd=ROOT, **more).stdout


def tools() -> Path:
    """The folder of llvm-cov and llvm-profdata that belong to this Rust."""
    host = next(line[6:] for line in output("rustc", "-vV").splitlines() if line.startswith("host: "))
    return Path(output("rustc", "--print", "sysroot").strip()) / "lib/rustlib" / host / "bin"


def folders(packages: list[str]) -> list[str]:
    """Where the code of the packages lies."""
    found = json.loads(output("cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"))["packages"]
    return [f"{Path(one['manifest_path']).parent}/src/" for one in found if one["name"] in packages]


def run_tests(packages: list[str], reports: str) -> list[str]:
    """Run every test, and return the programs that were tested."""
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "coverage"
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), RUSTFLAGS="-Cinstrument-coverage", LLVM_PROFILE_FILE=f"{reports}/%p-%m.profraw")
    asked = [word for package in packages for word in ("-p", package)]
    built = output("cargo", "test", "--locked", "--lib", "--bins", "--tests", *asked, "--no-run", "--message-format", "json", env=env)
    programs = [json.loads(line).get("executable") for line in built.splitlines()]
    subprocess.run(["cargo", "test", "--locked", "--lib", "--bins", "--tests", *asked, "--quiet"], check=True, cwd=ROOT, env=env)
    return [program for program in programs if program]


def measure(programs: list[str], reports: str) -> dict:
    """What llvm-cov knows about each function."""
    data = f"{reports}/all.profdata"
    output(str(tools() / "llvm-profdata"), "merge", "--sparse", *map(str, Path(reports).glob("*.profraw")), "-o", data)
    objects = [word for program in programs for word in ("--object", program)][1:]
    return json.loads(output(str(tools() / "llvm-cov"), "export", *objects, "--instr-profile", data))["data"][0]


def regions(data: dict, inside: list[str]) -> dict[tuple, int]:
    """How often each region ran, by its file and place, over all programs."""
    found: dict[tuple, int] = {}
    for function in data["functions"]:
        if function["filenames"][0].endswith(NOT_RUN[0]) and function["name"].endswith(NOT_RUN[1]):
            continue
        for line, column, end, end_column, count, file, _, kind, *_ in function["regions"]:
            name = function["filenames"][file]
            if kind == CODE and name.startswith(tuple(inside)) and "/tests" not in name:
                place = (name, line, column, end, end_column)
                found[place] = found.get(place, 0) + count
    return found


def report(found: dict[tuple, int]) -> bool:
    """Name each region that never ran. True when there is none, and there were some to run."""
    missed = sorted(place for place, count in found.items() if not count)
    for name, line, column, end, end_column in missed:
        print(f"[coverage] {os.path.relpath(name, ROOT)}:{line}:{column} to {end}:{end_column} never runs")
    share = 100 * (len(found) - len(missed)) / max(len(found), 1)
    print(f"[coverage] {share:.2f}% of {len(found)} regions of Rust code, 100% needed")
    return bool(found) and not missed


def main() -> int:
    """Measure the packages that are named. Every line belongs to a region, so all regions are all lines."""
    packages = sys.argv[1:]
    with tempfile.TemporaryDirectory() as reports:
        data = measure(run_tests(packages, reports), reports)
    return 0 if report(regions(data, folders(packages))) else 1


if __name__ == "__main__":
    sys.exit(main())
