# PIDGINS 6.2 | Flight Edition

## New in 6.2

6.2 is the game of 6.1 under names of its own: the same rooms, scoring and flight timing, proven by the same flights.

* **Names of their own.** The three birds of the climb are Crumb, Pepper and Dusk. In the rules their kinds are the dawdler, the cruiser and the swooper, and their habits are to chase, to ambush, to mirror and to be shy. A bird that comes down on another bonks it. A save from 6.0 or 6.1 is read as before.
* **A bird that moves by itself.** A bird in a room used to be one finished drawing at a time, swapped for the next: fine in a still, and stiff in motion. Now the studio hands the game the painting in six parts, the body, the two wings, the tail and the two feet (`assets/art/birds/parts0.webp` to `parts9.webp`, with `parts.json` to say where each lies), and how each of its 67 poses holds them (`figures.json`). The game has the studio's skeleton (`src/art/birds/figure.rs`) and draws every bird afresh each time the glass is painted. Nothing is picked from a list of drawings, so no pose is ever swapped for the next (`src/arena/animation/motion.rs`). The wings come down on the very tick of a beat and are raised again in time for the next, so every beat of a flurry is a whole stroke. A bird that leaps from a perch gets its wings up first. The body rides up on a stroke and rocks back a little. The head holds steady against the swings of the body and comes round after them. The tail and the feet come last, and swing past where they are going. A bird lets its feet down to land, comes in with its wings out, and folds them once it stands. On its feet it walks by the ground it covers: a foot that is set down stays where it was put, and its head holds back and is thrust on as a pigeon's is. In the air it leans on a spring: upright to rise and sink on the spot, stretched out along its path the faster it travels, back a little when it is carried backwards, and up on end again to set its feet down. The rules know nothing of any of it. The ten sheets of flight drawings are gone, and the browser's download is 4.5 MB smaller.
* **Straight up looks straight up.** A beat of both wings climbs as it always did. The bird now climbs upright and beats its wings in time with the taps, where it used to be drawn flying sideways.
* **A tumble in one piece.** A bird that tumbles turns head over heels smoothly. With reduced motion it keeps three still attitudes.
* **Lit by the room.** The pilot's cream edge and the dark rim around every bird are gone; they made stickers of the paintings. Each room's light is read from its own background as it loads: sunlight with some of its sky in it from above, and its own dusk from below. A bird wears a soft glow along the top of its outline, shade along the bottom and a little of each across its feathers, level on the glass however it turns. The pilot gets more of it, so the eye still finds its own bird first. The soft shape of each of a bird's parts carries the light, in place of the pilot's full-size edge.
* **One pen.** The stands, eggs, Sparks, feathers and arrows were drawn with a near-black line around them, and the birds and rooms with none. Each line is now a deep shade of the color beside it, the whites come down to a painter's white and the tones of the stands lie broader, as a brush leaves them. The shapes are the same to the pixel. A stand also takes the room's light the birds fly in: sun on its top, and a little shade on its front. The dark smudge behind a bird that is about to arrive is a pale mist.
* **A face that lives.** The painting has the face of the cover: eyes wide, and the bill open in a laugh. The studio now cuts that face into small pieces in other moods, each eye half shut and shut and the bill shut by thirds, for the five birds that wear it (`assets/art/birds/moods.webp`, with `moods.json` to say where on the painting each piece lies). The game lays them on the bird's face, wherever its body carries it. So a bird blinks in its own rhythm whatever it is doing, and blinks as it turns about. It shuts its eyes tight at a knock or a hard landing. Its bill opens for a beat of the wings, a climb, a dive, a fright or a cheep, and eases shut on a glide and at rest. A pilot left standing lets its lids droop after ten seconds and nods off after fourteen, until a step, a rival or a prize wakes it. A resting bird's blink used to be a drawing of its own, which moved the whole body for the length of the blink. The five bosses keep the faces of their portraits. With reduced motion every face stays as it was painted.
* **Weight and breath.** A drawing of a bird used to keep its painted size whatever happened to the bird. Now its body gives under a landing, the more the harder it comes down, and springs back. It stretches as it leaps, dips a little with each beat of the wings and draws out a little in a fast climb or a dive. Shorter is wider: it keeps its bulk. At rest it swells and sinks with its breath, deeper when the pilot dozes. A rival that gathers itself to take off crouches first, which is easier to read than the drawing alone was. The rules know nothing of any of it, and with reduced motion a bird keeps its painted size.
* **A turn in the air.** A bird that turned about in the air was mirrored from one picture to the next, and its head was at the other end at once. Now it comes round in an eighth of a second like the solid thing it is: it narrows to the width of a bird seen end on, unfolds the other way, and its lean swings on from where it was. On its feet it comes round the same way, sooner and with a little hop. With reduced motion it turns at once.
* **Story scenes that flow.** A film used to be a run of stills. Each panel replaced the last in one frame, and so did each shot. A wipe laid dark ink over the new picture and drew it away. The frame, the title above it and the caption under it jumped to their new places. Now a panel comes on over the one before it in a sixth of a second. A shot dissolves in over the last one, a blow in a twelfth of a second and the rest in a fifth; a wipe clears the shot before off the new one; and a film opens out of the dark. The frame glides from the shape of one shot to the shape of the next, and the title and the caption go with it. A caption goes before the next one comes. A speaker who speaks on keeps the ring and the face they were left with, and a face changes into its expression where it used to snap to it. The camera, the lines and the bars are drawn at the moment the glass is painted, between two ticks of the rules, so a pan is as smooth as the screen is fast. The shots are as long as they were, the camera keeps the path 6.0 worked out for it, and with reduced motion a film is the run of stills it was.
* **The wings fly on.** In the air a bird used to swap its pose for a greeting when it won a prize or a rival lined up on it, which snapped its wings to a new place for a fifth of a second. Now the wings fly on. Its face says it: the bill comes open, and for an egg the eyes shut a moment in delight. Its body says it too: it lifts at good news and starts at a fright. The rivals' own passing greetings in the air are gone for the same reason.

## New in 6.1

6.1 is the game of 6.0: the same rooms, rivals, scoring, flight timing and saves. It changes how the game looks, where it runs and how its code is laid out. The sections after this one are the 6.0 notes, brought up to date where 6.1 changed a fact. The [art credits](ART_CREDITS.md) say how each picture was made.

* **One painted flock.** All ten birds fly in the painted body of the cover, in all 67 poses. Pidgin’s flight drawings are unchanged, byte for byte. Crumb, Pepper, Dusk and the Messenger are the same painting in their own feathers and vests, and each boss wears the head of its own portrait. The toy models no longer draw any bird.
* **A face for every line.** Every bird has all 14 portraits, 140 in all. In 6.0 twelve story lines were spoken beside an empty ring.
* **Sharper films.** The 96 story panels are kept at 768 × 438 and shown as kept. 6.0 kept them at half that size and doubled each one on the phone.
* **One store.** The view from above and the parking lot show the round tower and the glass upper floor of the entrance painting. So do the eight story panels that show the store from afar.
* **A top bar without words.** The score sits over the rooms of the climb as fifteen pips, beside the level’s two goals, and Pidgin beside the lives left and the strength of the wings. The words LEVEL, LIVES and BOTH are gone. In 6.1 a fine cream edge marked out the pilot among the flock; 6.2 lights the birds instead.
* **To the edges of the glass.** On a phone with a notch, every screen paints behind the notch and the home bar. On the title the cover’s sky is carried on above the painting, sun and all. Nothing to read or touch moves.
* **A name card behind the birds.** A boss’s name and its word hang in the room, and the birds fly in front of them. In 6.0 the card lay over the playfield, and Pidgin could be lost under it as the perches fell away. It now comes in softly and is gone as the duel opens.
* **Round circles.** The wing buttons, the pause button and the medals are drawn with as many sides as their size needs. 6.0 drew every circle with twenty.
* **In a browser.** `cargo xtask web` builds the game and its page into `target/web`. The page shows how much of the game has arrived, and offers another try if the line drops.
* **An iPhone build without a Mac at hand.** In the repository that holds this project, the workflow `.github/workflows/pidgins-iphone.yml` builds the Xcode project on a hosted Mac, plays the game in Apple’s simulator with real touches, and keeps its pictures, a film and the unsigned app. The Xcode project now hands Xcode an object to link. Without one it made an app with no program in it.

### The code

* The rules are typed Rust in `src/sim`. The flight’s state, the game’s data and a tick’s events are plain types, and no JSON is read or written in a tick. The engine that worked on loose JSON is gone.
* The Flight Book’s save, the story and the arena’s two picture sheets are typed in the same way. A save is worded byte for byte as 6.0 worded it.
* Two kinds of save are read differently. A save that says something is still owed at a boss’s door goes on to the boss, where 6.0 stopped. A save whose two halves of the climb are more than a level apart, or whose switches or feats are of the wrong kind, is passed over for the generation before it.
* The arena’s drawing, the screens and the Flight Book have a file to each part. The developer’s screenshot and recording tools are in `src/game/studio.rs` and are compiled for Linux only.
* `cargo xtask audit` also holds the game, its tools, the Android manifest and the Xcode project to one version.

### Proof

* The recorded campaign and the five Rush duels come to the checksums of 6.0, state and events alike.
* Flights the recordings never fly are pinned to checksums taken from 6.0’s own engine before it was removed: wandering pilots, every room in the data, every film, old saves, the edges of the rules, and the sound each flight makes.
* The rules were broken in 159 places, one at a time, to see what the proofs would catch. They caught 143. Six more are pinned now, two were stores that nothing read and are gone, and eight change nothing that can be seen.
* `cargo run --release --locked -- --capture DIR` photographs 58 screens along the recorded flights on Linux, for comparing one build with another. `--capture DIR iphone` photographs them on an iPhone’s glass, notch and home bar included.
* `cargo run --release --locked -- --motion DIR 468 SCRIPT` flies a flight from a script on Linux and photographs every tick of it, with a note in `track.csv` of where the pilot’s feet are on the glass and in `poses.csv` of how it held itself. The script has a letter for each tick: `u` beats both wings, `a` and `d` the left one and the right, `l` and `r` hold one down, `A` and `D` dart, and any other letter rests. Two builds flown from one script can be laid side by side, tick for tick.
* `cargo run --release --locked -- --screening DIR 468 FILM` plays a film of the Cinema by itself on Linux and photographs every tick of it, with a note in `shots.csv` of the shot each tick was in. FILM is the film's place on the shelf, from nought, and two more numbers photograph only the ticks between them.
* `cargo xtask trailer` films the game on Linux: the title, the first film, a few seconds of every stage from the recorded climb, two rivals and three of the flock, on an iPhone’s glass, with the game’s own sound. It needs `xvfb-run` and FFmpeg, and writes `pidgins-trailer.mp4` in the target directory.
* `cargo test --locked` runs 118 tests. The bird studio keeps 24 of its own and the icon tool its own, as below.

6.1 has not run on a real iPhone. The build is unsigned, and Apple’s simulator is as far as it has gone. The Android app has not been built or run in 6.1. Its code passes the compiler’s checks and the linter for Android, and no more is claimed for it.

## The Rust conversion

The [Rust bird studio](tools/birds/main.rs) renders each character into RGBA before packing. Pidgin now uses the [original title illustration](tools/birds/painting/cover.webp) as his texture in every pose. The [renderer](tools/birds/painting/mod.rs) traces the contours of his body, wings, tail and feet, attaches them to a skeleton and draws them with a depth buffer. The face, beak and vest use the original source coordinates throughout. The wing feathers use their own local scale at the two shoulders. The illustration shows one view. Folding the wings, standing, blinking and stepping require approximations where the source hides a surface. Since 6.1 the other nine birds are drawn from the same painting. The [icon tool](tools/birds/icons.rs) blends colours by opacity before downsampling.

The [Rust build tools](tools/xtask/src/main.rs) replace the former helper scripts. The tools invoke the appropriate SDK programs and media codecs. Android builds require the SDK, NDK and JDK for signing utilities. Device installation on iPhone requires Xcode 26.x and Apple signing. The Android and iPhone build guides cover platform-specific setup. No optional asset tools run on either phone.

The frame sampler and input recordings use the same small Rust input type. A correction to an existing stroke is separate from starting a new flap. Since 6.1 the simulation is typed Rust and handles no JSON in a tick. The Android render thread waits while suspended and releases EGL surfaces before acknowledging destruction. The mixer closes its channel and joins its worker at shutdown.

## Smaller downloads

Install only the package for your device. All fifteen rooms, all five bosses, all six films, the full soundtrack and the bird art are embedded. The emulator package, standalone comparison, video and lossless soundtrack are optional. The native game never requests these downloads.

* The 6.0 ARM64 APK is about 21 MB. The 5.3 APK was 85.4 MB. Android can load the aligned native library directly from the APK. The build uses Rust link-time optimization and a single code generation unit.
* The full asset directory went from 79.7 MB to 19.3 MB. In 6.1 it is 21.2 MB, for the larger film panels and the added portraits. In 6.2 it is 17.6 MB: ten small sheets of a bird's parts took the place of the ten sheets of flight drawings. The artwork retains the dimensions of 5.3. Colors use lossy WebP compression. The sprite masks use lossless alpha. The [comparison](reports/mobile-textures.txt) reports absolute brightness change on a 0–255 scale and peak signal-to-noise ratio, both weighted by opacity. The report separates the 18 unchanged bird sheets from the earlier full set. The pose and flock tests cover the redrawn pilot. Both texture reports are 6.0’s measurements. They were not made again for 6.1: its changes to the pictures are listed in the art credits, and the bird report is its own.
* Film data occupies 4.43 MB. It was 2.09 MB in 6.0, at half the size each way, and 17.07 MB before. All 96 used panels are encoded independently. The game keeps the six cover textures and one active frame. A single 768 × 438 RGB panel is about 1 MB. This replaces a persistent 28.3 MB decoded RGB sheet. Temporary decoding and GPU memory are separate.
* The game streams an approximately 205 kbps, 44.1 kHz stereo MP3 made from the remaster. The [soundtrack measurements](audio-tools/README.md) compare it with the lossless file. The game keeps the full duration and sample rate. Compression is lossy.
* The optional iOS packaging pass in `cargo xtask ios strip` removes redundant bitcode and debug data before distribution. It compares symbol lists and linked ARM64 test images before accepting the smaller archive. Xcode still has to link and sign the app on a Mac.

## Pidgin’s wings

The opening illustration is the original painting. For the moving character the [Rust skeleton](tools/birds/painting/joints.rs) sizes the near wing to 76% and the far wing to 68% of their painted lengths. Each wing keeps the same scale in every pose. The asymmetry compensates for the large underside of the far wing in this three-quarter view. At the raised pose the span occupies about 660 pixels of a 960-pixel preview, down from 842. Body scale, flight physics and contact points are unchanged.

The shoulder, elbow, wrist and tip checks follow the landmark approach in the [Morphing Birds pigeon configuration](https://github.com/LydiaFrance/morphing_birds/blob/main/src/morphing_birds/configs/pigeon.yaml). The wrist folds farther back during recovery and reopens for the power stroke, informed by [Shen et al., Biomimetics 9, 555 (2024)](https://doi.org/10.3390/biomimetics9090555). The fit and angles are art direction for Pidgin. These sources are references only. No external mesh, motion data or toolkit code ships with the game.

## The ten birds

In 6.0 Pidgin, Messenger, Crumb, Pepper and Dusk gained narrower bodies, higher necks, closer shoulders and a tighter fold to the wings and tail, and the five bosses kept their broad 5.2 shapes. Since 6.1 all ten share one body, the cover’s. The primary feathers still reach full extension.

The [pilot’s skeleton](tools/birds/painting/joints.rs) rotates his head, beak, breast and jacket together. The inner wings pivot at the armholes. The outer feathers follow at the wrist. A regression test measures distances between landmarks in every one of his 67 poses to guard against stretching. His folded wing rests closer to his side. The title illustration keeps the original aspect ratio on tall displays. In the arena the renderer expands the pilot’s airborne drawing about the same actor center to accommodate the longer feathers. The controller, contact points and save data are unchanged.

The changes apply to animated characters in gameplay and to the matching portraits and icons throughout the interface. The separately painted title illustration remains as in 5.2. The story illustrations were enlarged for 6.1 and not redrawn.

* Until 6.1 each bird had a sheet of 67 flight drawings, rendered at 192 × 192. Since 6.2 a bird in a room is drawn from the six parts of its painting, kept on one 512 × 512 sheet a bird, and the 67 poses are figures the game reads. Each of the 140 painted portraits is rendered at 384 × 384, up from 192 × 192. Every bird has all fourteen. 6.0 had 114 and left 26 cells unused. Pidgin’s two sheets use WebP quality 96. Other roles use quality 90 and the shared icons use quality 92. The codec preserves alpha exactly.
* A bird’s sheet of parts is kept at about twice the size a phone shows it, and read through mipmaps. Since 6.2 a bird in a room has no line around it. The room's light parts it from the scenery: a glow along the top of its outline and shade along the bottom, with more of both for the pilot. The toe line, sprite canvas sizes and collision boxes stay intact.
* The Rust renderer tracks animation using simulation ticks. A bird’s figure is carried on once a tick and drawn part of the way from the tick before into this one, so a fast screen shows it smoothly and a repeated display frame does not advance the stroke. A boss’s challenge, an entrance and the gestures of a bird at rest aim at the approved poses.
* In Book → Birds, tap a portrait to play its 1.56-second greeting. The ten sequences include 74 timed expressions and six hops. Tapping the bird repeats the greeting. Reduced motion uses a static greeting and heart. A chirp accompanies the tap when sound is enabled.
* Input tests cover simultaneous and staggered thumb presses, held turns, buffering, independent dives and interrupted touches. Death and trial timeout clear pending input. The campaign replay also verifies that all ten birds unlock.
* The earlier 27-second bird preview uses the previous wingspan. It starts with a climb and shows all ten greetings from 6.2 seconds onward. The recording uses an unlocked test profile. Normal saves are unaffected.

### Checking the builds

The [bird report](reports/bird-report.json) measures the standing portraits. Each value is the average width covered by the character in the band 65–75% down a 384-pixel cell. The calculation includes folded feathers and weights translucent pixels by opacity. It excludes the widest part of an extended wing. The check also holds all ten birds to one toe line and one body, and verifies every cell for missing art and visible pixels at the borders. The 5.2 and 6.0 columns are what those releases measured.

| Bird | 5.2 | 6.0 | 6.1 |
|---|---:|---:|---:|
| Pidgin | 222.3 px | 173.4 px | 173.4 px |
| Messenger | 224.3 px | 177.7 px | 173.4 px |
| Crumb | 239.6 px | 191.2 px | 173.4 px |
| Pepper | 223.0 px | 191.8 px | 173.4 px |
| Dusk | 219.8 px | 189.4 px | 173.4 px |
| The Lot Watcher | 222.2 px | 222.2 px | 173.4 px |
| The Cart Corral King | 235.9 px | 235.9 px | 173.4 px |
| The Doorkeeper | 222.9 px | 222.9 px | 173.4 px |
| The Aisle Captain | 216.7 px | 216.7 px | 173.4 px |
| The Seed Veteran | 229.5 px | 229.5 px | 173.4 px |

Compile the studio with Rust. Run it with FFmpeg on the path to decode the original WebP once. The sheet packaging step also requires the libwebp encoder in FFmpeg. The original cover file in the studio stays out of the runtime packages. The last command looks over the finished sheets and prints the bird report.

```
rustc --edition=2021 -O tools/birds/main.rs -o studio
./studio target/raw
cargo xtask birds target/rebuilt-birds
cargo run --locked --release --example check_flock
```

Use `cargo xtask birds` without an output argument to replace the in-game sheets. The tool encodes all 22 sheets before installing any, and installs the three maps beside them: `parts.json`, where the six parts lie on a bird’s sheet; `figures.json`, how each pose holds them; and `moods.json`, where the pieces of the face lie.

## Other 5.1 upgrades retained

* Both wings light on a straight climb. Follow the wing trails and contact shadows to judge a landing. Each area has its own lighting and atmospheric effects. Disable motion in the Flight Book to reduce distractions.
* The Manual offers interactive tips. The Flight Book shows your progress toward medals, gives unlock clues and lets you greet all ten birds. A fixed width for each score and timer digit keeps the counters steady.
* All six films use revised transitions, caption treatment and portrait cues. The Rust renderer samples each illustration in isolation. Since 6.1 a panel is kept at 768 × 438 and shown as kept. The GPU holds the active panel and six covers.
* Headphones make the directional effects and different reflections in each location easier to hear. Warnings briefly lower the music. The supplied recording has a new stereo master with controlled bass, clearer midrange and a continuous loop. Its final 2.516 seconds of quiet decay now overlap the opening. See the [measurements and rebuild steps](audio-tools/README.md).

## What stayed consistent

The game keeps the supplied character identities, dialogue, level layouts, scoring and flight timing. The 4.0 input tracks still complete the campaign and all five Rush rounds, matching the expected state and event checksums. The native 5.0 save format is unchanged. This edition uses the same timing and sprite coordinates for collisions. Atlas coordinate tables, test recordings, credit history and license terms remain intact.

## Media checks

In the release audit, none of the shipped image, font, music and platform icon files matched the contents of an original 4.0 file or an earlier 5.0 media file. The Android launcher uses the 512-pixel icon in WebP format. The iPhone icon is its opaque 1024-pixel derivative. The additional story, shot and world JSON files contain revised presentation data.

The [texture report](reports/texture-report.json) compares decoded pixels with the 5.0 source textures. The Rust tool adjusted 30,646,073 of 31,878,091 visible pixels over 27 non-character textures. It retained every alpha value and pushed no new visible color channel to an extreme. Those checks refer to the pre-compression masters. See the [mobile measurements](reports/mobile-textures.txt) for both compression checks. Both fonts were rebuilt from the supplied variable faces with adjusted weights and spacing. The original recording was compressed. FLAC preserves the processed audio without another lossy encode.

The iPhone static library and the two Android native libraries each contain all runtime resources from this release. Each phone launcher supplies the icon separately. The game needs no network connection or media downloads.

## Optional production tools

All shipping assets are already included. The commands below take original, user-supplied inputs for optional remastering. An explicit output directory keeps the shipped assets unchanged. The texture pass reads the 5.3 lossless master tree. The optional verifier compares the decoded mobile art against those masters. For the bird sheets, repainted in 6.1, it checks dimensions only. The texture pass knows nothing of 6.1’s work on two backgrounds and the film panels, which those masters do not hold: encode into a folder of its own, and leave `stage-0-rear.webp`, `stage-1-rear.webp` and `film.bin` in the game as they are. The font tool reads WOFF2 using Rust, evaluates the variable outlines at the chosen weights and writes two static TrueType fonts. The display face has fixed-width numerals.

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

The audit checks project source extensions, the required resource count, nonempty files and WebP container lengths, and that the edition is written as one number everywhere. Both mobile build tasks compare all 55 game resources with the bytes in their compiled libraries. See the [main guide](README.md) for the results and remaining hardware checks.
