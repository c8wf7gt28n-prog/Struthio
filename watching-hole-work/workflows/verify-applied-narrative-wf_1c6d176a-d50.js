export const meta = {
  name: 'verify-applied-narrative',
  description: 'Adversarially verify the engine text fixes and the chapter gating docs, already applied to The Watching Hole',
  phases: [
    { title: 'Verify', detail: 'one adversarial verifier per applied patch' },
  ],
}

const ROOT = '/home/user/Struthio/watching-hole'
const SP = '/tmp/claude-0/s/708282960787/scratchpad/narrative2'
const OLDSP = '/tmp/claude-0/s/708282960787/scratchpad/narrative'
const ZIG = '/tmp/claude-0/s/708282960787/scratchpad/tools/zig-linux-x86_64-0.13.0/zig'
const BASE = '/home/user/Struthio/watching-hole-work/baseline/native-make-test.log'
const PRISTINE = '/tmp/claude-0/s/708282960787/scratchpad/wh0/Watching-Hole-0.21.0'

const COMMON = `
You are working on The Watching Hole, a one-bit narrative game about watching Kasandra (Kas), who knows she is watched. She lives in Aethelgard, a flooded underground city. The player knocks (1/2/3), looks through views, and leaves; time away is replayed on return. The project is at ${ROOT} (C engine in world/ and game/, browser shell in browser/*.js bundled into one offline HTML by tools/bundle.js, tests in tests/). The released 0.21.0 tree, untouched, is at ${PRISTINE}.

HARD RULES
- Never edit files under ${ROOT} or ${PRISTINE}. Another session is editing ${ROOT}. Make your own copy first: cp -a ${ROOT} <your scratch dir>/tree (about 1 GB with build outputs, which is fine), and work only in that copy. Do not commit, push or touch git.
- Save compatibility is sacred. Never renumber commands, never change what a command does to state for existing tapes, never change the state hash. Captions and messages (strings returned by act()/play() and shown by the browser) are NOT hashed, so text-only changes are save-safe.
- History (tab==="past", readouts at the history cursor via current()) must never show future state. Private intervals (CLOSED, drawn_shutter, the slats, Second Cup private time) must never be revealed.
- Panel banks are pinned by sha256: renderer pixels must not change.
- Build and test in your copy: export ZIG=${ZIG}; make test (native, about 3 minutes); make html (about 25 s); browser tests: node tests/<name>.js from the copy's root (Playwright and Chromium are installed; require('playwright') works). Full browser list: make -n browser-test. tests/world_frames.js needs make build/watch first.
- Write like the game: short plain sentences, Kas's voice in first person where she speaks, no exclamation marks.
`

const ENGINE_TASK = `
TASK: two text-only narrative fixes in the engine.
(1) A Life of Her Own absences finished the Night Bell silently. game/autonomy.inc advances the bell work clock during her own hours with no bell_note, unlike away_base in game/game.c. Repro: import After-the-shutter.whs (extras/panel-bank), play 712, 752, then away 600 (command 1024+600): Night Bell reaches 5/5 waiting for three knocks, but the returned line was a diary sentence. Fix (text only): when her own time crosses a bell stage, return the bell note for the new stage, and the same for the tend_room message. Keep every state write exactly as it is.
(2) The 02:14 question could be waited out. game.c refuses away time during night_question() but WAIT (534) stays allowed. Repro on a fresh game: 535 (Rest to 02:14) then 534, 534: the window closed with neither KEPT nor SAW and a generic line. Give that lapse a closing line of its own (text only), returned by the WAIT that ends the window with the question unanswered. Do NOT change allowed() or any state.
Constraints: the full native suite must print identical digests and pixel hashes; add native assertions that the new lines appear in the repro situations; the browser must show the returned line (api.line()).
`

const DOCS_TASK = `
TASK: chapter gating documentation, verified against the code.
(1) docs/MASTER-ARCHITECTURE.md: a "Chapter gates" section with one table: for every chapter (Night Bell, Night Post, Six Minutes, The Second Address, The Night Ferry, The Fourth Place, The Deep End, The Hours Between, A Life of Her Own, The Tin Mouse, The Watershed, The Night Rounds, The House Key, The Inner Life, The Long Years): what opens it in play (the exact condition, from allowed() in game/game.c and the *_allowed functions it dispatches to), the first command that raises the save header, and hard limits (20,000 turns, 1,048,576 events, 24,576 round stops, 5,844 watches, 32,768 decisions). Cite the function name for each gate.
(2) A native test that asserts each table row against allowed() (tests/lategates.c), so the table cannot silently drift.
(3) README.md: a short "Start here" section near the top and a compact "Chapters in story order" list linking each chapter to its README section anchor; three rows in the README sample table for The-Long-Years.whs, First-Spring.whs and Four-Years.whs.
(4) docs/THE-WORLD-THAT-REMEMBERS-HER.md: a top heading and an appendix "Where this lives in the game": design element -> code location -> status. Linked from docs/MASTER-ARCHITECTURE.md.
`

const VERDICT_SCHEMA = {
  type: 'object',
  properties: {
    sound: { type: 'boolean' },
    problems: { type: 'array', items: { type: 'object', properties: { severity: { type: 'string' }, problem: { type: 'string' }, evidence: { type: 'string' }, fix: { type: 'string' } }, required: ['severity', 'problem', 'evidence'] } },
    reproduced_tests: { type: 'array', items: { type: 'string' } },
    notes: { type: 'string' },
  },
  required: ['sound', 'problems'],
}

const verifyApplied = (label, task, res, extra) => agent(
  `${COMMON}
You are an adversarial verifier. Another agent produced a patch for the task below, and the lead has ALREADY applied it to ${ROOT}, together with later edits of their own: ${extra} Verify the code and documents as they stand in ${ROOT} now, not the patch file. Copy ${ROOT} to ${SP}/verify-${label}/tree, build and run the relevant tests there.

For save compatibility, run make test in your copy and compare every digest and pixel hash it prints with the 0.21.0 baseline log at ${BASE} (new tests print extra lines; every digest and hash the baseline prints must still appear identically). You can also build ${PRISTINE} in a copy to compare behaviour on the same script.

Try hard to find what is wrong: save-compatibility breaks, History leaks of future state, privacy leaks while the shutter or slats are shut, a line said in the wrong situation or missing in the right one, a lamp or bell message lost, docs claims the code contradicts (check every table row against the cited function and the save header table), README anchors that do not resolve to a heading, tests that cannot fail (try at least one mutant of the code under test and show that the test catches it). Report a problem only with concrete evidence (a command and its output, or file:line). Say what you checked and found sound in notes.

TASK GIVEN TO THE AUTHOR:
${task}

AUTHOR'S RESULT: read the JSON file ${res} first (its summary, tests, risks and sample lines; its patch_path is for reference only, the change is already in ${ROOT}).

Work only in ${SP}/verify-${label}/. An earlier verifier on this same task was cut off by a usage limit before it concluded; its partial logs and harness (no verdict) are in ${SP}/verify-${label}.paused/. You may reuse its harness, but check everything yourself.`,
  { label: `verify:${label}`, phase: 'Verify', schema: VERDICT_SCHEMA })

const [engine, docs] = await parallel([
  () => verifyApplied('engine-text', ENGINE_TASK, args.engine,
    'a reload check inside lapsed_night in tests/story.c (encode, new game, decode, then the lapse line must still be the text of the same turn); the lapse line is deliberately NOT gated on prior_rules, because a new early save is written as v4 and every v4-v14 turn replays with prior_rules=1, so a gate would hide the line after any reload. Treat that as intended unless you can show a concrete harm.'),
  () => verifyApplied('docs', DOCS_TASK, args.docs,
    'the 0.22.0 version bump in README.md and docs, and a BUILD-REPORT.md section describing this work.'),
])
return { engine, docs }
