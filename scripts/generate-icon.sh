#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="$ROOT/assets/icons/app-icon.svg"
OUT="$ROOT/assets/AppIcon.icns"

if ! command -v magick >/dev/null 2>&1; then
	echo "error: 'magick' (ImageMagick) is required to rasterize the SVG" >&2
	echo "  install it with: brew install imagemagick" >&2
	exit 1
fi

# ImageMagick rasterizes the SVG at its intrinsic size for a density of 96,
# so rendering at density (size * 96 / intrinsic) yields the exact target size.
INTRINSIC="$(magick -density 96 "$SRC" -format "%w" info:)"
density_for() { awk "BEGIN { printf \"%.2f\", $1 * 96 / $INTRINSIC }"; }

WORK="$(mktemp -d)"
ICONSET="$WORK/AppIcon.iconset"
mkdir -p "$ICONSET"

for size in 16 32 64 128 256 512 1024; do
	magick -background none -density "$(density_for "$size")" "$SRC" "$ICONSET/base-$size.png"
done

cp "$ICONSET/base-16.png"   "$ICONSET/icon_16x16.png"
cp "$ICONSET/base-32.png"   "$ICONSET/icon_16x16@2x.png"
cp "$ICONSET/base-32.png"   "$ICONSET/icon_32x32.png"
cp "$ICONSET/base-64.png"   "$ICONSET/icon_32x32@2x.png"
cp "$ICONSET/base-128.png"  "$ICONSET/icon_128x128.png"
cp "$ICONSET/base-256.png"  "$ICONSET/icon_128x128@2x.png"
cp "$ICONSET/base-256.png"  "$ICONSET/icon_256x256.png"
cp "$ICONSET/base-512.png"  "$ICONSET/icon_256x256@2x.png"
cp "$ICONSET/base-512.png"  "$ICONSET/icon_512x512.png"
cp "$ICONSET/base-1024.png" "$ICONSET/icon_512x512@2x.png"

iconutil -c icns -o "$OUT" "$ICONSET"
rm -rf "$WORK"

echo "Generated $OUT"
