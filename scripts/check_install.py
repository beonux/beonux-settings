#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Check an installation: exactly the files that belong there, and one place for the helper.

    scripts/check_install.py STAGE PREFIX

The app starts its helper as the administrator, and polkit allows one place
only. Both must name the file that was installed.
"""

import re
import sys
from pathlib import Path

HELPER = "libexec/beonux-settings-helper"
POLICY = "share/polkit-1/actions/org.beonux.settings.policy"
APP = "bin/beonux-system-settings"
WANTED = {
    APP,
    HELPER,
    POLICY,
    "libexec/beonux-share-choice",
    "share/applications/org.beonux.Settings.desktop",
    "share/glib-2.0/schemas/org.beonux.appearance.gschema.xml",
    "share/licenses/beonux-settings/Apache-2.0.txt",
    "share/licenses/beonux-settings/GPL-3.0-or-later.txt",
    "share/licenses/beonux-settings/MIT.txt",
    "share/man/man1/beonux-system-settings.1",
    "share/bash-completion/completions/beonux-system-settings",
    "share/fish/vendor_completions.d/beonux-system-settings.fish",
    "share/zsh/site-functions/_beonux-system-settings",
}


def faults_in(stage: Path, prefix: str) -> list[str]:
    """What is wrong with the files under `stage`."""
    home = stage / prefix.strip("/")
    found = {str(path.relative_to(stage)) for path in stage.rglob("*") if path.is_file()}
    wanted = {f"{prefix.strip('/')}/{name}" for name in WANTED}
    if found != wanted:
        return [f"missing {sorted(wanted - found)}, not expected {sorted(found - wanted)}"]
    helper = f"{prefix.rstrip('/')}/{HELPER}"
    allowed = set(re.findall(r'exec\.path">([^<]*)<', (home / POLICY).read_text(encoding="utf-8")))
    faults = [] if allowed == {helper} else [f"polkit allows {sorted(allowed)}, not {helper}"]
    if helper.encode() not in (home / APP).read_bytes():
        faults.append(f"the app does not know its helper at {helper}")
    return faults


def main() -> int:
    """Check the installation that the command line names."""
    stage, prefix = Path(sys.argv[1]), sys.argv[2]
    faults = faults_in(stage, prefix)
    print("\n".join(faults) if faults else f"installation in {prefix}: {len(WANTED)} files, one place for the helper")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
