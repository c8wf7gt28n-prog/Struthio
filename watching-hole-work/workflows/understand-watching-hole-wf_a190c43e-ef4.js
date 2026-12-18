export const meta = {
  name: 'understand-watching-hole',
  description: 'Map The Watching Hole 0.21.0 (engine, renderer, browser, words, tooling, play-test, vision gap) and surface evidenced improvement opportunities',
  phases: [
    { title: 'Map', detail: 'parallel subsystem readers + live play-test' },
    { title: 'Synthesize', detail: 'merge maps, rank opportunities' },
  ],
}

const ROOT = '/tmp/claude-0/s/708282960787/scratchpad/wh0/Watching-Hole-0.21.0'
const BUILT = '/tmp/claude-0/s/708282960787/scratchpad/wh'
const SCRATCH = '/tmp/claude-0/s/708282960787/scratchpad/agents'

const COMMON = `
You are helping understand a large, unusual software project: "The Watching Hole" 0.21.0 ("Living Engravings").
It is a one-bit (800x480 e-paper style) narrative game. A woman, Kasandra ("Kas"), lives in Aethelgard, a flooded underground city of 2,048 rooms; the player watches her through a hidden glass, knocks on it, and time passes even while the player is away (absence is replayed on return). The C engine (game/*.c, game/*.inc, world/) is compiled natively (terminal player build/watch) and to freestanding WebAssembly via Zig; a browser shell (browser/*.js, *.css, shell.html) is bundled by tools/bundle.js into one ~30 MB offline HTML file. Saves are command tapes (.whs) replayed deterministically; there are save header versions v2..v17. There is a word book (words/*.tsv compiled by tools/wordbook.py/wordpack.py), a Panel Press, and many tests (tests/*.c native, tests/*.js Playwright).

Project root (pristine, READ-ONLY, do not modify anything there): ${ROOT}
A copy with native binaries already built is at ${BUILT} (build/watch is the terminal player, build/world_demo etc.). Do NOT run make, do NOT modify files in either tree. You may run already-built binaries and read-only scripts.
Never open or cat the giant bundled HTML files (The-Watching-Hole.html, Panel-Press.html, Kasandras-Word-Book.html are 5-30 MB); read the sources instead.
If you need scratch files, write them only under ${SCRATCH}/<your-label>/ (create it).
Key docs: README.md, BUILD-REPORT.md, docs/MASTER-ARCHITECTURE.md (54 KB, per-chapter architecture), docs/*.md (per-chapter player guides), docs/THE-WORLD-THAT-REMEMBERS-HER.md (the design heart), reference/*.md (older design references).

Your output has two purposes: (1) a dense, accurate map of your area that a senior engineer could use to make safe changes; (2) a list of concrete improvement opportunities, each backed by evidence you actually checked (file:line with a short quote, or an exact reproduction). Prefer fewer, real, well-evidenced opportunities over many speculative ones. Mark anything you could not verify. Kinds: bug, ux, a11y, perf, robustness, docs, test, feature, narrative. Be specific about what any change must preserve (determinism, replay/parity, save compatibility, hashes, tests).
`

const SCHEMA = {
  type: 'object',
  properties: {
    area: { type: 'string' },
    summary: { type: 'string', description: 'Dense map of the area: purpose, structure, data flow, key mechanisms. 400-1200 words.' },
    key_files: { type: 'array', items: { type: 'object', properties: { path: { type: 'string' }, role: { type: 'string' } }, required: ['path', 'role'] } },
    invariants: { type: 'array', items: { type: 'string' }, description: 'Things any change must preserve' },
    opportunities: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          title: { type: 'string' },
          kind: { type: 'string', enum: ['bug', 'ux', 'a11y', 'perf', 'robustness', 'docs', 'test', 'feature', 'narrative'] },
          severity: { type: 'string', enum: ['high', 'medium', 'low'] },
          evidence: { type: 'string', description: 'file:line + quote, or exact repro steps and observed result' },
          verified: { type: 'boolean', description: 'true only if you directly confirmed it (ran it or read the exact code path)' },
          proposal: { type: 'string' },
          effort: { type: 'string', enum: ['small', 'medium', 'large'] },
          risk: { type: 'string', description: 'What could break; which tests/invariants are involved' },
        },
        required: ['title', 'kind', 'severity', 'evidence', 'verified', 'proposal', 'effort', 'risk'],
      },
    },
    open_questions: { type: 'array', items: { type: 'string' } },
  },
  required: ['area', 'summary', 'key_files', 'invariants', 'opportunities', 'open_questions'],
}

const READERS = [
  { key: 'engine-core', prompt: `AREA: the C simulation core and its persistence.
Read world/include/wh_world.h, world/src/world.c, game/game.h, game/game.c (and what it #includes), game/echoes.h, game/night_shift.h, game/host.c (terminal player) and game/freestanding.c (WASM exports). Read docs/MASTER-ARCHITECTURE.md sections "The three records", "Story text and history", "Away time", "The post and the door", "Device boundary".
Explain: the state layout (slots, room fields, journal/history), the command numbering scheme and dispatch, how a command is accepted/rejected/rolled back, how the tape (.whs) is encoded (header versions v2..v17, checksum), how replay and history recall ("History"/"Live") work, how away-time is replayed, the hash/digest, the memory budget (WH_HISTORY_CAP, 20,000 turns, 1,048,576 events), and the WASM export surface (what JS can call). Look for real bugs: integer overflow, unchecked bounds, rollback gaps, version-gating mistakes, UB. You may run ${BUILT}/build/watch (type help) to observe behavior.` },
  { key: 'chapters', prompt: `AREA: the chapter logic in game/*.inc (excluding pure drawing): e.g. six.inc, address.inc, ferry.inc, table.inc, return.inc, layers.inc, compact.inc, hours.inc, visits.inc, climate.inc, autonomy.inc, tin.inc, dispatch.inc, afterlight.inc, geography.inc, watershed.inc, rounds.inc, fabric.inc, cat.inc, occupied.inc, house.inc, inner.inc, thinking.inc, years.inc, fieldnotes.inc.
Produce a chapter-by-chapter map: entry command(s), gating conditions (what unlocks it), save version it selects, state slots it owns, main mechanics, endings/decisions. Build the overall story graph: from a fresh game, which chapters are reachable in what order, and what the player must do. Pay special attention to how the game models the relationship between Kas and the watcher (knocks, privacy, consent, the observer model, her decision in The Inner Life, sealing the exit vs keeping a hinge). Flag logic bugs and dead ends you can confirm from code.` },
  { key: 'renderer', prompt: `AREA: the one-bit renderer and art pipeline: game/render.c, section.c, section.h, fixtures.c, district.c, rooms.c, folio.c, wire.c, night.c, lock.c, table.c, bridges.c, tidechart.c, berths.c, and the drawing .inc files (engravings.inc, patina.inc, living_ink.inc, diorama.inc, sill.inc, longportrait.inc, inner_room.inc, seep.inc, deep_section.inc, survey_ink.inc, key_ink.inc, tin_ink.inc, paper.inc, sightlines.inc), legacy-core/core/draw.c and font.c, assets/plates.txt and the ink.pak format (tools/plates.js), and the compact 416x240 reduction.
Explain how a frame is composed (plates vs procedural cutaways), the frame-mode numbering, memory buffers, dithering, the compact path, and the native-vs-wasm parity guarantees. Look for rendering bugs, overreads, wasted work, and places where the visual experience could be improved without breaking the byte-exact parity/bank tests (note which tests pin pixels).` },
  { key: 'browser-shell', prompt: `AREA: the browser shell: browser/shell.html, browser/screen.css, browser/game.js, and tools/bundle.js (how the HTML is assembled, what @@DATA@@ contains, how WASM is instantiated, how big each embedded part is). Then the cross-cutting browser services: storage/autosave (localStorage keys, slot versions), browser/backup.js (.whb backups), away-time replay on return, the Saves dialog (samples), the Guide, History/Live, keyboard shortcuts, dialogs, error handling, sound (chimes.js), responsive layout.
Measure what you can: sizes of embedded assets (compute from tools/bundle.js inputs on disk, e.g. assets/ink.pak, fonts, saves, word bank), how the page boots (sync vs async work), what happens with storage quota errors or file:// restrictions. Look for real bugs, a11y issues (focus management in dialogs, aria, keyboard traps, color contrast), perf problems at boot, and UX friction.` },
  { key: 'browser-chapters', prompt: `AREA: the per-chapter browser modules in browser/ other than game.js: e.g. album.js, address.js, association.js, chimes.js, city.js, compact.js, cuts.js, district.js, duty.js, ferry.js, footsteps.js, fork.js, gates.js, hours.js, house.js, inner.js, keeps.js, key_plan.js, land.js, layers.js, letters.js, life.js, life_lines.js, memory_map.js, mind.js, mouse.js, night.js, paths.js, place_voice.js, round_voice.js, rounds.js, six.js, sky.js, strata.js, table.js, thread.js, tin.js, visits.js, watch_notes.js, weather.js, wordbook.js, year_cards.js, years.js (and their .css).
Map how they plug into game.js (registration pattern, shared helpers, which WASM reads they use), and which UI each exposes (buttons, dialogs, panels). Identify duplication, inconsistent patterns, bugs (e.g. stale state after History/Live switch, event listener leaks, unguarded nulls), a11y gaps, and UX inconsistencies between chapters.` },
  { key: 'words', prompt: `AREA: the writing system and word book: words/README.md, words/FORMAT.md, words/*.tsv, words/decoder.c/.h, tools/wordbook.py, tools/wordpack.py, browser/association.js, browser/wordbook.js/.html/.css, browser/letters.js, browser/life_lines.js, browser/round_voice.js, browser/place_voice.js, browser/watch_notes.js, browser/year_cards.js, and the docs/SECOND-READINGS.md guide.
Explain the grammar/format, the build pipeline and gates (entries revealed by turn), the packed bank format and decoder, how generated prose (journals, letters) is assembled and kept deterministic. Evaluate the prose quality and repetition risks with concrete examples (you may run python3 -I tools/wordbook.py style read-only checks only if they write nothing into the tree — prefer reading). Look for typos, inconsistent names, broken gates, grammar generator bugs, and ways to make the writing experience richer.` },
  { key: 'tooling', prompt: `AREA: build, test and release tooling: Makefile, tools/*.js and tools/*.py (bundle.js, bank.js, press.js, release.py, plates.js, wordbook.py, wordpack.py, read_frame.py, the *_reel.js and *_sheet.js generators), tests/*.js (Playwright harness patterns) and tests/*.c, legacy-core/ (what it is, whether it is still used), MANIFEST/sha256 files, and the three-ZIP release layout described in README.md.
Determine: how a developer goes from source to the three ZIPs; which steps need Zig, Node, Playwright, ImageMagick; how long things take; what is fragile (hard-coded paths, CHROMIUM env, network use, nondeterminism, timeouts); which tests are slow; whether there is a single command to run everything; whether the release is reproducible byte for byte. Propose concrete improvements (e.g. a check-all target, faster test runner, clearer errors).` },
  { key: 'vision-gap', prompt: `AREA: the narrative design vs. what is implemented.
Read docs/THE-WORLD-THAT-REMEMBERS-HER.md carefully (it states the heart of the game: append-only history, contradictions as recoverable past states, Kas keeping her own record of the observer, evidence of her construction such as KASANDRA_08/09/10, the shift from escapee to claimant, and the climactic moment where she asks for darkness that belongs to her: if the player agrees the screen goes black, she may return voluntarily with a room she has redesigned, some routes withheld). Also skim reference/Story-Rules.md, reference/Play.md, reference/Layer-System.md, the docs/*.md chapter guides, and README.md.
Then check the code (game/*.inc, game/game.c, browser/*.js, words/*.tsv) for each element of that vision: is it implemented, partially implemented, or absent? Use grep for concrete markers (e.g. KASANDRA_08, darkness, close the glass, privacy, consent, observer, decision, seal, hinge, redesign). For each element give evidence. Then propose the single most meaningful missing or weak piece of the experience that could be implemented within the existing architecture (deterministic command tape, new save version, C engine + browser), with a concrete sketch of commands, state, UI and tests. Also note any places where the shipped experience contradicts the design doc.` },
]

phase('Map')
const PLAYTEST = {
  key: 'play-test', prompt: `AREA: the live player experience, as a first-time player and as a returning player.
Use Playwright (require('playwright') works from any directory; chromium.launch() needs no options) to drive the shipped game file:///${ROOT}/The-Watching-Hole.html . Write your scripts in ${SCRATCH}/play-test/ and save screenshots there (deviceScaleFactor 1). Use a fresh browser context per scenario (storage is per-context).
Scenarios: (1) First 20-40 actions of a fresh game at 1340x900: read the opening, try the Guide, knock, rest, walk passages, open Map/Coat/Bell/Post/History, the word book, Loupe. Note anything confusing, unexplained, broken, slow, or inconsistent. (2) The Saves dialog: list the samples offered; load two or three samples (e.g. "First spring", "The Night Rounds", "The Long Years" or whatever exists) and check they start correctly. (3) Phone width 390x844: layout problems, tap targets, overflow. (4) Keyboard-only: Tab order, focus visibility, Escape behaviour, the documented shortcuts (M, C, B, P, H, W, L, 1-3, arrows). (5) Away time: if feasible, emulate leaving (e.g. manipulate Date via page.clock or addInitScript) and returning, and see how the return is communicated. Capture console errors and page errors throughout. Time the initial load.
Report concrete findings with the exact steps, what you saw, and screenshot file paths. Also describe, in a few paragraphs, what the experience feels like and where it is strongest and weakest.` ,
}

const all = [...READERS, PLAYTEST]
const results = await parallel(all.map(r => () => agent(COMMON + '\n' + r.prompt, { label: r.key, phase: 'Map', schema: SCHEMA })))
const maps = results.map((r, i) => r ? { ...r, area: r.area || all[i].key } : { area: all[i].key, failed: true })
log(`mapped ${maps.filter(m => !m.failed).length}/${all.length} areas`)

phase('Synthesize')
const SYN_SCHEMA = {
  type: 'object',
  properties: {
    one_paragraph: { type: 'string', description: 'What this software experience is, in one paragraph a newcomer would understand' },
    architecture: { type: 'string', description: 'Integrated architecture overview, 600-1500 words' },
    invariants: { type: 'array', items: { type: 'string' } },
    ranked: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          rank: { type: 'number' },
          title: { type: 'string' },
          kind: { type: 'string' },
          why: { type: 'string', description: 'Impact on the experience' },
          evidence: { type: 'string' },
          sources: { type: 'array', items: { type: 'string' }, description: 'which areas reported it' },
          proposal: { type: 'string' },
          effort: { type: 'string' },
          risk: { type: 'string' },
          verified: { type: 'boolean' },
        },
        required: ['rank', 'title', 'kind', 'why', 'evidence', 'sources', 'proposal', 'effort', 'risk', 'verified'],
      },
    },
    themes: { type: 'array', items: { type: 'string' }, description: 'Cross-cutting themes behind many opportunities' },
  },
  required: ['one_paragraph', 'architecture', 'invariants', 'ranked', 'themes'],
}
const synth = await agent(
  COMMON + `\nYou are the synthesizer. Below are JSON reports from ${all.length} parallel investigators of different areas. Merge them into one integrated picture. Deduplicate opportunities that describe the same thing (note all sources). Rank by impact on the player's experience and on the project's health, weighted by confidence (verified evidence ranks higher) and by risk to the project's strict invariants (determinism, save compatibility, byte-exact parity tests). Keep the strongest 25-40 opportunities. Spot-check a handful of the highest-ranked claims yourself against the source before ranking them at the top; if a claim is wrong, drop it or mark verified=false.\n\nREPORTS:\n` + JSON.stringify(maps),
  { label: 'synthesize', phase: 'Synthesize', schema: SYN_SCHEMA })
return { maps, synth }
