#!/usr/bin/env bash
# Builds STRUTHIO.apk, to put on a phone by hand:   app/android/apk.sh [processor…]
#
# Phones have an aarch64, and that is what it is built for unless told otherwise. An emulator on a PC wants x86_64.
# Google Play takes a bundle instead: see bundle.sh. What both need is in common.sh.
set -euo pipefail
cd "$(dirname "$0")"
. ./common.sh

out=$PWD/../../target/android
rm -rf "$out" && mkdir -p "$out"
build_libraries "$out" "${@:-aarch64}"

"$tools/aapt2" compile --dir res -o "$out/res.zip"
extras=$(pack_extras "$out/extras")
mapfile -t extras <<<"$extras"
"$tools/aapt2" link -o "$out/packed.apk" -I "$platform" --manifest AndroidManifest.xml \
    --min-sdk-version $oldest_android --target-sdk-version $newest_android \
    --version-name "$version" --version-code $version_code ${extras[0]:+"${extras[@]}"} "$out/res.zip"
# The library is loaded straight from the package, so it lies in it as it is.
(cd "$out" && zip -q0r packed.apk lib)
"$tools/zipalign" -P 16 4 "$out/packed.apk" "$out/STRUTHIO.apk"

find_key
"$tools/apksigner" sign --ks "$keystore" --ks-pass env:STRUTHIO_KEYSTORE_PASSWORD "$out/STRUTHIO.apk"
rm -rf "$out"/{lib,res.zip,packed.apk,extras}
ls -l "$out/STRUTHIO.apk"
