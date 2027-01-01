# What apk.sh and bundle.sh have in common: the tools, the version, the key, and the game as a library.
#
# Needs an Android SDK in ANDROID_HOME with a platform, build tools and an NDK; the newest of each is used.

oldest_android=30
newest_android=36

newest() { find -L "$ANDROID_HOME/$1" -mindepth 1 -maxdepth 1 -name "$2" | sort -V | tail -1; }
tools=$(newest build-tools '*')
platform=$(newest platforms 'android-[0-9][0-9]')/android.jar
compilers=$(newest ndk '*')/toolchains/llvm/prebuilt/linux-x86_64/bin
version=$(sed -n 's/^version = "\(.*\)"/\1/p' ../../Cargo.toml)
IFS=. read -r major minor patch <<<"$version"
version_code=$((major * 10000 + minor * 100 + patch))

# Builds the game for the processors named, into lib/ of the folder that is named first.
build_libraries() {
    local into=$1 processor target folder
    shift
    for processor in "$@"; do
        target=$processor-linux-android
        case $processor in aarch64) folder=arm64-v8a ;; *) folder=$processor ;; esac
        export "CARGO_TARGET_$(tr 'a-z-' 'A-Z_' <<<"$target")_LINKER=$compilers/$target$oldest_android-clang"
        # Newer phones have pages of memory of 16 KB, and only load what is laid out for them.
        cargo rustc --locked --release -p struthio-app --lib --crate-type cdylib --target "$target" \
            -- -C link-arg=-Wl,-z,max-page-size=16384
        install -D "../../target/$target/release/libstruthio_app.so" "$into/lib/$folder/libstruthio.so"
    done
}

# What comes with the game where it is sold: the book of its source and the controller to print. They are not in the
# repository, which anybody can read. Lay them in arcade/extras and the app is packed with them, and offers them under
# its settings; without them it says nothing of any. Prints what aapt2 needs to be told.
pack_extras() {
    local into=$1 from=../../extras
    [ -d "$from" ] || { echo "packed without the extras: there is no arcade/extras" >&2 && return; }
    install -D -m 644 -t "$into" "$from/book.pdf" "$from/controller.zip"
    printf '%s\n' -A "$into"
}

# Android updates an app only if the new one is signed with the same key as the old. STRUTHIO_KEYSTORE and
# STRUTHIO_KEYSTORE_PASSWORD name yours; without them the app is signed with this computer's own key for trying things.
keystore=${STRUTHIO_KEYSTORE:-$HOME/.android/debug.keystore}
export STRUTHIO_KEYSTORE_PASSWORD=${STRUTHIO_KEYSTORE_PASSWORD:-android}
find_key() {
    [ -f "$keystore" ] && return
    [ -z "${STRUTHIO_KEYSTORE:-}" ] || { echo "there is no key at $keystore" >&2 && return 1; }
    mkdir -p "$(dirname "$keystore")"
    keytool -genkeypair -keystore "$keystore" -storepass:env STRUTHIO_KEYSTORE_PASSWORD -alias struthio \
        -keyalg RSA -keysize 4096 -validity 10000 -dname "CN=STRUTHIO"
}
