# The Watching Hole · The Hours Between

## A first evening with Kas

One cup is drying upside down. The other has a chip in the rim. Before you touch anything, decide which one you think is yours.

Open **The-Watching-Hole.html** in a desktop browser with WebAssembly enabled. You can play offline. If you have a story in progress, choose **Saves → Export save** first. The browser keeps one local playthrough when storage is available. Starting a chapter replaces it. Keep any lines you wrote yourself with **Our story → Save book**. Those lines live outside the .whs file.

There are two ways into this part of the house.

- **Saves → Hours · The Second Cup → Continue** puts you at the Warm Wall before a visit.
- **Saves → Hours · Salt Orchard → Continue** takes you straight to the folded paper under the bowl.

Both starts give you the same house. You can grow a pear and bring it home for tea in one playthrough. To carry on from your own save, finish the first shutter decision and let Kas open it herself. Choose **Start The Hours Between** at the Warm Wall, or **Hours** in the row of room views. Earlier saves keep their old routines until you start Hours.

## The Second Cup

For a first visit, choose **Wait for Eight**. If you’d like to see her coming, try two **15 min** steps first. Open **Weather dial** and look at the Listening Door if Kas knows it. Eight takes the long way up.

1. Choose **Let Eight in**, then **Sit together**. On a first visit with tea and no fruit, look for a wet handprint.
2. Choose **Compare the two handprints**. Kas asks for a few minutes to herself.
3. Choose **Give Kas the room**. The little light in the shutter is all you get to see. Use **Wait for Kas** to meet her at the moment she opens it. A knock brings the second catch down and makes the wait longer.
4. When you see her eye, try **Two taps**. Look at the cups again. Choose **Return the cup** when you’re ready.

Try the same greeting twice. On your next visit, listen to what Eight says about it. Kas can learn one, two or three taps, or a palm held quietly to the glass. If you change an established greeting she remembers the old one long enough to try them both.

You can miss a visit. Eight waits twelve game minutes at the door. If Kas is away, look for a button outside when you come home. **What Eight left** keeps eight different traces. The last one adds a line to the drawer. You can find them all even if you never plant a pear.

## Grow something to share

From the Warm Wall, walk through **Drain Gallery → Lower Reservoir → Salt Orchard 01**. Choose **Hours** if you’re looking at the bath or a cutaway.

1. **Open the folded paper** and **Plant a pip here**. Set out the enamel pan. There’s a button in the bottom so Kas can tell when she has enough water.
2. If the stone is wet, **Catch the run-off**. Otherwise, six quarter hours will cover the button even in clear weather. Feed the cotton wick through the tap.
3. Light the little bulb if offered, or leave the tin lamp here. Try **6 hours** and check the growth marks. If the leaves stall, read the hint. Steam can scorch them and a soaked trough can stop growth. Try **Cool and drain this branch** or mend the drain. The wick stays in place.
4. **Follow the white moth** when the option appears. You can also leave the light on through dusk or night once the sapling is big enough. A full growth bar still needs pollen.
5. **Pick the pear** and **Take a pear home**. When Eight is at the door or sitting over tea, choose **Share a pear with Eight**. Later, unfold the twist of paper she leaves.

Pruning starts another crop on the same wick. After the first harvest, you can plant in the other fifteen circuits. Each circuit has room for one tree. Choose a place you’ll enjoy coming back to.

### Find the last tree

**Kas’s orchard** remembers the turn when you planted each tree. Choose a tree, compare it with planting day or take the walk. The sixteenth planting adds a page to **Our story**. Try bringing every tree to fruit at the same time.

To see a fully grown example, export your game and load **extras/panel-bank/Sixteen-Trees.whs** through Saves. Open **Sixteen Trees**. Compare the first and last trees with their planting days. Open **Our story** and look for **Which one?**

## Give Kas the spanner

At a familiar address choose **Leave a job**. Walk a room or two away along an open passage, return to **Hours** and choose **Leave for 1h**. Check the last repair and open **Field notes**. Kas can pack a joint, put a pan under it, write down what she found and come back.

The difference between **1 hour** and **Leave for 1h** matters here. The first passes time together. The second gives Kas time alone for work. A marked job needs at least an hour away. Allow half an hour for the work plus seven minutes for each passage she walks in either direction. Short breaks add up toward preparation. She still needs enough time to complete the walk in one trip. She needs a familiar route open both ways.

With **Let Kas choose her rounds**, a break of at least ninety minutes gives her one job of her own if you haven’t marked one. She favours damp rooms and loose joints nearby. She can stay where she is if there’s nowhere suitable to go.

Try **Take a note** in the same room before and after a repair. Each address can hold observations about water, moths, minerals, machinery, quiet and growth. The strongest sign gets the page. A tree can keep her attention for a long time.

## Watch the same place change

**Watch a shift** plays up to six hours in saved quarter-hour steps. It stops for a change in the visit at home or for ripe fruit. You can interrupt it with a click or key. For a long jump, **6 hours** takes a single turn.

After coming back, choose an address under **While you were away** to see a split view of the changes. When you return to a familiar room, **Since your last visit** compares it to the last time you stood there. The comparison only appears when the room has had time to change.

Open **Weather dial**. Select **Rain**, **Works**, **Pans** or **Roots**, then choose a circuit and an address. The inlet reports rain even where Kas has never been. Room details appear as she learns the building. Turn the cutaway, move the slider back a few turns, then choose **Replay rain**. A private turn stays covered. At the latest turn, **Mark route** sets a destination for your next walk.

**Compare** lets you hold one room at the same angle and slide between two moments. Try a pan you set down before walking away. **History** lets you read the house as it was on a recorded turn. Choose **Live** to return to the present. Reading the past leaves your decisions intact.

## Inside the clock

For makers, a useful first experiment is to trace one drop of rain.

- In **game/climate.inc**, a repeating three-day weather pattern advances every ninety minutes. Each circuit hears it twenty-three minutes after the previous one. The water supply, heat, floor and repairs determine how wet the stone gets. Mending one joint can dry the next address along the line.
- In **game/game.c**, a command advances the shared clock. **game/hours.inc** schedules repairs and round trips. Pans count five-minute intervals. Growth checks half-hour boundaries even during a long absence. **game/visits.inc** keeps the guest, the greeting and the latch on that same clock.
- **game/living_ink.inc** draws changes in the room’s own coordinates so a patch of wet stone stays beside its drain as you turn. **browser/weather.js** reads the recorded turns to show what happened elsewhere.

The sixteen circuits cover 512 main rooms. Each joins one interior to 31 district addresses. The older 1,536 rooms under **Post → Open the deep routes** remain available outside this system. Sixteen new illustrations cover moments at the Warm Wall and Salt Orchard. The four cutaway angles use shared geometry and the room’s current state. Individual drops, moths and repairs can change between illustrated moments.

The browser records up to 20,000 turns. With **Bell → Count real time away** enabled, returning after hiding or closing the page can add up to 31 days in a single turn. Important decisions can hold the clock. An imported save starts counting away time when you load it. The game reconstructs events on return, so a week away leaves one recorded arrival, with no minute-by-minute film to rewind.

This edition runs in the browser. The light, water and power belong to the simulation. The sealed solar device still needs physical tests for its display, battery life and storage.
