#!/usr/bin/env bash
# Builds STRUTHIO.aab, which is what Google Play takes:   app/android/bundle.sh
#
# Play makes each phone an app of its own from it. STRUTHIO-from-bundle.apk beside it is made the same way, for every
# phone at once: put that on a phone to try what Play will hand out.
#
# Play takes an upload only if it is signed with your upload key, and only if its version is higher than the last one:
# raise `version` in Cargo.toml each time. What the key is called, and what else this needs, is in common.sh. Maven
# fetches Google's bundletool.
set -euo pipefail
cd "$(dirname "$0")"
. ./common.sh

out=$PWD/../../target/bundle
rm -rf "$out" && mkdir -p "$out/base/manifest"
build_libraries "$out/base" aarch64 x86_64

"$tools/aapt2" compile --dir res -o "$out/res.zip"
extras=$(pack_extras "$out/extras")
mapfile -t extras <<<"$extras"
"$tools/aapt2" link --proto-format -o "$out/packed.zip" -I "$platform" --manifest AndroidManifest.xml \
    --min-sdk-version $oldest_android --target-sdk-version $newest_android \
    --version-name "$version" --version-code $version_code ${extras[0]:+"${extras[@]}"} "$out/res.zip"
unzip -q "$out/packed.zip" -d "$out/base"
mv "$out/base/AndroidManifest.xml" "$out/base/manifest/"
(cd "$out/base" && zip -qr ../base.zip .)

mvn -q -B -f bundletool.xml org.apache.maven.plugins:maven-dependency-plugin:3.8.1:copy-dependencies \
    -DoutputDirectory="$out/bundletool"
bundletool() { java -cp "$out/bundletool/*" com.android.tools.build.bundletool.BundleToolMain "$@"; }
bundletool build-bundle --modules="$out/base.zip" --config=bundle.json --output="$out/STRUTHIO.aab"

find_key
key=$(keytool -list -keystore "$keystore" -storepass:env STRUTHIO_KEYSTORE_PASSWORD 2>/dev/null |
    sed -n 's/^\([^,]*\),.*PrivateKeyEntry.*/\1/p' | head -1)
jarsigner -keystore "$keystore" -storepass:env STRUTHIO_KEYSTORE_PASSWORD "$out/STRUTHIO.aab" "$key" >/dev/null
bundletool validate --bundle="$out/STRUTHIO.aab" >/dev/null

(umask 077 && printf %s "$STRUTHIO_KEYSTORE_PASSWORD" >"$out/password")
bundletool build-apks --mode=universal --bundle="$out/STRUTHIO.aab" --output="$out/all.apks" --aapt2="$tools/aapt2" \
    --ks="$keystore" --ks-key-alias="$key" --ks-pass="file:$out/password"
rm "$out/password"
unzip -qp "$out/all.apks" universal.apk >"$out/STRUTHIO-from-bundle.apk"
rm -rf "$out"/{base,base.zip,res.zip,packed.zip,bundletool,all.apks,extras}
ls -l "$out"
