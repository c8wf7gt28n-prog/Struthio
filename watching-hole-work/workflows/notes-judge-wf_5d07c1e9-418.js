export const meta = {
  name: 'notes-judge',
  description: 'Merge the two Notes on the glass drafts onto the current Watching Hole tree, then verify the result adversarially',
  phases: [
    { title: 'Judge', detail: 'start from the tested draft, graft the best of the other' },
    { title: 'Verify', detail: 'adversarial check of the final patch' },
  ],
}

const ROOT = '/home/user/Struthio/watching-hole'
const OLD = '/tmp/claude-0/s/708282960787/scratchpad/narrative'
const SP = '/tmp/claude-0/s/708282960787/scratchpad/narrative2'
const ZIG = '/tmp/claude-0/s/708282960787/scratchpad/tools/zig-linux-x86_64-0.13.0/zig'

const COMMON = `
You are working on The Watching Hole, a one-bit narrative game about watching Kasandra (Kas), who knows she is watched. She lives in Aethelgard, a flooded underground city. The player knocks (1/2/3), looks through views, and leaves; time away is replayed on return. The project is at ${ROOT} (C engine in world/ and game/, browser shell in browser/*.js bundled into one offline HTML by tools/bundle.js, tests in tests/).

HARD RULES
- Never edit files under ${ROOT}. Another session is editing it. Make your own copy first: cp -a ${ROOT} <your scratch dir>/tree (about 1 GB with build outputs, which is fine) and work only in that copy. Do not commit, push or touch git.
- Save compatibility is sacred: no engine change, no new commands, no save change. The state hash and all pixel hashes must stay identical.
- History (tab==="past", readouts at the history cursor via current()) must never show future state. Private intervals (CLOSED flag 2048, drawn_shutter, the Second Cup slats read(154)>0, Second Cup private time) must never be revealed.
- In the browser, every file in browser/*.js except wordbook.js and association.js shares ONE classic-script global scope: a new top-level name must not collide with an existing one (grep before naming).
- Build and test in your copy: export ZIG=${ZIG}; make test (native, about 3 minutes); make html (about 25 s); browser tests: node tests/<name>.js from the copy's root (Playwright and Chromium are installed; require('playwright') works). Full list: make -n browser-test. tests/world_frames.js needs make build/watch first.
- Write like the game: short plain sentences, Kas's voice in first person, no exclamation marks, no therapy-speak. Read game/game.c (knock(), use(), act()), game/visits.inc, browser/keeps.js, browser/mind.js and words/*.tsv for her voice.
`

const TASK = `
FEATURE: "Notes on the glass". Kas keeps her own record of the observer (the player), in her hand, as a section of the Coat tab and of the History side panel. It realizes paragraph 13 of docs/THE-WORLD-THAT-REMEMBERS-HER.md ("Kasandra begins keeping her own record of the observer... compare what the player promises with what the player does"). Browser only. Read only readouts at the current history cursor (read(k) goes through current()), never live state, so History shows only what she knew then. Hidden entirely while the shutter is closed or the slats are drawn. Each line appears only once its chapter or counter exists: a first-evening player sees one or two lines, a long story more, at most about six at once. Every line must be true to the numbers and phrased as her observation of the player. Accessible: real text, headings consistent with the Coat. tests/notes.js (Playwright, offline, like tests/keeps.js) covers a fresh game, samples whose lines match the readouts, History at earlier turns (no future leakage), privacy while shut, and no page errors; it is listed in the Makefile browser-test target.
`

const DRAFTS = `
TWO DRAFTS EXIST. Both drafting agents were stopped by a usage limit before they could report, so read their files directly.

Draft A (angle: restraint, her voice first) is complete and tested.
- Patch: ${OLD}/notes-a/patch.diff. It touches only Makefile, browser/game.js (two calls of glassNotesSection(): in coat() and in the History side panel), browser/notes.css, browser/notes.js, tests/notes.js and tools/bundle.js, and it applies cleanly to the current ${ROOT}.
- ${OLD}/notes-a/tree2 is a fresh copy of ${ROOT} with that patch applied. There, make test printed digests identical to the baseline (tree2-digests.txt against baseline-digests.txt), and all 56 browser checks passed (${OLD}/notes-a/blogs2/RESULTS and one log per test; notes.log says "All 24 lines, first evening, both nights, the bell, the shutter both ways, two Second Cup runs, her returns, theories, History and privacy").
- Screenshots: ${OLD}/notes-a/shots/ (some predate later wording changes).

Draft B (angle: evidence, each line sets a promise beside a deed) is partial and untested.
- Code in ${OLD}/notes-b/tree: browser/notes.js (glassNotes() and glassNotesPane()), tests/notes.js, and its hooks in browser/game.js, browser/screen.css, tools/bundle.js and the Makefile. Its tree was copied from an older ${ROOT}, so diff single files, not the whole tree.
- Screenshots: ${OLD}/notes-b/shots/.
- Ideas worth weighing: (1) her first-hour forecast set beside how long you actually stayed away: "On day three I gave you fifty in a hundred to be back within the hour. You came back after thirty-one days." (Draft A only states the expectation.) (2) A tally of the questions she put to you on the wire in The Inner Life: right, wrong, left still, still waiting. (Draft A has her theories: "Perhaps you're only a clock.") (3) List semantics with a labelled heading, and "Through turn N" beside the heading in History. (4) Counts written as words ("three knocks to three looks").
`

const STALE = `
${ROOT} has changed since both drafts were made: the 0.22.0 version bump, browser/game.js save-state labels, browser/house.js, tests/house.js, tests/tabs.js, tests/shell.js, game/game.c, tests/story.c, tests/absence.c, tests/lategates.c, README.md, docs/, tools/release.py and BUILD-REPORT.md. Port only the feature: its browser file(s), its CSS, the hooks that add the section, its bundle registration, tests/notes.js and its Makefile line, plus one short clause in the Guide's Evidence entry in browser/game.js (the entry that begins ["Evidence","Coat keeps her finds.) so players know the notes exist; tests/shell.js checks the Guide's order, so run it. Nothing else may change. Read every hunk of your final patch.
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
    screenshots: { type: 'array', items: { type: 'string' } },
  },
  required: ['patch_path', 'applies_cleanly', 'summary', 'files_changed', 'tests_run', 'digests_unchanged', 'sample_lines'],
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

phase('Judge')
const judged = await agent(`${COMMON}
${TASK}
${DRAFTS}
${STALE}
You are the judge and final author. Judge the drafts on: truth to the readouts at the History cursor, no History or privacy leaks, her voice, restraint (a margin, not a dashboard), placement in the Coat, test quality (tests that fail if a line lies or leaks), accessibility and global-scope safety.

Start from Draft A, which is complete and passes everything. Graft from Draft B only what makes the page truer to the design without losing restraint, and only lines you can prove true at every History turn. Her forecast set beside your actual return is the strongest candidate, since it is exactly "compare what the player promises with what the player does"; decide whether it replaces or joins Draft A's expectation line. Keep at most six lines on a page and say which give way first.

Work: cp -a ${ROOT} ${SP}/notes-final/tree, port the feature, make html, then run tests/notes.js (extend it to cover every line you keep or add, including at least one History turn just before and just after each line first appears), tests/shell.js, tests/keeps.js, and the full browser suite 3 at a time (make -n browser-test; make build/watch first for world_frames). Run make test once and compare its digests with ${OLD}/notes-a/baseline-digests.txt. Take three Playwright screenshots at deviceScaleFactor 1 into ${SP}/notes-final/shots/: a fresh game's Coat, a long story's Coat (a sample from Saves, e.g. A month apart or The Inner Life), and the same story in History at an early turn.

Write the final patch to ${SP}/notes-final/patch.diff with a/ b/ paths relative to the watching-hole directory: cd ${SP}/notes-final/tree && diff -ruN --exclude=build --exclude=The-Watching-Hole.html --exclude=Kasandras-Word-Book.html --exclude='*.wasm' ${ROOT} . (fix the path prefixes), and check: cd ${ROOT} && patch -p1 --dry-run < ${SP}/notes-final/patch.diff. In summary, say which draft won, what you grafted and why, and what you left out. In sample_lines give every line the page can show, each with its condition.`,
  { label: 'judge:notes', phase: 'Judge', schema: PATCH_SCHEMA })

if (!judged) return { judged: null, verdict: null }

phase('Verify')
const verdict = await agent(`${COMMON}
${TASK}
You are an adversarial verifier. Another agent wrote the final patch for this feature: ${judged.patch_path}. Its report: ${JSON.stringify(judged)}

Copy ${ROOT} to ${SP}/verify-notes/tree, apply the patch there (patch -p1), make html, and try hard to find what is wrong. Report a problem only with concrete evidence (a command and its output, or file:line).
- The patch touches only the feature's files and the one Guide clause, and reverts nothing in ${ROOT}: read every hunk against ${ROOT}.
- History: write a Playwright probe that loads several sample saves (Saves in the game, or the .whs files in extras/ and build/) and steps the History cursor across the turns where each line first becomes true. No line may appear at a turn before its event, and every line's numbers must match the readouts at that turn.
- Privacy: with the shutter closed (flag 2048) or the slats drawn (read(154)>0), live and in History at such a turn, the section is absent and nothing else reveals what she wrote.
- Truth: for each line in the report's sample_lines, find a situation that shows it and check its words against the state, including plurals, number words and day counts.
- Globals: list every top-level name the patch adds and grep browser/*.js (except wordbook.js and association.js) for collisions.
- Cost: time glassNotes() (or the patch's equivalent) on the longest sample, The Long Years or Four years if available, and on a 20,000-turn tape if you can make one. It should not slow the Coat noticeably.
- Tests: mutate at least two conditions in the new code (for example, drop a privacy check, or read a future turn) and show tests/notes.js fails for each.
- Run tests/notes.js, tests/shell.js, tests/keeps.js and tests/tabs.js yourself.
- Voice: no exclamation marks; nothing she could not know; nothing that reads like a dashboard.

Work only in ${SP}/verify-notes/.`,
  { label: 'verify:notes', phase: 'Verify', schema: VERDICT_SCHEMA })

return { judged, verdict }
