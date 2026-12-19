#!/bin/bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$PROJECT_DIR/../target/apple"
profile=dev
folder=debug
if [[ "$CONFIGURATION" == Release ]]; then profile=release; folder=release; fi
outputs=()
for arch in $ARCHS; do
    case "$PLATFORM_NAME:$arch" in
        macosx:arm64) target=aarch64-apple-darwin ;;
        macosx:x86_64) target=x86_64-apple-darwin ;;
        iphoneos:arm64) target=aarch64-apple-ios ;;
        iphonesimulator:arm64) target=aarch64-apple-ios-sim ;;
        iphonesimulator:x86_64) target=x86_64-apple-ios ;;
        *) echo "error: Unsupported platform $PLATFORM_NAME $arch"; exit 1 ;;
    esac
    cargo build --manifest-path "$PROJECT_DIR/../Cargo.toml" --locked --target "$target" --lib --no-default-features --features editor --profile "$profile"
    outputs+=("$CARGO_TARGET_DIR/$target/$folder/libeldiron_first_light.a")
done
mkdir -p "$DERIVED_FILE_DIR"
xcrun lipo -create "${outputs[@]}" -output "$DERIVED_FILE_DIR/libeldiron_first_light.a"
