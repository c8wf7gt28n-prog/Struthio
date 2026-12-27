#!/usr/bin/env bash
# Builds STRUTHIO.apk:   app/android/apk.sh [processor…]
#
# Phones have an aarch64, and that is what it is built for unless told otherwise. An emulator on a PC wants x86_64.
#
# Needs an Android SDK in ANDROID_HOME with a platform, build tools and an NDK; the newest of each is used.
#
# Android updates an app only if the new one is signed with the same key as the old. STRUTHIO_KEYSTORE and
# STRUTHIO_KEYSTORE_PASSWORD name yours; without them the app is signed with this computer's own key for trying things.
set -euo pipefail
cd "$(dirname "$0")"

oldest_android=30
newest_android=36

newest() { find -L "$ANDROID_HOME/$1" -mindepth 1 -maxdepth 1 -name "$2" | sort -V | tail -1; }
tools=$(newest build-tools '*')
platform=$(newest platforms 'android-[0-9][0-9]')/android.jar
compilers=$(newest ndk '*')/toolchains/llvm/prebuilt/linux-x86_64/bin
version=$(sed -n 's/^version = "\(.*\)"/\1/p' ../../Cargo.toml)
IFS=. read -r major minor patch <<<"$version"

out=$PWD/../../target/android
rm -rf "$out" && mkdir -p "$out"

for processor in "${@:-aarch64}"; do
    target=$processor-linux-android
    case $processor in aarch64) folder=arm64-v8a ;; *) folder=$processor ;; esac
    export "CARGO_TARGET_$(tr 'a-z-' 'A-Z_' <<<"$target")_LINKER=$compilers/$target$oldest_android-clang"
    # Newer phones have pages of memory of 16 KB, and only load what is laid out for them.
    cargo rustc --locked --release -p struthio-app --lib --crate-type cdylib --target "$target" \
        -- -C link-arg=-Wl,-z,max-page-size=16384
    install -D "../../target/$target/release/libstruthio_app.so" "$out/lib/$folder/libstruthio.so"
done

"$tools/aapt2" compile --dir res -o "$out/res.zip"
"$tools/aapt2" link -o "$out/packed.apk" -I "$platform" --manifest AndroidManifest.xml \
    --min-sdk-version $oldest_android --target-sdk-version $newest_android \
    --version-name "$version" --version-code $((major * 10000 + minor * 100 + patch)) "$out/res.zip"
# The library is loaded straight from the package, so it lies in it as it is.
(cd "$out" && zip -q0r packed.apk lib)
"$tools/zipalign" -P 16 4 "$out/packed.apk" "$out/STRUTHIO.apk"

keystore=${STRUTHIO_KEYSTORE:-$HOME/.android/debug.keystore}
export STRUTHIO_KEYSTORE_PASSWORD=${STRUTHIO_KEYSTORE_PASSWORD:-android}
if [ ! -f "$keystore" ]; then
    mkdir -p "$(dirname "$keystore")"
    keytool -genkeypair -keystore "$keystore" -storepass:env STRUTHIO_KEYSTORE_PASSWORD -alias struthio \
        -keyalg RSA -keysize 4096 -validity 10000 -dname "CN=STRUTHIO"
fi
"$tools/apksigner" sign --ks "$keystore" --ks-pass env:STRUTHIO_KEYSTORE_PASSWORD "$out/STRUTHIO.apk"
rm -r "$out"/{lib,res.zip,packed.apk}
ls -l "$out/STRUTHIO.apk"
