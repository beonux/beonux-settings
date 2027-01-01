#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Runs a command on a screen that nobody sees: that of mutter, without a monitor.
set -euo pipefail

# Services of the desktop can start on the bus. One mounts a folder here and ends without taking it away,
# others leave folders that nobody may write to. Nothing outside of this file system is touched.
clean_up() {
  fusermount3 -u -- "$BEONUX_HIDDEN/doc" 2>/dev/null || true
  find "$BEONUX_HIDDEN" -xdev -type d ! -perm -u+w -exec chmod u+w -- {} + 2>/dev/null || true
  rm -rf --one-file-system -- "$BEONUX_HIDDEN"
}

if [[ -z "${BEONUX_HIDDEN:-}" ]]; then
  # A bus of its own, which ends with it.
  BEONUX_HIDDEN="$(mktemp -d)"
  trap clean_up EXIT
  # Nothing may be mounted in a folder that is deleted at the end.
  export BEONUX_HIDDEN GVFS_DISABLE_FUSE=1 GIO_USE_VFS=local GSETTINGS_BACKEND=memory GTK_A11Y=none
  export XDG_RUNTIME_DIR="$BEONUX_HIDDEN"
  # The style that a person has chosen for GTK has no say in a test.
  export XDG_CONFIG_HOME="$BEONUX_HIDDEN/config"
  # No window of a person comes back here, and none of a test comes back to a person.
  # mise, if it runs our Python, still finds its own.
  export MISE_STATE_DIR="${MISE_STATE_DIR:-${XDG_STATE_HOME:-$HOME/.local/state}/mise}"
  export XDG_STATE_HOME="$BEONUX_HIDDEN/state"
  # A cache for compilers starts with the first build and outlives it. It must not live in our folder.
  command -v sccache >/dev/null && sccache --start-server >/dev/null 2>&1 || true
  # What the command leaves in its folder for a while is gone at the end, also when it fails.
  export TMPDIR="$BEONUX_HIDDEN/tmp"
  mkdir -- "$TMPDIR"
  dbus-run-session -- "${BASH_SOURCE[0]}" "$@"
  exit
fi

name="beonux-hidden"
mutter --headless --no-x11 --virtual-monitor "${BEONUX_SCREEN:-1280x800}" --wayland-display "$name" \
  >"$BEONUX_HIDDEN/log" 2>&1 &
screen=$!
trap 'kill "$screen" 2>/dev/null || true; wait "$screen" 2>/dev/null || true' EXIT
for _ in {1..400}; do
  [[ -S "$BEONUX_HIDDEN/$name" ]] && break
  sleep 0.1
done
if [[ ! -S "$BEONUX_HIDDEN/$name" ]]; then
  cat "$BEONUX_HIDDEN/log" >&2
  exit 1
fi
WAYLAND_DISPLAY="$name" GDK_BACKEND=wayland "$@"
