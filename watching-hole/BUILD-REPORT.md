# The Watching Hole · 0.22.0 · Living Engravings

December 18, 2026

## Two tabs, one story

This edition keeps every rule, picture and save of 0.21.0. Both panel banks, all of their tapes and every picture hash are unchanged. It changes how your story is kept, how a new player finds their way, and what Kas says, including the notes she now keeps on you.

Two tabs of one browser share one local save. In 0.21.0 the first save one tab heard from the other, even a clock update, stopped it until the player chose a story. Now each save carries a name and a trail of the 15 saves it grew from, each with a 53-bit hash of its story: the tape, the margins, the clock setting and the deep post. A tab that hears of a save finds the newest save both stories share. If only one story moved, the other tab follows it. If both moved, only the tab that was written over asks, and its turn is still there to keep or export. tests/tabs.js plays every crossing in both orders, missed events, a 0.21.0 save and 26 real races at -6 to +6 ms.

Opening the saved story really reloads it, even when the tab's own turn never reached storage. Time a tab spent hidden while the stories disagreed passes for the story the player keeps. Walks, House Key visits and bench work wait until the player chooses, and a walk from the House Key desk shows the choice behind it.

## A first hour

The Guide opens with Start here: the first move, Kasandra, wayfinding, away time, evidence and controls. Chapters follow, folded, in the order Kas meets them. The Kasandra entry says what the game counts: knocks add to ritual and trust, and turning to the glass itself raises intrusion and her fear. Saves lists this playthrough first, then 32 chapter starts in 14 groups in story order, each with a line from the sample table. Button labels are unchanged.

The README has the same Start here and a chapter map in story order. docs/MASTER-ARCHITECTURE.md has a table of chapter gates: the condition in play, the gate function, the header and the hard limits. tests/lategates.c plays every row and fails if the table stops naming a gate.

## What she says

- Notes on the glass: the Coat, and History at any turn, now show a short page in her hand about you. Whether you knocked before she saw the glint above the lamp, what you did at 02:14, the bell, the shutter, the slats, your greeting, whether she expects you back within the hour, and in The Inner Life what she thinks you are. Each line reads only the selected turn, appears once its event has happened, and the page is hidden while the shutter or the slats are closed. At most six lines show. tests/notes.js checks all 24 lines, History and privacy.
- A stage of bell work reached during her own hours is the news when you come back. In 0.21.0 the hour's line replaced it. A finished lamp job waits behind the bell, and nothing is said behind her slats or the shutter.
- Her 02:14 question can lapse. If the hour passes four with neither answer: "At four she draws the corner of the cloth back onto the bench. 'Not tonight, then.' She turns to face the glass again." The line survives a reload.
- The Bell page shows a knock's reply only for knocks made on it. The Warm Wall window captions match their views again. In 0.21.0 they were four places off and, after supper, read past the end of their list.

## Other corrections

- A held Enter no longer repeats turns on a control the game refocused. Stop watching no longer restarts a shift. The Night Rounds plan list records one turn when you press Enter or leave it, not one per arrow key, including a press past either end and a mouse press on another control.
- Dialogs open on themselves: Space scrolls, Escape closes, and the keyboard returns to the control you used. Word book lines and drafts survive Escape, and away time that arrives while the book is open waits until it closes.
- The event journal (1,048,576 events) and the tape (20,000 turns) warn in Saves before they fill. A long absence keeps what still fits, and a refused turn names the cause.
- Load save file sends a .whb to the backup preview and refuses a damaged or foreign file before asking.
- The art pack decodes natively where the browser can, which shortens start-up under load.
- The word book's pictures are compressed at zlib level 9. The pixels are identical and the book is 51,664 bytes smaller.
- release.py refuses to build without build/watch.wasm, and no longer drops a missing print from ZIP 02 silently.

### Verification of 0.22.0

- All 25 native test programs, 56 browser checks and seven Panel Press checks passed. The room survey found 8,192 distinct room and camera rasters.
- Native and WebAssembly replay agreed across 528 states and 6,864 picture hashes. Both exported picture banks and all 15 tapes matched 0.21.0 byte for byte.
- The three ZIPs, unpacked together into an empty folder, rebuilt the game and the word book byte for byte and passed every native test.
- Both panel sizes were checked in software. Hardware timing, energy, ghosting and fit remain open.

## 0.21.0 · A room seen twice

Compare Last Landing at Watch 12 and Watch 331. The staircase fixes the position of the windows. Look where the light falls. Turn the room, then slide between the two visits again. The Loupe uses the recorded turns and leaves the running story in place.

Generated cutaways now project daylight from the room's window bays, shade contact points, distinguish surface materials and resolve reflections in the floodwater. Kas can reach a work point with a jointed arm. Earlier water levels, drying time and moved furnishings leave visible evidence. The new shading and silhouette work uses a small set of reusable rows. The smaller panel combines samples before the final one-bit screen. The 345 composed plates remain intact.

See docs/LIVING-ENGRAVINGS.md for controls and a guided visit. The player is complete in ZIP 01. ZIP 02 contains Panel Press for reconstructing both banks. ZIP 03 contains the editable project and tests. Keep a separate backup of your own story.

### Verification of 0.21.0

- All 24 native test programs, 53 browser checks and seven Panel Press checks passed. The room survey found 8,192 distinct room and camera rasters.
- Native and WebAssembly replay agreed across 528 states and 6,864 picture hashes. Both exported picture banks matched their native builds byte for byte.
- An offline transfer of a 0.20.0 test backup preserved the command tape, both margin notes, clock settings and current position through restore, reload and inspection in the Loupe.
- Both panel sizes were checked in software. Hardware timing, energy, ghosting and fit remain open.

## 0.20.0 · Second Readings

This is a text edition. The room graph, art, calendar, game rules, save headers and unlock tests are unchanged. Previously saved actions reconstruct the edited text. The game and its standalone reader draw on the same source.

| Measurement | Previous | Current |
| --- | ---: | ---: |
| Authored words in the counted manuscript fields | 17,539 | 30,287 |
| Distinct normalized tokens in the concordance | 2,351 | 2,865 |
| Short drafts from authored parts | 1,840 | 6,210 |
| Paired readings | 0 | 64 |
| Words in the four-year sample’s 16 letters, before signatures | 746 | 1,089 |
| Repeated opening sentences in a ten-stop window on the 1,152-stop cat trial | 647 | 2 |
| Distinct sentences in the 744-hour diary trial | 735 | 865 |

The manuscript figure excludes generated combinations, separate runtime narration and interface text. The cat trial deliberately holds the same assignment for twelve days. The companion test checks all 5,844 six-hour passages for prefix consistency and short-term repetition in the four-year example. These figures describe specific histories. Dialogue in other histories can repeat.

The C dialogue edits preserve the order and number of story literals. The browser uses weighted word overlap to connect readings and vary draft suggestions. Its night entries and letters refer to earlier occurrences on the same tape, with no external model or network. See docs/SECOND-READINGS.md and tests/readings.js for a walk through the book.

## The Long Years

| Check | Result |
| --- | --- |
| Four-Years.whs | 1,461 days, 5,844 watches, 16 photographs and eight thumbprints. Kas crossed 29,653 doors and visited 1,793 distinct rooms in this example. There were 956 watches ending together and 3,093 revised water estimates. |
| Alternate route | Marking each card as it arrived produced 29,496 door crossings, 1,777 distinct rooms and 959 meetings. All 15 cards marked before the final watch led to returns. |
| Carryover | One v14 run with all 24,576 original rounds plus four years used 574,318 events. The 20,000-turn and 1,048,576-event limits still apply. A smaller 16,000-event test forced a mid-command rollback, followed by successful retry and replay. |
| Read-only history | Verified all recorded paths, chapter boundaries, split advances, privacy, both historical cameras, early recall and v17 reload. Clock and marks change future decisions. |
| Pictures | Workroom, garden, negatives, two portraits, four bearings and two panel sizes. Panel Press checked 354 outputs including 16 letters, search, image exports, earlier marks and mobile layout. |
| Backups | Verified a v16 migration, a v17 full book with 48 written lines, an older turn, a checksum failure, impossible commands, restore cancellation, conflict handling, quota failure and recovery. |
| Platforms | Native C simulation and browser WebAssembly. The original parity suite compared 528 states and 6,864 frame hashes. The handheld remains a design study. |

The counts above describe test runs, and vary with route, time and marks. Commands, data layout and replay are documented in docs/MASTER-ARCHITECTURE.md. The portable backup format is in docs/BACKUPS.md.

## The Inner Life

Six new saved starts branch from the same Night Rounds tape. The normal sample maker advances the real clock in six-hour steps and touches the wire. To make the second branch it issues one 12-day absence. The first is also replayed in Panel Press. The drawings include three recompositions of existing Kas portraits and three original views of the miniature and the door.

| Experiment | Result on the supplied starting tape |
| --- | --- |
| Native answer matrix | 27 patterns of matching, missing and remaining silent. Four keep a hinge and 23 seal the exit. Three patterns with two matches still lead to sealing. These counts do not predict player behavior. |
| Continuous clock | 24,576 quarter hours. 1,034 remembered addresses and 446,621 journal events. The limit is shared with Night Rounds. |
| Replay | Ten days together and split reproduce the same room observations and project results. Historical frames, shutter protection, corruption rejection and round checkpoints checked. |
| Browser absence | Reopening after a simulated twelve days reproduces the twelve-day sample byte for byte. Saving a sample, reloading during a question and answering from a phone-sized layout were exercised. |
| Objects and geometry | Five different starts yielded five different sets of ordered origins. Four cutaway angles and 24 distinct workroom compositions were checked against previous stops. |
| Atlas | 64 floor sheets, 2,048 addresses, 4,770 directed passages, two water maps, room history and export. |
| Panel Press | The 30-turn journal produces 256 checked images across two sizes and up to six viewpoints. |
| Compatibility | Loaded, recalled and re-exported the 36 example tapes from release 0.17.0. |

The browser uses a deterministic local simulation. Real time away is replayed on return and bounded per return. The estimates and decisions are game mechanics. This release has no microphone, camera or trained AI dependency. It is an offline computer edition. It does not include a tested low-power hardware port. The earlier 256 MB and 512 MB banks are optional reproducible illustration archives. The new journal prints are generated by the engine on demand.

## The House Key

The numerical tests search three finite models. Each edge changes one puzzle state or represents an ordinary walk with an exact door count. A reverse search found a route to a goal from every reachable position in each model. These results do not cover every combination with away time, other chapters, closed shutters, or a full journal.

| Manual puzzle | Reachable states | Directed transitions | Least actions |
| --- | ---: | ---: | ---: |
| Warm Wall through reopening | 5,156 | 22,765 | 37 |
| Four Bridges through the last clock answer | 18,545 | 46,084 | 26 |
| Workshop after the first look through fitting the key | 19,952 | 91,113 | 30 |

The opening has 60 shortest command sequences. **Ways forward** stops at the personal choice after 35 actions on a shortest route. It also stops four answers short of the clock goal. All 24 first-crossing orders work. Four need 26 actions, sixteen need 28 and four need 30. Each machine visited before its supplier adds a second round trip. The two independent puzzle models were checked against 10,837 accepted commands and 221,748 permission queries in WebAssembly, including 130 rejected attempts and 22 replay round trips.

The workshop test compares an independent inventory model to 315,000 C rule calls. It checks 496 finished arrangements, shortest hints, and routes to the benches from all 2,048 addresses. The native campaign test runs 3,448 accepted commands and 743 rejections, including both forms of evidence for the district lifts. The browser test plays an entire solution, reloads partway, compares exact save bytes, checks historical controls and rides home. A second run at 390 px deliberately leaves the file at the wrong bench after 12 actions. After reload the predicted 26 remaining actions bring the total to 38.

### Other corrections

- A knock or glance outside the active early-morning scene no longer records a privacy breach. The decision uses the time before the action.
- The supper invitation can be accepted at home or aboard the ferry after the required voyage. An unrelated room cannot teleport Kas to the table.
- A visitor gets one shared pear per visit. Pollination on the half-hour preserves the growth earned on that tick.
- Three Second Address buttons now describe the action they perform. The clock keeps installed parts after a missed answer.

Panel Press reconstructs 31 journal positions. The test compares 62 frames against the engine across the two sizes. The host tests use desktop builds and headless Chromium. Physical display, energy use and board behavior remain unverified.

## The Night Rounds

The four-night sample starts with Two Keys, accepts commands 712, 752, 761, 802 and 806, then spends 5,760 minutes away in one command. The route is a result of the simulation. The return to Steam Bedside Cord is detected by comparing the two travelers’ earlier stops with the completed bed. No route is stored in the browser code.

| Check | Result |
| --- | --- |
| Four Nights | 384 quarter hours. Kas reached 131 distinct addresses across all 16 districts and four tiers, covered 9,030.6 m, completed 36 jobs and met the cat three times. The cat stopped at 120 distinct addresses |
| 31 days from the same start | 2,976 stops, 507 distinct Kas addresses, 222 jobs and 131 meetings. This includes repeated encounters |
| Full trail | The native test follows both travelers through 24,576 entries and checks door continuity, previous visits, incoming bearings, work and history. Additional tests cover a pinned trip to room 2047, return, split time, pause, privacy, rejected loads and v14 replay |
| Geometry | 2,048 addresses, 112 landmarks and 64 shaft entrances. Lighting and historical room readings are checked over 384 stops |
| Game and editor | Offline browser tests cover the dual replay, the 18 map views, pinning, mobile widths down to 320 px, four cameras, print export, history safety and a simulated 181-minute absence |
| Diary | The four tested plans produced 1,109 distinct entries over 1,536 stops and reached all ten activity types. Entries use shared writing and can repeat |
| Panel Press | Both sample tapes play offline at both sizes. The 384-stop journal supplies 3,072 camera selections. The fixed frame banks continue to match their earlier byte counts and hashes |

The new daybook is a deterministic simulation. It has no background process while the browser is closed. A closed shutter hides its readings. Counts in these checks describe specific runs. New preferences, valve releases or starting positions can change the results.

## The Watershed

All earlier addresses remain. Four bearings are available in the survey for each of the 2,048 rooms. The 512 main rooms keep their story views and the lower levels keep the Night Post. The new city has 16 runoff trees. A player can survey, plan a walk and release water on any floor. The earlier hourly walks by Kas and the mouse use the main 512 addresses.

| Check | Result |
| --- | --- |
| Walking graph | 2,385 paired passages. Exhaustive removal identified the same 940 bridges as the low-link search. The 48 stair links connect four levels |
| Geography | 16 outlets, a strictly downhill receiver chain from every other room, elevations from −16.81 m to +4.05 m |
| Hydraulic cycle | Independently recomputed 589,824 room samples over 288 quarter hours. Rain and groundwater contributions balance against flow at the outlets |
| Releases | Both valve speeds accepted at every address. Tests cover 16 districts at once, 38,400 L per trial, earlier peak retention, the high clock bits, privacy, tape replay and rollback |
| Gallery | 8,192 distinct game frames at one survey time even after removing the top 95 rows. Six representative addresses and all four bearings matched the native renderer, including an additional wet frame and a byte-identical save |
| Writing | Unique names and notes at the initial survey. Core paragraphs, 48 district landmarks, 31 street motifs and 96 lower templates combine with district vocabulary and water responses. Phrases can recur |
| Navigation | Three route objectives agreed with an independent solver across 40 pairs. The viewer was checked between 320 and 1,360 CSS pixels, including time comparison, sound control, PNG export, routes, atlas and local reload |
| Panel Press | All 8,192 views render on demand at either size. The two fixed sample banks retain the earlier sets. Both browser binary exports and indexes matched the command-line builds |

This is a discrete game model. Atmospheric light, sound and temperature are calculated cues. The interpolation between surveyed points is cartographic. No physical measurements were taken.

## The Tin Mouse

The update adds one independently routed messenger. Eight chooses the address and writes the letter. She keeps her earlier schedule of visits. Only Kas and the mouse have separate walks. They use the 512 main addresses. A complete playthrough retains access to all 2,048 rooms. The 16 projected figures, 88 authored exchanges, eight one-bit masters, three puzzle responses and return visits belong to the new chapter. Names, moods and callbacks can vary within the authored material. Long runs repeat some language.

| Identical start and 744 hours apart | Sheltered route | Fewest doors |
| --- | ---: | ---: |
| Mouse crossings | 184 | 180 |
| Wet crossings | 12 | 22 |
| Letters delivered | 31 | 31 |
| Hour of sixteenth light | 157 | 163 |
| Distinct rooms where Kas stopped | 109 | 99 |
| Garden sites | 4 | 11 |
| Pears shared | 4 | 12 |

These observations come from the included saves. The two plans change later choices, so the results capture the whole run. They do not measure the effect of a single isolated crossing.

The native test checks edges, weather, reply forecasts, stars, an early wind, calling the mouse back, hidden history, the high bit of the lamp, a damaged tape with a new checksum and equivalent split time. Browser tests cover both views, route playback, first and subsequent letters, five widths for the lamp, print export and history. The lock test arrives at three distinct keys in three histories, verifies wrong attempts, reload and all three outcomes, and follows Kas back to her chosen room. The v11 sample retained all 2,976 cutaway images across 744 decisions and four bearings.

## A Life of Her Own

Kas can act independently in the 512 primary rooms. In an eligible absence every complete hour produces one decision. The real clock supplies elapsed time on return. The simulator replays integer operations locally. The writing uses authored descriptions and callbacks. A long journal can repeat lines. The night decks still use their existing routines.

| Same 31 days from Two Keys | Her judgement | Exploration |
| --- | ---: | ---: |
| Decisions | 744 | 744 |
| Distinct rooms where she stopped | 110 | 238 |
| Newly explored rooms | 94 | 222 |
| Garden sites by the end | 11 | 0 |

At her own pace she hung the chime at decision 28, planted the first pip at 200, picked fruit at 230 and shared a pear at 241. She shared 18 pears in all. These results describe these particular saves.

In a separate paired experiment her first nine tasks and destinations matched. At hour ten the two histories produced different decisions from Brass Market 02. The score for going home changed from 64 to 68 with frequent check-ins. The four keys scored 67 both times. See the reader guide for the setup.

The native test recalculates both scores, each wet and return forecast and every place update across the two month runs. It checks each crossing against open edges, tests a split absence, restores history and rejects a damaged save. The same test ran under address and undefined behavior sanitizers. Offline browser tests cover map scrubbing at four widths, an eight-hour return counted once, split-screen revisits, branch exports, pairwise decision changes, a saved album and chime playback. All 29 supplied saves passed loading, recall and export.

## The Hours Between

Hours is optional after the shutter. All 512 main addresses now respond to a three-day pressure cycle, local wetness, heat, repairs, motion and light. The 1,536 lower rooms retain their night systems and gain the physical model when the survey opens. The exterior climate belongs to the game. The browser uses no sensor input.

There are 16 new story illustrations and 192 field observations. The notes cover six causes at 16 interiors and 16 kinds of district. Addresses in a district share writing. Four cutaways per primary room combine authored geometry and changing overlays. The orchard, lamps, cups, water, furniture and characters use the room’s coordinates.

The native tests replay one long visit and the same time divided into two breaks. They compare the objects Eight leaves, exercise all eight traces, cover both choices at the shutter and check a repeated greeting. They also check six timed stops on a repair trip, a second crop, two gardens, a 31-day absence and a pan still full after 41,943,040 minutes. A 478-turn legal playthrough ends with 16 ripe pears. All fifteen earlier sample saves passed loading, recall and re-export.

Offline tests cover the two new starts, stops during a timed watch, reload during a private interval, room comparisons from the return note, the fruit at tea, routing, word notes, four weather bearings and phone-width layouts. The renderer test recovers 84 distinct cutaway states from tea, planting, fruit and pruning after reload and reverse recall. Checksums establish that replays match. They cannot establish that every handmade and generated composition is equally successful.

## A smaller playable map

The default browser map uses 512 rooms with four new cutaway angles each. All sixteen letters and the lock can be completed here. A scripted street round reached the roof and the lock with all tickets and copper plates in 1,135 turns including the opening save. The deep route stays available for earlier games and further exploration. Switching routes preserves the same post records.

Each main room has local controls, a service connection, a place for Kas's lamp and a reversible print. A single circuit joins 32 places. Service travel, footprints, chalk, lamp work and major chapter decisions reappear in History. Room comparisons include split images and changed pixels. The stock route finder keeps using the original paths.

## Pictures and writing

The 2,048 additional cutaways were rendered from the same completed street tour. With their upper 95 rows removed, all 2,048 images still have different hashes. This detects duplicate outputs. It does not establish that every composition feels equally different. The two illustrated rooms received 24 new full-screen pictures. Other rooms rely on their existing scenes and the new procedural geometry. Small details such as lamp position can vary across the illustrated angles.

The bath chapter opens a two-way passage to the Observation Theater. Its two outcomes can be revisited. The reader keeps the words of the first swim when the player opens the drain again. The 246-entry book includes 115 verbs, 733 forms, 36 papers including letters, 39 margins, 64 paired readings and 6,210 distinct line previews. The 48 street tickets have individual lines that accompany the copper inscriptions.

## Replay and verification

The player accepts save headers v2 through v17. Cutaways and the street post use v9. Starting Hours uses v10. A Life of Her Own uses v11. The Tin Mouse uses v12. The Watershed uses v13. The Night Rounds uses v14. The workshop and revised replay rules use v15. The Inner Life uses v16. The Long Years uses v17. Legacy command tapes keep their previous replay rules. The layer test checks both pool choices, a two-way passage, service circuits, exchanging a print twice, an hour split between absences, load rollback, sequential and reverse recall, and a 20,000-turn tape. The browser test plays the bath at phone width, reloads the ending and revisits an earlier turn.

## The Fourth Place in 0.10.0

Four keepsakes recall the first night, Eight’s teaspoon, Ten’s ticket and the voice through the wall. The first bridge and the decision at the door set the places. The C renderer draws the supper table at the selected turn. Sixteen new illustrations cover both arrivals, the memories, the replies and the visits afterwards. A double knock brings Kas back for seven different visits.

The native suite ran 96 routes across both earlier endings, all 24 orders of placement and the two replies, plus two variations on the first night. It checked 588 wrong offers, interrupted absences, resumed sailing, 3,374 recalled turns, import and rollback. The shared rendering check includes table mode 17. Offline browser checks at 390 and 1,340 pixels cover placement by picture and keyboard, a half-set table on reload, the hand gesture, historical comparisons, the annotated book, sail-away, v7 migration and v8 reimport.

The word book now has a section for The Fourth Place. A player can write on their side of a turn and export an illustrated book through the selected point. A local annotation does not enter the C tape or change its hash. The 49-page reading edition follows The Long Way for 10,746 turns. The playable shortcut begins at the end of turn 10,723 and accepts the invitation. Its words and pictures come from the same numbered turns.

## Writing changes in 0.9.1

The writing pass covers the main story, all three later chapters, the book, the correspondence and the generated rooms. The two endings remain. Each has different dialogue with Eight present or absent. No player choices, puzzle answers, room IDs, save fields or picture masters changed.

| Compared with 0.9.0 | Edited |
| --- | ---: |
| Camera captions at source, including templates | 246 |
| Camera captions after applying district vocabulary | 2,848 of 5,651 |
| Copper inscriptions | 14 of 48 |
| Dictionary entries | 86 of 200 |
| Margin notes | 6 of 16 |
| Found papers | 12 of 16 |
| Letter exchanges | 12 of 16 |
| Verb construction sets | 72 of 92 |

The caption count measures exact text differences. A single template can change up to sixteen captions. Unmarked streets now show their own observations on arrival. The new prose check exercises three responses at the false exit, 16 delivery lines, eight missed cabins, both responses to past intrusions and both companion variants of the two ferry endings.

## The Night Ferry

The ferry joins sixteen existing rooms through twenty-four two-way water channels. Each pier has its own wide illustration and a separate inspection. Its chalk marks, camera selection and visit log use the same room state on foot and by water. Three observations describe the deck, side and end of one of eight cabins. Two decisions at the ticket punch lead to two versions of the return ferry.

Native tests ran 24 full routes with 824 sailings and 167 tide waits. Sixteen additional past histories exercised every cabin number. The tests include both earlier key choices, all six orders of the three signals, wrong doors, split absences, recall, invalid input, restoration and free sailing after each outcome.

Offline Chromium runs used the controls at 390 and 1,340 pixels, including chart selection, the shore route, a missed door, save and reload, both endings and free navigation. Earlier 0.9.0 checks at 320, 390 and 1,376 pixels opened the book at 57 different points in live play and recall. Earlier turns hid discoveries made later. The charts and cabin plans use the same C renderer as the terminal version. Their artwork is generated from the selected turn.

## The Second Address

The four branches of the concourse are scenes connected to B5-02. All 24 first-crossing orders were played with each of the two earlier replies and each of the two key decisions. The 96 native runs cover all return-letter locations. They exercise leaving a machine half assembled, trying the wrong object, missing a bell, loading a partial solution, rejecting an altered version and returning from History. Branches share some scenes and lead to two different endings.

The browser test plays the two decisions at widths of 390 and 1,340 pixels, one by touch-sized buttons and one using keyboard bells. It follows the envelope route, compares a restored scene with its first crossing, revisits the clock in History, reloads and exports. The twelve new words are gated on the selected turn.

## Six Minutes

The chair opens a twelve-scene story. A six-minute absence at home can span several visits. Both the soft knock and quiet paths are exercised natively, including retrying the slip, leaving home, replaying earlier turns, v5 round trips, and a full month away. The offline browser test follows both paths, uses a controlled clock, and checks the comparison view does not change the turn, pixels or state hash. Four bench images cover the game day.

## Art and inspection

There are 345 distinct 800 × 480 one-bit masters. They occupy 16,560,000 bytes before compression. The previous ferry chapter added 12 story illustrations and two views at each of 16 piers. The illustrations were generated for this project and converted into one-bit masters. The renderer also uses crops, shared backgrounds, hand-coded foreground objects and state-dependent effects. Some rooms will look related. The ship watermark in P139 is especially subtle on the smaller display.

All 345 originals were compared byte by byte against the gallery at full size. The 416 × 240 versions were checked for image content. The gallery test covers search, download and a 390-pixel viewport. The example GIF verifies the source hash of each of 21 game captures before adding its paper tint.

The camera check compared 51 inner views, 992 street views and 4,608 night views against the capture index in both resolutions. Within each group the samples were distinct, even when the top 125 rows of the full frames were dropped. This measures exact duplication. It cannot judge composition or ensure every scene feels unique. Visual review used selected views.

## Game and world

| Check | Result |
| --- | --- |
| Addresses | 16 inner rooms, 496 district rooms and 1,536 rooms on 48 decks. All 2,048 reachable |
| Connections | 4,778 directed links, including 2,385 two-way passages |
| Original camera positions | 5,651 total. The original 1,043 plus 4,608 views made from the shared art library, C drawing routines, 96 sets of authored observations and 16 district vocabularies |
| Continuity | Original 512 room records and 1,226 links preserved. Four original privacy paths exercised |
| Native story | Traversal covered all rooms and viewpoints, all 48 copper plates and all 48 tickets. 11,921 turns, 29,590 journal events, state hash 45d5f229 |
| Native postal run | 1,372 turns, 3,753 events, state hash bf82ebf9. Tested 16 letters out of order, mistakes, ticket reuse, mail lifts, three signs, bell-dependent response, final envelope, replay and recovery |
| Capacity | 20,000 accepted turns and 40,016-byte v4 save. Tested round trip, invalid actions, bad checksums and restoration of the previous live game and history cursor |
| Native and WebAssembly | 264 live and 264 recalled states with 6,864 matching frame hashes across thirteen outputs. Zero WebAssembly imports |
| Browser | Offline Chromium. Tested original route, rain, bell, elapsed time, storage migration, export and reload. Clicked through the ticket route and wrong dial, linked letter, historic visibility, lift, door and epilogue. Game checked at 390 and 1,280 pixel widths |

## Word book

The counted manuscript fields contain 30,287 prose words. The language pack stores 2,775 rows in 99,083 bytes, including indexes and checksum. Uncompressed row text takes 178,618 bytes. All 2,775 rows pass the C decoder byte for byte.

## Export and hardware boundaries

| Storage | Compact set | Full set |
| --- | ---: | ---: |
| Sampled states | 4,399 | 8,583 |
| Distinct images across both sizes | 8,390 | 16,752 |
| Frame bytes | 253,713,600 | 506,580,480 |
| Index bytes | 2,200,066 | 4,381,418 |
| Remaining decimal bytes after images and index | 86,334 | 1,038,102 |

The 624-hour Winding-Key walk adds 12 Compact records and 46 Full records. The 344-hour Her-Path walk adds 35 Compact records and 409 Full records. Each bank also includes 64 Hours samples from one continuous replay. Compact includes 61 Deep End samples and Full includes 429. Both sets include 121 ferry captures and 61 supper captures. One-Knock and The-Cloth give both continuations and all 16 new illustrations. Every exported byte range passed SHA-256 verification. The independent browser export of each full binary and its JSON index matched the corresponding command-line output. A separately saved small PBM matched its recorded frame hash. See docs/PANEL-GUIDE.md for checksums.

The main full capture tour covers 10,603 turns and 27,021 events. It reaches the roof, all 16 letters and the door's last envelope. The compact route covers 7,147 turns. Many combinations of the simulation are drawn on demand.

The host WebAssembly module starts with 74,055,680 bytes of linear memory. The browser allocates more for displays, the dictionary, exports and the user interface. The panel exports are art data. A physical device still needs its own runtime, memory layout, storage reserves, screen controller and measured power and timing budgets. No physical unit or iOS browser was tested.
