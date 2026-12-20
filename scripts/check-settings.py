# SPDX-License-Identifier: MIT
"""Validate all system, kernel, desktop, and AI settings in beonux-settings."""

from __future__ import annotations

import configparser
import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def fail(msg: str) -> None:
    """Function `fail`."""
    print(f"[check-settings] ERROR: {msg}", file=sys.stderr)
    raise SystemExit(1)


def check_json_files() -> int:
    """Function `check_json_files`."""
    files = sorted(ROOT.glob("usr/**/*.json"))
    if not files:
        fail("No JSON files found under usr/")
    for path in files:
        try:
            json.loads(path.read_text(encoding="utf-8"))
        except Exception as exc:
            fail(f"Invalid JSON in {path.relative_to(ROOT)}: {exc}")
    return len(files)


def check_toml_files() -> int:
    """Function `check_toml_files`."""
    files = sorted(list(ROOT.glob("etc/**/*.toml")) + list(ROOT.glob("usr/**/*.toml")))
    if not files:
        fail("No TOML files found")
    for path in files:
        try:
            tomllib.loads(path.read_text(encoding="utf-8"))
        except Exception as exc:
            fail(f"Invalid TOML in {path.relative_to(ROOT)}: {exc}")
    return len(files)


def check_sysctl() -> int:
    """Function `check_sysctl`."""
    files = sorted((ROOT / "usr/lib/sysctl.d").glob("*.conf"))
    if not files:
        fail("No sysctl.d files found")
    seen: dict[str, Path] = {}
    key_re = re.compile(r"^[a-z0-9_.-]+$")
    for path in files:
        for lineno, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            line = raw.strip()
            if not line or line.startswith("#") or line.startswith(";"):
                continue
            if "=" not in line:
                fail(f"{path.relative_to(ROOT)}:{lineno}: missing '=' in sysctl entry")
            key, val = (part.strip() for part in line.split("=", 1))
            if not key_re.match(key) or not val:
                fail(f"{path.relative_to(ROOT)}:{lineno}: malformed sysctl '{line}'")
            if key in seen:
                fail(
                    f"Duplicate sysctl key '{key}' in {path.relative_to(ROOT)} "
                    f"(already defined in {seen[key].relative_to(ROOT)})"
                )
            seen[key] = path
    required_keys = {
        "kernel.kptr_restrict",
        "kernel.yama.ptrace_scope",
        "net.ipv4.tcp_syncookies",
        "vm.max_map_count",
        "vm.swappiness",
        "net.core.default_qdisc",
        "net.ipv4.tcp_congestion_control",
    }
    missing = required_keys - set(seen)
    if missing:
        fail(f"Missing required sysctl keys: {sorted(missing)}")
    return len(seen)


def check_desktop_files() -> int:
    """Function `check_desktop_files`."""
    files = sorted((ROOT / "usr/share/applications").glob("*.desktop"))
    if not files:
        fail("No .desktop files found")
    for path in files:
        parser = configparser.ConfigParser(interpolation=None)
        parser.read(path, encoding="utf-8")
        if "Desktop Entry" not in parser:
            fail(f"{path.relative_to(ROOT)}: missing [Desktop Entry]")
        entry = parser["Desktop Entry"]
        for field in ("Type", "Name", "Exec"):
            if not entry.get(field, "").strip():
                fail(f"{path.relative_to(ROOT)}: missing required field '{field}'")
    return len(files)


def check_systemd_units() -> int:
    """Function `check_systemd_units`."""
    patterns = [
        "usr/lib/systemd/system/*.service",
        "usr/lib/systemd/user/*.service",
        "usr/lib/systemd/user/*.d/*.conf",
        "usr/lib/systemd/*.conf",
        "usr/lib/systemd/*.d/*.conf",
        "etc/systemd/system/*.d/*.conf",
        "etc/systemd/network/*.network",
        "etc/systemd/resolved.conf.d/*.conf",
    ]
    files = sorted({p for pat in patterns for p in ROOT.glob(pat)})
    if not files:
        fail("No systemd unit or config files found")
    for path in files:
        parser = configparser.ConfigParser(interpolation=None, strict=False)
        try:
            parser.read(path, encoding="utf-8")
        except Exception as exc:
            fail(f"Invalid systemd INI in {path.relative_to(ROOT)}: {exc}")
        if not parser.sections():
            fail(f"{path.relative_to(ROOT)}: no INI sections found")
    return len(files)


def check_udev_rules() -> int:
    """Function `check_udev_rules`."""
    files = sorted((ROOT / "usr/lib/udev/rules.d").glob("*.rules"))
    if not files:
        fail("No udev rules found")
    for path in files:
        active = [
            line.strip()
            for line in path.read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.strip().startswith("#")
        ]
        if not active:
            fail(f"{path.relative_to(ROOT)}: empty udev rules file")
        for line in active:
            if "=" not in line:
                fail(f"{path.relative_to(ROOT)}: malformed udev rule '{line}'")
    return len(files)


def check_tmpfiles_and_modprobe() -> int:
    """Function `check_tmpfiles_and_modprobe`."""
    count = 0
    for path in sorted((ROOT / "usr/lib/tmpfiles.d").glob("*.conf")):
        for lineno, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            line = raw.strip()
            if not line or line.startswith("#"):
                continue
            parts = line.split()
            if len(parts) < 2 or parts[0] not in {"d", "D", "f", "F", "w", "w+", "C", "L", "L+"}:
                fail(f"{path.relative_to(ROOT)}:{lineno}: invalid tmpfiles rule '{line}'")
            count += 1
    for path in sorted((ROOT / "usr/lib/modprobe.d").glob("*.conf")):
        for lineno, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            line = raw.strip()
            if not line or line.startswith("#"):
                continue
            parts = line.split()
            if len(parts) < 2 or parts[0] not in {"blacklist", "options", "install", "alias", "softdep"}:
                fail(f"{path.relative_to(ROOT)}:{lineno}: invalid modprobe directive '{line}'")
            count += 1
    return count


def check_security_policies() -> None:
    """Function `check_security_policies`."""
    nft = (ROOT / "etc/nftables.conf").read_text(encoding="utf-8")
    if "policy drop;" not in nft:
        fail("etc/nftables.conf must enforce default-deny 'policy drop;'")
    pqc = (ROOT / "etc/ssh/ssh_config.d/10-beonux-pqc.conf").read_text(encoding="utf-8")
    if "mlkem768x25519-sha256" not in pqc:
        fail("etc/ssh/ssh_config.d/10-beonux-pqc.conf must prefer mlkem768x25519-sha256")
    ai_svc = (ROOT / "usr/lib/systemd/user/beonux-ai.service").read_text(encoding="utf-8")
    if "--host 127.0.0.1" not in ai_svc:
        fail("beonux-ai.service must bind strictly to 127.0.0.1")
    preset = (ROOT / "usr/lib/systemd/system-preset/10-beonux.preset").read_text(encoding="utf-8")
    if "disable sshd.service" not in preset or "enable nftables.service" not in preset:
        fail("10-beonux.preset must disable sshd.service and enable nftables.service")


def main() -> int:
    """Function `main`."""
    n_json = check_json_files()
    n_toml = check_toml_files()
    n_sysctl = check_sysctl()
    n_desktop = check_desktop_files()
    n_systemd = check_systemd_units()
    n_udev = check_udev_rules()
    n_misc = check_tmpfiles_and_modprobe()
    check_security_policies()
    print(
        f"[check-settings] OK: {n_json} JSON, {n_toml} TOML, {n_sysctl} sysctl keys, "
        f"{n_desktop} desktop entries, {n_systemd} systemd configs, {n_udev} udev rule files, "
        f"{n_misc} tmpfiles/modprobe directives."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
