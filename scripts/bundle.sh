#!/bin/sh
# Builds dist/Vitrine.app; `--dmg` also builds dist/Vitrine.dmg.
#   VITRINE_SIGN_ID        Developer ID Application identity (default: ad-hoc signing)
#   VITRINE_NOTARY_PROFILE notarytool keychain profile (xcrun notarytool store-credentials);
#                          with a Developer ID, notarizes and staples the app and the DMG
set -eu
cd "$(dirname "$0")/.."
DMG=false
[ "${1:-}" = "--dmg" ] && DMG=true
SIGN_ID="${VITRINE_SIGN_ID:--}"

cargo build --release -p vitrine
VERSION=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys;print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"]=="vitrine"))')
BUILD=$(git rev-list --count HEAD)
APP=dist/Vitrine.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/vitrine "$APP/Contents/MacOS/vitrine"
cp packaging/macos/Vitrine.icns "$APP/Contents/Resources/Vitrine.icns"
sed -e "s/__VERSION__/$VERSION/" -e "s/__BUILD__/$BUILD/" packaging/macos/Info.plist > "$APP/Contents/Info.plist"

# Notarization needs a secure timestamp; ad-hoc builds skip it (it needs the network).
if [ "$SIGN_ID" = "-" ]; then TIMESTAMP=--timestamp=none; else TIMESTAMP=--timestamp; fi
codesign --force --options runtime $TIMESTAMP --entitlements packaging/macos/entitlements.plist --sign "$SIGN_ID" "$APP"
codesign --verify --strict "$APP"

notarize() {
    [ "$SIGN_ID" != "-" ] && [ -n "${VITRINE_NOTARY_PROFILE:-}" ] || return 0
    xcrun notarytool submit "$1" --keychain-profile "$VITRINE_NOTARY_PROFILE" --wait
    xcrun stapler staple "$2"
}

if [ "$SIGN_ID" != "-" ] && [ -n "${VITRINE_NOTARY_PROFILE:-}" ]; then
    # notarytool takes a zip of the app; the ticket is stapled to the app itself.
    ditto -c -k --keepParent "$APP" dist/Vitrine-notarize.zip
    notarize dist/Vitrine-notarize.zip "$APP"
    rm dist/Vitrine-notarize.zip
fi

if $DMG; then
    rm -f dist/Vitrine.dmg
    STAGE=$(mktemp -d)
    cp -R "$APP" "$STAGE/"
    ln -s /Applications "$STAGE/Applications"
    hdiutil create -quiet -volname Vitrine -srcfolder "$STAGE" -format UDZO dist/Vitrine.dmg
    rm -rf "$STAGE"
    if [ "$SIGN_ID" != "-" ]; then
        codesign --force --timestamp --sign "$SIGN_ID" dist/Vitrine.dmg
        notarize dist/Vitrine.dmg dist/Vitrine.dmg
    fi
    echo "Built dist/Vitrine.dmg"
fi
echo "Built $APP ($VERSION build $BUILD, signed: $([ "$SIGN_ID" = "-" ] && echo ad-hoc || echo "$SIGN_ID"))"
