export const meta = {
  name: 'review-0211',
  description: 'Adversarial review of the Watching Hole 0.21.1 shell and caption changes, then verification of each finding',
  phases: [
    { title: 'Review', detail: 'four independent reviewers, one per dimension' },
    { title: 'Verify', detail: 'one skeptic per reviewer tries to refute each finding' },
  ],
}

const PATCH = '/tmp/claude-0/s/708282960787/scratchpad/review/diff.patch'
const TREE = '/home/user/Struthio/watching-hole'
const BASE = '/tmp/claude-0/s/708282960787/scratchpad/wh0/Watching-Hole-0.21.0'
const SCRATCH = '/tmp/claude-0/s/708282960787/scratchpad/review'

const COMMON = `
You are reviewing a patch to "The Watching Hole" 0.21.0, a one-bit narrative game: a C engine compiled to WebAssembly plus a browser shell (browser/*.js) that tools/bundle.js inlines into ONE classic script (all browser/*.js files except wordbook.js/association.js share one global scope; wordbook.js runs inside an iframe srcdoc and reaches the host via window.frameElement.hand/.desk/.wordPlate).
The unified diff is at ${PATCH} (pristine tree: ${BASE}; patched tree: ${TREE}). Read the diff, then read the surrounding code in the patched tree as needed (browser/game.js is central: store/restore/catchUp/park/wake, modal, go/select/drawUI, openBook).
DO NOT modify any file in either tree. You may write scratch files only under ${SCRATCH}/<your-label>/ . You may run node scripts with Playwright against file://${TREE}/The-Watching-Hole.html (already built from the patched sources; require('playwright') works from any directory; chromium.launch() needs no options; use a fresh browser context per scenario; do not run make).
Invariants the patch must keep: deterministic replay and save compatibility (no change to what commands a tape records unless the player does it); every action saved immediately to localStorage key wh.tape.v17.0 with optimistic concurrency (model === stored value before writing); History (tab==="past") is read-only; no data loss; existing tests' expectations (tests/*.js) unless a change is intended.
Report only real problems in the CHANGED code or problems the change introduces/exposes: bugs, data-loss paths, regressions, races, a11y regressions, broken edge cases. For each, give exact file:line, a concrete failure scenario (inputs/steps -> wrong result), and if you could, a reproduction you ran. Do not report style nits. If you find nothing real, return an empty list.`

const DIMENSIONS = [
  { key: 'storage', prompt: `DIMENSION: saving and time. Scrutinize the new two-tab logic (clean(), adoptSave(), takeOver(), stale(), conflictNote/useSaved/keepMine, store() mismatch path, wake(), the storage event listener), the away time held while the word book is open (heldAway, bookOpen(), store() writing at:now-heldAway, the popup close listener applying catchUp), and how they interact with park()/wake()/restore()/catchUp(), backup.js install() (which swaps api to a twin engine), sample starts (resume()), the heartbeat setInterval, History mode, and the clock-going-backwards case. Look for: false conflicts, silent data loss, double-counted or lost away time, infinite loops (store -> takeOver -> select -> ... -> store), adopting a save while the player has unsaved turns, exceptions (e.g., stopWatch/housePlanner/seaTarget not defined at call time), and cases where a hidden tab adopts and then miscomputes away time. Try to build a two-page Playwright scenario (same browser context) that breaks it.` },
  { key: 'focus', prompt: `DIMENSION: dialogs, focus and keyboard. Scrutinize modal() (focus on the dialog itself after showModal, microtask refocus on re-render), focusKey()/refocus(), the drawUI() wrapper (focus restoration across side/#lenses/#hoursBar, fallback to #title, <details> open-state persistence by detailsKey), shell.html (tabindex=-1 on #popup and #title, aria-labelledby), screen.css outline removal, the word book Escape handling in openBook, and the #nightPref keyboard handling in duty.js. Check the many chapter readers that call modal() and then set their own focus or className, readers that chain via popup.addEventListener("close",...,{once:true}), and the global keydown handler (which ignores events when popup.open or the target is a range/SELECT). Look for: keyboard traps, focus jumping unexpectedly (e.g., stealing focus from a control the player is using, scroll jumps), Space/Enter now triggering something unintended, details reopened that should be closed, refocus matching the wrong control and causing an unintended action on Enter, microtask running after a different dialog opened, and macOS/Windows/Linux differences in select keyboard behavior that could still record turns per arrow key or never commit.` },
  { key: 'chapters', prompt: `DIMENSION: chapter-module edits and engine captions. Scrutinize: cuts.js fixed flag (History guard), duty.js plural() use and #nightPref, city.js plural, ferry.js cabin aria-label, land.js/six.js/thread.js/weather.js canvas roles/labels, the bell() knock-reply change and the Rest to 02:14 label in game.js choose(), the Guide Controls text, the Load save file changes (tapeShape(), crc32(), .whb routed to backupButtons.preview, lastDecode message), backup.js buttons.preview, and the engine fix in game/layers.inc for Warm Wall window captions with the new tests (tests/window_captions.h, tests/layers.c, tests/compare.c). For the C change, check index math against the view[] array and case 108 plate selection in game/layers.inc, and that the change cannot alter hashed state (captions are not hashed). Check that plural() exists before use and is not shadowed, that tapeShape matches the engine's decode() header rules (game/game.c decode/pack) so it never rejects a tape the engine would accept, and that unpack() via Uint8Array.fromBase64 behaves identically to the old atob path for every base64 input in the bundle (padding, whitespace) and for stored tapes in restore().` },
  { key: 'tests', prompt: `DIMENSION: tests and build. Scrutinize tests/shell.js (new), the tests/offline.js change, tests/layers.c and tests/compare.c additions, tests/window_captions.h, and the Makefile changes. Are the new tests actually testing the intended behavior (not vacuous: e.g., conditional assertions that silently skip, waits that pass for the wrong reason, races)? Are they deterministic and robust under load (smooth scrolling, async close events, storage events across pages)? Does tests/shell.js leave state that could affect other tests (it writes only to its own browser context)? Run tests/shell.js once yourself (cd ${TREE} && node tests/shell.js) and report the result; if it fails, diagnose. Also list important behaviors of the patch that no test covers.` },
]

const FINDINGS = {
  type: 'object',
  properties: {
    findings: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          title: { type: 'string' },
          file: { type: 'string' },
          line: { type: 'integer' },
          severity: { type: 'string', enum: ['high', 'medium', 'low'] },
          scenario: { type: 'string', description: 'concrete steps/inputs -> wrong result' },
          evidence: { type: 'string', description: 'code quotes and/or reproduction output' },
          reproduced: { type: 'boolean' },
          fix: { type: 'string' },
        },
        required: ['title', 'file', 'line', 'severity', 'scenario', 'evidence', 'reproduced', 'fix'],
      },
    },
    untested: { type: 'array', items: { type: 'string' } },
    notes: { type: 'string' },
  },
  required: ['findings', 'untested', 'notes'],
}

const VERDICTS = {
  type: 'object',
  properties: {
    verdicts: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          title: { type: 'string' },
          verdict: { type: 'string', enum: ['confirmed', 'plausible', 'refuted'] },
          reason: { type: 'string' },
          reproduction: { type: 'string' },
          better_fix: { type: 'string' },
        },
        required: ['title', 'verdict', 'reason', 'reproduction', 'better_fix'],
      },
    },
  },
  required: ['verdicts'],
}

const results = await pipeline(
  DIMENSIONS,
  d => agent(COMMON + '\n' + d.prompt + `\nWrite scratch files under ${SCRATCH}/${d.key}/ .`, { label: 'review:' + d.key, phase: 'Review', schema: FINDINGS }),
  (r, d) => {
    if (!r || !r.findings || !r.findings.length) return { dimension: d.key, review: r, verdicts: [] }
    return agent(COMMON + `\nYou are a skeptical verifier. Another reviewer reported the findings below for the dimension "${d.key}". For EACH finding, try hard to REFUTE it: read the exact code, reason about whether the scenario can really happen in this code, and where practical reproduce it (Playwright scenario or node script). Return one verdict per finding (same title): confirmed (you reproduced it or the code path is certain), plausible (likely but not demonstrated), or refuted (explain why it cannot happen). Suggest a better fix if the proposed one is wrong or incomplete. Write scratch files under ${SCRATCH}/verify-${d.key}/ .\n\nFINDINGS:\n` + JSON.stringify(r.findings, null, 1),
      { label: 'verify:' + d.key, phase: 'Verify', schema: VERDICTS })
      .then(v => ({ dimension: d.key, review: r, verdicts: v ? v.verdicts : null }), e => ({ dimension: d.key, review: r, verdicts: null, error: String(e) }))
  },
)
return results.filter(Boolean)
