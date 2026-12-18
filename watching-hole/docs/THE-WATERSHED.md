# The Watching Hole · The Watershed

A test tank stands over Chalk Quay. Open the wide valve at eleven. At a quarter past, water is pushing through the post office. At half past, the valve stair is ankle deep. The woman in the room below still has fifteen minutes to get her blankets off the floor.

## See it happen

Export your current save if you want to keep it. Choose **Saves → Water in the post → Continue**. The sample replaces the current playthrough and opens at N01-33, Quay Valve Stair.

1. The gauge reads 239 mm. Turn the room using the four compass buttons, or tap the drawing. Find the high mark on the corner post.
2. Choose **First survey**. Slide the divider between the two drawings. The left side shows this room at 10:50, before the release. The right side shows it at 11:30. The furnishings occupy the same places. The water has hidden most of the floor.
3. Choose **Reset**, then **Follow 15 min**. You are now looking at N01-65 in Lodgings. Kas is still at the Warm Wall. **Find Kas** takes the viewer back to her.
4. Look back upstairs with **City atlas** or **Walk a route**. At N01-33 advance an hour. Compare the new water level with the high mark. A fresh storm can arrive before the room has dried.
5. Use **Listen** to play a brief sound made from the direction and distance of the nearest machine, the floor finish and the water reading. This enables sound. The speaker control on the main game mutes it again.

Only the sample shortcut opens the instrument straight away. Loading its .whs file also works. Use **City atlas** to look up N01-33 after importing.

## Carry on from an earlier playthrough

Start Hours after Kas has claimed the Warm Wall. Choose **Unfold the survey · The Watershed** in Room or Map. The new rules apply from that turn. Keep a separate export if you plan to return to an older edition. Old turns retain the original rules and recordings.

**Saves → The Watershed → Continue** starts at the bench with Hours, independent decisions and the tin mouse already enabled. The test tank is full. Neither shortcut requires replaying the early story.

## Learn the streets

**City atlas** shows 512 addresses on each of four levels. A district has its own street landing and three linked lower landings. There are 48 vertical connections. The 16 main rooms sit at the heads of the districts. The selection stays on the same address when you change fields.

- **Water now**, **Water in 1 h** and **Water in 3 h** share the engine with the room gauge. Forecasts assume no new release.
- **Stops** counts physical arrivals. Reading a map, opening a door in the survey or changing camera does not give Kas a visit.
- **Elevation** shows the fall towards the sea. Contours interpolate the measured positions. Close dots on different floors can be a long walk apart.
- **Drainage** follows the downhill chain and its tributaries. Try a room with a large upstream area, then inspect the headwater.
- **Save four-floor print** makes a PNG of the selected map field with a depth section beneath the four plans.

In **Inspect room**, choose an adjoining room to look through a wall. The camera keeps its bearing as you move the viewer. Recorded scenes, the lock and the original story controls remain in Room. The shutter still takes precedence.

## Three ways to the workshop

Open **Routes** at the fresh Watershed start. The default trip leads from the Warm Wall to A4-01, Lens Workshop. All three figures include the two endpoints when measuring water.

| Choice | Distance | Deepest crossing | Climb |
| --- | ---: | ---: | ---: |
| Shortest | 818.6 m | 113 mm | 0.81 m |
| Least effort | 865.1 m | 26 mm | 2.21 m |
| Least water | 1,081.2 m | 3 mm | 1.35 m |

The long route keeps your feet almost dry. It costs another 262.6 metres. Touch the elevation profile to locate a deep crossing, then look inside that room. Select **Walk one passage** to take a legal step from Kas’s current position. The game updates the route with conditions at the new time. These are distances through the modelled city. Each normal walking turn still takes seven game minutes, including time spent inspecting the passage.

A bridge in the route list is a passage whose removal would disconnect part of the walking map. Some of these are ladders and some are ordinary doors. The ferry and mail lifts have separate story rules.

## Run an experiment

Choose any room and open its **Fast** or **Slow** valve. Both send 38,400 litres. The first runs for 60 minutes at 640 L/min. The second runs for 120 minutes at 320 L/min. The release starts on a quarter-hour boundary and can advance the clock by up to fourteen minutes to get there. The experiment changes the same save that Kas lives in.

Water travels one drain per quarter hour. Choose **Follow 15 min** to ride the leading edge, or stay put and use **+ 15 min**. The front stops at the outlet while the rest of the water drains. One release per district can be in transit. The next test can start once the tail has passed. Earlier crests remain on the walls.

The levels measure standing water in a simplified flow model. An impulsive release, an existing pool and a damp patch are different things. Household repairs affect damp, work and plants. They do not reverse a district’s downhill plumbing. Kas and the mouse still plan their own long walks on the main 512 addresses. The survey and player-directed walks reach every floor.

**History** can open the same instruments at an earlier survey turn. Time, valves and walking stay locked there. The comparison slider also works during ordinary inspection. It uses the selected room on both sides, even when Kas was somewhere else.

## Terminal

After building the native host, try the following input in a fresh session. The final filename must be unused.

```text
import extras/panel-bank/The-Watershed.whs
gauge N01-33
fast R01-01
803
803
gauge N01-33
cut N01-33 0 stair.pbm
```

Use 802 to begin surveying after Hours. Commands 803, 804 and 805 advance 15, 60 and 360 minutes. The four camera numbers run clockwise from NE. Replace fast with slow for the narrow valve. Panel Press also renders these addresses directly at 800 × 480 and 416 × 240.
