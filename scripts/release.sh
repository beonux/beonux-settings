#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0

# Write the files of a release into dist/. It sends nothing anywhere: release.yml does that,
# and only for a signed tag.
#
#   scripts/release.sh NAME source     the source, and the crates it needs without a network
#   scripts/release.sh NAME program    what `make install` puts on a computer, for this processor
#   scripts/release.sh NAME sums       the checksums, and the package recipe with the right one
#   scripts/release.sh NAME notes      prints the text beside the files; behind it the file with what
#                                      GitHub says about the merged changes, or nothing for a trial
#
# The same commit gives the same archives: names, owners and times in them are fixed.
set -euo pipefail

name=$1 part=$2
cd "$(dirname "$0")/.."
version=$(python3 -I scripts/check_versions.py --print)
SOURCE_DATE_EPOCH=$(git log -1 --format=%ct)
export SOURCE_DATE_EPOCH
mkdir -p dist

pack() { # ARCHIVE FOLDER ENTRY
    tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$SOURCE_DATE_EPOCH" \
        -C "$2" -cf - "$3" | gzip -n -9 > "dist/$1"
}

case $part in
source)
    git archive --format=tar --prefix="$name-$version/" HEAD | gzip -n -9 > "dist/$name-$version.tar.gz"
    python3 -I scripts/sbom.py > "dist/$name-$version.spdx.json"
    python3 -I scripts/cyclonedx.py "$name" "$version" < "dist/$name-$version.spdx.json" > "dist/$name-$version.cdx.json"
    if grep -q '^source = ' Cargo.lock; then
        work=$(mktemp -d)
        trap 'rm -rf "$work"' EXIT
        mkdir -p "$work/$name-$version/.cargo"
        # The folder unpacks over the source, and tells Cargo where to look. What the source tells
        # Cargo already comes first, so that nothing is lost.
        {
            if [ -f .cargo/config.toml ]; then cat .cargo/config.toml && echo; fi
            cargo vendor --locked --versioned-dirs "$work/$name-$version/vendor" 2> /dev/null |
                sed 's|^directory = .*|directory = "vendor"|'
        } > "$work/$name-$version/.cargo/config.toml"
        grep -q '^directory = "vendor"$' "$work/$name-$version/.cargo/config.toml"
        pack "$name-$version-crates.tar.gz" "$work" "$name-$version"
    fi
    ;;
program)
    stage=$(mktemp -d)
    trap 'rm -rf "$stage"' EXIT
    system=$(uname -m)-linux
    # What the program says of its source does not name the folders of the computer that builds.
    export RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/$name --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/usr/src/cargo"
    make --no-print-directory build
    make --no-print-directory install PREFIX=/usr DESTDIR="$stage/$name-$version-$system"
    # Most crates ask that their licence goes along with the program.
    python3 -I scripts/crate_licences.py > "$stage/$name-$version-$system/usr/share/licenses/$name/crates.txt"
    if grep -rlaF -e "$PWD" -e "$HOME/" "$stage"; then
        echo "release.sh: these files name a folder of this computer" >&2
        exit 1
    fi
    pack "$name-$version-$system.tar.gz" "$stage" "$name-$version-$system"
    ;;
sums)
    if [ -f pkg/arch/PKGBUILD ]; then
        sums=()
        for archive in "dist/$name-$version.tar.gz" "dist/$name-$version-crates.tar.gz"; do
            [ ! -f "$archive" ] || sums+=("'$(sha256sum "$archive" | cut -d' ' -f1)'")
        done
        sed "s|^sha256sums=.*|sha256sums=(${sums[*]})|" pkg/arch/PKGBUILD > dist/PKGBUILD
    fi
    (cd dist && rm -f SHA256SUMS && sha256sum -- * > SHA256SUMS && sha256sum --quiet -c SHA256SUMS)
    cat dist/SHA256SUMS
    ;;
notes)
    python3 -I scripts/release_notes.py "$name" "$version" "${@:3}"
    ;;
*)
    echo "release.sh: no part called $part" >&2
    exit 2
    ;;
esac
