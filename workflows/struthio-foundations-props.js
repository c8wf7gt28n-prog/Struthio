export const meta = {
  name: 'struthio-foundations',
  description: 'Build modules of the Rust STRUTHIO in parallel, each in its own git worktree; then a verifier proves each against the old game and fixes it, and an editor makes the code beautiful',
  phases: [
    { title: 'Build', detail: 'one engineer per module, each in an isolated git worktree' },
    { title: 'Verify', detail: 'an independent verifier compares each module with the old game, breaks it and fixes it' },
    { title: 'Edit', detail: 'an editor makes each module clean, hygienic and beautiful without changing what it does' },
  ],
}

const S = '/tmp/claude-0/s/975223776811/scratchpad'

const HOUSE = `You are one of a team rebuilding STRUTHIO, a much-loved arcade game, in Rust. Read this whole brief before you start.

THE GAME
STRUTHIO is in the family of Joust. You ride an ostrich, flap to fly, and unseat rival riders by meeting them with your lance higher than theirs. There is one tower of floating islands, eight screens tall, from a grid floor (lava beneath it) up to the moon. Take the six rings in any order, then the gold ring at the moon: it destroys every rival and starts the next, harder round. Unseated rivals leave eggs; take them before they hatch.

THE REBUILD
The old game is JavaScript that draws through WebGPU, and its owner is sick of WebGPU errors. The new game is one Rust crate that draws every pixel itself into a frame in memory, compiled to WebAssembly; a small page copies each finished frame to a canvas. A frame is 768 pixels wide: three to each of the world's 256. The playfield is 768 by 1152; on a tall phone the frame grows (up to 1664 rows) so that a HUD fits above the playfield and wing pads below it.
The owner's words: "Pure rust", "Clean, hygienic, and beautiful code", "Improve the look if you want", "Improve along the way in ways that would surprise me", "Take my software to the max". And one promise made to them: the game must feel exactly as it does today.

WHERE THINGS ARE
You work in a git worktree of the repository (git rev-parse --show-toplevel prints its root). The crate is in arcade/ inside it (Cargo.toml is there; run cargo from arcade/). Rust is 1.100, the 2024 edition. Never write anything under /home/user/Struthio/arcade: that is a different checkout of the same repository, and it is not yours.
Already written, and frozen unless your job says otherwise:
  arcade/src/lib.rs                the module map
  arcade/src/sim/                  the rules: State, Input, step, Event. Bit-exact with the old game, proven by arcade/tests/golden.rs
  arcade/src/host.rs               the boundary to whatever runs the game: Signal in, Request out, the Game trait
  arcade/src/gfx/surface.rs        the pixel surface: premultiplied RGBA, one u32 a pixel
  arcade/src/gfx/png.rs            writes a Surface as a PNG file
  arcade/src/art/mod.rs            decode(): a WebP picture to a Surface
  arcade/examples/first_light.rs   a rough first frame drawn the simplest possible way; it shows how the world maps to the frame
The old JavaScript game is still in the tree and is your reference: arcade/src/**/*.mjs, arcade/tests/*.mjs, arcade/index.html, arcade/assets/. It is dense, but it is the truth about how the game behaves. Read the parts your job names, and port what they do, not how they are written. It cannot be run in a browser here (headless WebGPU fails), but its modules that do not draw run under node, and arcade/tests/*.mjs show how: use them as an oracle (compute expected values with the JavaScript, assert that the Rust gives the same).

YOUR PATHS
Create and change only the paths your job lists. Read anything. If you need something changed elsewhere (a dependency, a line in lib.rs, an item in sim or host), do not change it: work around it and say so under "needs" in your report. Colleagues are building the other modules at the same time, each in a worktree of their own; you cannot see their work and they cannot see yours.

THE HOUSE STYLE
Before you write, read arcade/src/sim/step.rs, arcade/src/sim/state.rs, arcade/src/host.rs and arcade/src/gfx/surface.rs, and write code that belongs beside them.
 1. Every module opens with //! lines that say what it is, in the game's own words. Every pub item has a /// line unless its name already says everything. Comments say why; they never narrate what the next line does.
 2. Names come from the game (wing, lance, rider, island, ring, egg, tower) and from plain English. No abbreviations (ctx, cfg, mgr, tmp, buf, idx), no get_ prefixes, no Manager, Helper, Util, Handler, Data or Info.
 3. Small functions that read from top to bottom. Data in tables, not in chains of branches. Types that make a wrong call hard to write: an enum, not a string or a pair of flags.
 4. No dead code, no commented-out code, no TODO or FIXME, no #[allow(...)] without a comment that earns it, no unsafe (the crate denies it), no new dependencies, no global mutable state, no printing from library code.
 5. Nothing that arrives from outside the crate (stored text, host signals, recorded flights) may panic the game: handle it. expect("why this cannot fail") is right for true invariants only.
 6. A number that means something gets a named constant, with its unit in the name or the doc. Whole-number maths wherever the rules or a recording depend on the result; floats are fine for pictures and sound.
 7. Library code must build for wasm32-unknown-unknown: no clocks (Instant, SystemTime), threads, files or environment variables. Time comes in as arguments. Tests and examples may use files.
 8. Tests sit beside the code in #[cfg(test)] mod tests (or in arcade/tests/ where your job says so). They test what the code promises, not how it does it, and their names read as sentences (a_chord_inside_the_window_is_one_straight_flap). Keep your module's tests under ten seconds in total.
 9. The public API will be used by engineers who have only your doc comments. Make the call sites read well, and put a short worked example in the module docs.
Simple and finished beats clever and sprawling. If you find yourself writing a framework, stop. If the job is larger than you can finish well, finish the most important parts completely, in the order the brief lists them, and report the rest as gaps.

THE FOUR CHECKS
From arcade/ in the worktree, all four must pass before any report:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test
    cargo build --lib --release --target wasm32-unknown-unknown
Work is committed on the worktree's own branch and never pushed; other branches and worktrees are never touched.

TEMPORARY FILES, AND SHOWING THE WORK
Temporary files go in {S}/work/<job>/ (create it). Pictures and sounds worth showing the owner go in {S}/show/, named <job>_<what>, and are listed in the report. If the job draws anything, look at it: write a PNG (struthio::gfx::png::encode), open it with the Read tool, and keep going until it looks right. To look at a WebP, or to shrink a large PNG for viewing, convert it with python3 and PIL into the scratch space.`

const BUILDER = `YOU ARE THE BUILDER of this module.
When the four checks pass, commit: git add -A arcade && git commit -m "<module>: <what it now does>"

YOUR REPORT
It is read by the engineer who will join the modules together and who has not seen your work. Be exact, and be honest: a gap you report costs little; a gap found later costs a lot.
  worktree   the output of: git rev-parse --show-toplevel
  branch     the output of: git rev-parse --abbrev-ref HEAD
  commit     the output of: git rev-parse HEAD, after your commit
  summary    what now exists, in a short paragraph
  api        the public items other modules will use: each signature with one line on what it is for
  decisions  choices you made that the integrator must know (formats, coordinate conventions, what you left out and why)
  needs      anything you need changed outside your paths, or "nothing"
  checks     the commands you ran and their results, with every measurement your job asks for
  gaps       what you did not do, could not verify, or are unsure about; "none" only if that is true
  previews   the files you put in {S}/show/`

const JOBS = [
  {
    key: 'gfx',
    brief: `THE JOB: drawing (module gfx)
Paths: arcade/src/gfx/** (keep every name and signature already in surface.rs and png.rs; add freely), arcade/examples/gfx_*.rs, arcade/tests/gfx_*.rs.

Everything the rest of the game needs to put pixels on a Surface. The world view, the HUD and the menus will all be written on top of what is built here, so it must be correct at every edge, fast, and a pleasure to call.

Speed is a requirement, not a hope: a whole frame is composed sixty times a second in WebAssembly on a phone, with no graphics card. There is no unsafe and there are no SIMD intrinsics; write loops the compiler turns into SIMD (the wasm build enables simd128 in arcade/.cargo/config.toml): work on whole rows as slices, zip instead of index, keep inner loops free of branches, and blend two channels at a time inside a u32 where that helps.

Build:
 1. Rectangles and clipping: a rectangle type in whole frame pixels, with intersection. Every drawing call clips correctly on all four sides, including shapes wholly outside the surface and at negative positions.
 2. Sprites: draw a surface, or a rectangular part of one, onto another:
      - replacing (an opaque copy), over (premultiplied alpha), or added (light; saturating);
      - mirrored left to right (riders face both ways);
      - faded (an opacity) and tinted (multiplied by a colour): the translucent ghost of a best run, flashes, fades;
      - stretched to any size, nearest or smooth, for effects and menus (this path may be slower).
    If measurement shows it pays, add a prepared form for big layers that are mostly clear or mostly solid (runs per row), so that clear runs cost nothing and solid runs are copies.
 3. Shapes: rectangle (solid or translucent), gradient (top to bottom, side to side), rounded panel with an optional border, line, disc, ring with a thickness and optionally only an arc of it, triangle, and a soft round glow that is added like light. Anti-aliased wherever an edge would otherwise look jagged.
 4. Lettering. The old game's 5 by 7 bitmap font is in arcade/src/data/rules.mjs under font_5x7 (51 glyphs: space ! ' ( ) + , - . / 0-9 : ; ? A-Z [ ]); read its format there and port it to a Rust table. Add the few glyphs a game needs and it lacks (at least % # & * = < > " and a multiplication sign), drawn in the same hand. Draw text at whole-number scales with a fill (one colour, or a gradient from top to bottom), and optionally an outline, a drop shadow and a glow; measure text before drawing it; align left, centre or right; digits all the same width so that a score does not jitter. The game's poster (arcade/assets/art/hero-art.webp) shows the look to live up to: gold lettering with a dark outline.
 5. The grade: the finishing pass that turns the composed scene into the frame the player sees. Bloom (bright things glow: threshold, shrink, blur, add back), a tone curve and a colour tint through lookup tables, a vignette, optional scanlines, and a whole-pixel shake. The old game's finishing pass is the post shader in arcade/src/render/renderer.mjs (WGSL; look for Post, bloom, exposure, scanline, vignette and the blue grade): its look is the default. Put the settings in a struct whose fields the caller can vary from frame to frame (warmer near the lava, colder near the moon), and make turning bloom or scanlines off cost nothing.
 6. Colour: only the helpers the above needs (from 0xRRGGBB, mixing, scaling).

Budgets, measured natively on this machine in the dev profile (it is optimised; see Cargo.toml), for a 768 by 1152 frame: an opaque full-frame copy under 0.3 ms; a full-frame alpha layer under 2 ms; forty 96 by 96 alpha sprites under 0.4 ms; the grade with bloom under 3 ms, without bloom under 1.2 ms. A phone in WebAssembly will be several times slower, so beat these where you can.

Proof:
 - Tests: blending against a plain floating-point reference, within one step in 255, over a grid of colours and alphas; every clipping case; mirroring; added light saturates and never wraps; text measures what it draws; the grade with everything off returns the scene unchanged; everything is deterministic.
 - arcade/examples/gfx_bench.rs prints the median time of each budgeted operation. The numbers go in the report.
 - arcade/examples/gfx_card.rs draws a test card that uses everything and writes it as a PNG to the path given as its argument. Make it handsome: it will be shown to the owner as the first proof of the new renderer. Save it as {S}/show/gfx_card.png.`,
  },
  {
    key: 'backdrop',
    brief: `THE JOB: the backdrop (module view::backdrop)
Paths: arcade/src/view/backdrop.rs, or arcade/src/view/backdrop/** for more than one file (arcade/src/view/mod.rs already declares the module; do not edit it), arcade/examples/backdrop_*.rs, arcade/tests/backdrop_*.rs.

The painted night behind the tower and everything alive in it. It is the first thing drawn each frame and it covers the whole playfield, so it is also the most expensive thing in the frame: it must be fast.

What to build: a Backdrop that is loaded once and then draws itself for a given moment:
    Backdrop::load() -> Backdrop
    backdrop.draw(&mut frame, top, &moment)
where frame is a Surface 768 wide, top is the frame row where the 1152-row playfield starts (the frame may be taller than the playfield), and the moment says how far up the tower the camera is (0.0 at the floor to 1.0 at the summit), the time in seconds, and where the music's beat is. draw must write every pixel of those 1152 rows, all opaque, and nothing outside them.

What to port:
 - The two plates: arcade/assets/art/background-rear.webp (768 by 2304, solid) and background-near.webp (768 by 2304, with alpha). Decode them with crate::art::decode.
 - How they scroll with the climb: world() in arcade/src/render/scene.mjs and backgroundProgress in arcade/src/render/camera.mjs. With rest = 1 - climb, the rear plate shows a 768 by 1152 window starting at row round(rest x 1152); the near plate shows a 768 by 768 window starting at row round(rest x 1536), stretched to 1152 rows.
 - The depth grade baked into the plates when they load: depthGrade and ARCADE_DEPTH in arcade/src/render/grade.mjs, used by buildAtlas in arcade/src/render/atlas.mjs.
 - Everything that moves: the MATERIAL_WORLD part of the fragment shader in arcade/src/render/renderer.mjs (WGSL), and buildArcadeGlobe in arcade/src/app/art.mjs. The moon turns (it sits at rear-plate texel (608, 254), radius 118, one turn every 50 seconds); stars twinkle; pulses run along the grid floor; the city glows; a shooting star crosses now and then; gold glints run up the vines of the near pillars and their cyan edges shimmer. Some of it moves with the music: see how arcade/src/app/session.mjs feeds the renderer its beat and drive values.
   Port the look faithfully, but not the method: the shader shaded every pixel every frame, and this must not. The plates are still; pay only for what moves (find the stars once, at load; redraw only the moon's disc; touch only the rows a pulse is on).
 - Not part of this job: the old finishing pass (bloom, tone curve, blue grade, scanlines, vignette). A colleague is building that in the drawing module. Draw what the old shader produced before that pass, and report anything in the backdrop that depended on it.

Then improve it, as the owner asked, with taste and at no cost per frame:
 - A colour journey. The mood should change with the climb: ember warmth low down, near the lava; cold cobalt in the middle of the tower; violet and silver near the moon. Plate rows correspond to height, so this can be baked into the plates at load.
 - One or two living details of your own, only if they earn their place: a faint aurora in the highest screens, far lightning in the city, a second kind of shooting star. Fewer and better.

Budgets: draw for a full playfield in under 1.2 ms (median, natively, dev profile); memory under 30 MB; report how long load takes.

Reference pictures of the old game: {S}/ref/panel_vs_browser_1479.png, panel_vs_browser_2809.png and panel_vs_browser_climb_6000.png (each is two 320 by 480 views of one moment side by side; the right half is the old browser game after its finishing pass). {S}/show/first_light.png is the rough first frame from arcade/examples/first_light.rs: plates only, no grade, nothing moving.

Proof:
 - Tests: every playfield pixel is written and opaque at climb 0, at 1 and between; nothing outside the playfield rows is touched; the same moment always gives the same pixels; nothing reads outside a plate at either end of the climb.
 - arcade/examples/backdrop_bench.rs prints the median draw time.
 - arcade/examples/backdrop_show.rs writes frames at climb 0, 0.25, 0.5, 0.75 and 1 as {S}/show/backdrop_000.png to backdrop_100.png, and one picture that shows the moving things at a few moments. Look at them, and compare them with the references.`,
  },
  {
    key: 'islands',
    brief: `THE JOB: the islands (module art::islands)
Paths: arcade/src/art/islands.rs, or arcade/src/art/islands/** (arcade/src/art/mod.rs already declares the module; do not edit it), arcade/examples/islands_*.rs, arcade/tests/islands_*.rs.

The picture of each of the forty-three islands of the tower (sim::tower::ISLANDS; number 0 is the ground), prepared once at the size it is drawn, and the knowledge of where it goes.

How the world maps to the frame: a world pixel is three frame pixels across; heights are doubled on the way to the screen ("presentation y = 2 x sim y", arcade/src/render/camera.mjs), so with the camera's top at camera_top (in doubled world pixels), a world point (x, y) is at frame pixel (3 x, 3 (2 y - camera_top)). An island's walkable top is the top edge of its rect in State::platforms. The world wraps every 256 pixels, so an island that crosses the edge is drawn twice; that is the caller's job, but the docs must say so.

What to port:
 - The sheet and its ten masters: arcade/assets/art/islands.webp and islands.json (nine island looks and the ground; capTop is the row of the walkable top; the rows above it are decoration that stands on the island). There is no JSON reader in the crate yet: write the ten rows as a Rust table.
 - The layout and the bakes: arcade/src/render/islands.mjs (buildIslandLayout, islandGeometry, bakeIslandLayout: which master an island wears, its depth, the lip fit, the area-resampled bake at screen size) and how arcade/src/render/atlas.mjs and arcade/src/app/art.mjs prepare the sheet first.
 - How an island is put on screen: islandPlan, drawPlatform, drawIslandArt, drawGroundCourt, drawIslandMaster, islandCurrent and signalY in arcade/src/render/scene.mjs, including the thin gold line along the lip, and the MATERIAL_ARCADE_ISLAND part of the shader in arcade/src/render/renderer.mjs (what it does to an island's colours).
 - sim::tower::Island already carries look (0 the ground, 1 to 9) and mirror, generated from the same map the JavaScript uses. Check that the JavaScript's choice of master and mirroring agrees with them for all forty-three; if it does not, follow the JavaScript and report the difference.
 - The tower's islands never warn, rise or vanish (sim::state::Platform has only a tick and a rect), so port only what a standing island shows.

What to build:
    Islands::load() -> Islands
    for island number n: its picture (a Surface at frame size with decoration, cap and body in one piece, already mirrored if the island is mirrored) and the offset from the frame position of the island's top-left corner to the picture's top-left corner
    the island's moving light (islandCurrent) as data, not as drawing: for a tick and the music's drive, the small coloured rectangles to draw, in the same frame-pixel terms. The colleague who writes the world view will draw them.
No drawing code in the library beyond what baking needs; a colleague is building the drawing module in parallel. The examples may carry a tiny private blit to compose their pictures.
Use the best resampling you can for the bakes (area averaging when shrinking): these are the surfaces the player stands on and looks at for the whole game.

Budgets: load in under 250 ms natively; all island pictures together under 12 MB.

Proof:
 - Tests: all forty-three pictures exist and none is empty; drawing each at its offset puts the cap's top row exactly on the island's top edge and spans its width; mirrored islands are mirrored; loading twice gives identical pictures.
 - arcade/examples/islands_show.rs writes {S}/show/islands_sheet.png (all forty-three on a dark ground, a faint line across each at its walkable top, its number beside it) and {S}/show/islands_tower.png (every island at its resting place in the tower: the whole tower in one tall picture, or a few screens of it). Look at them: lips level, decoration standing on the island and not floating, nothing cropped, no fringes of wrong colour at the edges.`,
  },
  {
    key: 'riders',
    brief: `THE JOB: the riders (module art::riders)
Paths: arcade/src/art/riders.rs, or arcade/src/art/riders/** (arcade/src/art/mod.rs already declares the module; do not edit it), arcade/examples/riders_*.rs, arcade/tests/riders_*.rs.

Every pose of the player's mount and of the three classes of rival, ready to draw, and the choice of which pose a rider shows at each moment.

What to port:
 - The sheet: arcade/assets/art/jousters.webp is 1536 by 1152, a grid of 16 by 12 cells of 96 pixels: 192 poses of one bird and its rider. Cells and the draw offset are in arcade/src/render/sprites.mjs.
 - The liveries: one sheet becomes four riders (the player, BOUNDER, HUNTER and SHADOW; see CLASS_ROW in arcade/src/render/scene.mjs). How: arcade/src/render/bird-inks.mjs and the bird-ink and MATERIAL_ARCADE_PLAYER parts of the shader in arcade/src/render/renderer.mjs, plus markJousterRims in arcade/src/app/art.mjs (what rims are and why they are marked). The old game recoloured in the shader, for every pixel of every frame; recolour once, at load.
 - The motion: arcade/src/render/bird-animation.mjs chooses a pose from what a rider is doing (its pose ranges run from NEUTRAL 0-7 to VERTICAL_ASCENT 186-191), and drawActors, drawPlayer, drawMount, birdLandingGap, joustAligned, playerStroke and actorStroke in arcade/src/render/scene.mjs work out what it is told (on the ground or not, the age and period of the wing beat, the gap to the island below, tumbling in lava, lance aligned with an enemy, hurt, straight up). bird-animation.mjs does not draw, so it runs under node: use it as the oracle.
 - Where a rider is drawn. In world pixels (256 across; heights doubled on the way to the screen), a rider whose body is at (x, y) in the sim's 256ths of a pixel has its 32 by 32 cell at left = floor(x / 256) - 1 and top = (floor(y / 256) + 25) x 2 - camera_top - 25 - 4, where camera_top is the camera's top in doubled world pixels; multiply by three for frame pixels. The world wraps every 256 pixels, so a rider near an edge is drawn twice. See projectAnchoredY in arcade/src/render/camera.mjs and SPRITE_DRAW_OFFSET.
 - Not part of this job: eggs, fallen riders on foot and the spawn shimmer (arcade/src/render/props.mjs) are drawn with shapes by a colleague later.

What to build:
    Riders::load() -> Riders
    for a livery and a pose number: the picture, trimmed to what is inked so that memory stays small, and where it sits inside its 96-pixel cell when the rider faces right and when it faces left (the caller mirrors the picture; a colleague's drawing module does that)
    the mapping from sim::state::Class to a livery, and the placing rule above as a function
    a gait: a small piece of state for each rider (the player, and each rival by its id) that, given the sim::State and the few facts only the session knows (hurt by a clash, the picture's tick), returns the pose to show now. It must be deterministic, and it must forget riders that are gone.
No drawing code in the library; a colleague is building the drawing module in parallel. The examples may carry a tiny private blit.

Budgets: all liveries together under 12 MB; load under 200 ms natively.

Proof:
 - Tests: every pose of every livery is inked and lies inside its cell; the liveries differ from one another where they should and agree where they should; the gait gives the same poses as bird-animation.mjs over a recorded flight (fly arcade/tests/golden/climb.frames through the sim, as arcade/tests/golden.rs does, and compare with values generated from the JavaScript); a rider that is gone is forgotten.
 - arcade/examples/riders_show.rs writes {S}/show/riders_player.png, riders_bounder.png, riders_hunter.png and riders_shadow.png (all 192 poses of each on a dark ground) and {S}/show/riders_gait.png (a film strip of the player's pose every few ticks over a stretch of the recorded climb that has flapping, landing and running). Look at them: the liveries should be distinct at a glance, with no fringes and no holes.`,
  },
  {
    key: 'audio',
    brief: `THE JOB: sound (module audio)
Paths: arcade/src/audio/**, arcade/examples/audio_*.rs, arcade/tests/audio_*.rs.

Every decision about sound is made in Rust. The host is deliberately dumb (read arcade/src/host.rs): it keeps the sounds it is taught (Request::Learn: mono samples), plays one with a gain, a pan and a pitch (Request::Play), and loops one music file, arcade/assets/audio/tarmac-at-midnight-loop.mp3 at 120 beats a minute, gliding to whatever mix it is told (Request::Music) and reporting where the loop is (Signal::MusicAt).

Build two things:
 1. The instrument. Synthesise every sound effect of the game once, at start-up, into mono samples at 48,000 a second, and hand them over as Request::Learn. The old game's instrument is arcade/src/audio/synth.mjs (its voices and its table of effects), played live by arcade/src/audio/worklet.mjs; keep each effect's recipe (oscillators, envelopes, pitches, noise, filters) so that each sounds as it did. Where the old game varied a sound as it played (pitch by a rival's tier, by the place in an egg chain), use Play's pitch, gain and pan, or render a few variants.
 2. The director. Turn what happens into cues. Once a tick it hears the sim's events (sim::Event, with the State for positions), and the session tells it about moments outside the rules (a menu move, accept, back, pause, resume, a run starting, game over, a new record, the replay starting). It leaves Request::Play and Request::Music for the session to collect. Port what the old game played and when: arcade/src/audio/conductor.mjs, music.mjs and stereo.mjs, the audio section of arcade/src/data/rules.mjs (the levels of the buses, the caps on voices, and eventMap with its priorities and its quantising of some cues to the next beat), and every place arcade/src/app/session.mjs touches audio. Every cue the old game had must still be there.
The director also owns the two volumes the player sets (sound and music, each 0 to 10) and the music's mix: ducked under the big moments as before, and muffled (Music::brightness) while paused and after a death, opening up again when play resumes.

Then make it better, with taste, as the owner asked to be surprised: pan from where a thing happens on the screen; pitch that climbs along an egg chain and with each ring of a round; a low thud under the sparkle of a won joust. Do not overdo it; the old sounds are loved.

Budgets: all samples together under 6 MB (1.5 million samples); synthesising all of them in under 150 ms natively; no single effect longer than three seconds.

Proof:
 - Tests: every sound is finite, stays within -1 to 1, is not silent, and begins and ends near zero so that it cannot click; a burst of fifty flaps in one tick does not become fifty plays (the caps hold); quantised cues wait for the beat when the music is playing and do not wait for ever when it is not; pausing muffles the music and resuming opens it; a sound volume of 0 means no Play at all and a music volume of 0 means a silent mix; the director is deterministic.
 - arcade/examples/audio_show.rs writes each sound as {S}/show/audio/<name>.wav and all of them in sequence, a second apart, as {S}/show/audio_reel.wav (the WAV writer lives in the example). Where the old synth can be run under node, compare a few effects' length, loudness and pitch with it and report what you found.`,
  },
  {
    key: 'input',
    brief: `THE JOB: the controls (module input)
Paths: arcade/src/input/**, arcade/tests/input_*.rs.

Fingers, keys and pads come in as host::Signal; wing beats go out. The same devices are read two ways: in flight, as one sim::Input for each tick; in menus, as moves (up, down, left, right, accept, back, pause) and taps at a place on the frame.

What to port, exactly, because the feel of the game lives here:
 - arcade/src/input/input.mjs: the normaliser (a queue of at most four flaps; two wings pressed within 100 ms are one straight-up chord, and a pending one-wing flap is upgraded rather than doubled; a queued flap that the game cannot take is dropped after 8 ticks; darts; which keys are which wing; cleaning up when the mode changes, and holding back buttons that were already down) and the gamepad reader (sticks, d-pads, hats on an axis, an axis that never centred being ignored after 45 polls, which buttons flap and which start).
 - arcade/src/ui/controls.mjs: the touch deck (which wing a touch means, with hysteresis at the split and a slop around the pads; sliding from one wing to the other; and the DART, a downward flick on a wing: within 60 degrees of straight down, at least a tenth of the pad's size, a diagonal flick choosing the dart's side, checked while moving and again on release; touches on a menu screen, where both wings together mean accept).
 - arcade/src/app/desk.mjs and the DESK_KEYS list in arcade/src/render/scene.mjs: keyboard play (the keyboard dart on Down or S, towards a held arrow or else the way the bird faces; Escape pauses), and arcade/tests/desk.mjs for how those are tested.
 - The input section of arcade/src/data/rules.mjs (the wing regions in the old 256 by 384 screen: LEFT_WING [8,304,112,72], RIGHT_WING [136,304,112,72]; the chord window; the flap buffer), and every place arcade/src/app/session.mjs uses the input object (frame({acceptFlap}), setMode, the start and pause keys, polling pads).
 - How a flap reaches the rules: see how the old arcade/src/sim/game.mjs and step.mjs read flapEdge, flapKind and chordEdge, and how sim::Input (arcade/src/sim/state.rs) names the same things; find out exactly when the kind is Flap::Plain.
These modules do not draw: run them under node as the oracle, and feed the same sequences of events to both.

What is different now:
 - There are no page buttons. The wing pads are two rectangles in frame pixels, which the session supplies and may change at any time (on a tall phone they sit below the playfield; otherwise they lie over its bottom edge, at the old regions times three). Take them as plain [f32; 4] (x, y, width, height).
 - There is no clock in library code. The session hands over each Signal together with the time of the frame it arrived in, in milliseconds; the chord window is measured with that.
 - Keys arrive by their KeyboardEvent.code names, and pads as Signal::Pad (buttons as bits, axes as a list) with no name, so keep what is learnt about a pad by its index and drop it on Signal::PadGone.
 - A held mouse button on a pad is a finger.
 - Remember which kind of device was used last (touch, keys or pad), so that the screen can show the right prompts and hide the wing pads from someone playing on keys.

What to build: one Controls value that the session owns, with: a way in for each Signal and its time; the wing pads' rectangles; the mode (flying, or a menu); one call a tick that returns the sim::Input, told whether the game can take a flap now; the menu moves since last asked; which wings are held now (the pads light up); the device last used.

Proof: tests that pin every rule above, each checked against the JavaScript: chords inside and outside the window; the queue's cap; the buffer's expiry; every dart cone; sliding between wings; the mode change; the keyboard's both-wings keys, the Meta key clearing held keys, the keyboard dart's direction; pads with stuck axes and hats; and that a long random stream of signals never panics and never leaves a wing stuck down after everything is released.`,
  },
  {
    key: 'save',
    brief: `THE JOB: memory (module save)
Paths: arcade/src/save/**, arcade/tests/save_*.rs, arcade/tests/fixtures/save/**.

What outlives the tab. The host stores text under keys (read arcade/src/host.rs: Request::Store and Request::Forget; at start-up every stored entry whose key begins "struthio." arrives as Signal::Stored, and Signal::Forgetful says that nothing can be stored). This module decides what is kept and in what form, and survives anything that comes back: missing, cut short, tampered with, or written by another version.

The most important fact: the new game must read the old game's saves, so that nobody loses a high score or a climb in progress. The old game keeps its data in the same storage under the namespace struthio.arcade.v1: arcade/src/save/checkpoint.mjs (the keys; two alternating slots with a pointer, so that a write cut short by a closing tab never costs the last good save; the checksum; records; the warning flag), arcade/src/save/schema.mjs and save-schema.mjs (what a valid save is), arcade/src/core/canonical.mjs (the canonical JSON it hashes), and arcade/src/app/desk.mjs with section 3 of arcade/tests/desk.mjs (desk mode keeps its run in slots of its own under .desk. and shares the records). The Rust rules already write a State in exactly the old game's canonical form: sim::digest::state_json. So keep the old format and the old keys, write them exactly as the old game does, and add new keys beside them for what is new. Then old saves simply work.

Build:
 1. A small strict JSON reader and writer of your own (no dependencies): limits on depth and size, canonical output with sorted keys where a checksum depends on it, never a panic on any input.
 2. The run in progress: a State out to text and back. The reader rejects anything that is not a valid State (the enums have from_name; check the ranges the rules rely on, such as island numbers) and never panics.
 3. Records: the best score and round as the old game kept them, and, new beside them, a table of the ten best runs (score, round, rivals unseated, the date as text, whether it was a daily tower).
 4. Settings, new: sound and music volume (0 to 10 each), screen shake, reduced flashing, scanlines, the ghost of the best run, vibration. Sensible defaults when absent or invalid.
 5. The best flight: a block of text that a colleague's module (flight) produces, kept and given back unchanged, guarded by a checksum. It can be tens of kilobytes.
 6. Desk mode, as the old game did it.
One value that the session owns holds all of this: it is fed each Signal::Stored at start-up, answers questions (is there a run to continue? the records, the settings, the best flight), takes changes, and leaves the Request::Store and Request::Forget for the session to collect. If the host is Forgetful it still works for the length of the visit and can say so, so that the HUD can warn SAVE NOT UPDATED as the old one did. The old game saved at the moments the rules mark with Event::Checkpoint; see where arcade/src/app/session.mjs calls writeCheckpoint and clearRun.

Proof:
 - Port arcade/tests/save.mjs and the storage checks of arcade/tests/desk.mjs.
 - Real old saves as fixtures: run the old save code under node (memoryStorage() and the calls in arcade/tests/desk.mjs show how) to write saves at several moments of a run; keep the stored key and value pairs under arcade/tests/fixtures/save/; test that Rust reads them to the same State (compare sim::digest::state_json), and that what Rust writes, the JavaScript reads back.
 - Round trips along real flights: fly arcade/tests/golden/*.frames through the sim (as arcade/tests/golden.rs does), save and restore every few hundred ticks, and check that the restored State equals the original.
 - Hostile input: every prefix of a valid save, and thousands of single-character changes to one, are each either rejected or read as exactly the original; nothing panics; a torn write leaves the previous save readable.`,
  },
  {
    key: 'flight',
    brief: `THE JOB: flights on record (module flight)
Paths: arcade/src/flight/**, arcade/tests/flight_*.rs.

The rules are deterministic: a flight is its seed and one byte of input for each tick (sim::Input::to_byte and from_byte), and flying it again gives the same flight, digest for digest (arcade/tests/golden.rs shows a flight being flown and checked). Two of the surprises promised to the owner are built on that, and this module is what they stand on.

 1. LAST FLIGHT. When a run ends, the game replays its last seconds, slowing down into the fatal moment, and the player may grab the controls at any point of the replay and fly on from there: a second chance, not ranked. This was prototyped for the old game; port its design: {S}/jsref/flight.mjs (the recorder and the replay's speed curve), {S}/jsref/flight.test.mjs (its tests) and {S}/jsref/last_flight_1.10.0.diff (how the session and the scene used it: when the replay starts, the film bars and the progress line, TAKE OVER, how a taken-over run is marked as practice and kept out of the records).
 2. THE GHOST. The player's best flight flies the tower beside them as a translucent bird. The ghost is the recorded flight flown again in a State of its own, one tick for each tick of the live run. It is only a picture: it never touches the live State.

Build:
 - A recorder for the run being flown: the seed, every tick's input, a snapshot of the State every so many ticks (a State is small and Clone) so that any recent moment can be reached without flying from the start, and whether the run is ranked.
 - The replay: from a recorder, the last seconds as a sequence the session steps once for each picture frame: which State to show now (and the events of the ticks just flown, for sounds and effects), how far along it is, and the State to hand back if the player takes over now.
 - The ghost: made from a recorded flight; stepped with the live run; while it has something to show, where its bird is and everything a colleague's gait needs to pose it (the gait reads a State, so give access to the ghost's); finished when the recording ends.
 - The text form of a flight, for storage (a colleague's save module keeps it as an opaque block): versioned, compact (inputs repeat for long stretches; a ten-minute flight should be under 20 KB of text), self-checking, plain ASCII, and strict to read: any damage is an error, never a panic. A summary travels with it (score, round, ticks, whether ranked).
 - Verification: a stored flight is flown again and must reach the score and round it claims before it is trusted as a ghost. Flying tens of thousands of ticks takes a moment, so let it be done a slice at a time.
 - The rule for which flight is best: the higher score; a practice run never is.

Proof:
 - Record a flight from each of arcade/tests/golden/*.frames, write it as text, read it back and fly it: the digest chain matches the recorded .chain (two of those runs are "shielded", which is a test device and not part of the game: see how arcade/tests/golden.rs applies it, and use the two that are not shielded where the difference matters).
 - A replay started from a snapshot shows exactly the States the original run passed through; a take-over at any tick hands back exactly the State the original had at that tick.
 - The ghost stays in step and ends cleanly; it survives the live run pausing, dying, and outliving it.
 - Damaged text: every prefix, and thousands of single-character changes, are rejected or read back exactly; nothing panics.
 - The size bound: report what the longest recording comes to (wild.frames, 60,000 ticks of random input, is the worst case for size).`,
  },
  {
    key: 'pilot',
    brief: `THE JOB: the pilot (module pilot), the camera, and the long flights
Paths: arcade/src/pilot/**, arcade/src/view/camera.rs (arcade/src/view/mod.rs already declares it; do not edit mod.rs), arcade/tests/soak.rs, arcade/examples/pilot_*.rs.

 1. The pilot: a bird that flies itself. Each tick it looks at the sim::State, as a player looks at the screen, and answers with a sim::Input. The game will use it for the attract mode (the game playing itself behind the title screen, as an arcade cabinet does), and the tests use it for long flights.
    Start from the bot in arcade/tests/tower-sim.mjs, which climbs the whole tower round after round. Then make it worth watching: it goes for rings; it attacks from above and gives way when it is lower; it collects eggs; it keeps out of the lava; and it flies like a person, not like a machine (no frame-perfect twitching, a reaction time, the odd mistake). Give it a skill setting, from clumsy to expert. It must be deterministic: the same State and the same pilot (with its own explicitly seeded randomness; sim::rng shows the house generator) always give the same Input.
 2. The camera: port arcade/src/render/camera.mjs (TowerCamera and the projection helpers) to arcade/src/view/camera.rs: whole-number maths, the same dead zone, limits, summit hold and easing, tick for tick. It is needed here because the long-flight checks ask what is on screen, and the world view will be built on it next. It does not draw, so it runs under node: check the port against the JavaScript over a recorded flight.
 3. The long flights: port arcade/tests/tower-sim.mjs to arcade/tests/soak.rs: twelve rounds flown by the pilot with every check that file makes (the cap on rivals, zones, the camera, rivals arriving off screen, the same seed flown twice giving the same digest chain) and a mortal run that ends in game over. Its save round trip needs a module a colleague is still writing: leave that one check out and report it.

Proof: the tests above, in under ten seconds in total; and arcade/examples/pilot_report.rs, which flies a few seeds at each skill and prints rounds reached, score, deaths and rivals unseated, so that the attract mode's skill can be chosen. Its table goes in the report.`,
  },
  {
    key: 'proof',
    brief: `THE JOB: proof of the rules
Paths: arcade/tests/tower_rings.rs, arcade/tests/tower_layout.rs, arcade/tests/joust_rules.rs, arcade/tests/golden.rs, arcade/tests/golden/**, and, only to fix a difference from the old game that can be demonstrated, arcade/src/sim/**.

The Rust rules in arcade/src/sim/ are a port of arcade/src/sim/*.mjs and arcade/src/core/*.mjs. They replay four recorded flights of the old game digest for digest (arcade/tests/golden.rs; the recordings are in arcade/tests/golden/, one byte a tick, with the digest chain every 600 ticks). That is strong, but it is not everything, and this job closes what is open.

 1. Events the recordings never reach. The four flights never touch lava and no fallen rider ever remounts, so the paths behind Event::LavaContact, Event::LavaRescue and Event::Mount (arcade/src/sim/event.rs lists every event) have never been compared with the old game. The recordings were made by {S}/gold.mjs, which flies the JavaScript rules under node, with the bot from arcade/tests/tower-sim.mjs or with random input, and writes .frames and .chain files ({S}/climb.each, mortal.each, wild.each and wild_mortal.each hold every tick's digest of the existing four, for finding the first tick that differs). gold.mjs has the path of the other checkout written into it: copy it into the scratch space and point the copy at this worktree before running it. Write new recordings that reach those paths, and every other branch of arcade/src/sim/step.mjs and ai.mjs that the four can be shown not to reach (sink in the lava and be rescued inside the window; sink and die; leave a fallen rider alone until it remounts; let an egg hatch; take the gold ring with rivals in the air; earn the extra lives; the mercy and stall rules; a wing run dry). Aim for every Event variant and every branch you can name. Add them to arcade/tests/golden.rs.
    If Rust and JavaScript then differ, the JavaScript is right: find the first differing tick, find the cause in arcade/src/sim/, fix it with the smallest change, and report exactly what was wrong.
    A second, independent source of recordings exists if it helps: an earlier C port of the same rules kept traces on another branch (git fetch origin claude/handheld-core-port, then look under handheld/golden/ and handheld/core/ in FETCH_HEAD with git show and git ls-tree). Use it only if its format carries inputs and digests you can replay.
 2. The old game's own rule tests, ported to Rust integration tests against the sim: arcade/tests/tower-rings.mjs (where the rings are) to tower_rings.rs; arcade/tests/tower-layout.mjs and tower-report.mjs (every island and ring can be reached, by flying the real physics with sim::fly_player from each world tick they use) to tower_layout.rs; arcade/tests/rules.mjs (the joust contact cases) to joust_rules.rs. Port every check; where one cannot be ported, say why.
 3. Read arcade/src/sim/*.rs against the JavaScript once more with fresh eyes, file by file, looking for what a recording would not catch: a constant that only matters in round 30, an overflow, a path that only a damaged save reaches. Report what you find even if you cannot make it fail.

Proof: cargo test in under twenty seconds in total; in the report, a table of every Event variant with the recording that reaches it, and the list of branches still unreached.`,
  },
  {
    key: 'web',
    brief: `THE JOB: the page (module web, and the only JavaScript left in the game)
Paths: arcade/src/web/**, arcade/index.html, arcade/struthio.js, arcade/struthio.wasm, arcade/sw.js, arcade/manifest.webmanifest, arcade/_headers, arcade/tools/build.sh, arcade/tools/build.py (delete it once read), arcade/tests/web/**, arcade/assets/arcade.css and arcade/assets/arcade-frame.css (replace or delete), arcade/SHA256SUMS.txt, arcade/.gitignore. Leave arcade/src/**/*.mjs and arcade/tests/*.mjs alone: colleagues are still reading them. This job replaces the old page: its index.html, sw.js and tools/build.py are there to read first and then to overwrite.

The one host there is: a browser page that runs anything that implements host::Game (read arcade/src/host.rs twice; it is the whole contract). The real game is being written by others and does not exist yet, so a small stand-in proves the boundary.

Build:
 1. arcade/src/web/mod.rs: the WebAssembly side. Plain exported functions with the C ABI, no wasm-bindgen, and no imports at all: the module must instantiate with an empty import object. The game lives in a thread_local. This is the one module allowed to say unsafe, and only for the export attribute (#[unsafe(no_mangle)] in the 2024 edition): put #![allow(unsafe_code)] at its top with the reason, and need no other unsafe. Bytes come in through a buffer that Rust owns (one export reserves room and returns its address, the page writes, another export says what was written); requests go out the same way (after each frame the page reads a buffer of encoded Requests). The frame is read straight from memory: its address, width and height are exports. Design the byte encoding of each Signal and each Request, document it once, in one table in the module docs, and keep the Rust and JavaScript sides visibly in step with it. A panic must never be silent: the release build aborts on panic, so install a hook that leaves the message where the page can read it after the trap.
 2. arcade/src/web/probe.rs: the stand-in, a small Game that proves every part of the boundary and will be deleted when the real game lands: a picture that changes every tick; a mark that follows each pointer; keys and pads shown as they are pressed; a short beep that it synthesises, teaches the host and plays on a tap; a counter that it stores and finds again after a reload; a frame that grows and shrinks with the Viewport (FRAME_WIDTH wide, between PLAYFIELD_HEIGHT and TALLEST_FRAME rows, following the viewport's shape); each kind of Request raised at least once; a panic on a chosen key, to test the error screen. One function in mod.rs chooses the game, so that the integrator swaps a single line.
 3. arcade/struthio.js: the page side, an ES module with no dependencies and no build step, as clean as the Rust. Start the module (streaming, with a fallback); keep the canvas the size of the frame; run the loop on requestAnimationFrame and copy the frame to the canvas only when the game returns a new one (putImageData from a view on the module's memory, made again if the memory grew). Send every Signal: a Flag for each switch in the address bar, and one named date with the local date as YYYY-MM-DD; Stored for every localStorage entry whose key starts with "struthio." (or Forgetful if storage is blocked); Entropy from crypto; the Viewport at start and on every resize and turn of the device; pointers (captured, mapped into frame pixels, including touches on the bars around the canvas); keys by code with repeat, without letting game keys scroll the page; every connected gamepad each frame, and PadGone; Focus from visibility and blur; MusicAt each frame while the loop plays. Carry out every Request: WebAudio (a buffer for each Learn; Play with gain, pan and pitch; the music loop fetched only when it is first asked for, decoded, looped, with a gain and a low-pass for brightness, gliding over glide_ms; audio unlocked on the first gesture, and a Music asked for before that honoured after it); localStorage for Store and Forget; navigator.vibrate; a live region for Announce; Share with a PNG of the picture through navigator.share, falling back to a download; Fullscreen.
 4. arcade/index.html: the canvas and almost nothing else. No scrolling, zooming, text selection or long-press menus; touch-action none; the canvas scaled by CSS to fit the window inside the safe-area insets, keeping its shape, in portrait and landscape; a loading state in plain CSS until the first frame arrives (the game draws its own loading screen after that); and an error screen, never a blank page, for a browser without WebAssembly and for a trap, showing the panic's message and a reload button. On a wide window the game's poster (arcade/assets/art/hero-art.webp) may sit dimmed behind the frame, if it looks good.
 5. Installed and offline, as before: arcade/manifest.webmanifest (keep its name, id, scope and icons), arcade/sw.js (the page, the script, the module, the music and the icons, in a cache named for the build; an update must never leave a new page running an old module, or the reverse), arcade/_headers.
 6. arcade/tools/build.sh: builds the release module, copies it to arcade/struthio.wasm (it is committed: the site is static files served straight from the repository, with no build step on the server), and stamps the build's identity (from the module's hash) wherever the page and the service worker need it. Use wasm-opt only if it happens to be installed. Read the old arcade/tools/build.py for what the old build did (the service worker's list, SHA256SUMS.txt) and keep what still makes sense.

Proof: arcade/tests/web/smoke.mjs, run by node with Playwright. Playwright and Chromium are already installed: require('playwright') works from any directory and chromium.launch() needs no options; do not install either. The test serves the arcade/ directory of the worktree on localhost and checks: the page loads with no console errors and no failed requests; the canvas shows frames that change; a pointer, a key and a resize each reach the game (the probe shows it; read pixels back from the canvas); a stored value survives a reload; the page works when localStorage throws; the chosen key's panic brings up the error screen with the message; and the module and the script agree on the encoding of every Signal and every Request (send each, and have the probe echo what it received). Measure and report: the module's size; the time from navigation to the first frame; the average time of one frame call and of one copy to the canvas, at 768 by 1152 and at 768 by 1664. Take screenshots at deviceScaleFactor 2 of a phone (390 by 844) and of a desktop window (1280 by 800) into {S}/show/web_phone.png and {S}/show/web_desktop.png.`,
  },
  {
    key: 'perf',
    brief: `THE JOB: the speed lab
Paths: arcade/examples/perf_*.rs, arcade/tools/perf/**.

The whole plan rests on one bet: that Rust compiled to WebAssembly can compose a 768 by 1152 frame (up to 768 by 1664) sixty times a second on a mid-range phone, with no graphics card. Nobody has measured it yet. This job measures it.

Build a harness that runs drawing kernels as WebAssembly and times them, and use it to find out how such loops must be written to be fast:
 1. arcade/examples/perf_kernels.rs: the kernels a frame is made of, each at a realistic size, in safe Rust on the pixel format arcade/src/gfx/surface.rs defines (premultiplied RGBA in a u32): copying a full frame row by row; alpha "over" of a full-frame layer, written in several styles (a byte at a time; two channels at a time inside a u32; whatever else is plausible); forty 96 by 96 sprites over; added, saturating light; a lookup-table grade over a full frame; shrinking a frame to a quarter in each direction; a separable blur at quarter size; adding the blurred quarter back at full size; skipping runs of a mostly clear layer. It builds natively, where it prints medians, and for wasm32-unknown-unknown, where node or a page calls exported functions (an example is its own crate: it may carry #![allow(unsafe_code)] for the export attribute, with the reason; the timing is done outside, because WebAssembly has no clock).
 2. arcade/tools/perf/run.mjs: loads the built example in node and reports milliseconds for each kernel (the median of many runs, after warming up); then does the same inside headless Chromium through Playwright (already installed: require('playwright') works from any directory and chromium.launch() needs no options; do not install it), there also under 4x and 6x CPU throttling (CDP Emulation.setCPUThrottlingRate) as stand-ins for phones, and with the cost of putImageData at both frame sizes.
 3. Whether the compiler vectorised each kernel for WebAssembly: count the SIMD instructions in each exported function of the .wasm (simd128 is enabled in arcade/.cargo/config.toml; a small parser of the code section will do, or wasm-tools or wabt if they happen to be installed), and find out which shapes of loop vectorise and which do not.
Then answer, with numbers, in the report: how long does a typical frame take (one full copy, one full alpha layer, sixty sprites, twenty glows 200 pixels across, the grade with bloom) natively, in node, in Chromium, and under 4x and 6x throttling? Does it fit in 16.6 ms with room to spare at 4x? What must the drawing code do, and what must it avoid, to stay fast (concrete rules, each with the measurement behind it)? If it does not fit: what are the options (drawing the playfield at two thirds of the size and scaling up, leaving bloom out on slow devices, a frame every other refresh), and what does each buy?
The harness stays in the repository: the real renderer's frames will be timed with it later, so make adding a kernel easy.`,
  },
  {
    key: 'props',
    brief: `THE JOB: the small things (modules art::props and art::rings)
Paths: arcade/src/art/props.rs and arcade/src/art/rings.rs (or a directory for either), in arcade/src/art/mod.rs only the two lines that declare them, arcade/examples/props_*.rs, arcade/tests/props_*.rs.

The old game did not keep its small things on a sheet: when it loaded, it painted them with code, pixel by pixel and anti-aliased, into its atlas. They are the eggs that unseated rivals leave (whole, cracking twice, open, and tilting left and right), the shimmer in which a rider arrives, and the rings: the turning band, the locked ring, the halo, the shockwave and the sparks, in two colourings (the six rings of a round, and the gold ring at the moon). This job brings them to Rust.

What to port:
 - arcade/src/render/props.mjs: the eggs and the shimmer (the painters, the cell sizes, which frame is which).
 - arcade/src/render/ring-fx.mjs: the rings: the painters (band, locked, halo, shock, spark), the tones, and the two functions that say what is drawn, where, how large and when: emitLiveRing (a ring that is there to be taken, with its intro) and emitRingBurst (a ring being taken).
 - The colours they use by name (C[...]): find the palette they are given (the palette in arcade/src/data/rules.mjs, and how arcade/src/render/atlas.mjs calls the painters) and bring over the colours that are needed, as named constants.
 - How the scene uses them: drawRings, the EGG, HATCHING, DISMOUNTED, SPAWNING and REMOUNTING branches of drawActors, and the ring burst in drawFeelFeedback, all in arcade/src/render/scene.mjs; and whatever the shader in arcade/src/render/renderer.mjs does to these cells (how a halo or a shimmer is blended: over, or added like light).
 - Sizes: the old screen was 256 by 384 drawn three times larger, and the frame is now 768 wide, so a thing 24 old pixels across is 72 frame pixels across. Find out for each picture whether the old cell was already painted at that final size (a ring band cell is 72 pixels) and paint every picture at the size it is shown, so that nothing is scaled when it is drawn.
These painters do not draw to the screen, so they run under node. Use them as the oracle: paint each picture with the JavaScript on a plain surface, and compare the Rust picture with it.

What to build:
    Props::load() and Rings::load(): every picture, as a Surface (premultiplied, as arcade/src/gfx/surface.rs defines), found by what it is (an egg by its frame; a ring picture by kind and frame), never by a bare number
    what is drawn where and when, as data and not as drawing:
      - for a ring that is there to be taken (its kind, its centre in frame pixels, the tick, its age since its intro began): the pictures to draw, in order, each with its position, its size, whether it is laid over or added like light, and its opacity
      - the same for a ring being taken (the burst, by its age)
      - for an egg, a fallen rider on foot, a hatching egg and an arriving or remounting rider (from the sim::state::Actor, the tick and the picture's tick): the picture and where it goes relative to the rider's cell. The placing of a rider's cell is: left = floor(x / 256) - 1 and top = (floor(y / 256) + 25) x 2 - camera_top - 25 - 4 in the old 256-wide screen, times three for frame pixels.
    The colleague who writes the world view draws these with the drawing module, which is being built in parallel: no drawing code in the library beyond what painting needs. The examples may carry a tiny private blit.
Keep the designs: these are the game's own small things and they are loved. Where the old painter was limited by its atlas (few frames, small cells), more frames or a cleaner edge are welcome if the thing still looks the same in motion.

Budgets: load under 60 ms natively; all pictures together under 3 MB.

Proof:
 - Tests: every picture matches the JavaScript's within a small tolerance (values generated under node and kept in the test, or regenerated by a script you keep under arcade/tests/); what is drawn where and when matches emitLiveRing and emitRingBurst over a range of ticks and ages, and the scene's choice of egg frame over an egg's whole life; loading twice gives identical pictures.
 - arcade/examples/props_show.rs writes {S}/show/props_sheet.png (every picture on a dark ground, labelled) and {S}/show/props_ring_life.png (a film strip of one ring of each kind: its intro, its life, and its burst when taken, composed on a dark ground, and beneath it the life of an egg from laid to hatched). Look at them.`,
  },
]

const BUILT = {
  type: 'object',
  properties: {
    worktree: { type: 'string' },
    branch: { type: 'string' },
    commit: { type: 'string' },
    summary: { type: 'string' },
    api: { type: 'string' },
    decisions: { type: 'string' },
    needs: { type: 'string' },
    checks: { type: 'string' },
    gaps: { type: 'string' },
    previews: { type: 'array', items: { type: 'string' } },
  },
  required: ['worktree', 'branch', 'commit', 'summary', 'api', 'decisions', 'needs', 'checks', 'gaps'],
}

const REVIEWED = {
  type: 'object',
  properties: {
    verdict: { type: 'string', enum: ['ready', 'ready-with-notes', 'not-ready'] },
    commit: { type: 'string' },
    fixed: { type: 'array', items: { type: 'string' } },
    remaining: { type: 'array', items: { type: 'string' } },
    api: { type: 'string' },
    measurements: { type: 'string' },
    previews: { type: 'array', items: { type: 'string' } },
  },
  required: ['verdict', 'commit', 'fixed', 'remaining', 'api'],
}

const place = text => text.split('{S}').join(S)

const whereTheWorkIs = built => `The work is committed on branch ${built.branch} in the git worktree at ${built.worktree}. Work only inside that directory: cd there first, and use paths inside it for every file you read or change. Never change anything under /home/user/Struthio/arcade, which is another checkout. If the directory is missing, recreate it with: git -C /home/user/Struthio worktree add ${built.worktree} ${built.branch}`

const REVIEW_REPORT = `YOUR REPORT
  verdict        ready (nothing of substance remains), ready-with-notes (usable; what remains is listed), or not-ready (say what blocks it)
  commit         the output of: git rev-parse HEAD, after your commit
  fixed          each thing you found and put right, one line each
  remaining      everything still open, including what those before you left open, and why
  api            the public API as it stands after your changes: each signature with one line on what it is for
  measurements   the measurements the brief asks for, as you measured them
  previews       the files in {S}/show/ that are current`

const buildPrompt = job => place([HOUSE, job.brief, BUILDER].join('\n\n'))

const verifyPrompt = (job, built) => place([
  HOUSE,
  'THE BRIEF THE BUILDER WAS GIVEN',
  job.brief,
  `YOU ARE NOT THE BUILDER. YOU ARE THE VERIFIER.
A colleague was given the brief above and says the work is done. Their report is at the end of this message. Your task is to prove the work wrong wherever it is wrong, and to put it right before it joins the game. Assume there are defects: there nearly always are. An editor will attend to the code's style after you; your subject is whether it does what it must.

${whereTheWorkIs(built)}

 1. Run the four checks yourself. Do not trust the report.
 2. Read every line the builder wrote. Then read the JavaScript the brief names and compare the behaviour, case by case: numbers copied wrong, off-by-ones, cases skipped, behaviour quietly simplified. For each defect you can demonstrate, write a test that fails, then fix the code.
 3. Go through the brief sentence by sentence. Is each thing it asks for present, and does it work? Build what is missing if it is small; report it if it is not.
 4. Try to break it: hostile input, edges, zero and negative sizes, very long runs, the wasm target. Fix what breaks.
 5. If the job draws pictures or makes sounds, make the previews again after your changes, look at the pictures with the Read tool, and judge them with a critical eye against the references the brief names: would this impress someone who loves the old game? Fix what would not.
 6. Check the report against the facts: anything claimed that is not so, any gap not admitted, any measurement you cannot reproduce. If a budget is missed, make the code faster, or report by how much it misses.
 7. Run the four checks again, then commit on the same branch: git add -A arcade && git commit -m "<module>: verified"`,
  REVIEW_REPORT,
  'THE BUILDER\'S REPORT',
  JSON.stringify(built, null, 2),
].join('\n\n'))

const editPrompt = (job, built, verified) => place([
  HOUSE,
  'THE BRIEF THE BUILDER WAS GIVEN',
  job.brief,
  `YOU ARE NOT THE BUILDER OR THE VERIFIER. YOU ARE THE EDITOR.
One colleague built this module and a second verified and corrected its behaviour; their reports are at the end of this message. What the code does is now settled, and you must not change it. Your subject is the code itself. The owner asked, in these words, for "clean, hygienic, and beautiful code", and will read it.

${whereTheWorkIs(built)}

 1. Run the four checks first. They must pass before you touch anything; if they do not, put that right first and say so.
 2. Read every file of the module slowly, as a reader who has never seen it. Does each //! opening say what the module is, in the game's own words? Could a function be shorter, a name truer, a type make a wrong call impossible? Is there duplication, dead code, an abstraction or a generic nobody needs, a clever line that should be a plain one? Is every comment worth its line (delete those that narrate; keep and sharpen those that say why)? Does every number that means something have a name and a unit? Rewrite what falls short of the house style.
 3. The public API. Read only the doc comments and signatures (cargo doc helps) and write the code a caller would write, as the worked example in the module docs; it must compile as a doc-test. If that code is awkward, improve the API until it reads well. Every pub item is documented.
 4. The tests: names that read as sentences; each one proves something; no two prove the same thing; all of them fast.
 5. One voice with the rest of the crate (sim, host, gfx::surface): the same vocabulary, the same shapes.
 6. Hygiene: no TODO or FIXME, no commented-out code, no leftovers from debugging, no stray files, no #[allow(...)] without a reason beside it.
 7. Keep the tests passing after every change. If the job has previews, make them again at the end: they must look the same as before your edits. Run the four checks, then commit on the same branch: git add -A arcade && git commit -m "<module>: edited"
Do not add features. Do not change behaviour. If you come across a defect in behaviour, fix it only if the fix is small and certain, with a test, and report it.`,
  REVIEW_REPORT,
  'THE BUILDER\'S REPORT',
  JSON.stringify(built, null, 2),
  'THE VERIFIER\'S REPORT',
  JSON.stringify(verified, null, 2),
].join('\n\n'))

const outcome = (job, built, verified, edited, error) => {
  const last = edited || verified
  return {
    job: job.key,
    worktree: built.worktree,
    branch: built.branch,
    commit: (last && last.commit) || built.commit,
    verdict: last ? last.verdict : 'unreviewed',
    stages: [built ? 'built' : null, verified ? 'verified' : null, edited ? 'edited' : null].filter(Boolean).join(', '),
    summary: built.summary,
    api: (last && last.api) || built.api,
    decisions: built.decisions,
    needs: built.needs,
    gaps: built.gaps,
    fixed: [...(verified ? verified.fixed : []), ...(edited ? edited.fixed : [])],
    remaining: last ? last.remaining : [],
    measurements: (last && last.measurements) || built.checks,
    previews: (last && last.previews) || built.previews || [],
    error: error || null,
  }
}

const wanted = args && Array.isArray(args.jobs) ? args.jobs : JOBS.map(job => job.key)
const jobs = JOBS.filter(job => wanted.includes(job.key))
log('building: ' + jobs.map(job => job.key).join(', '))

const results = await pipeline(
  jobs,
  job => agent(buildPrompt(job), { label: 'build:' + job.key, phase: 'Build', schema: BUILT, isolation: 'worktree' }),
  (built, job) => {
    if (!built) return { built: null, verified: null }
    return agent(verifyPrompt(job, built), { label: 'verify:' + job.key, phase: 'Verify', schema: REVIEWED }).then(
      verified => ({ built, verified }),
      error => ({ built, verified: null, error: String(error) }),
    )
  },
  (sofar, job) => {
    if (!sofar || !sofar.built) return { job: job.key, verdict: 'not-built' }
    const { built, verified } = sofar
    if (!verified) return outcome(job, built, null, null, sofar.error || 'the verifier did not finish')
    return agent(editPrompt(job, built, verified), { label: 'edit:' + job.key, phase: 'Edit', schema: REVIEWED }).then(
      edited => outcome(job, built, verified, edited, null),
      error => outcome(job, built, verified, null, String(error)),
    )
  },
)

return results.map((result, index) => result || { job: jobs[index].key, verdict: 'not-built' })
