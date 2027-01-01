# PIDGINS 6.2 for Android

Use the ARM64 test APK on an Android 9 or newer phone with support for 4096-pixel textures. The separate x86-64 build is intended for emulators. The game works offline from first launch. It requests no permissions and keeps campaign files private.

## Install

If you have the two source ZIPs, assemble the project as described in the main README and follow the build instructions below to create an APK.

Open the ARM64 APK on the phone and allow installation from that source if the phone requests it. For USB installation on an authorized test device, run `adb install -r /path/to/your.apk`. Launch PIDGINS from the Android launcher in portrait orientation.

The package identifier and private files directory are unchanged from 5.4. Updating an existing installation requires a matching signing key. Uninstalling or clearing the app's data deletes saved progress.

## Native host

Android's built-in `android.app.NativeActivity` loads `libpidgins.so` and invokes `ANativeActivity_onCreate`. The manifest specifies `hasCode="false"` because the APK contains no DEX bytecode. All application code is Rust. The Android framework still supplies platform classes, the NDK and graphics and audio drivers.

* `src/android.rs` connects lifecycle, screen insets, the native window and private storage to the game.
* `src/android/input.rs` reads the native input queue on the main looper. The manifest opts into legacy Back delivery on the target SDK, so Back and Escape reach the same pause action.
* `src/android/commands.rs` wakes the looper for haptics and voluntary score sharing over an unnamed local socket pair. It requires no network access.
* `src/android/services.rs` uses JNI from Rust on the UI thread to access system bars, cutouts, haptics and the Android share sheet.
* `vendor/miniquad/src/native/android.rs` runs EGL on the render thread, blocks while suspended and acknowledges release of the surface before Android destroys it. The Rust mixer streams to AAudio.

## Rebuild the test APK

Install Rust with rustup, a JDK such as 17 or 21 for SDK and signing utilities, and the Android SDK command-line tools on Linux or macOS. Set `ANDROID_HOME` to the SDK directory. Run these commands in the project root.

```sh
sdkmanager "platforms;android-35" "build-tools;35.0.0" "ndk;27.3.13750724" "platform-tools"
rustup target add aarch64-linux-android x86_64-linux-android
cargo xtask android arm64-v8a
cargo xtask android x86_64
```

Each command accepts an optional output path ending in `.apk`. Use `cargo xtask android both` for a larger build containing both architectures. The Rust packager checks the native entry, API 28 imports, embedded assets, 16 KiB ELF and ZIP alignment, signing and the absence of DEX files. A first build needs access to the crates pinned by the Cargo lockfiles.

Use `ANDROID_NDK_HOME`, `ANDROID_JAR` and `BUILD_TOOLS` for nonstandard SDK locations. The packager creates or reuses a development key at `~/.android/pidgins-native-debug.jks`. Set `PIDGINS_DEBUG_KEY` to change that path. Keep signing keys outside the source tree. A new key will differ from the one used for an existing APK.

## Before distribution

Check first launch in airplane mode, two-thumb flaps and dives, cutout and gesture clearance, Back, hardware volume buttons, haptic preferences, voluntary score sharing and cancel. Lock and unlock the phone mid-flight. Switch apps, return to the game, and test pause and save recovery after a fresh process launch. Play through Cinema and Rush. Check frame timing, battery use and memory on physical devices.

Choose a permanent application ID and production signing key for publication. Increase the version code for each release and review current Play target SDK and App Bundle requirements. The local build command produces a development-signed, sideloadable APK.
