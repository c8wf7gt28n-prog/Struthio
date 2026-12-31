# PIDGINS 6.0 | Flight Edition

## The Rust conversion

The [Rust bird studio](tools/birds/main.rs) renders each character into RGBA before packing. Pidgin now uses the [original title illustration](tools/birds/painting/cover.webp) as his texture in every pose. The [renderer](tools/birds/painting/mod.rs) traces the contours of his body, wings, tail and feet, attaches them to a skeleton and draws them with a depth buffer. The face, beak and vest use the original source coordinates throughout. The wing feathers use their own local scale at the two shoulders. The illustration shows one view. Folding the wings, standing, blinking and stepping require approximations where the source hides a surface. The other nine characters retain their 6.0 sheets. The [icon tool](tools/birds/icons.rs) blends colours by opacity before downsampling.

The [Rust build tools](tools/xtask/src/main.rs) replace the former helper scripts. The tools invoke the appropriate SDK programs and media codecs. Android builds require the SDK, NDK and JDK for signing utilities. Device installation on iPhone requires Xcode 26.x and Apple signing. The Android and iPhone build guides cover platform-specific setup. No optional asset tools run on either phone.

The frame sampler and input recordings use the same small Rust input type. A correction to an existing stroke is separate from starting a new flap. The simulation compares borrowed arena keys, avoiding a temporary JSON array on steady frames. The Android render thread waits while suspended and releases EGL surfaces before acknowledging destruction. The mixer closes its channel and joins its worker at shutdown.

## Smaller downloads

Install only the package for your device. All fifteen rooms, all five bosses, all six films, the full soundtrack and the bird art are embedded. The emulator package, standalone comparison, video and lossless soundtrack are optional. The native game never requests these downloads.

* The 6.0 ARM64 APK is about 21 MB. The 5.3 APK was 85.4 MB. Android can load the aligned native library directly from the APK. The build uses Rust link-time optimization and a single code generation unit.
* The full asset directory went from 79.7 MB to 19.3 MB. The artwork retains the dimensions of 5.3. Colors use lossy WebP compression. The sprite masks use lossless alpha. The [comparison](reports/mobile-textures.txt) reports absolute brightness change on a 0–255 scale and peak signal-to-noise ratio, both weighted by opacity. The report separates the 18 unchanged bird sheets from the earlier full set. The pose and flock tests cover the redrawn pilot.
* Film data occupies 2.09 MB, previously 17.07 MB. All 96 used panels are encoded independently. The game keeps the six cover textures and one active frame. A single 384 × 219 RGB panel is about 252 kB. This replaces a persistent 28.3 MB decoded RGB sheet. Temporary decoding and GPU memory are separate.
* The game streams an approximately 205 kbps, 44.1 kHz stereo MP3 made from the remaster. The [soundtrack measurements](audio-tools/README.md) compare it with the lossless file. The game keeps the full duration and sample rate. Compression is lossy.
* The optional iOS packaging pass in `cargo xtask ios strip` removes redundant bitcode and debug data before distribution. It compares symbol lists and linked ARM64 test images before accepting the smaller archive. Xcode still has to link and sign the app on a Mac.

## Pidgin’s wings

The opening illustration is the original painting. For the moving character the [Rust skeleton](tools/birds/painting/joints.rs) sizes the near wing to 76% and the far wing to 68% of their painted lengths. Each wing keeps the same scale in every pose. The asymmetry compensates for the large underside of the far wing in this three-quarter view. At the raised pose the span occupies about 660 pixels of a 960-pixel preview, down from 842. Body scale, flight physics and contact points are unchanged.

The shoulder, elbow, wrist and tip checks follow the landmark approach in the [Morphing Birds pigeon configuration](https://github.com/LydiaFrance/morphing_birds/blob/main/src/morphing_birds/configs/pigeon.yaml). The wrist folds farther back during recovery and reopens for the power stroke, informed by [Shen et al., Biomimetics 9, 555 (2024)](https://doi.org/10.3390/biomimetics9090555). The fit and angles are art direction for Pidgin. These sources are references only. No external mesh, motion data or toolkit code ships with the game.

## The ten birds

Pidgin, Messenger, Bounder, Hunter and Shadow have narrower bodies, higher necks, closer shoulders and a tighter fold to the wings and tail. The head and accessories scale together. The primary feathers still reach full extension. All five bosses retain their broad 5.2 shapes and have gold braid around the coat hem.

The [pilot’s skeleton](tools/birds/painting/joints.rs) rotates his head, beak, breast and jacket together. The inner wings pivot at the armholes. The outer feathers follow at the wrist. A regression test measures distances between landmarks in every one of his 67 poses to guard against stretching. His folded wing rests closer to his side. The title illustration keeps the original aspect ratio on tall displays. In the arena the renderer expands the pilot’s airborne drawing about the same actor center to accommodate the longer feathers. The controller, contact points and save data are unchanged.

The changes apply to animated characters in gameplay and to the matching portraits and icons throughout the interface. The separately painted title and story illustrations remain as in 5.2.

* Each of the 670 flight drawings is rendered at 192 × 192, up from 96 × 96. Each of the 114 painted portraits is rendered at 384 × 384, up from 192 × 192. The 26 intentionally unused portrait cells are still transparent. Pidgin’s two sheets use WebP quality 96. Other roles use quality 90 and the shared icons use quality 92. The codec preserves alpha exactly.
* At narrower display resolutions the renderer downsamples a flight sheet once, weighting the colors by opacity. The mounted bird has a subtle shadow behind its contour to make it easier to pick out against busy scenery. The toe line, sprite canvas sizes and collision boxes stay intact.
* The Rust renderer tracks animation using simulation ticks. Takeoffs, banks, climbs, impacts, egg hatching and the different rivals’ gestures use the approved poses. A repeated display frame does not advance the stroke.
* In Book → Birds, tap a portrait to play its 1.56-second greeting. The ten sequences include 74 timed expressions and six hops. Tapping the bird repeats the greeting. Reduced motion uses a static greeting and heart. A chirp accompanies the tap when sound is enabled.
* Input tests cover simultaneous and staggered thumb presses, held turns, buffering, independent dives and interrupted touches. Death and trial timeout clear pending input. The campaign replay also verifies that all ten birds unlock.
* The earlier 27-second bird preview uses the previous wingspan. It starts with a climb and shows all ten greetings from 6.2 seconds onward. The recording uses an unlocked test profile. Normal saves are unaffected.

### Checking the builds

The [bird report](reports/bird-report.json) compares standing portraits at the same resolution. Each value is the average width covered by the character in the band 65–75% down a 384-pixel cell. The calculation includes folded feathers and weights translucent pixels by opacity. It excludes the widest part of an extended wing. The test also compares the alpha channel of every boss image pixel by pixel against 5.2, checks the toe line and verifies every cell for missing art and visible pixels at the borders.

| Bird | Build | 5.2 | 6.0 | Width reduction |
|---|---|---:|---:|---:|
| Pidgin | Slim | 222.3 px | 173.4 px | 22.0% |
| Messenger | Slim | 224.3 px | 177.7 px | 20.8% |
| Bounder | Slim | 239.6 px | 191.2 px | 20.2% |
| Hunter | Slim | 223.0 px | 191.8 px | 14.0% |
| Shadow | Slim | 219.8 px | 189.4 px | 13.8% |
| The Lot Watcher | Broad | 222.2 px | 222.2 px | 0.0% |
| The Cart Corral King | Broad | 235.9 px | 235.9 px | 0.0% |
| The Doorkeeper | Broad | 222.9 px | 222.9 px | 0.0% |
| The Aisle Captain | Broad | 216.7 px | 216.7 px | 0.0% |
| The Seed Veteran | Broad | 229.5 px | 229.5 px | 0.0% |

Compile the studio with Rust. Run it with FFmpeg on the path to decode the original WebP once. The sheet packaging step also requires the libwebp encoder in FFmpeg. The original cover file in the studio stays out of the runtime packages. To compare against 5.2, supply that version’s source directory to the last command.

```
rustc --edition=2021 -O tools/birds/main.rs -o studio
./studio target/raw
cargo xtask birds target/rebuilt-birds
cargo run --locked --release --example check_flock -- /path/to/PIDGINS-5.2
```

Use `cargo xtask birds` without an output argument to replace the in-game sheets. The tool checks all 21 sheets before installing them.

## Other 5.1 upgrades retained

* Both wings light on a straight climb. Follow the wing trails and contact shadows to judge a landing. Each area has its own lighting and atmospheric effects. Disable motion in the Flight Book to reduce distractions.
* The Manual offers interactive tips. The Flight Book shows your progress toward medals, gives unlock clues and lets you greet all ten birds. A fixed width for each score and timer digit keeps the counters steady.
* All six films use revised transitions, caption treatment and portrait cues. The Rust renderer samples each illustration in isolation, reconstructs the active 384 × 219 panel at 768 × 438, and limits edge overshoot. The GPU holds the active panel and six covers. Enlarging an illustration cannot restore missing source detail.
* Headphones make the directional effects and different reflections in each location easier to hear. Warnings briefly lower the music. The supplied recording has a new stereo master with controlled bass, clearer midrange and a continuous loop. Its final 2.516 seconds of quiet decay now overlap the opening. See the [measurements and rebuild steps](audio-tools/README.md).

## What stayed consistent

The game keeps the supplied character identities, dialogue, level layouts, scoring and flight timing. The 4.0 input tracks still complete the campaign and all five Rush rounds, matching the expected state and event checksums. The native 5.0 save format is unchanged. This edition uses the same timing and sprite coordinates for collisions. Atlas coordinate tables, test recordings, credit history and license terms remain intact.

## Media checks

In the release audit, none of the shipped image, font, music and platform icon files matched the contents of an original 4.0 file or an earlier 5.0 media file. The Android launcher uses the 512-pixel icon in WebP format. The iPhone icon is its opaque 1024-pixel derivative. The additional story, shot and world JSON files contain revised presentation data.

The [texture report](reports/texture-report.json) compares decoded pixels with the 5.0 source textures. The Rust tool adjusted 30,646,073 of 31,878,091 visible pixels over 27 non-character textures. It retained every alpha value and pushed no new visible color channel to an extreme. Those checks refer to the pre-compression masters. See the [mobile measurements](reports/mobile-textures.txt) for both compression checks. Both fonts were rebuilt from the supplied variable faces with adjusted weights and spacing. The original recording was compressed. FLAC preserves the processed audio without another lossy encode.

The iPhone static library and the two Android native libraries each contain all runtime resources from this release. Each phone launcher supplies the icon separately. The game needs no network connection or media downloads.

## Optional production tools

All shipping assets are already included. The commands below take original, user-supplied inputs for optional remastering. An explicit output directory keeps the shipped assets unchanged. The texture pass reads the 5.3 lossless master tree. The optional verifier compares the decoded mobile art against those masters. For Pidgin’s redrawn sheets and the portrait icons, it checks dimensions and occupied cells separately from the compression measurements. The font tool reads WOFF2 using Rust, evaluates the variable outlines at the chosen weights and writes two static TrueType fonts. The display face has fixed-width numerals.

```
cargo xtask fonts /path/to/4.0 target/fonts
cargo xtask audio /path/to/4.0/episodes/pidgins/assets/wings_above_the_plaza.mp3 target/audio
cargo xtask textures /path/to/PIDGINS-5.3 target/encoded
cargo run --release --locked --example verify_mobile -- /path/to/PIDGINS-5.3
cargo test --release --locked --manifest-path tools/restore/Cargo.toml
```

The optional restoration program can reproduce the lossless textures using 5.0 as input. Supply the 5.0 project and a separate output tree with empty directories matching the game's asset, Android drawable and iOS app icon directories. Run `cargo run --release --locked --manifest-path tools/restore/Cargo.toml -- /path/to/PIDGINS-5.0 /path/to/masters`.

## Build archives

For the two source ZIPs, run `cargo xtask split target/share` with a fresh destination. It uses the same source list as the full package and verifies each archived file against its original. See [assembly instructions](README.md#put-the-project-together). No mobile SDK is needed to create the source ZIPs.

Run the following after configuring the platform toolchains. The archive tool requires tar and xz. It uses a shared XZ dictionary across both compiled builds and the source. The APK remains directly installable. Neither ZIP contains developer keys. The project’s local Miniquad dependency and its license files travel with the source.

```
cargo xtask android arm64-v8a target/phone.apk
cargo xtask ios device
cargo xtask package target/phone.apk ios/lib/aarch64-apple-ios/libpidgins.a target/distribution
```

To remove debug and bitcode sections before packaging, with llvm-nm and ld64.lld installed, use `cargo xtask ios strip ios/lib/aarch64-apple-ios/libpidgins.a target/compact.a`. Pass the new library to the package command. The strip command compares both symbol lists and linked ARM64 test images with unresolved Apple SDK references. This test does not replace an Xcode link or a signed launch on a real iPhone.

## Regression checks

```
cargo test --release --locked
cargo clippy --locked --all-targets -- -D warnings
cargo xtask audit
rustc --edition=2021 -O --test tools/birds/main.rs -o target/studio-tests
./target/studio-tests
rustc --edition=2021 -O --test tools/birds/icons.rs -o target/icon-tests
./target/icon-tests
```

The audit checks project source extensions, the required resource count, nonempty files and WebP container lengths. Both mobile build tasks compare all 55 game resources with the bytes in their compiled libraries. See the [main guide](README.md) for the results and remaining hardware checks.
