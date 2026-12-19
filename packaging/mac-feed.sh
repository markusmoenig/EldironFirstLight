#!/bin/bash
set -euo pipefail
dmg=$1
key=$2
signer="$PWD/target/sparkle-2.11.0/bin/sign_update"
app="$PWD/target/mac-package/Eldiron First Light.app"
plist="$app/Contents/Info.plist"
version=$(plutil -extract CFBundleVersion raw "$plist")
bundle=$(plutil -extract CFBundleIdentifier raw "$plist")
minimum=$(plutil -extract LSMinimumSystemVersion raw "$plist")
feed=$(plutil -extract SUFeedURL raw "$plist")
public=$(plutil -extract SUPublicEDKey raw "$plist")
file=$(basename "$dmg")
test "$file" = "Eldiron-First-Light-$version.dmg"
signature=$("$signer" --ed-key-file "$key" -p "$dmg")
# Check the DMG against the very public key embedded in the released app.
swift - "$public" "$signature" "$dmg" <<'SWIFT'
import Foundation
import CryptoKit
let args = CommandLine.arguments
let key = try Curve25519.Signing.PublicKey(rawRepresentation: Data(base64Encoded: args[1])!)
let file = try Data(contentsOf: URL(fileURLWithPath: args[3]))
guard key.isValidSignature(Data(base64Encoded: args[2])!, for: file) else { exit(1) }
SWIFT
cd "$(dirname "$dmg")"
cat > appcast.xml <<XML
<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0" xmlns:sparkle="http://www.andymatuschak.org/xml-namespaces/sparkle">
  <channel>
    <title>Eldiron: First Light</title>
    <sparkle:bundleIdentifier>$bundle</sparkle:bundleIdentifier>
    <item>
      <title>First Light $version</title>
      <sparkle:version>$version</sparkle:version>
      <sparkle:shortVersionString>$version</sparkle:shortVersionString>
      <sparkle:minimumSystemVersion>$minimum</sparkle:minimumSystemVersion>
      <pubDate>$(LC_ALL=C date -u '+%a, %d %b %Y %H:%M:%S +0000')</pubDate>
      <enclosure url="${feed%/*}/$file" length="$(stat -f%z "$file")" type="application/octet-stream" sparkle:edSignature="$signature" />
    </item>
  </channel>
</rss>
XML
"$signer" --ed-key-file "$key" appcast.xml
"$signer" --ed-key-file "$key" --verify appcast.xml
printf '{"version":"%s","file":"%s","minimum":"%s"}\n' "$version" "$file" "$minimum" > manifest.json
shasum -a256 "$file" appcast.xml manifest.json > SHA256SUMS.txt
zip -q -0 ../website-mac.zip "$file" appcast.xml manifest.json SHA256SUMS.txt
