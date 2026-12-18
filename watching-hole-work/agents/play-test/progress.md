# play-test agent progress (saved periodically to survive resets)
## Status
- [start] fresh. Plan: read README/docs player guides + browser shell sources, then Playwright scenarios 1-5.
## Findings so far
(none yet)
- [07:20] s1a done: cold load ~0.63s to load event, ~1.6s to ready (3 runs), JS heap ~364 MB after load; no console errors. Screens: s1a-first-screen.png
- s1b/s1c done (fresh game, 1340x900). Notes:
  * Guide ("At the glass") = 31 sections/1307 words, ordered newest-chapter-first (Living Engravings, Tin Mouse, A Life of Her Own...). "Your first move" is 9th; spoilers for late chapters on day 1. Controls section omits B,P,W,L.
  * Ways forward: "The shutter 0 / 11" but only 9 checklist rows (2 hidden later rows: switch plate / way home) - minor.
  * P on day 1 -> "Beyond the shutter / Chapter two" teaser with orange primary "Start the district post" (guarded by confirm dialog). Spoiler-ish (Eight).
  * Cutaway lens on day 1 at Manifold exposes Deep End controls (stool/ceiling/chalk/lamp, circuit water/relay/steam, print/swap). Lens switches cost a turn + 1 game minute.
  * Each view change / knock = 1 turn + 1 min; passage = 7 min.
  * No console errors so far.
- s1d: hint-following bot reaches False Exit in 32 actions (turn 31, 22:49); hints/goal box excellent; no errors.
- s1e: Rest to 02:14 -> decision "Cover the glass"/"Look through the aperture"; after covering, "Rest to 02:14" still offered at 02:15 (would skip ~24h?) - check. Bell: Leave 8h -> "While you were away / 8h, Three rings" itinerary; answer -> "+2h" -> she tried a door. Strong.
- s2 (Saves): 37 buttons in one flat list (bodyH 2220px in 828px dialog), newest chapter first, no per-sample description (README has a table of starting points). Loads: First spring 408ms, Night Rounds 212, Long Years 338, Four years 1162, Four nights 337, Long way (10,723 turns) 103ms(!), Month apart 120, Inner Life 254. Reload persists. No errors.
  * BUG (low): duty.js:33 "Day 91 · 1 letters" (no singular); same line n+" stops", read(291)+" jobs".
  * UX: header clock "DAY 101" vs Long Years "Day 91" on same screen (two calendars).
- s2b: README Living Engravings walk-through works (First spring -> L -> D2-01 under The Long Years -> Watch 12 vs Watch 331 slider). Loupe list ~70+ options per journal in one select. Closing Loupe leaves turn unchanged (247). No errors.
- NEXT: s3 phone 390x844, s4 keyboard, s5 away time.
- s3 phone 390x844: no horizontal overflow in any tab/dialog; header icon buttons 32x40, expand 32x32 (below 44 but above 24); bell checkbox 19x19 (label clickable). Words count badge hidden on phone. Dialogs fit (word book full-screen iframe ok).
- s3b: after tapping a passage low on page, go() scrolls .liner into view; title+copy visible. OK. BUT focus falls to BODY after every action (choices re-rendered) -> check keyboard cost in s4.
- s4 keyboard: Tab order logical (header 5 -> expand -> prev/next -> lenses -> nav 6 -> Ways forward -> passages -> knocks -> rest/wait -> Show route); focus ring solid 2px orange everywhere. All documented shortcuts work (M C B P H W L 1-3 arrows Esc; uppercase too). After an action focus -> BODY (Chrome keeps nav start point: 2 Tabs back to passages). Dialog close returns focus to opener.
  * A11Y: long dialogs (Guide 3886px scroll, Saves 1506px) open with focus on Close; pressing Space (page-down for readers) CLOSES the dialog (s4b.json). 
  * UX: knocking (1-3) in Bell tab before bell is ready spends a turn+minute with no visible reply (bell pane shows bell_note, not knock line).
- NEXT: s5 away-time.
- s5 away (fake Date.now, new page per visit): 8h -> Bell tab "While you were away / 8h · Three rings" + itinerary (strong). 5 min reopen also makes an "Away 5m" turn and forces Bell tab. 3 days with bell pending -> same "Three more rings" text. Pending decision -> "She waited for your answer. No time was added." 40d -> "31 days recorded..." Clock back -> message. Hidden 90 min -> Bell tab 1h30m. No errors.
  * UX: "Leave for 8 hours" stays even when "She needs 6h 30m more".
- s5b VERIFIED DATA LOSS: word book Build a line kept lines/drafts lost when (1) tab hidden >=1 min while book open (catchUp game.js:91 popup.close()), or (2) Escape pressed inside draft textarea (game.js:849-851 only exempts non-empty search). <1 min hidden: safe.
- s6 files: Export .whs ok (18 B, "Aethelgard-turn-1.whs"); Back up .whb ok; Load shipped The-Night-Rounds.whs ok; junk -> "Save rejected... intact"; a .whb in the .whs loader asks "Load this playthrough?" BEFORE validating (confirm-then-reject); Restore backup preview good ("VERIFIED / TURN 1 ...").
  * Two tabs: merely OPENING a 2nd tab (restore()->store(now) writes) flips 1st tab to "Another tab changed this save" (message only at page bottom, below footer). Need clean re-verify (no action in tab 2).
- s7 returns: Night Rounds/Life/Inner Life/First spring return to Room with a new Kas line + moved location; no explicit "while you were away" banner in those chapters (only clock/location change; Replay goes orange in Rounds). Hours shows "While you were away · 3h" panel (good) BUT headline copy = unanswered Night Bell line "Three more rings..." (same text after 3h and 2d) - the sample base tape leaves the bell ringing, so bell text dominates returns in later-chapter samples.
  * VERIFIED clean two-tab: opening tab 2 (no action) flips tab 1 to conflict; tab 1 keeps playing (turns 1->3), close tab 2, reload tab 1 -> 1 turn: 2 actions silently lost (msg only at y=880 of 900).
  * Rest to 02:14 again at 02:15 -> skips to Day 03 02:14 (+24h) unlabeled.
  * Knock in Bell tab: +1 turn/+1 min, text unchanged (verified).
  * Pluralization: duty.js:33 ("1 letters", n stops, jobs), duty.js:71 ("1 meetings" seen in s7-the-night-rounds-back-2d.png, rooms/places/doors), city.js:234/407 visits+" stops" (city.js:337 does it right).
- s8 perf (Long way 10,724 turns): load 205ms, History tab 84ms, Earlier 131ms, Save book 0.72s (2.9MB html), Compare 456ms, knock 24ms. Fine.
  * VERIFIED PERF: word book open decodes 3.97MB base64 bookHTML every time (decoder.decode(unpack(bookHTML)) game.js:853) = ~400ms; open->iframe load ~1.2s (under load). Cache once.
  * VERIFIED PERF: unpack() (game.js:11 Uint8Array.from(atob(s),ch=>ch.charCodeAt(0))) on 22MB plates at startup = 2.2-2.8s under load vs 0.17-0.28s plain loop vs 0.05s Uint8Array.fromBase64; bytes identical (dbg_unpack2.js). readyAt 4.2-4.7s under load avg 14; ~1.6s unloaded.
- s9 contrast: no WCAG failures on Room/Bell/History/Map (non-disabled text).
- s10: Windows lens at turn 1 day 1 shows lines that presume the flood/meal ("You could see the water coming before I could", "The same four windows remember the flood and the meal"). Cutaway relay usable day 1: "The relay falls open... a cage comes down" (room goes DARK). Deep End systems exposed from turn 0.
- s11: cold start 390x844: unthrottled readyAt 3.8s (machine load ~16), 4x CPU throttle readyAt 15s, DCL 5.7s; loading state = black canvas + "Opening the glass…" (no progress). s11b: early clicks are just queued (main thread blocked) - no errors.
