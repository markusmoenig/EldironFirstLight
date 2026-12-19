#!/bin/bash
# Only run on an ephemeral GitHub macOS runner after build-mac.sh.
set -euo pipefail
set +x
umask 077
cd "$(dirname "$0")/.."
test "${RUNNER_ENVIRONMENT:-}" = github-hosted
work=$(mktemp -d "$RUNNER_TEMP/first-light.XXXXXXXX")
keychain="$work/release.keychain-db"
cleanup() {
  security delete-keychain "$keychain" >/dev/null 2>&1 || true
  rm -rf "$work"
}
trap cleanup EXIT
printf %s "$FL_MAC_P12" | base64 -D > "$work/release.p12"
printf %s "$FL_MAC_API_KEY" | base64 -D > "$work/auth.p8"
printf %s "$FL_MAC_SPARKLE_KEY" > "$work/sparkle.key"
unset FL_MAC_P12 FL_MAC_API_KEY FL_MAC_SPARKLE_KEY

password=$(openssl rand -hex 32)
security create-keychain -p "$password" "$keychain"
security set-keychain-settings -lut 3600 "$keychain"
security unlock-keychain -p "$password" "$keychain"
security import "$work/release.p12" -k "$keychain" -P "$FL_MAC_P12_PASSWORD" -T /usr/bin/codesign
unset FL_MAC_P12_PASSWORD
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$password" "$keychain" >/dev/null
unset password
security list-keychains -d user -s "$keychain"
identity=$(security find-identity -v -p codesigning "$keychain" | awk '/Developer ID Application: .*\(G6R6L3VH62\)/ {print $2}')
[[ "$identity" =~ ^[0-9A-Fa-f]{40}$ ]] || { echo 'Missing or ambiguous Developer ID Application identity'; exit 1; }
sign() {
  codesign --force --timestamp --options runtime --keychain "$keychain" --sign "$identity" "$1"
}
app="$PWD/target/mac-package/Eldiron First Light.app"
framework="$app/Contents/Frameworks/Sparkle.framework"
nested="$framework/Versions/B"
for item in "$nested"/XPCServices/*.xpc "$nested/Autoupdate" "$nested/Updater.app" "$framework" "$app"; do
  sign "$item"
done
codesign --verify --deep --strict --verbose=2 "$app"
version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
out="$PWD/target/mac-dist"
mkdir -p "$out"
dmg="$out/Eldiron-First-Light-$version.dmg"
ln -s /Applications "$PWD/target/mac-package/Applications"
hdiutil create -quiet -fs HFS+ -volname 'Eldiron First Light' -srcfolder "$PWD/target/mac-package" -format UDZO "$dmg"
sign "$dmg"
codesign --verify --strict "$dmg"
auth=(--key "$work/auth.p8" --key-id "$FL_MAC_API_KEY_ID" --issuer "$FL_MAC_ISSUER")
submission=$(xcrun notarytool submit "$dmg" "${auth[@]}" --output-format json | plutil -extract id raw -)
echo "Apple notarization submission $submission"
result=$(xcrun notarytool wait "$submission" "${auth[@]}" --timeout 90m --output-format json | plutil -extract status raw -)
if [[ "$result" != Accepted ]]; then
  xcrun notarytool log "$submission" "${auth[@]}"
  exit 1
fi
xcrun stapler staple "$dmg"
xcrun stapler validate "$dmg"
spctl --assess --type open --context context:primary-signature -v "$dmg"
bash packaging/mac-feed.sh "$dmg" "$work/sparkle.key"
