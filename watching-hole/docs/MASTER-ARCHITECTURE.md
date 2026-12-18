# How Aethelgard keeps its history · 0.21.0

## Living Engravings

The renderer keeps the 0.20.0 world journal and tape version. The same recorded values feed the 800 × 480 and compact views. No topic ranking, action, choice, gate or simulated day depends on a camera.

**Light.** In game/section.c, bay_kind() supplies all four walls to both geometry and lighting. game/engravings.inc projects a reverse ray from the visible world point to the first wall. Horizontal travel is the sky vector per five units of fall. Wall-local coordinates select an arch, wheel, flat pane, shutter or an opaque bay. Thin bars and the rim attenuate the beam. The two walls removed for a cutaway still admit light. The deck receives a 160 × 160 shadow field with height-dependent opacity. Four neighboring depths resolve directional contours. Four samples three dots away approximate occlusion. This is an approximation based on visible surfaces. A prop outside the cut can lose its shadow.

**Marks.** The new patina.inc reads the moved stool, crest and current water, built fixtures, job ages and drying timer. Surface markings are drawn before the actors with the existing depth test. The height of a salt line is rounded to the nearest 20 mm. A partial recession under that resolution can be invisible. Moving water samples the reflected scene, two clock-driven waves and a diminishing ring at the post. The small scatter pattern is fixed in place.

**Reach.** In living_ink.inc a two-segment arm of lengths 16 and 15 uses integer fixed point with 64 subdivisions per world unit. Segment lengths bound the distance between shoulder and grip. The elbow bends away from the body. Pose and prop share their grip coordinates. These are authored gestures. The solver does not simulate force or collisions.

**Ink.** The existing 48,000-byte frame serves as a one-bit stencil until the renderer reaches each scanline. The last two stencil rows occupy 200 bytes. For compact scenes, two rows of light values and flags occupy 1,600 bytes. There is no full extra luminance plane. The compact loop combines each 2 × 2 group and makes the ink decision once, with contrast protection and a native legend. It keeps eight black columns at each side. The 768,000-byte depth buffer is still present. These sizes describe working arrays in the desktop code.

**Playback.** Every small_* entry point that can reach a cutaway brackets one synchronous render, including an invalid request. section_ready() clears the request on exit. Other scenes keep the old plate reducer. small_round_frame() brings Night Rounds onto the same path as small_year_frame(). The Loupe copies each exposure before reusing the buffer and restores the cursor and main frame in a finally block. The journals retain their own chronology. The Loupe exports a full native canvas, without the slider or magnification.

Run tests/engravings.js after make html for the history and screening checks. tests/gallery.js covers the offline viewer. tests/sections.js and tests/pressnight.js compare exported files with a second instance of the renderer.

## Second Readings

The portable word bank contains 2,775 records. The reader filters entry IDs, papers, revealed annotations and 64 hand-authored pairings against the selected turn before it builds a local text index. A pair requires both word IDs. Standalone editorial access deliberately shows all paths.

In browser/association.js a spelling maps to a headword only if the reader can see that entry. Each document receives weights proportional to (1 + log term frequency) times log(1 + (N + 0.5) / (document frequency + 0.5)). Vectors have unit Euclidean length. Cosine similarity, direct pairings, the paired entries and up to eight visible margins contribute to the ranking. A margin’s contribution falls by a factor of 0.78 with each earlier note. All weights are recomputed locally when the reader opens or a margin changes. These links provide a reading order. They never open a locked entry.

Try a memory ranks the 54 authored combinations for the selected verb. It rewards overlap with the current word and the reader’s earlier writing, then penalizes repeated cadence, complement, ending and vocabulary across nine recent suggestions. Kept lines and current-cycle suggestions are excluded. Ties resolve in source order. Next variation is a separate exhaustive traversal. The authoring compiler checks all 6,210 combinations for uniqueness, the 14-word ceiling and the 140-character margin limit.

The longer narratives use their own clocks. In browser/round_voice.js and life_lines.js, recurrence and continuity affect the prose of the two earlier journals. In watch_notes.js a per-reader cache reconstructs each six-hour note from the history prefix. It tracks earlier stops by address, meetings, conditions and recent language. The letter writer in year_cards.js looks back only to the exposure, scoring witnessed returns by elapsed time, change in water, prior use and earlier turns of phrase. Reopening a book discards its reading cache. No save migration is required.

## The Long Years

The optional second book is implemented in game/years.inc. The save stores accepted inputs. Decoding reconstructs routes, card choices, predictive errors and the current calendar. It appends a 31-bit journal field to each room. The high usable bit tracks distinct addresses crossed. The low 30 bits of the first 48 slots hold counters, the current best exposure and sixteen watch pointers. The hash consumes this lane only once it has data, preserving old digests.

Command 890 starts the calendar after a decision in The Inner Life or a full first book. Commands 892–895 advance six hours, one day, one week and thirty days. Commands 896–911 mark earned cards. An existing plan, map pin, pause switch, 15-minute clock and away command still work. Each completed six-hour interval writes one watch. A later order can interrupt a planned walk. Her recalled water and the cat’s live water price their routes separately. The shortest-path predecessor chain records up to nine of Kas’s doors and seven of the cat’s. A crossing updates the actual room history. Each final address receives a dated print. Stain timestamps use indices above 24,576 for the new trail.

The book holds 5,844 pairs of paths. Each season has a checkpoint from just before its first decision. Replaying the events through the selected watch recovers both travelers and the condition of the room. The current cursor and shutter control access to all reads. Looking at old prints cannot create a turn or expose a future mark. If a command aborts, the count in the journal gates the unused cache. Replaying a watch replaces its entry.

Read 430 tests visibility. Reads 431–439 return watches, completed days, earned cards, thumbprint mask, exposure index by season, opening turn, carried minutes, doors and distinct rooms. Reads 440–446 give revised estimates, cat meetings, return mask, workroom, braces, garden visits and goal reason. The year_step fields 0–20 record minute, Kas from and to, cat from and to, goal, activity, observed and predicted depth, attachment, door count, district, distinct count, corrections, desk, season, earlier marks, command turn, first visit, meetings and cat doors. year_path returns each traveler’s addresses starting with the source. year_frame takes the watch, subject and camera. Subjects 0 and 1 select Kas and cat. Subject 2 selects a workroom illustration. small_year_frame converts a historical print to 416 by 240.

The browser keeps a separate v17 storage slot and reads earlier slots on first use. See BACKUPS.md for the portable envelope. Native saves remain .whs tapes. See THE-LONG-YEARS.md for the player route and tests/years.c for bounds, privacy, split time, graph adjacency and rollback checks.

## The Night Rounds

The city layout is unchanged. See THE-NIGHT-ROUNDS.md for a player’s route through the sample. The street plan is shared with the earlier surveys. Rebuild the latest browser with make html. Generate both panel banks before running node tools/press.js. The optional story print and film use node tools/bed_reel.js with Playwright, Chromium and ImageMagick.

**Static geometry.** In game/fabric.inc, a breadth-first Brandes pass from every address distributes path counts through the unweighted pedestrian graph. Fixed-point contributions and a logarithmic scale give a bounded centrality score. Passage lengths determine which landmark and shaft are closest. Unit-capacity flow with reverse edges counts up to four edge-disjoint ways to reach other shaft entrances. Views extend through collinear openings on one tier.

**Local conditions.** The daily temperature cycle shifts by 75 minutes per floor. Each open connection contributes one weighted exchange with a neighbor’s local temperature, moisture, light, noise and draught. Distances and stairs reduce the exchange. A brace reduces it further. This calculation uses the selected minute and the state of both rooms at that instant. Moisture and the estimated wall temperature contribute to condensation. Light and condensation limit the sightline. Drying time is estimated at hanging, then counted down in quarter hours.

**Two journeys.** In game/rounds.inc, each traveler pays a positive cost for an edge. The step price includes length, slope, missing lamps and both current and next-tick water. Dijkstra’s algorithm determines the first step. The cat pays a steeper cost for water. Its decisions depend on shelter, warmth, recent scents, current trust, presence of a bed, rest and exploration. Kas scores candidate jobs by fatigue, novelty, location, previous work, the cat and the value learned for that room. She records both the winning offer and the runner-up. A destination persists while individual steps are repriced. The learned value moves about one quarter of the way toward a reward formed from comfort, novelty, water, company and completed work. Trust and each room’s learned value are bounded. These are explicit deterministic policies with access to the underlying survey.

**Persistence.** The five extra 32-bit fields per room hold tread counts and bearings, last timestamps for each traveler, furniture, learned value and work time. They only enter the state hash when populated, protecting older saves. The command tape regenerates two trails together on load. Each footfall records the event boundary, previous stop by each traveler in their respective rooms, both goals, conditions, choice scores, duration and outcome. A checkpoint every 1,024 steps bounds reconstruction in the middle of long absences. The memory camera reconstructs a separate world. History hides future stops and blocks actions. The display finds bed returns from the two trails at the selected cursor.

| Interface | Meaning |
| --- | --- |
| 806, 807 | Start or toggle duty |
| 808–812, 813 | Own judgment, exploration, repairs, cat, home, then clear pin |
| 814–817 | Advance one, four, 24 or 96 quarter hours |
| 52096 + room | Pin an address from 0 through 2047 |
| readout 280–299 | Visibility, count, duty, positions, jobs, trust, fatigue and summaries |
| readout 300–309, 330–335 | Footprints, work, learned value, drying and limits |
| readout 310–329 | Geometry and current conditions |
| round_step(i,k), round_frame(i,who,cam) | 32 recorded fields and two historical cameras, each with four bearings |

When on duty, eligible absences advance these two travelers. This takes over the absence interval from the older hourly planner. Pausing restores the older eligibility rules. Closed shutters, unresolved story encounters, active journeys and existing projects can delay rounds. Commands 803–805 still measure the water while staying in place.

## One room, many states

B5-02 always denotes one physical room. Choosing another view changes its camera field. Flooding updates the water level in the shared drain network. Clearing it leaves a mark. The doorway, pipe, bench and hidden glass can all be drawn from the same room and the same moment.

Edit `world/data/` first. The compiler checks identifiers, partners for each traversable link, camera numbering and reachability. It builds the C layout and the browser atlas together. The 16 authored rooms have 51 named camera positions. The 16 outer districts each have 31 sites, each with a wide and a detail view. A fixed district recipe keeps the layout reproducible. The generator reuses architectural motifs and text templates. An address change can break a save.

The night post adds 48 decks of 32 rooms below the districts. Each floor has three viewpoints per address and five independent loops in an eight-column, four-row grid. The 96 site descriptions are each applied to the 16 district vocabularies. The art shares a consistent perspective, district symbol and room seed across angles. The first 512 addresses keep their original IDs and link order.

There are 2,385 paired passages and eight additional links for physical or narrative relationships. A SOUND link can connect two rooms without opening a walkable shortcut. Network effects operate on system memberships. The C game checks the active gates on every proposed move. The browser can preview routes and show hints. It cannot commit a move the game rejects.

## The Watershed

The survey derives from the existing directed edge list. Keep **game/geography.inc** and **game/watershed.inc** free of host time and mutable caches of played history. Geometry and the periodic solution are identical for every legal tape on this layout. Static tables are built once on the first accepted 802.

### Coordinates, bridges and sound

The district centres follow a four by four serpentine grid on 100 m centres. The street sites occupy a six-column grid at 10 m centres. Three decks below have eight columns each. All four site-zero landings in each district have identical plan coordinates. Integer distance uses the nearest decimetre of the straight three-dimensional segment between centres, including its signed height difference. Local drawings magnify the room and omit the connecting corridors.

A graph traversal from each outlet assigns a downhill parent to every other site within its district. The bottom landings slope towards the sea. Climbing each parent relation adds a positive rise. A reverse pass accumulates catchment size and the longest upstream trace. The atlas uses an inverse-cube distance weight on a 2.5 m mesh to draw contour lines. Only room elevations are used in the simulation. A crossing of lines on the plan creates no extra door.

An iterative low-link traversal identifies single points of disconnection in the pedestrian graph. Breadth-first searches supply distance to home, shaft access and a nearest machine. **browser/paths.js** runs Dijkstra on distance and on effort. The effort model adds uphill, downhill, ladder and wet-floor costs to distance. Least water first minimizes the greatest depth seen, then finds the shortest route under that ceiling. It includes both endpoints. Routes use a snapshot, recalculated on each step. The C engine retains authority over movement. Kas and the mouse use grade and known standing water in their own costs during the survey.

### Fifteen-minute flow

One period is 288 quarter hours. At an address r and tick t, natural flow in L/min equals its local input plus the sum of the flows of immediate tributaries at t−1. Street exposure sets a collection coefficient for the existing three-day weather cycle. Underground seepage samples the nearest street column with a delay of six ticks per tier plus a local offset of zero to five ticks. Pump rooms admit more seepage. A descending pass over the drainage tree shifts each flow forward one tick, including across the period boundary.

The floor stores fifteen minutes of throughflow. Depth in mm is the nearest integer to 15 times flow divided by floor area in square metres, capped at 800. The floor area varies with address, material and upstream count. This is a transport model with a fixed residence time. It omits hydraulic back-pressure, lateral spill and changes in cross-section. A cistern adds exactly 640 L/min for four ticks or 320 L/min for eight. Its contribution is delayed one tick at each successive drain. It never appears on a neighbouring branch. An outlet releases the pulse from the simulated network.

The crest scan uses the survey start, the periodic natural maximum, the current valve trace and any older test record. At the next release in that district the outgoing trial's crest is committed along its path as excess head above the original system line pressure. No per-minute journal entries are required. The v13 activation requires the original pressure circuit to have completed its story arc. Hourly work and gardens combine this water signal with the older local damp, repair and heating rules.

### Interface and storage

| Entry | Use |
| --- | --- |
| 802 | Activate the survey at the present turn |
| 803 to 805 | Wait 15, 60 or 360 minutes |
| 48000 + room, 50048 + room | Fast or slow tank. Room ID runs from 0 through 2047 |
| Slots 1860 to 1862 | First turn and split clock. The previous low seven postal bits remain untouched |
| Slots 1864 to 1895 | Two words per district for origin, speed and launch tick |
| Slots 1896 to 1911 | Release counts per district |
| readout 230 to 272 | Access, space, readings, weather, pathways, release and history |
| street(a,b,k) | Distance, access, bridge, rise, effort, wet class or bearing |
| forecast(r,n) | Level n ticks from the selected time, 0 through 288 |
| view_place and small_place | Guarded apertures into any surveyed room |
| Frame modes 43 to 46 | The current survey room at the four bearings |

The layer adds 1,179,648 bytes of derived natural flow samples in host memory. A microcontroller implementation could evaluate only the relevant subtrees on demand. These tables are never added to a .whs file. **tests/geography.c**, **tests/watershed.c** and **tests/world_frames.js** check spatial, physical, journal and visual invariants. Use **node tools/water_reel.js** after making the HTML to reproduce the four-floor movie.

## The Tin Mouse

Command 761 activates the new chapter. It depends on Hours and independent time. Commands 762 through 765 restore Eight’s discretion, recall an unsatisfied mouse, toggle the travel rule or wind a resting mouse. Commands 770 through 785 suggest a particular district, limited to districts with a known non-home address. Eight selects the target from familiar rooms. She weighs estimated speed of response, a declining bonus for little evidence, unlit districts, previous visits, route costs and the suggested district. Her decision is fixed for that letter.

The mouse moves before Kas, at most one edge per full independent hour. Both route planners share the directed world graph and gate conditions. A tiny pennant on a successful exchange site reduces Kas’s future entry cost by two. A new estimate of the chance of a reply within six hours is entered on delivery. Recalls stay out of the sample. The household winds the spring for 24 hours after each delivery once all 16 lights are on. Ordinary time, private scenes and priority jobs can interrupt the walkers.

The source is in game/tin.inc, dispatch.inc and afterlight.inc. Slots 1720 onward keep the mechanism, lamp, first delivery offsets, posterior counts and key. Epochs on the last 512 addresses store a seven-bit stop count and the exchange pennant. Readouts 201–219 give the present state and 220–227 the key and visits. Fields 74–103 in episode(i,k) contain both ends of the mouse step, phase, flags, trip times and evidence. Field 79 is read as unsigned, preserving the sixteenth star. Fields 104–105 hold the lamp choice and number of quiet visits. Fields for absent actors return −1. The two historical cameras share a read-only reconstruction. Never move the live cursor to synthesize a side view.

The key uses the earliest first delivery, the longest remaining first round trip, then the longest remaining first wait. Ties favor earlier arrivals. Commands 786–801 attempt a district. Command 766 leaves the lamp with them. Command 767 asks for a window. Kas can decline if interruptions of her shutter outnumber respected requests. The third selected district supplies the lamp site. After 20 independent hours a slowly increasing incentive competes with her other tasks. The success is recorded as a Listen action with a nonzero result. A star-marked lamp remains in the room in all four views.

## A Life of Her Own

Command 752 opts into the independent planner in game/autonomy.inc. Command 753 pauses and resumes. Commands 754–757 set a preference. Command 758 changes the request to come home. Commands 759 and 760 mark the most recent aim once. Each complete hour of eligible absence triggers a decision. Consecutive absence commands are a single spell until an active command closes it.

Dijkstra’s algorithm finds the cheapest approach to each known destination and each doorway at the boundary of her knowledge. Movement costs include a base of 5, predicted wet risk divided by 16, 4 when exhausted, 3 for ladders or 2 for crawls and a possible 5 for standing water. She takes one edge at a time. A task can happen upon arrival. The ranking sums eight integer terms. Each decision records the two leading plans and the actual action.

The wet forecast conditions on circuit and weather. The return forecast groups elapsed hours into 1, 2, 3, 4, 5–8, 9–12, 13–24 and 25 or more. An absence contributes one miss to each earlier interval and one hit to its final interval. Each forecast takes the integer part of 100 × (hits + 1) / (hits + misses + 2). Counts decay by halving at 240 observations. In later intervals this predicts a return within the interval, which can span several hours.

The value function uses TD(0). Form the error from the outcome plus the rounded three-quarter value of the destination, less the old value of the origin. Add a rounded quarter of that error to the origin and clip to [−60, 60]. Halfway values round away from zero. The planner incorporates one quarter of the stored value alongside the learned task reward.

A v11 tape still holds commands. Decoding reconstructs up to 32,768 indexed decisions, subject to the event and command limits. The browser reads 106 fields per decision through episode(i,k). life_frame(i,bearing) replays into a separate world at the event boundary for that decision. Bearings 0–3 are the four corners and 4 is the illustration. This also handles multiple decisions within one command. The history cursor and privacy state restrict access. Fork the day instantiates a second copy of the engine for a trial, which uses additional browser memory.

## The Hours Between

Command 712 starts Hours after the initial shutter opens. Room keys and passages retain their existing numbers. The eighteen sample saves include two short starts and one grown orchard. The browser calls the same C command interpreter as the native build. A timed watch issues up to 24 quarter-hour commands while the page is in view and pauses when a visitor arrives or a pear ripens.

Each service district owns a set of 32 addresses. The weather sequence has 48 readings at 90-minute intervals. The district lags the preceding one by 23 minutes. A repair influences drainage at the current and following address. The engine computes surface wetness, machine shifts, local moths and condensation from the clock and stored settings. Beds update on half-hour boundaries within elapsed time. The visit simulation evaluates a departing guest’s trace at the minute of departure.

The low seven bits of each night object word remain available to the post office. Room 512 + r holds a print, repair flag, six note flags and five high timestamp bits. Room 1024 + r holds the low pan clock or a full-pan marker. Five words from 1536 store visits. The life clocks and counters begin at 1551. Sixteen bed words start at 1570. This layout supports one planted site per circuit. Clearing a bad command rolls these fields back through the existing event journal.

The Rain register and comparison viewer recall the recorded turns, restore the old cursor synchronously and never save a temporary view. The return note compares the earlier and later room readings. The tree book finds planting turns in the command log. A covered interval hides room surfaces, tools and the book. The Hours shutter uses illustration 318. It never exposes a cutaway. Saved files remain accessible to their owners.

## The Deep End

The primary route contains rooms 0–511. The other 1,536 rooms retain their original IDs, edges and ticket storage. In street mode the browser filters walking routes and exits. The native line host exposes both routes. A ticket collected at a street chute changes the same record the underground clerk uses.

### Layer state

Each of the 16 interior rooms owns the service circuit for its district. The local shade, stool position, interior chalk, tracks, requested job and completed job occupy the eight bits of the room's damage byte. The established district chalk bit still drives the map. The owning interior's door byte holds the pressure, relay and steam settings. A pressure change updates the derived water level of the entire branch. The original puzzle water stays authoritative for escape and safety. The Lower Reservoir has an independent drain. Draining the pool wets the Drain Gallery and Sluice and leaves evidence after refilling.

Object word 11 stores the lens, lamp address, four earned memories, minutes of lamp work and save marker. Word 13 holds the pool decision. An impression uses bits 8–18 of the object word at 512 plus the main room ID. Postal bits below it remain independent. Swapping the six settings writes the previous values back into that print. The full journal preserves both states and each lamp move. Entering a dry room from a wet one can leave footprints.

A maintenance route pairs the interior with district address 15. Addresses 01–14 pair with 17–30 and 16 pairs with 31. When the inspection window opens, a passage between 4 and 6 takes priority at those two rooms. Service routes appear as actions on the room and map. Automatic walks use the stable passages.

### Commands and drawing

| Commands | Action |
| --- | --- |
| 662–665 | Look from NE, SE, SW, NW |
| 666–669 | Cycle shade, move stool, toggle chalk, set down or retrieve lamp |
| 670–671 | Print the six settings or exchange them |
| 672–674 | Turn water wheel, switch relay, change steam |
| 675–679 | Street ticket, three dial values, lift home |
| 680–695 | Street mail lifts to districts 01–16 |
| 696–699 | Four illustrated windows at addresses 0 and 4 |
| 700–706 | Bath actions from the shoe to the inspection booth and the two choices |
| 707–710 | Take passage, request or cancel lamp work, reel in lamp, return to Story |

The section renderer projects a common room model through four isometric cameras into a 16-bit depth buffer. The 800 × 480 scratch buffer for depth alone occupies 768,000 bytes. The cutaways use fixtures, foreground geometry and computed one-bit illumination. The two illustrated sets also have independent compositions. Their perspectives and details differ a little between drawings.

The room reader holds a selected address and a comparison endpoint. It calls recall against the same journal, reads the controls and renders the selected place, even when Kas was in a different room. The next sequential recall can advance from the existing reconstruction. Random seeks use a checkpoint every 512 turns. The reader restores its caller's cursor between batches. A closed shutter returns no view.

## The three records

1. The live world holds state for 2,048 rooms, Kasandra and the observer. Signals change local integer values, including trust and intrusion. Her perception of the observer affects the time she takes before reopening the shutter. No camera, microphone, identity, cloud service or trained model is involved.
2. The in-memory event journal records sequence, actor, time, field, old and new values. Failed game actions restore the preceding state. A checkpoint every 512 turns bounds the reconstruction work for distant memories. A preview reconstructs a separate world and blocks actions. The host builds reserve 1,048,576 event slots. A command that would overflow the journal is rolled back like any other failure. Readout 18 gives the slots left and readout 19 counts refused events, so the page can say the journal is full instead of blaming the story. On return the page keeps as much of a long absence as still fits.
3. A portable save stores accepted commands. On load, rules reproduce the event journal and checkpoints. A wrong checksum, illegal move or final hash mismatch rejects the save. Failed replays restore the prior tape and cursor.

The current player reads v2 through v17 saves. It selects the export header from the latest chapter reached in the live game. A history preview leaves that header alone.

| Header | Magic | First action that selects it |
| --- | --- | --- |
| v4 | `0x04394857` | A new game, including the night post |
| v5 | `0x05394857` | Taking the chair in Six Minutes, command 570 |
| v6 | `0x06394857` | Lifting the cup in The Second Address, command 583 |
| v7 | `0x07394857` | Answering the call of The Night Ferry, command 608 |
| v8 | `0x08394857` | Accepting the invitation, command 645 |
| v9 | `0x09394857` | First accepted command in 662–710 |
| v10 | `0x0a394857` | Start Hours with command 712 |
| v11 | `0x0b394857` | Give Kas her own time with command 752 |
| v12 | `0x0c394857` | Wind the tin mouse with command 761 |
| v13 | `0x0d394857` | Open The Watershed with command 802 after Hours |
| v14 | `0x0e394857` | Start The Night Rounds with command 806 after The Watershed |
| v15 | `0x0f394857` | First House Key action or move whose result needs the revised clock or privacy rules |
| v16 | `0x10394857` | Opening The Inner Life with command 880 during active rounds |
| v17 | `0x11394857` | Opening the optional four-year calendar with command 890 |

The tape is little-endian. It holds a 32-bit magic value, 32-bit count field, 32-bit final state hash, that many 16-bit commands and a trailing CRC32 of the preceding bytes. The maximum is 20,000 turns or 40,016 bytes. A checksum detects accidental damage. It provides no authentication. Change the tape version or write a migration when changing the meaning of commands, layout IDs or rules.

In v15 through v17 the low 16 bits hold the number of turns and the high 16 bits count the initial commands to replay under the earlier rules. Earlier versions have an ordinary 32-bit turn count. A loaded old story can continue under the revised rules without rewriting its original events. A prefix longer than the tape, a House Key action in that prefix, or a v15 replay with no upgrade is invalid.

The design essay behind these records is [THE-WORLD-THAT-REMEMBERS-HER.md](THE-WORLD-THAT-REMEMBERS-HER.md). Its appendix maps each of its ideas to the code and says how much of it was built.

## Chapter gates

allowed() in game/game.c is the only gate. play() calls it before every command, and the browser asks it before it offers a button. It refuses everything while History shows an earlier turn, during a memory preview and once the tape holds 20,000 turns (TURN_CAP). Every chapter shares the 1,048,576-event journal (WH_HISTORY_CAP, set in the Makefile). wh_set() refuses the event that would overflow it and play() rolls the whole turn back. While the shutter is down (CLOSED) only WAIT and time away pass. At the shutter choice, at the Warm Wall with RETURNING and no HOME, only GIVE (532) and WATCH (533) pass. latch_hour() sets HOME when Kas first reopens the shutter. Nothing clears HOME, and GIVE and WATCH need RETURNING without HOME, so CLOSED never comes back. During a Second Cup private pause (drawn_shutter()) only WAIT and the visit commands pass.

pack() picks the export header from the live state. The highest header whose chapter has begun wins. The Header column gives the first accepted command that selects it. chapters() in tests/lategates.c plays every row from a new game or a sample save. It fails if a gate moves or if a row stops naming its gate, opening command and header.

| Chapter | Opens in play | Gate | Header | Hard limits |
| --- | --- | --- | --- | --- |
| Night Bell | A new game. Time away, commands 1025–45664, is open from the first turn. It is refused only at her 02:14 question (Warm Wall, dry floor, after Rest, no SAW, KEPT or HOME, 02:14–03:59) and at the shutter choice. Time away drives bell work. After 480 minutes three knocks (522) answer the bell | The time-away branch of allowed() and night_question(). Bell work in away_base(), the answer in knock() | None. A new game writes v4 | 44,640 minutes per absence. Bell work stops at 480 minutes |
| Night Post | HOME. Until then path() refuses every room from 16 up. A ticket (544) needs a stamped deck site whose ticket is still in its clip | night_allowed(), path() | None. Commands 544–569 keep v4. A street desk action (675–695, compact_allowed()) selects v9 | Shared limits only |
| Six Minutes | HOME, shutter open, Kas at the Warm Wall. The chair (570) needs beat 0 | six_allowed() | 570 selects v5 | Shared limits only |
| The Second Address | Six Minutes finished (beat 12), HOME, shutter open. The cup (583) at the Warm Wall at address stage 0 | address_allowed() | 583 selects v6 | Shared limits only |
| The Night Ferry | The letter opened (607), address stage 12 or more, HOME, shutter open. The call (608) at the Warm Wall at voyage 0 | ferry_allowed() | 608 selects v7 | Shared limits only |
| The Fourth Place | HOME and voyage 11 or more, after either ferry ending. The invitation (645) with nobody seated, at the Warm Wall, or aboard at voyage 12 or more. A tape replayed under the earlier rules accepts it in any room | table_allowed() | 645 selects v8 | Shared limits only |
| The Deep End | Kas off the night decks, below room 512. No HOME is needed for the cameras 662–665 (a different one each time), the controls 666–674, the windows 696–699 at rooms 0 and 4, lamp work where the lamp stands (708) or the return to Story (710). The bath (700–706 at room 4, 700 only after window 699), passages (707) and reeling in the lamp from another room (709) need HOME | layer_allowed() | 662, or the first accepted command in 662–710, selects v9 | Shared limits only |
| The Hours Between | HOME, shutter open, Hours not started, Kas off the night decks | hours_allowed() | 712 selects v10 | Shared limits only |
| A Life of Her Own | Hours started, HOME, shutter open, no private pause, Kas off the night decks, her own time not yet on. free_hours() also wants her not aboard, no repair job waiting (730 sets one, 731 clears it), and at the Warm Wall not Six Minutes beat 2 or 9, the table at sitting 9 before quiet 3, or a Second Cup request | mind_allowed(), free_hours() | 752 selects v11 | 32,768 decisions (LIFE_CAP). one_hour() stops writing at the cap. Time still passes and her book says it is full |
| The Tin Mouse | Her own time on and not paused (753 pauses), the mouse not yet wound, fewer than 32,768 decisions, and free_hours() | tin_allowed(), reached through mind_allowed() | 761 selects v12 | 32,768 decisions. At the cap 761, 762–765 and 770–785 refuse. The cut actions 766, 767 and 786–801 stay open |
| The Watershed | Hours started, HOME, shutter open, no private pause, survey not yet open. Any room, the night decks included. Neither A Life of Her Own nor the Tin Mouse is needed | hydro_allowed() | 802 selects v13 | Shared limits only |
| The Night Rounds | The survey on and visible (shutter open, no private pause), rounds not started, Kas not aboard, no repair job. No room check | round_allowed() | 806 selects v14 | 24,576 stops (NR_MAX). At the cap 807–817 and the map pins refuse. The last stop takes Kas off duty |
| The House Key | HOME, shutter open, no private pause, Kas at the Warm Wall, the workshop not yet found. Hours are not needed | hk_allowed() | 840 selects v15. So does any move that needs the revised rules | Shared limits only |
| The Inner Life | Rounds visible and on duty. round_free() also wants her not aboard, no repair job and no private beat at the Warm Wall. The project not started, fewer than 24,576 stops, The Long Years not begun | il_allowed(), round_free() | 880 selects v16 | 24,576 stops. At the cap 880 refuses and The Long Years opens instead |
| The Long Years | Rounds visible, the calendar not begun, Kas not aboard, no repair job, and either her decision in The Inner Life (IL_END) or 24,576 stops. Rounds may be off duty | yr_allowed() | 890 selects v17 | 5,844 watches (Y_MAX). At the cap the walks 807–817, 892–895 and the map pins refuse. Earned cards 896–911 can still be marked. The last watch takes Kas off duty |

The caps are tested at full size elsewhere. tests/layers.c and tests/story.c fill 20,000 turns. tests/years.c runs 24,576 stops and 5,844 watches, and a build with a 16,000-event journal checks the rollback.

## The Inner Life

Command 880 starts the project. Commands 881 through 883 send one to three taps and 884 declines the open test. Existing rounds and away commands continue to supply time. A v16 tape must include the launch outside the legacy prefix. The room hash retains the exact earlier byte lanes and appends the survey and patina lane only when used. Per-room storage grows by eight bytes. There is no extra save payload.

In game/inner.inc the high 24 bits of object words 1988 through 2017 store the start, studio, active plan, evidence, deadline, verdict and rolling fixture locations. Six five-word material records use 2018 through 2047. The old low postal bits are retained. Field 400 addresses the origin, 401 the current physical place, 402 custody, 403 and 404 the pickup and installation stops. Condition and sentimental value are derived from the find and journey. The model stage counts installed finds. No item can be installed remotely.

Each quarter hour, a visited room records ten bits of measured water, seven of sticking and eight of familiarity. Confidence is 100H/(H+t) with whole hours t since observation and H = 15 + 4 min(visits,15). The estimate mixes the old measurement with a floor and exposure prior. Her route search uses that estimate, remembered sticking, affection and recent repairs. Each edge retains a strictly positive cost. The cat still uses its own water observations. Kas’s route estimates can be wrong. Her ordinary maintenance scoring continues to use some actual room properties. Her geographic knowledge is partial.

A material response combines samples at 0, 15, 60, 240 and 720 minutes with a wet upstream joint and retained moisture. Its stain carries 7 bits of residual moisture, 9 bits of wear in fifths of a point and a 15-bit footfall index. At most two rooms acquire persistent stains per step. A coprime sweep touches all addresses in 4,096 steps. Braces and the movable drain mitigate damage. A sticky door raises route cost and leaves all original paths intact. The older Watershed still computes water itself.

Project bids yield to a pin, returning home and severe fatigue. Kas first chooses a workroom from home, her present location and previously visited rooms. The choice uses shelter, learned preference, bedding and water. Six pieces are found on distinct trips and individually carried to the table. The model is symbolic. Its skyline is seeded by the studio rather than a literal scale reproduction of all rooms. After the main decision she moves a drain, a shelf and a cord to new sites and repeats experiments.

Four integer belief weights sum to 10,000. For each reply, mix 98 percent of each weight with 2 percent uniform belief, multiply by the row of likelihoods in il_answer and normalize. A match on photographs is stronger evidence for a continuing witness than an echoed rhythm. The active test expires after 64 rounds. Kas goes to room 7 to decide. Two or more matches and at least 3,000 points of witness weight retain a hinge. Otherwise she bolts the door. This changes the composition, letter and fixtures. It preserves her world and the ordinary walking graph.

The additional round_step fields 32 through 39 contain work type, piece, stage, old water, present sticking, old sticking, estimated water and flags for surprise, timeout and question. They are unavailable before the project. The same round checkpoints supply inner_frame, real photographic clues, replays of object finds and the historical map. Normal history is read-only. In browser/inner.js the letter is assembled from the earliest pickup, selected workroom, decision time and outcome. Separate photographs of the same room are rendered at their respective stop.

Run node tests/inner_ink.js after make html. The same files can reproduce the journal reel with node tools/inner_reel.js when Playwright, Chromium and ImageMagick are installed.

## The House Key

The workshop uses the existing life storage at indices 1980 through 1987. The first word encodes phase × 625 + wax + 5 × brass + 25 × file + 125 × glass. A digit is a bench 0–3 or the roll 4. At most two digits can be 4. Next come the opening turn, four last-change turns, a landing bit mask and a trip count. The first six phases encode three wax conditions crossed with two brass conditions. Phases 6 through 8 are traced, cut and fitted. Fitted brass has address zero and cannot be packed.

Command 840 discovers the lock. Commands 841–844 pack, 845–848 put down and 849–854 perform the six jobs. The exported pure function key_try checks the part transitions. The live interpreter also checks room, shutter, history and availability. Command 855 returns from a landing and 856–871 call the lift from home. In the browser planner only, 872–875 mean walking to a bench. Each walk becomes normal journaled door crossings. These planner labels are never stored as commands.

The search in browser/key_plan.js builds four shortest-path trees. It explores reachable bench arrangements, then processes predecessor lists by increasing integer cost from every fitted terminal. It costs one to handle an object or work at a bench. Travel uses the exact door distance between benches. A different room can enter at any of the four benches. The browser uses the least sum of entry cost and cost to finish. This is a recommendation, and the live engine rechecks each step. The separate implementation in tests/key_plan.js checks transition agreement and the distance recurrence. See tests/progression.js for the two earlier puzzle graphs.

## Story text and history

When a walk or camera move has no special line, the browser reads the observation in the atlas. The terminal host gets the same observations through a separate generated header, build/captions.h. The WebAssembly build does not carry a second copy. Run `node tests/prose.js` after building the player to check caption lengths, exact duplication, key story variants and the letter counter.

Readout 24 accepts a turn index. It uses the journal to identify newly set object bits in the destination room during that turn. The browser uses this to recognise a pipe tag and a delivered letter in History even when the sentence changes. Portable saves replay commands and reconstruct the new text. The false exit reads the inspected switches, Ten’s private interval reads the glass history, and the end scene checks the earlier key decision.

## The Fourth Place

The supper scene uses the first view of room zero after a completed ferry trip. The invitation can bring Kas home from any pier. The ferry remains tied up at its previous address. Navigation remains open. The first bridge crossed determines who sits at the upper left. The reply in Six Minutes determines which way round the rest sit.

| Commands | Purpose |
| --- | --- |
| 645–648 | Invitation, plank, glass, settings. Use 648 again after each successful placement. |
| 649–652 | Select one of four objects in story order |
| 653–656 | Offer the object to a seat in reading order. A miss keeps the object. |
| 657 | Pull up the chair. Repeat to face Kas at the glass. |
| 658 or 659 | Answer once or ask for quiet. Quiet requires three minutes of absence at home. |
| 660–661 | Hear her reply, then return to the room |
| 521 | At home on view zero after supper, two knocks advance a seven-visit cycle |

Room 10 holds an object word. Bits 0–3 record the scene, 4–6 the object in hand, 7–10 the owners served, 11–12 the quiet minutes and 13–15 the return visit. Readouts 81 to 87 return stage, object, mask, seat owner by index, picture, minutes and visit. The state and camera replay through the ordinary journal. Pointer timing never enters a save. The completed reply is a single command.

The browser selects previous events through the active turn and lazily reconstructs their frames. Each reconstruction restores the original cursor and framebuffer. A page can link to an earlier scene. The downloadable book contains indexed PNG pictures, selected words, the player’s annotations and print CSS. It carries no script or command tape. Notes stay in the local autosave separately from the v8 tape and get cleared on starting or loading a playthrough. A shut glass blocks the reader.

The Long Way starts with the full tour and advances the Night Bell to its answer. The build reads the new slip from the simulator and matches departure to the solo ferry’s tide. Each command goes through the same validator as a live playthrough. The short and long saves are separate. The reading edition uses the extension generated by `tools/long_way.js`.

## The Night Ferry

Kas can answer the call at the Warm Wall after reading the letter from The Second Address. Her choice about the key determines where she boards. With one key she starts alone at Chalk Quay, pier 01. With a spare she starts with Eight at Copper Roofs, pier 16. The original decision, the first bridge Kas crossed and her response during Six Minutes also determine which of eight cabins belonged to Ten. Revisiting a pier cannot change the answer.

The ferry connects site 24 in each of the 16 districts. Pier `p` is room ID `39 + 31 * (p - 1)`, so landing at 04 reaches the same R04-24 that Kas can visit on foot. The two routes share the room's chalk, camera and visit history. A separate bit records whether the ferry has called there. The 2,048 room IDs and 5,651 viewpoints stay fixed.

### Navigation and the passenger register

`game/ferry.inc` numbers the chart from 01 at the upper left to 16 at the lower right. Each of the 24 two-way channels between adjacent piers opens at high tide, at low tide or at both. The tide is `(minute / 15) & 1`, with 0 for low. The engine checks a channel at departure. A crossing takes 15 minutes, so a channel can close for the return trip. Waiting spends only the time left to the next change. Neither the chart nor the renderer advances the clock.

| Commands | Effect |
| --- | --- |
| 608–612 | Answer the call, find the fare, reach the pier, take the wheel and cast off |
| 613–628 | Sail to pier 01–16 using command `612 + destination` |
| 629 | Wait for the tide to turn |
| 630 | Listen in the detail view of an unheard signal |
| 631 | Open the register at Terminal Nine, pier 08, after collecting all three signals |
| 632–639 | Try cabin 1–8. Each wrong choice stays marked and cannot be chosen again. |
| 640–644 | Welcome Ten, punch the ticket or grant privacy, finish the voyage and sail again |

Kas can collect the signals in any order. The horn at Whisper Vault (04) identifies the deck. The gate at Weir Gardens (11) identifies the side. The bell at Bell Foundry (15) identifies the end of the ship. Each signal adds its own pair of words to the notebook. Unheard clues stay blank even in a preview of an earlier turn.

The privacy route counts up to ten minutes of absence while Kas is aboard at stage 10. Multiple absences add together. A longer absence advances the world by the whole interval and leaves the decision to finish with the player. Kas does no automatic scouting while aboard. The two endings occupy stages 11 and 12. Sailing again enters stage 13 or 14 and keeps the chart, signals and tide rules available for exploration.

### Journal storage and readouts

The object word of room ID 1 holds stage in bits 0–3, pier in 4–8, heard signals in 9–11, wrong cabins in 12–19 and privacy minutes in 20–23. Room ID 5 holds the landing mask with bit `p - 1` for pier `p`. The chart in `game/tidechart.c` and the directory in `game/berths.c` both read the world at the selected turn. Replaying before a signal or a wrong guess removes that mark from the display.

| `readout` number | Meaning |
| --- | --- |
| 67–69 | Stage, ferry pier and visited landing mask |
| 70–71 | Tide and heard signals, with bits 0, 1 and 2 for horn, weir and bell |
| 72 | Cabin facts filtered by the heard mask. Bits 2, 1 and 0 represent deck, side and end. Read 71 to distinguish an unheard clue from a known zero. |
| 73–75 | Wrong cabin mask, current plate index or −1, and privacy minutes |
| 76 | Minutes to the next tide change, from 1 to 15 |
| 77 | Pass `100 * from + to` as the second argument. A result of −1 means no channel, 0 means closed and 1 means open. |
| 78–80 | Room ID of the ferry, pier at Kas's location and signal bit at the ferry |

## The Second Address

Commands 583 through 607 begin with the saucer and end with reading the letter. The first accepted saucer action selects v6 (magic 0x06394857). Older headers reject new commands. All stages are part of the same 20,000-turn replayable journal. To preserve the room graph the chapter uses camera zero of room B5-02. Each wing's four states are arrival, removal, installation and operation. A tool leaves the coat only when its receiving machine is fitted. No irreversible action is triggered by the clock.

In game/address.inc, object word 4 stores stage, active bridge, three separate bit masks, progress on the clock and the sealed envelope. Word 9 stores one decimal digit per first crossing. The last digit is the first bell. The first digit selects the destination for the envelope. Readouts 57 to 66 expose stage, location, items taken, installations, route, correct chimes, current art index, running machines, letter location and collection. Dynamic mode 8 in game/bridges.c redraws the concourse from the selected turn. The map clock starts at 02:14 and loses fifteen minutes per correct bell. The story clock continues forward. The map stays readable without sound. One-Key.whs and Two-Keys.whs store alternate paths for Panel Press. The game reads the same events in the browser and native terminal.

## Six Minutes

Commands 570–582 cover Six Minutes. The chair is available in the Warm Wall once Kas has opened the shutter. In game/six.inc the object word in inner room 12 holds stage, rhythm progress, privacy minutes, reply and rhythm permutation. Readouts 51–56 give these in that order except that the rhythm code precedes privacy minutes and the last value is the bench image. The puzzle order is fixed when the chapter starts. It depends on the number of visits, letters and day. Replaying a move cannot reroll it.

Only an absence spent at the Warm Wall moves the private clock at stages 2 and 9. A long absence is divided at the moment the sixth minute elapses. This records the correct time without spending the minutes twice. The ordinary bell work clock keeps running. While the chair needs attention Kas stays at the bench for these visits. Any outstanding decisions remain with the player. Visit events 8 and 9 describe the paper and the quiet reply. Off the clock uses four six-hour periods on the second home view after at least fifteen cumulative minutes away. The first view records the new story.

On suitable dark corners a later visit adds a small rendering from game/return.inc. Previous visits and up to two whole days away control its age. No new commands or state fields are needed for the motif. Compare pulls two historical frames and restores the original cursor synchronously.

## Away time

The browser keeps one local record under `wh.tape.v17.0` containing the tape, wall-clock anchor, remainder below a minute and the clock switch. It can read the old v16, v15, v14, v13, v12, v11, v10, v9, v8, v7, v6, v5, v3 or v2 slot when the origin matches. On page hide it saves the anchor. A visible 30-second heartbeat gives a fallback when a mobile process vanishes. On return it converts elapsed time to a single deterministic action, bounded to 44,640 minutes. A clock moving backward creates no action. Returning twice consumes the same time only once. The native terminal passes durations explicitly.

Tabs of one profile share the record. Each record also carries the word book margins, a random name, and the names of the 15 records it grew from, each with a hash of its story (tape, margins and the two settings). A storage event only says that the record changed; the tab then reads what storage holds. Two tabs can save within the same few milliseconds, each before it hears of the other, and either write can land last. The newest record both grew from decides. A tab whose story hasn't moved since then takes the other story. A tab whose story moved on while the other only kept time writes its own story back. When both stories moved on, automatic writes stop until the player chooses which story to keep. A tab that shares no recent record, after a long sleep or beside an older edition, follows only a story that carries on every turn and margin it holds. `tests/tabs.js` plays each crossing in both orders and races real writes.

An absence is 1024 plus a positive minute count, up to command 45664. A legacy v3 tape uses magic 0x03394857 and can carry these absences. A v2 tape uses 0x02394857 and carries only original commands. Imports reproduce the original 512-room state hash. New journal writes cover the whole expanded state and use the appropriate header through v17. The wall-clock anchor lives outside the tape. Replay never reads the machine clock.

The object words at room IDs 8, 3, 15 and 2 store total away minutes, work minutes, fractional shutter hour and scouting progress respectively. Reserve those words when extending these rooms. Five construction milestones occur after 15, 60, 180, 360 and 480 minutes of work. They move Kas within the shelter or let her work locally elsewhere. The closed shutter uses 60 or 120 minutes before work resumes. Time behind it is private. An unanswered question freezes the away clock.

After the reply, an absence crossing a two-hour threshold can reveal one unvisited neighboring room by a permitted two-way route. Kas avoids floodwater, the final exit and the Warm Wall during these scouting trips. She cannot grant herself a story key. The browser reconstructs the itinerary from journal events. Bell detail views are illustrations of completed steps using the current surroundings. Use the main history for exact world states at the end of each turn.

## The post and the door

Commands 544 through 569 cover ticket collection, dialing, signs, visitors, mail lifts and the last envelope. Travel to an address from 512 through 2047 is a separate command beginning at 46080. A walking shortcut always issues one legal command per passage. The mail lift is a single 12-minute action that becomes available only after that office has issued its letter.

Each ticket uses bit 2 of its room's object word. Bit 3 at Dispatch records delivery and bits 4 and 5 store progress on the three-digit dial. Room six stores two bits for the current sign, two for the latest visitor outcome and bit 4 for the last envelope. No ticket can be taken twice. The journal can reproduce every change. Autonomous scouting from the old street entrances stays above ground to preserve the itinerary of pre-expansion saves.

## Drawing the world

`assets/ink.pak` holds 345 one-bit source illustrations of 48,000 bytes each, or 16,560,000 bytes in total. The line order of `assets/plates.txt` matches the zero-based plate numbers. The original drawings retain IDs 000–228. The ferry adds 12 story drawings at 229–240 and a wide and detail view for each pier at 241–272. Supper and the home visits add drawings 273–288. The bath uses 289–300 and Warm Wall uses 301–312. The Second Cup uses 313–320 and Salt Orchard uses 321–328. A Life of Her Own uses 329–336. The Tin Mouse uses 337–344. Run `node tools/plates.js check` to verify the count, size, content and distinctness of the masters.

`game/render.c` uses the shared raster primitives in `legacy-core/core/` to draw into an 800 × 480 framebuffer. A byte holds eight pixels, most significant first. One means dark ink. The warm paper tint belongs to the viewer. The 416 × 240 preview samples the light values of cutaways or the existing dots of static images. It uses eight black columns per side. Its buffer holds 12,480 bytes. Check small lettering on actual glass before adopting this layout.

The same renderer supplies scenes and diagrams for live play, history and Panel Press. The original shutter blanks every mode. The later shutter shows the same covered panel in every mode. The ferry's wide view adds an address and, once Kas reaches the ferry, a gauge tied to the chart's tide. The inspection view leaves out the gauge.

| Mode | Panel |
| --- | --- |
| 0–4 | Scene, local map, coat, transcript and district survey |
| 5–7 | Night Bell, inside the lock and postal map |
| 8 | Four bridges, available from Second Address stage 4 |
| 9 | Tide chart, available from ferry stage 3 |
| 10–15 | Night Bell stages already reached |
| 16 | Cabin directory, available from ferry stage 5. At stage 6 the directory is also the wide scene aboard the ferry. |
| 17 | The table from supper stage 4. During placement it is also the wide scene at home. |
| 30–33 | Current room in cutaway from four corners |
| 34–37 | Four illustrated views of Warm Wall or Lower Reservoir |
| 100–147 | Deck entrance prints for the illustrated dictionary |
| 200–512 | Original drawings with mode `200 + plate` |

## Inspect the panel bank

`tools/bank.js` plays legal routes, renders both sizes and indexes equal images only once. The live game draws each frame on demand. A panel bank lets a future device player test indexed reads from storage. Generate either edition from the project root using an unused output directory. The build creates that directory.

| Command | Output | Viewpoints | Records | Distinct rasters | Image bytes | Index bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `make compact-bank` | `build/panel-256/` | 2,579 | 4,399 | 8,390 | 253,713,600 | 2,200,066 |
| `make bank` | `build/panel-bank/` | 5,651 | 8,583 | 16,752 | 506,580,480 | 4,381,418 |

Each entry in `frames.json` carries a room, view, turn, mode, state label and two byte ranges into `frames.bin`. Each range has an offset from byte zero, length and SHA-256. The `save` field selects the matching tape, with `tour.whs` as the default. Keep the index, binary and tapes from one edition together. The compact tour takes one principal view per night room. Its turn numbers differ from the full tour.

Both editions cover all 2,048 addresses. Winding-Key.whs adds 12 Compact and 46 Full samples. Her-Path.whs adds 35 Compact and 409 Full samples. Each set includes 64 Hours captures. Compact adds 61 Deep End captures and Full adds 429. The new cutaway gallery renders all four corners on demand. Each includes the two Six Minutes replies, both key decisions and 121 records of The Night Ferry and 61 of The Fourth Place. The 45 records on `Pilot.whs` begin the voyage at Copper Roofs. The 76 on `Supper.whs` visit every pier from Chalk Quay. Across the two routes each edition includes 34 tide charts and 10 dedicated cabin panels. The record sets sample particular histories. The renderer composes other combinations of clues, chalk, visits and time during play.

To inspect the opening chart at Copper Roofs in the full bank, run `python3 tools/read_frame.py 7425 chart.pbm --bank build/panel-bank`. The compact equivalent uses record 4017 and `--bank build/panel-256`. Add `--small` for 416 × 240. The program verifies the chosen range before writing. Run `python3 tools/read_frame.py --verify --bank build/panel-bank` to check the entire binary and both sizes of every record.

## Device boundary

The released WebAssembly build starts with 74,055,680 bytes of linear memory. The live, historical and rollback worlds, all events, art, checkpoints and a framebuffer are held in memory. The browser also uses memory for the UI. A device port needs paged journals, bounded buffers, streaming artwork, a verified display and a measured power model. A nominal flash capacity alone cannot answer whether that port fits. The old Berths simulator remains a separate place to study clock and energy behavior.
