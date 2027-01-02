# STRUTHIO · ARCADE

You climb one tower of floating islands, eight screens tall, from the grid
floor to the moon. Take the six rings in any order, then take the gold ring at
the moon: it destroys every rival and starts the next, harder round. The ring
placements run through ten fixed sets, then repeat.

The game is written in Rust. It draws every pixel itself, so it asks the
browser for no WebGPU, no WebGL and no graphics card.

## Play

Serve the folder and open the address in any current browser:

    node tools/serve.mjs            # or: python3 -m http.server 8000

The browser needs WebAssembly with SIMD: Chrome or Edge 91, Firefox 89,
Safari 16.4, or anything later. Served over https, the game installs as an app
and plays without a network: on an iPhone, open the address in Safari and choose
Share, then Add to Home Screen.

| Action | Touch | Keys | Controller |
| --- | --- | --- | --- |
| Flap left or right | tap that wing | ← → or A D | stick or d-pad |
| Flap straight up, hard | tap both wings, or between them | ↑, W, Space or Enter | up, or any face button |
| Dart | flick down on a wing | ↓ or S | down |
| Pause | the button at the top right | Esc | Start |

### What the screen tells you

- **Your bird upright**, neck and lance to the sky and a wing to either side: it
  rises straight up, and whoever it meets now is beaten.
- **The stripes** spread under the little moon are the strength in your wings, and
  so are the rings of light around the two you press. Flapping spends it, from
  the tips inwards, and it comes back on any island. When they burn red, land.
- **The little moon** turns with the big one. The six rings of the round stand
  beside it and light up as you take them. When all are lit, the gold ring
  closes around it: that is where it hangs, at the moon.
- **The score** turns to gold once it is your best ever.
- **The jouster** counts the lives you have left: it reels when you lose one
  and lands anew when you win one.
- **The line at the right** is the whole tower. The arrow is you, the fainter
  one your ghost, and the bright rings are those still to take.
- **The red along the islands** is lava, and heat runs through it. It is light
  and burns nobody: every island is ground to stand on.

### Besides the climb

- **Your ghost** is your best run, flying the tower beside you.
- **Last flight** shows the end of a run again. Take the wings at any moment of
  it for a second chance, which is not ranked.
- **The daily tower** is the same for everyone, all day.
- **Your climb** draws a finished run: how high it was when, its rings, its falls.
- **The photo** is the whole run in one long exposure, on the game's own box, to
  save or share.
- **Left alone**, the title plays to itself and gives away a tip or two.

A run is saved as it goes. Close the page mid-climb and the title offers
CONTINUE: the run waits on the pause card, whole, with its ghost beside it and
its climb and its photo from the first wing beat. If the browser has no room to
keep the run, the pause card says NOT SAVED. High scores from STRUTHIO ARCADE
1.x are still there.

## The app

`app` is the same game with no browser around it, for iPhone and iPad (iOS 15
or later) and for Android 11 or later. The game draws and sounds the same in
all of them: only what holds it is another.

    app/android/apk.sh                  builds target/android/STRUTHIO.apk
    app/android/bundle.sh               builds target/bundle/STRUTHIO.aab, for Google Play: see app/android/store
    open app/ios/Struthio.xcodeproj     on a Mac: name your team under Signing, and run it on your phone

GitHub builds both whenever `app` changes, and plays them on simulated phones.
What came out, and pictures of it, are kept with each run under Actions.

The game keeps a run, the records and the settings on the phone. It asks for
nothing, and sends nothing anywhere.

## Desk mode

For play at a desk with a keyboard (Graphite opens the game this way), add
`?desk` to the address:

- there is no title: a new run waits, and the first wing beat begins it;
- the screen takes no taps or clicks, and a controller still works;
- a run that ends offers a new one at once;
- its run is saved apart from the other, and the records are shared.

`?seed=7` asks for one particular tower, with or without the desk.

## Forgiveness

Small, invisible helps in the player's favour, after Celeste's and Nintendo's
published practice:

- **Mercy invincibility:** 2.5 s after a respawn, as long as Super Mario Bros.
  after a hit (158 frames).
- **Straight up wins:** rising straight up (a both-wings flap, no sideways
  drift) always wins a contact with a rival, whatever the heights. The bird
  stands upright in the air only while that holds.
- **Two thumbs, one flap:** nobody's thumbs land together to the tick. If the
  second comes up to a tenth of a second late, the flap is straightened in the
  air at once, and up to 0.16 s late it still lifts you straight up. When they
  lift unevenly, the slower thumb does not steer for a tenth of a second.
- **Joust grace:** a rival up to 2.5 px higher only bounces you.
- **Corner correction:** clipping an island's underside by up to 4 px slides
  you round the edge instead of bonking.
- **Ring slack:** rings are caught 2 px beyond their drawn radius.
- **Quiet assist:** from the third death since your last ring, one fewer rival
  is in play until you take a ring.
- **Flap buffer:** a flap pressed up to 8 ticks early is kept and fires as soon
  as it can.

You start with 11 Joust Marks (lives), the maximum.

## The code

    index.html struthio.js   the page: hands the game touches and time, shows its picture
    struthio.wasm            the game, built from src and committed
    sw.js                    keeps a copy for when there is no network
    licences.txt             the pieces that others wrote, and their words; it goes with the page and the apps
    src                      the game; src/lib.rs says what each module is
    art                      the paintings, built into the game
    assets                   what the page itself loads: the music, the icons
    ../docs                  the page and all it needs once more, for GitHub Pages
    tests                    tests/golden holds what version 1.9.0 did, and this game is held to it
    app                      the game as an app; app/src/lib.rs says what each module is
    examples                 pictures, sounds and timings of single parts
    tools                    build, serve, measure

`src/sim` is the rules, in whole numbers, sixty ticks a second: the same inputs
always fly the same flight, on every machine. Nothing in `src` but `src/web`
knows that a browser exists.

## Working on it

You need Rust 1.89 or later with its browser target
(`rustup target add wasm32-unknown-unknown`).

    tools/build.sh              builds struthio.wasm and stamps its version
    cargo test --workspace      the rules, the pictures, the sounds, the saves, the app
    node tests/page.mjs         the page in a real browser (needs Playwright)
    node tools/perf/run.mjs     how long a frame takes there, on a phone and slower

## Release

    STRUTHIO_KEYSTORE=… STRUTHIO_KEYSTORE_PASSWORD=… tools/release.sh

builds all that is sold, into `dist/release`: the app for Google Play, and one
zip for anybody who buys it elsewhere, with the game, the book of its source
and the kit to make a stencil. The book and the kit are not in this
repository: lay them in `extras`, as `book.pdf` and `stencil.zip`.


GitHub can serve the game itself: under Settings, Pages, choose this branch and
the folder `/docs`, where `tools/build.sh` keeps a copy of the site.

    tools/build.sh zip

builds the game and packs `dist/STRUTHIO_ARCADE_<version>.zip`: unpack it
wherever else static files are served. `_headers` is for Cloudflare Pages and
Netlify; elsewhere, mirror its rules, so that `sw.js` is never served from a
cache.
