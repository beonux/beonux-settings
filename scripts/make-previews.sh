#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Draw the small pictures of the Wallpaper page (ImageMagick): the dark picture on the left, the light one on the right.
# Usage: scripts/make-previews.sh <jpeg folder of beonux-wallpapers> <wallpapers folder of beonux-core>
set -euo pipefail
photos=${1:?the jpeg folder of beonux-wallpapers}
own=${2:?the wallpapers folder of beonux-core}
to="$(cd "$(dirname "$0")/.." && pwd)/src/app/src/previews"
# Twice the size on the page, 144 by 89, for screens with small points.
draw() {
    magick "$1" -resize '288x178^' -gravity center -extent 288x178 +gravity \
        \( "$2" -resize '288x178^' -gravity center -extent 288x178 +gravity -crop 144x178+144+0 +repage \) \
        -geometry +144+0 -composite -strip -quality 88 "$to/$3.jpg"
}
for name in balloon peak peacock gold boat jetty; do draw "$photos/$name-dark.jpg" "$photos/$name-light.jpg" "$name"; done
draw "$own/beonux-dark.png" "$own/beonux-light.png" beonux
