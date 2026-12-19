#!/bin/bash
# Build a universal .app with Sparkle for direct distribution. Xcode and iPad
# builds outside this script have no Sparkle dependency.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(awk -F '"' '/^version = / {print $2; exit}' Cargo.toml)
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
if [[ "${GITHUB_REF:-}" == refs/tags/* ]]; then
  test "$GITHUB_REF" = "refs/tags/rust-v$version"
fi
sparkle="$PWD/target/sparkle-2.11.0"
mkdir -p "$sparkle"
(
  cd "$sparkle"
  if [[ ! -f Sparkle.tar.xz ]]; then
    curl -fsSL --retry 3 -o Sparkle.tar.xz https://github.com/sparkle-project/Sparkle/releases/download/2.11.0/Sparkle-2.11.0.tar.xz
  fi
  echo '34940e60a4f8a0b1c3bcbb8a6ecc15a0708b55d0b667e9a3bfc732df354bb89e  Sparkle.tar.xz' | shasum -a256 -c -
  tar xf Sparkle.tar.xz
)

derived="$PWD/target/mac-release"
xcodebuild -quiet -project apple/EldironFirstLight.xcodeproj -scheme EldironFirstLight \
  -configuration Release -sdk macosx -destination 'generic/platform=macOS' \
  -derivedDataPath "$derived" 'ARCHS=arm64 x86_64' ONLY_ACTIVE_ARCH=NO \
  CODE_SIGNING_ALLOWED=NO ENABLE_HARDENED_RUNTIME=YES \
  'OTHER_SWIFT_FLAGS=$(inherited) -D FIRST_LIGHT_SPARKLE' \
  "FRAMEWORK_SEARCH_PATHS=$sparkle" 'OTHER_LDFLAGS=$(inherited) -framework Sparkle' \
  'LD_RUNPATH_SEARCH_PATHS=@executable_path/../Frameworks' build

out="$PWD/target/mac-package"
mkdir -p "$out"
app="$out/Eldiron First Light.app"
if [[ -e "$app" ]]; then
  echo "Use a clean target/mac-package directory before rebuilding." >&2
  exit 1
fi
ditto "$derived/Build/Products/Release/Eldiron First Light.app" "$app"
ditto "$sparkle/Sparkle.framework" "$app/Contents/Frameworks/Sparkle.framework"
cp "$sparkle/LICENSE" "$app/Contents/Resources/Sparkle-LICENSE.txt"
plist="$app/Contents/Info.plist"
plutil -replace CFBundleShortVersionString -string "$version" "$plist"
plutil -replace CFBundleVersion -string "$version" "$plist"
plutil -insert SUFeedURL -string "https://markusmoenig.github.io/EldironFirstLight/downloads/mac/appcast.xml" "$plist"
plutil -insert SUPublicEDKey -string "$(cat packaging/mac-update-key.base64)" "$plist"
plutil -insert SUVerifyUpdateBeforeExtraction -bool YES "$plist"
plutil -insert SURequireFeedBundleIdentifier -bool YES "$plist"
plutil -insert SURequireSignedFeed -bool YES "$plist"
plutil -insert SUAllowsAutomaticUpdates -bool NO "$plist"
plutil -lint "$plist"
for binary in "$app/Contents/MacOS/Eldiron First Light" "$app/Contents/Frameworks/Sparkle.framework/Sparkle"; do
  architectures=" $(lipo -archs "$binary") "
  [[ "$architectures" == *' arm64 '* && "$architectures" == *' x86_64 '* ]]
done
echo "Prepared universal Eldiron First Light $version"
