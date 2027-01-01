# PIDGINS 6.2 · Flight Edition

A game by R. A. Peddycoart. Fly through 15 rooms, take on five rivals, and meet all ten birds in the Flight Book. The native game, mobile entry points, artwork generator and build tools are written in Rust.

## Put the project together

If you have **PIDGINS.zip** and **art.zip**, use both files from the same release.

1. In Files, save both ZIPs in an empty folder and tap each one to extract it.
2. Press and hold the extracted **art** folder and choose **Move**.
3. Open **PIDGINS → assets** and tap **Move**. Keep the folder name `art`.

A complete project has `Cargo.toml` at the top and these folders inside `assets`.

```text
PIDGINS/
├── Cargo.toml
├── README.md
├── assets/
│   ├── art/
│   │   ├── arena/
│   │   ├── backgrounds/
│   │   └── birds/
│   ├── film.bin
│   └── music.mp3
├── src/
└── tools/
```

If these folders are already present, the project is assembled. Keep the hidden `.cargo` directory when copying it. The ZIPs contain editable source. Installing a native app requires a platform build and signing.

## Check and build

Use Rust 1.90 or newer with Cargo. The first build needs access to crates.io or a populated Cargo cache. From the folder containing `Cargo.toml`, run the following commands.

```sh
cargo xtask audit
cargo test --locked --release --lib
```

The audit checks for all 59 runtime resources. If the artwork is missing, check that `assets/art/birds/parts0.webp` exists and that there is only one `art` folder in the path.

| Target | Build from source |
| --- | --- |
| [iPhone](ios/README.md) | On a Mac, run `cargo xtask ios device`. Open `ios/Pidgins.xcodeproj` in Xcode 26.x, choose a team and sign the app. Requires iOS 16 or newer. |
| [Android](android/README.md) | With the SDK, NDK and JDK configured, run `cargo xtask android arm64-v8a`. For an emulator use `x86_64`. Requires Android 9 or newer. |
| Browser | Run `cargo xtask web`, then serve `target/web` from any web server and open it on a phone. Needs the `wasm32-unknown-unknown` Rust target. Sound starts at the first touch, and the Flight Book is kept by the browser. |
| Linux | Install X11, OpenGL and the PulseAudio simple client library. Run `cargo run --locked --release`. |

The mobile builds embed the artwork, six films and soundtrack. They play offline and save progress locally. An upgrade needs matching app identifiers and signing credentials to keep access to existing saves.

## Flight controls

Tap either wing to flap in that direction. Hold to steer. Tap both wings together to climb. Slide down on a wing to dive. Land on a perch to recover energy. On Linux, use A and D or the arrow keys, Space to climb, and Esc to pause.

Collect three Sparks in 19 seconds to start a duel. Hit your rival from above three times and collect the eggs before they hatch. Pause and choose **Save & exit** to keep your campaign checkpoint. Rush is a timed run through all five rivals.

## Work on Pidgin

The [bird studio](tools/birds/main.rs) maps the original [cover painting](tools/birds/painting/cover.webp) onto Pidgin’s [skeleton](tools/birds/painting/joints.rs). The raised wingspan is about 22% shorter than the earlier version. His face, vest and torso keep their proportions across the stroke. Every other bird is the same painting in its own feathers and vest, and each boss wears the head of its portrait. The [cast list](tools/birds/painting/casting.rs) says who wears what. The studio also paints the same face in other [moods](tools/birds/painting/moods.rs), eyes shutting and the [bill](tools/birds/painting/bill.rs) shutting, as small pieces the game lays over any pose. For play it hands each bird over in six [parts](tools/birds/painting/parts.rs), with how every pose holds them. The game has the same [skeleton](src/art/birds/figure.rs) and [moves](src/arena/animation/motion.rs) the parts itself.

The 22 finished sheets are in `assets/art/birds`: ten of parts, ten of portraits, the icons and the moods. To try a change, install FFmpeg with libwebp and render into a separate folder.

```sh
cargo xtask birds target/studio
```

This cuts the ten birds into their parts, writes the figures of the 67 poses and renders the 140 portraits. Run `cargo xtask birds` without a destination only when you want to replace the in-game sheets.

## Project map

| Location | Contents |
| --- | --- |
| `src/` | Gameplay, controls, drawing, audio and save handling |
| `src/android.rs`, `src/android/`, `src/ios.rs`, `src/ios/` | Native entry points, touch events, haptics and app lifecycle |
| `android/`, `ios/` | Platform settings, app icons, Xcode project and setup guides |
| `assets/` | Game art, level data, fonts, music and films |
| `tools/`, `audio-tools/` | Rust generators, media processing, checks and packaging |
| `tests/`, `examples/` | Campaign and Rush recordings, artwork comparisons and verification |
| `reports/` | Bird measurements and texture reports |
| `vendor/`, `notices/` | Local Miniquad dependency, licenses and third-party notices |

## Share a clean copy

Run `cargo xtask split target/share` from a complete project. Choose a new output folder on each run. The tool verifies the source and emits **PIDGINS.zip** and **art.zip**. Build products, local signing keys and Finder metadata stay out of both files.

See the [production guide](UPGRADE.md), [art credits](ART_CREDITS.md), [soundtrack notes](audio-tools/README.md) and [third-party notices](notices/README.md). Retain the notices and font licenses when distributing builds.
