#!/bin/sh
# Builds the game and puts it beside the page: struthio.wasm is committed,
# because the site is static files with no build step where it is served. A
# copy of the whole site goes into ../docs, for GitHub Pages can serve that.
#
#     tools/build.sh        builds the game
#     tools/build.sh zip    builds it and packs dist/STRUTHIO_ARCADE_<version>.zip, ready for a web host
set -e
cd "$(dirname "$0")/.."

cargo build --lib --release --target wasm32-unknown-unknown
cat target/wasm32-unknown-unknown/release/struthio.wasm > struthio.wasm

# The version stands in the address of the code (see sw.js). It is a checksum
# of every file that sw.js keeps, but for the places it is written itself.
stamped() { sed -E "s/\?v=[0-9]*\"/?v=$1\"/; s/^const VERSION = '[0-9]*'/const VERSION = '$1'/" "$2"; }
version=$({
  stamped '' index.html
  stamped '' sw.js
  cat struthio.js struthio.wasm manifest.webmanifest licences.txt assets/audio/* assets/icons/*
} | cksum | cut -d ' ' -f 1)
for file in index.html sw.js; do
  stamped "$version" "$file" > "$file.new"
  mv "$file.new" "$file"
done
echo "version $version"
ls -l struthio.wasm

# What a web host needs.
site="_headers index.html privacy.html licences.txt manifest.webmanifest struthio.js struthio.wasm sw.js assets/audio assets/icons assets/share-card.jpg"

rm -rf ../docs
mkdir ../docs
tar -cf - $site | tar -xf - -C ../docs
touch ../docs/.nojekyll # says that this is a site already, and not one that GitHub has yet to build

if [ "$1" = zip ]; then
  release=dist/STRUTHIO_ARCADE_$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml).zip
  mkdir -p dist
  rm -f "$release"
  zip -q -X -r "$release" $site
  ls -l "$release"
fi
