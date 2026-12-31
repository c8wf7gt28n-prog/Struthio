# Miniquad 0.4.11 for PIDGINS

This directory contains the Rust library and build metadata from [Miniquad 0.4.11](https://crates.io/crates/miniquad/0.4.11), with local changes for PIDGINS. The upstream project is dual-licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE). The main Cargo manifest pins this copy through its crates.io patch. Upstream demo projects, Java host and JNI injection helpers are omitted. Of the web support scripts only the loader, [js/gl.js](js/gl.js), is kept, unchanged, for the browser build.

## Local changes

* Android uses Rust entry points for NativeActivity, explicit window ownership, a blocking receive when suspended and synchronous EGL teardown. The activity thread waits until the renderer releases its acquired window reference. A process-local clipboard suffices for this game. The Android asset reader uses the NDK asset manager and closes each file after copying its data. Full-screen mode, haptics and score sharing belong to the game's [native host](../../src/android.rs).
* iOS uses the GLKView delegate's by-value rectangle signature, distinct Metal and GL callbacks, a fresh allocation for the OpenGL ES 2 fallback and thread-local startup state and GL handle.
* The Linux X11 clipboard keeps shared text in a mutex. The display replacement helper and IME code are compiled only on the targets that use them.

Build from the game root. The local Android event API is specific to the PIDGINS host. Switching back to the published crate would require changing that host.
