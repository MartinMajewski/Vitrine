#!/bin/sh
# Builds dist/Vitrine.app for local testing. Ad-hoc signed unless VITRINE_SIGN_ID is set
# (feature 011 adds Developer ID signing and notarization).
set -eu
cd "$(dirname "$0")/.."
cargo build --release -p vitrine
VERSION=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys;print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"]=="vitrine"))')
BUILD=$(git rev-list --count HEAD)
APP=dist/Vitrine.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/vitrine "$APP/Contents/MacOS/vitrine"
sed -e "s/__VERSION__/$VERSION/" -e "s/__BUILD__/$BUILD/" packaging/macos/Info.plist > "$APP/Contents/Info.plist"
codesign --force --options runtime --timestamp=none --entitlements packaging/macos/entitlements.plist --sign "${VITRINE_SIGN_ID:--}" "$APP"
codesign --verify --strict "$APP"
echo "Built $APP ($VERSION build $BUILD)"
