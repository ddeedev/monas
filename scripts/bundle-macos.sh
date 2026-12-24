#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP_NAME="Monas"
BUNDLE_ID="com.ddeedev.monas"
VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$ROOT/crates/app/Cargo.toml" | head -n1)"
APP="$ROOT/target/release/$APP_NAME.app"

cargo build --release -p monas

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$ROOT/target/release/monas" "$APP/Contents/MacOS/monas"
sed "s/0\.1\.0/$VERSION/" "$ROOT/scripts/Dev.plist" >"$APP/Contents/Dev.plist"

if [ -f "$ROOT/assets/AppIcon.icns" ]; then
  cp "$ROOT/assets/AppIcon.icns" "$APP/Contents/Resources/AppIcon.icns"
fi

codesign --force --sign - "$APP"
echo "Built $APP"
