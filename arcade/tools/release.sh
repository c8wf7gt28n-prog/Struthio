#!/usr/bin/env bash
# Builds everything that is sold, into dist/release:
#
#     STRUTHIO_KEYSTORE=… STRUTHIO_KEYSTORE_PASSWORD=… tools/release.sh
#
#     STRUTHIO-<version>.aab            for Google Play: the app, with the book and the stencil kit in it
#     STRUTHIO-<version>-complete.zip   for anybody who buys it elsewhere: the app, the page, the book, the stencil kit
#     SHA256SUMS.txt                    to see that a copy is whole
#
# The book and the stencil kit are not in the repository, for anybody can read that: they are extras/book.pdf and
# extras/stencil.zip. What the app needs is said in app/android/common.sh.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${STRUTHIO_KEYSTORE:?names the key that releases are signed with}"
for extra in extras/book.pdf extras/stencil.zip; do
    [ -f "$extra" ] || { echo "there is no $extra" >&2 && exit 1; }
done

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
tools/build.sh zip
app/android/bundle.sh

out=dist/release box=dist/STRUTHIO
rm -rf "$out" "$box" && mkdir -p "$out" "$box/Play in a browser" "$box/Make your own stencil"
cp target/bundle/STRUTHIO.aab "$out/STRUTHIO-$version.aab"
cp target/bundle/STRUTHIO-from-bundle.apk "$box/STRUTHIO for Android.apk"
unzip -q "dist/STRUTHIO_ARCADE_$version.zip" -d "$box/Play in a browser"
cp extras/book.pdf "$box/STRUTHIO The Source Code.pdf"
unzip -q extras/stencil.zip -d "$box/Make your own stencil"
cp tools/release-readme.txt "$box/Read me first.txt"
(cd dist && zip -qrX "release/STRUTHIO-$version-complete.zip" STRUTHIO)
rm -r "$box"
(cd "$out" && sha256sum STRUTHIO* >SHA256SUMS.txt)
ls -l "$out"
