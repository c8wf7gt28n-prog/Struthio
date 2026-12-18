export const meta = {
  name: 'narrative-pass',
  description: 'Draft Notes on the glass, two engine text fixes and the chapter gating docs for The Watching Hole, each as a verified patch',
  phases: [
    { title: 'Draft', detail: 'independent drafts in scratch copies' },
    { title: 'Judge', detail: 'pick and merge the Notes drafts' },
    { title: 'Verify', detail: 'adversarial check of each patch' },
  ],
}

const ROOT = '/home/user/Struthio/watching-hole'
const SP = '/tmp/claude-0/s/708282960787/scratchpad/narrative'
const ZIG = '/tmp/claude-0/s/708282960787/scratchpad/tools/zig-linux-x86_64-0.13.0/zig'

const COMMON = `
You are working on The Watching Hole, a one-bit narrative game about watching Kasandra (Kas), who knows she is watched. She lives in Aethelgard, a flooded underground city. The player knocks (1/2/3), looks through views, and leaves; time away is replayed on return. The project is at ${ROOT} (C engine in world/ and game/, browser shell in browser/*.js bundled into one offline HTML by tools/bundle.js, tests in tests/).

HARD RULES
- Never edit files under ${ROOT}. Another session is editing it. Make your own copy first: cp -a ${ROOT} <your scratch dir>/tree (exclude nothing; it is about 1 GB with build outputs, which is fine), and work only in that copy. Return your change as a unified diff relative to the watching-hole directory (paths like a/browser/game.js b/browser/game.js), written to the file named in your task, produced with: cd <copy> && diff -ruN --exclude=build --exclude='*.html' --exclude='*.wasm' ${ROOT} . > patch  (or git diff --no-index). Check the patch applies cleanly to ${ROOT} with: cd ${ROOT} && patch -p1 --dry-run < patch.
- Save compatibility is sacred. Never renumber commands, never change what a command does to state for existing tapes, never change the state hash. Captions and messages (strings returned by act()/play() and shown by the browser) are NOT hashed, so text-only changes are save-safe. Prove it: the native suite prints digests and pixel hashes; they must be identical before and after your change.
- History (tab==="past", readouts at the history cursor via current()) must never show future state. Private intervals (CLOSED, drawn_shutter, the slats, Second Cup private time) must never be revealed.
- Panel banks are pinned by sha256: do not change renderer pixels.
- In the browser, every file in browser/*.js except wordbook.js and association.js shares ONE classic-script global scope: a new top-level name must not collide with an existing one (grep before naming).
- Build and test in your copy: export ZIG=${ZIG}; make test (native, about 3 minutes) ; make html (bundles The-Watching-Hole.html, about 25 s); browser tests: node tests/<name>.js from the copy's root (Playwright and Chromium are installed; require('playwright') works). Full browser list: make -n browser-test.
- Write like the game: short plain sentences, Kas's voice in first person where she speaks, no exclamation marks, no therapy-speak. Read game/game.c (knock(), use(), act()), game/visits.inc, browser/keeps.js, browser/mind.js, words/*.tsv for her voice.
- Do not commit or push anything. Do not touch git in ${ROOT}.
`

const NOTES_TASK = `
TASK: "Notes on the glass" — Kas keeps her own record of the observer (the player), in her hand, as a section in the Coat tab. This realizes the design heart in docs/THE-WORLD-THAT-REMEMBERS-HER.md (paragraph 13: "Kasandra begins keeping her own record of the observer... compare what the player promises with what the player does."), which the shipped game never shows as such.

What exists (verify each before using it):
- Observer/Kas counters: readouts 8 (trust), 9 (autonomy), 10 (intrusion) in game/game.c readout(); world.c signals: every knock (WH_SIGNAL_TAP) adds observer.ritual and Kas trust; turning to the hidden_glass view (room 0, view 4) is WH_SIGNAL_LOOK (intrusion and fear); watching at 02:14 is a breach; drawing the cloth / giving her the shutter respects privacy. Flags SAW, KEPT, NEVER, CLOSED, HOME in game/game.h (readout 2 is FLAGS).
- Second Cup (visits.inc): kept/intrusions/streak/rhythm/hush/total, readouts 150-169.
- Inner Life (inner.inc): right/wrong/quiet/odds readouts 368-373.
- A Life of Her Own: her forecast of your return, shown as "Your return" in browser/mind.js (lines ~211-235).
- The pattern to follow for a Coat section that reads readouts at the current cursor: browser/keeps.js (and how coat() in browser/game.js includes sections).

Design constraints:
- Browser-only. No engine change, no new commands, no save change.
- Read only readouts at the current history cursor (read(k) goes through current()), never live state, so History shows only what she knew then.
- Hidden entirely while the shutter is closed or the slats are drawn, and never reveal private-interval content.
- Show each line only once its chapter or counter exists (a first-evening player sees one or two lines; a long story sees more). Lines must be true to the numbers, and phrased as her observations of the player ("You knocked twice before you ever looked." / "You kept the cloth shut nine times."). No numbers she couldn't know. Keep it to at most about six lines at once.
- Accessible: real text, headings consistent with the Coat.
- Add tests/notes.js (Playwright, offline, like tests/keeps.js): at least (1) a fresh game shows the section with the right first-evening line(s); (2) after a sample (e.g. Saves → Hours · The Second Cup or The Inner Life or A month apart) lines match the readouts; (3) in History at an earlier turn the lines match that turn's readouts (no future leakage); (4) hidden while the shutter is closed; (5) no page errors. Wire it into the Makefile browser-test list (look at how other tests are listed) in your copy.
- Run the full browser suite in your copy at the end (make -n browser-test lists them; run them all, 3 at a time is fine) and report results.
`

const DRAFTERS = [
  { key: 'notes-a', angle: 'Angle A: restraint. Few lines, her voice first; prefer the qualitative over counts (but every line must be true to the readouts). Think about what she would actually write in a margin.' },
  { key: 'notes-b', angle: 'Angle B: evidence. Each line compares a promise with a deed using the counters (kept vs intrusions, knocks vs looks, forecast vs actual return), phrased in her voice; precise and checkable.' },
]

const ENGINE_TASK = `
TASK: two text-only narrative fixes in the engine, both found and reproduced by an earlier reader (verify them first with build/watch --script or a small C harness in your copy):
(1) A Life of Her Own absences finish the Night Bell silently. game/autonomy.inc around line 486: \`int bell=work(&live);if(bell<480)set(WIRE_CLOCK,WH_F_OBJECT_BITS,bell+minutes>480?480:bell+minutes);\` advances the bell work clock with no wire_step walk and no bell_note, unlike away_base in game/game.c (~391-403). Repro: import After-the-shutter.whs (extras/panel-bank), play 712, 752, then away 600 (command 1024+600): Night Bell reaches 5/5 waiting for three knocks, but the returned line is a diary sentence, and the bell's completion is never announced. Fix (text only): when own_time crosses a bell stage, return bell_note(stage_of(new)) before (or instead of) the returned message, and the same for the tend_room message. Keep every state write exactly as it is.
(2) The 02:14 question can be waited out. game.c:177 refuses away time during night_question() to protect her question, but WAIT (534) stays allowed. Repro on a fresh game: 535 (Rest to 02:14) then 534, 534: the window closes with neither KEPT nor SAW and a generic line. Give that lapse a closing line of its own (text only), returned by the WAIT that ends the window with the question unanswered. Do NOT change allowed() or any state.
Constraints: the full native suite must print identical digests and pixel hashes (compare the output of make test before and after in your copy, excluding timing lines). Some tests may assert exact message text: update them only if they assert the old text for these exact situations, and add native assertions (in the most fitting tests/*.c) that the new lines appear in the repro situations. Check the browser shows the returned line (api.line()) in those situations with a short Playwright probe, and run the browser tests that cover bells and life (make -n browser-test; e.g. tests/life.js, tests/mind.js, tests/progression.js, tests/away.js) in your copy.
Write the patch to ${SP}/engine-text/patch.diff and a short report.
`

const DOCS_TASK = `
TASK: chapter gating documentation, verified against the code.
(1) In docs/MASTER-ARCHITECTURE.md, add a "Chapter gates" section with one table: for every chapter (Night Bell, Night Post, Six Minutes, The Second Address, The Night Ferry, The Fourth Place, The Deep End, The Hours Between, A Life of Her Own, The Tin Mouse, The Watershed, The Night Rounds, The House Key, The Inner Life, The Long Years) give: what opens it in play (the exact condition, from allowed() in game/game.c:171 and the *_allowed functions it dispatches to: six_allowed, address_allowed, ferry_allowed, table_allowed, layer_allowed, compact_allowed, hours_allowed, mind_allowed, hydro_allowed, round_allowed, hk_allowed, il_allowed, yr_allowed, night_allowed), the first command that raises the save header (the existing version table at MASTER-ARCHITECTURE ~186-199), and hard limits (20,000 turns, 1,048,576 events, 24,576 round stops, 5,844 watches, 32,768 decisions; check each). Cite the function name for each gate. An earlier reader claimed: Six Minutes needs room 0 and HOME; Second Address needs Six stage 12; Ferry needs address stage >=12; Fourth Place needs voyage >=11; Watershed needs only Hours; Rounds need the Watershed and not aboard; Inner Life needs active rounds; Years need IL_END or 24,576 rounds; the Deep End cameras work before HOME. Verify every claim in code; do not copy unverified ones.
(2) Add a native test that asserts each table row against allowed() where practical (extend tests/lategates.c or add a check to an existing test; wire any new test into the Makefile like the others), so the table cannot silently drift.
(3) README.md: add a short "Start here" section near the top (after the opening, before "## See the same place twice"): three to five sentences for a new player (open the game, the first evening at the Warm Wall, knocks, leaving and coming back, Guide and Saves), and a compact "Chapters in story order" list linking each chapter to its README section anchor. The README sections are currently ordered newest-first; do not reorder them, only add the map. Also add three rows to the README sample table for The-Long-Years.whs, First-Spring.whs and Four-Years.whs (descriptions from docs/THE-LONG-YEARS.md and README "Start The Long Years").
(4) docs/THE-WORLD-THAT-REMEMBERS-HER.md is unlinked and has no heading. Add a top heading and an appendix "Where this lives in the game": design element -> code location -> status (built / partial / reinterpreted / absent), concise, spoiler-light (developer doc). Link it from docs/MASTER-ARCHITECTURE.md.
Run make test in your copy to show nothing broke. Write the patch to ${SP}/docs/patch.diff and a short report.
`

const PATCH_SCHEMA = {
  type: 'object',
  properties: {
    patch_path: { type: 'string' },
    applies_cleanly: { type: 'boolean' },
    summary: { type: 'string' },
    files_changed: { type: 'array', items: { type: 'string' } },
    tests_run: { type: 'array', items: { type: 'object', properties: { name: { type: 'string' }, passed: { type: 'boolean' }, note: { type: 'string' } }, required: ['name', 'passed'] } },
    digests_unchanged: { type: 'boolean' },
    risks: { type: 'array', items: { type: 'string' } },
    sample_lines: { type: 'array', items: { type: 'string' } },
  },
  required: ['patch_path', 'applies_cleanly', 'summary', 'files_changed', 'tests_run', 'digests_unchanged'],
}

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

const verify = (label, task, res) => agent(
  `${COMMON}\nYou are an adversarial verifier. Another agent produced this patch for the task below. Try hard to find what is wrong: save-compatibility breaks (digests/pixel hashes), History leaks of future state, privacy leaks while shut, wrong numbers in lines, global name collisions in the browser scope, broken or missing tests, text that does not fit the game's voice, docs claims that the code contradicts. Apply the patch to your own fresh copy of ${ROOT} (cp -a, then patch -p1), build and run the relevant tests yourself. Default to reporting a problem only with concrete evidence (a command and its output, or file:line).\n\nTASK GIVEN TO THE AUTHOR:\n${task}\n\nAUTHOR'S RESULT:\n${JSON.stringify(res)}\n\nWork in ${SP}/verify-${label}/.`,
  { label: `verify:${label}`, phase: 'Verify', schema: VERDICT_SCHEMA })

phase('Draft')
const [notesFinal, engineRes, docsRes] = await parallel([
  async () => {
    const drafts = (await parallel(DRAFTERS.map(d => () => agent(
      `${COMMON}\n${NOTES_TASK}\n${d.angle}\nWork in ${SP}/${d.key}/ (make it). Write your patch to ${SP}/${d.key}/patch.diff. In sample_lines give every line your implementation can show, with its condition.`,
      { label: `draft:${d.key}`, phase: 'Draft', schema: PATCH_SCHEMA })))).filter(Boolean)
    if (!drafts.length) return null
    const judged = await agent(
      `${COMMON}\n${NOTES_TASK}\nYou are the judge. Two independent drafts of this feature exist:\n${JSON.stringify(drafts)}\nRead both patches. Judge them on: truth to the readouts, no History or privacy leaks, her voice, restraint (not intrusive clutter), test quality, global-scope safety. Then produce ONE final implementation: start from the better draft and graft the best lines or tests from the other. Make your own fresh copy of ${ROOT} in ${SP}/notes-final/, apply, build, run tests/notes.js and the full browser suite, and write the final patch to ${SP}/notes-final/patch.diff. In summary, say which draft won and what you grafted.`,
      { label: 'judge:notes', phase: 'Judge', schema: PATCH_SCHEMA })
    if (!judged) return null
    const v = await verify('notes', NOTES_TASK, judged)
    return { result: judged, verdict: v, drafts }
  },
  async () => {
    const r = await agent(`${COMMON}\n${ENGINE_TASK}\nWork in ${SP}/engine-text/.`, { label: 'draft:engine-text', phase: 'Draft', schema: PATCH_SCHEMA })
    if (!r) return null
    return { result: r, verdict: await verify('engine-text', ENGINE_TASK, r) }
  },
  async () => {
    const r = await agent(`${COMMON}\n${DOCS_TASK}\nWork in ${SP}/docs/.`, { label: 'draft:docs', phase: 'Draft', schema: PATCH_SCHEMA })
    if (!r) return null
    return { result: r, verdict: await verify('docs', DOCS_TASK, r) }
  },
])
return { notes: notesFinal, engine: engineRes, docs: docsRes }
