#!/bin/sh
# Xcode runs this in place of a compiler: cargo builds the program, and Xcode packs and signs what it finds.
set -eu
PATH="$HOME/.cargo/bin:$PATH"
cd "$SRCROOT/../.."

set --
for arch in $ARCHS; do
  case "$PLATFORM_NAME-$arch" in
    iphoneos-arm64) target=aarch64-apple-ios ;;
    iphonesimulator-arm64) target=aarch64-apple-ios-sim ;;
    iphonesimulator-x86_64) target=x86_64-apple-ios ;;
    *) echo "error: there is no STRUTHIO for $PLATFORM_NAME on $arch" >&2; exit 1 ;;
  esac
  if command -v rustup >/dev/null; then rustup target add "$target"; fi
  # Xcode speaks of the phone. What cargo builds for itself on the way is for the Mac.
  env -u SDKROOT -u LIBRARY_PATH -u CPATH cargo build --release --locked -p struthio-app --bin struthio --target "$target"
  set -- "$@" "target/$target/release/struthio"
done

mkdir -p "$TARGET_BUILD_DIR/$EXECUTABLE_FOLDER_PATH"
lipo -create "$@" -output "$TARGET_BUILD_DIR/$EXECUTABLE_PATH"
