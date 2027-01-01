# PIDGINS 6.0 credits

R. A. Peddycoart created the original PIDGINS game and supplied its artwork and audio. Version 6.0 uses the Rust bird studio in `tools/birds` and the Rust production tools in `tools/xtask`. The following original credits are preserved for attribution and historical reference. Mentions of C++, JavaScript or older paths describe earlier releases.

# PIDGINS 6.2 credits

## A face in other moods

The birds blink and shut their bills in 6.2. The lids are the ones the bird studio already painted for the few drawings that blink, in colours matched to the cover (`tools/birds/painting/expression.rs`). They can now close over any pose. The shut bill is the cover's own bill: its lower half is hinged along the line of the mouth and swung up under the upper half. Where the open mouth was, feathers from the cover's forehead are let in and blended into the feathers round them by Poisson image editing (Pérez, Gangnet and Blake, 2003), written out in `tools/birds/painting/bill.rs`. The pieces are in `assets/art/birds/moods.webp`, a row for each of the five birds that wear the cover's face, in that bird's own feathers.

## Birds that move by themselves

In a room a bird is no longer a sheet of drawings. The bird studio cuts the same painting into six parts, the body, the two wings, the tail and the two feet, each in that bird's own feathers and vest (`tools/birds/painting/parts.rs`, and `assets/art/birds/parts0.webp` to `parts9.webp`). The game moves them on the studio's skeleton. Nothing was painted for it, and the portraits are the renders they were. How a wing folds at the wrist as it rises follows the same reference as the studio's poses (Shen et al., Biomimetics 9, 555 (2024)); a walking bird's head holds still over the ground and is thrust on, as a pigeon's is. No motion data and no code from elsewhere ships with the game.

# PIDGINS 6.1 credits

## The sky above the cover

On a phone with a notch, the title's sky runs on above the painting, behind the notch. That sky is not painted. The game makes it as it starts, from the painting's top edge. The open sky's colour along the edge is carried up, and settles to one blue that deepens as fast as the painting's own sky does. The sun sits in the painting's top left corner, so its glow is laid round that corner, as bright at each distance as it is along the edge. A few fading rows soften the clouds the edge cuts through. `src/art/sky.rs` does this, and the cover file is unchanged.

## A face for every line

In a film the speaker's portrait follows the line: a wink, a shout, wings out. In 6.0 each bird had eleven of the fourteen portraits and four birds had one more, so ten of Pidgin's lines and two of the Messenger's were spoken beside an empty ring. Every bird now has all fourteen.

The 26 added portraits are poses each bird already had in its flight sheet. The bird studio rendered them at portrait size from the same paintings. The portraits that were there are the same renders as before, encoded again beside the new ones, as close to their renders as they were to within 0.11 dB. The ten portrait sheets and the icon sheet grew by 0.55 MB together.

## Sharper films

The 96 story panels are kept at 768 × 438, twice their size in 6.0, and the game shows them as they are kept. In 6.0 it doubled each panel on the phone as it came on.

Each panel was enlarged four times from the 6.0 panel with the Real-ESRGAN x4plus model (Xintao Wang and others, BSD 3-Clause), held to the tones of that panel, and reduced to its kept size. Measured at the old size, no panel's brightness or colour moved by half a level in 255. Nothing was drawn anew. `cargo xtask film` packs the sheet of panels into `assets/film.bin`, which grew from 2.09 MB to 4.43 MB.

## One store

The view from above and the parking lot now show the round tower and the glass upper floor of the entrance painting, so the three outdoor stages read as one building. Both additions were made on the existing paintings. The signs on the tower are scaled copies of the sign already on each painting's storefront, and the flowers are cut from the entrance painting's planter. The glass, the pale bands and the tower's shade were painted by a script to each picture's own light. The entrance painting is unchanged. The two retouched files were encoded once more from the shipped textures at quality 92.

The story's films show the store from afar in eight panels: the prologue's first look, the two frames on the ledge, the first ring, the three frames of the flight over the lot, and the view from the cart corral. Each has the same glass upper floor now, made the same way. The tower stands where nothing is in front of its place. On the ledge the birds and a palm are, so those two frames have the glass floor alone. The prologue's first panel had left the sign off the storefront, and it has one now. Every small sign in these panels is a scaled copy of the sign on the storefront in the cart-corral panel. The other 88 panels are the same bytes as before.

## One painted flock

All ten birds now fly in the painted body of the cover, in all 67 poses. Pidgin is unchanged, pixel for pixel.

Each boss wears the head, crown and whiskers of its own portrait in `assets/flock.webp`, set on the cover's shoulders. Its feathers are shifted toward the grey of that portrait, and its vest is the cover's vest in the boss's colour. The matte that cuts the five heads from the flock painting is `tools/birds/painting/heads.webp`, in the painting's own layout. It was made once with a graph-cut tool and hand-drawn outlines.

Crumb, Pepper, Dusk and the Messenger are the cover in other feathers: the greys pass through a colour curve, the shimmer of the neck is gathered round another hue, and the vest is dyed. Crumb's curl is the loose feather that drifts beside Pidgin on the cover. Pepper's crest and Dusk's two tufts are the cover's own tail feathers. Pepper and Dusk rest their lids lower. Nothing in these birds was drawn anew.

The bird studio composes every plate from the two paintings and that one matte each time it runs. `tools/birds/painting/casting.rs` says who wears what. The toy models that drew the rivals and the bosses before are in this repository's history.

# PIDGINS 4.0 credits

The Definitive Edition preserves the approved Encore sheets, portraits, poses, backgrounds, cinema panels, music and sound sources. The short uses gameplay captures, staged poses of the same characters and music and effects from the game.

Project, original concept, supplied artwork and soundtrack by R.A. Peddycoart. This edition builds on the supplied P5 Full and Compact releases. It is an unofficial employee concept.

## Encore · 3.9.2

The game and Flight Studio share the C++ models and the same curved-bill surface. The paired sheet uses the same pose IDs in each version, with additional 96-pixel flight rows. The companion film uses the project’s own soundtrack, effects, painted stages, title, character models and footage from the 3.9.2 Flight Book and campaign. The film adds titles, model performances and camera moves.

## Meet the flock · 3.9.1

The new characters use the project’s C++ renderer and WebGL viewer. The comparison pairs the 3.9 and 3.9.1 rigs at matching pose indices. The companion film `PIDGINS_3.9.1_Flock.mp4` cuts between specially posed model shots, screen captures of an automated campaign, the ending and the title illustration. The camera crops, name cards, music edit and sound effects come from the same project. The painted story panels and title art are unchanged.

## Flight book · 3.9

The map uses R.A. Peddycoart’s scenery. The new character art comes from the project’s C++ rig, including the ten birds’ eyes and Pidgin’s vest. The share image was converted to JPEG for size. The game draws the route and prize displays. The comparison uses matching poses from both C++ models and screenshots from the game. The companion film is `PIDGINS_3.9_Flight_Book.mp4`.

## Save me a spot · 3.8

All story illustrations, sprites, environments, title artwork and music are from R.A. Peddycoart’s project. This pass edits the staging, camera direction and dialogue. The game draws the foreground and transitions. The promotional film uses footage from Cinema and an automated campaign replay with editorial crops, titles and a mix from the game. The comparison matches the same story times and winner pose times in both editions.

## Five rivals · 3.7

The portraits, pins, sprites, chapter illustrations and music come from R.A. Peddycoart’s game. Game code draws the winged frames, trails, jewels, lights and stage. The synthesizer supplies the rival sounds. The 24-second reel uses an automated campaign replay, editorial framing, title artwork, the existing score and game effects. The five comparison pairs use identical input ticks and crops.

## Bonks, Sparks and eggs · 3.6

The game draws the faceted Sparks, shell pieces, hearts, stars and winged badges at startup. The Bonk, catch, Spark, hatch and boss accents use the existing game synthesizer. The chicks use R.A. Peddycoart’s original PIDGINS character sheet. The short film uses a campaign replay with editorial camera moves, captions, the existing title art, game effects and the original game soundtrack. Each comparison pair uses the same input tick and framing.

## Dimensional platforms · 3.5

Original in-game code draws the new surfaces, storefronts, cooling assemblies, stamped parcels, curb sections and moving components. The drawings reuse details from the existing retail island sheet. The illustrated backgrounds, story, score and character sprites come from R.A. Peddycoart’s project. The comparison uses matched gameplay crops. The short film combines an automated campaign replay, reframing, captions, title artwork and a mix of the game's score and effects.

## Living environments · 3.4

The game draws the new vehicles, passengers, courier, butterfly, warehouse equipment, mouse, clouds and light using the code in `src/render`. The stage paintings, playable bird designs, music and story come from the existing project. The comparison pairs the same campaign frames from 3.3 and 3.4. The vertical trailer edits a 3.4 campaign replay with close-ups, titles, the original game illustration and a mix of the game score and effects.

## Flight and landing · 3.3

The existing models and game artwork supply every character pose. The runtime draws the new wind trails and landing effects and uses the original game score. The promotional footage uses a campaign replay, edited closeups and titles.

## Character animation · 3.2

The 3.2 models build on the project’s original Pidgins C++ rig. The new sprite sheet, expressions and reunion heart use the renderer in `tools/flight.cpp`. Flight Studio draws the same poses from the rig with a WebGL 2 material shader. The original illustrated title, story paintings and score carry forward.

## Visual polish · 3.1

The project’s 3.0 Cuteness Preview supplies all ten birds and the illustrated backgrounds, title art and films. The game renderer adds the new platform shading, depth, shell animation, impact lettering, lighting and victory shelf. The menus, field guide, dialogue, boss cards and result screens reuse the project’s artwork and typefaces.

## Showcase edition · 3.0

Six new location illustrations were made with OpenAI image generation using the existing PIDGINS cast and story art as visual references. The dialogue portraits and the two birds on the victory screen draw on the existing 3D pose sheet. The wing controls and guide illustrations are drawn with vector paths. The runtime draws the dimensional Sparks, spotted shells, feathers, dash trails and impact effects.

The supplied recording of Wings Above the Plaza carries over from the respective 2.6 editions. The room ambience, warning calls and moving dash sound are synthesized locally in the audio engine. The game uses the bundled Fredoka and Nunito fonts under the licenses in `src/ui/fonts`.

## Scenery and expressions in 2.6

The six new background paintings were generated with OpenAI image generation using the earlier game artwork as reference. They follow the same journey from the air above the store to the seed pallet. The transparent framing art carries over from the previous release. The renderer adds original balloons, palm fronds, department signs, light fixtures, pallet racks and seed heads. The material drawings and camera projection live in `src/render/scenery.mjs`.

The revised 3D rig gives the ten birds shallower eyes, lower lids, smaller catchlights and a more consistent gaze. The gameplay sheet and the separate Flight Studio share that rig. The illustrated story sequences, menu portraits and soundtrack carry over from 2.5.

## Flight artwork in 2.5

The new gameplay birds follow R.A. Peddycoart’s original cast and animation timing. A hand-coded 3D rig in `tools/flight.cpp` poses the head, wings, tail and feet. An orthographic camera keeps the birds at a consistent scale through each turn. Soft feather shading, gold reflections and a narrow rim of light separate the birds from the scenery.

The C++ renderer and `tools/bake.cjs` produce the transparent WebP sheet used during play. The ten roles have 57 pose slots each. The original 192-frame timing for each role determines when to reuse a pose. The finished sheet is included in the game.

## Scenery, portraits and sound

For 2.4, the game projects new decks, fascias, lights, glazing and side supports around the existing retail artwork. The original retail illustrations supply the object faces. The renderer draws the new surfaces from geometry at runtime.

For 2.3, two new AI-generated illustrations carry the cast into the Rival Rush lineup and the cup celebration. Six new AI-generated enamel pin designs mark the five duels and the series win. The in-game arrow, bird outlines and impact flashes are drawn by the renderer.

The 2.2 title, share picture, application icons, cast portraits, six background paintings and film illustrations use AI-generated artwork directed from the original game designs. The supervising visual idea was a bright miniature store seen from the scale of a pigeon, moving from blue morning sky to the warm light of the seed pallet. The title illustration and cast portraits also supply menu and ending art.

The retail objects and foreground cutouts remain in use. In 6.2 the stands and effects (`assets/art/arena/decks.webp` and `fx.webp`) are the same pictures with their dark outlines recolored from the color beside each line and their highlights softened, to match the painted birds and rooms. The game draws egg and Spark effects, material highlights and foreground lighting. The illustrated field manual and boss cards use the existing portrait artwork.

Wings Above the Plaza uses the project's supplied stereo recording. This version adjusts dynamics, level and peak headroom. In-game sound effects use the local synthesizer and presentation stage.

Fredoka and Nunito are bundled locally. Their SIL Open Font License texts are in src/ui/fonts/fredoka-LICENSE.txt and src/ui/fonts/nunito-LICENSE.txt.

## Original production records

Descriptions of earlier approvals and art files below pertain to their own releases.

---

# PIDGINS art integration — 1.10.0

Project, creative direction, original supplied artwork and soundtrack: R.A. Peddycoart.

The owner approved all reviewed assets before this integration. New scenery and retail islands were created with the built-in image-generation tool in a cheerful stylized family-animation direction, using retail blue, white, yellow, khaki and colorful merchandise. The entrance and seed-pallet rear plates were corrected to be fully opaque before approval. Middle grounds use true transparency.

## Island sources

Six approved 4-column, 3-row source sheets, twelve designs each:

1. Above the lot: roof edges, vents, skylights, cabinets, lamp bars and maintenance frames.
2. Parking lot: cart corrals, delivery trailers, wheel stops, signs, lights and cart-return fixtures.
3. Store entrance: canopies, door headers, vestibules, greeter counters, displays, planters and lockers.
4. Inside the store: colorful merchandise shelves, checkout fixtures, coolers, towels, jars, toys and snack displays.
5. Stocked back room: merchandise racks, cartons, pallets, stock cages, trolleys, packing benches and totes.
6. Bird-seed destination: seed-bag pallets, crates, shelves, tubs, bins, barrels and delivery trolleys.

Production preparation extracts complete objects, removes detached cutout speckle, scales proportionally, and packs the 72 designs into `assets/retail-islands.webp` (1920 × 768). The episode manifest holds the complete object rectangles, department assignments and landing anchors. Five boss records reuse these designs. The ground curb is retained from the 1.8.0 retail art. Runtime preparation does not regenerate artwork.

## Scenery and retained media

Six opaque rear plates are 768 × 2112; six transparent middle plates are 768 × 3584. Shorter cloud and shelf groups are spaced along their scrolling strips without stretching the objects. Approved art is compressed to WebP for deployment. Review contact sheets and original generation sheets are not part of the PWA download.

The supplied three-role character sheet is unchanged. Measured whole poses populate the existing 192 animation slots per role; repeated holds remain intentional. The supplied `wings_above_the_plaza.mp3`, title, guide, cinema, icons and share art are unchanged.

## 1.10.0 interface and collectibles

The reference-inspired white/blue frame, yellow pips and six-ray collectible symbols are code-drawn presentation assets. Existing approved scenery and source media are unchanged.

## 1.11.0 title and interface

New title hero artwork was generated for this release using the previous PIDGINS title as its character reference. Controller feathers, HUD egg and manual diagrams are code-native SVG. Larger egg animation is painted in the runtime atlas. Approved scenery, platform art and bird sprite source files remain unchanged in the full distribution.

## 1.12.0 cinema

New original pixel-art cinema illustrations generated with the built-in image-generation tool, using the approved PIDGINS hero and six scenery areas as references. See CINEMA_ART_PRODUCTION.md for the exact prompt. Runtime typography and transitions are code-native. The approved gameplay scenery and sprite sources are unchanged.

## 1.13.0 face cuts
Twelve new original PIDGINS face illustrations generated with the built-in image-generation tool using the approved 1.12 cinema characters as reference. The expanded 64-shot sequence reuses 44 packed image cells, retaining the existing 4096 x 2048 GPU texture. The exact new prompt is recorded in CINEMA_ART_PRODUCTION.md.

## 1.14.0 motion cinema
54 original motion frames generated with the built-in image-generation tool using approved PIDGINS characters and settings. Exact prompts are in CINEMA_ART_PRODUCTION.md. Countdown and spark effects are code-native.

## 1.15.0 motion cinema
Three original hero-recovery poses generated with the built-in image-generation tool using the approved PIDGINS hero and messenger. Exact prompt is in CINEMA_ART_PRODUCTION.md. Cinema glints, streaks, camera moves and game-over interface are code-native.


1.16.0 adds three original AI-generated cinema viewpoint stills: LOT_OVERHEAD, CART_WHEEL, RACK_CANYON. Generated with the built-in image-generation tool; project reference art supplied for character/style continuity. Packed into episodes/pidgins/assets/cinema-panels.webp. Prompts: CINEMA_ART_PRODUCTION.md.

## 6.2.0 arcade Pidgin

Pidgin in play is drawn by `tools/arcade`: the painted hero of the title, posed in depth and reduced to hard pixels. The order of his wing beat follows Eadweard Muybridge's photographs of a pigeon flying (Animal Locomotion, plate 756, 1887; public domain, from the Wellcome Collection). No other game's art is used.
