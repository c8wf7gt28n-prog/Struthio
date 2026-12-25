export const meta = {
  name: 'struthio-look',
  description: 'Look development for the Rust STRUTHIO: three art directions mocked up from the real art, judged through three lenses, then one final look book for the engineers',
  phases: [
    { title: 'Explore', detail: 'three art directors each develop a direction as mock frames and a recipe' },
    { title: 'Judge', detail: 'three judges score the directions: the owner, the player, the engineer' },
    { title: 'Decide', detail: 'one final look: the best direction with the best ideas of the others grafted in' },
  ],
}

const S = '/tmp/claude-0/s/975223776811/scratchpad'

const LOOK = `You are an art director doing look development for STRUTHIO, a much-loved arcade game that is being rebuilt. Read this whole brief before you start.

THE GAME
STRUTHIO is in the family of Joust. You ride an ostrich, flap to fly, and unseat rival riders by meeting them with your lance higher than theirs. There is one tower of floating islands, eight screens tall, from a grid floor (lava beneath it) up to the moon. Take the six rings in any order, then the gold ring at the moon: it destroys every rival and starts the next, harder round. Unseated rivals leave eggs; take them before they hatch. It is played upright on a phone (thumbs on two wing pads) and on a desk with keys.

THE REBUILD, AND YOUR PART IN IT
The old game drew through WebGPU. The new one is written in Rust and draws every pixel itself on the CPU, into a frame 768 pixels wide (the playfield is 768 by 1152; on a tall phone the frame grows to as much as 768 by 1664, with a HUD above the playfield and two wing pads below it), sixty times a second, on a phone. Engineers are writing that renderer now. Your job is to find the look they will build towards: mock frames made from the game's real art, and the exact recipe behind them.
The owner said of the game as it is: "I already love it. I think it's perfect." And then: "Can you make this AAA?", "Can you blow my mind", "Improve the look if you want", "Take my software to the max". So the art stays (the painted plates, the islands, the riders) and it must remain unmistakably the same game. What you may change is everything the art lives in: light, colour, atmosphere, effects, and the furniture of the screen (HUD, wing pads, title).

WHAT EXISTS (read only: do not change, add or delete anything under /home/user/Struthio)
 - The art: /home/user/Struthio/arcade/assets/art/ : background-rear.webp and background-near.webp (the two painted plates, 768 by 2304), islands.webp with islands.json, jousters.webp (192 poses of 96 pixels), and hero-art.webp, the game's poster, which is the spirit to live up to.
 - The old game's look: pictures in {S}/ref/ (panel_vs_browser_1479.png, panel_vs_browser_2809.png, panel_vs_browser_climb_6000.png: each is two 320 by 480 views of one moment side by side; the right half is the old browser game). Its finishing pass is the post shader in /home/user/Struthio/arcade/src/render/renderer.mjs (bloom, a tone curve with exposure 1.8 and white 1.6, a blue grade towards hue 218, a scanline, a vignette); what it draws is in src/render/scene.mjs, ring-fx.mjs (rings), props.mjs (eggs), bird-inks.mjs (the four liveries: the player and the BOUNDER, HUNTER and SHADOW rivals); its HUD is src/ui/hud.mjs with index.html and assets/arcade.css; its wing pads are in src/ui/controls.mjs and the same CSS.
 - A rough first frame from the new Rust code: from /home/user/Struthio/arcade run
       cargo run --example first_light -- <tick> <out.png>
   It flies a recorded climb to that tick and composes plates, islands and riders with no grade, no rings, no effects and one livery for everyone ({S}/show/first_light.png is tick 6000). It is your quickest source of true base frames. To get layers or positions out (islands apart from the backdrop, where riders, rings and eggs are), copy arcade/examples/first_light.rs into a small cargo project of your own in your work directory that depends on the crate by path, and change your copy.
 - The tower's facts: /home/user/Struthio/arcade/src/sim/tower.rs (the islands; the rings in RING_SETS and GOLD_RING; heights) and rules.rs (the lava is at y 352, just under the ground at 336). Heights are doubled on the way to the screen and a world pixel is three frame pixels.
 - The lettering: a 5 by 7 bitmap font in /home/user/Struthio/arcade/src/data/rules.mjs (font_5x7); the new game draws all its text with it, at whole-number scales, with outlines, gradients and glows.

WHAT A CPU CAN AFFORD
The frame is 885,000 pixels, sixty times a second, on a phone, with no graphics card. Affordable: a lookup table applied to every pixel; one blur at a quarter of the size for bloom; sprites; soft glows added like light; a few hundred particles; effects that touch a band of rows; anything worked out once at load (baked into the art). Not affordable: noise or ray marching for every pixel every frame, large blurs at full size, many full-screen layers. Every step of your recipe must say what it costs, and the whole must be affordable.

WHAT MUST NEVER BE LOST
The game is read at a glance, on a phone, perhaps in daylight. The player's rider, each rival and which class it is, the lances, eggs, rings, the lava and the lip of every island must stand out from the backdrop. A beautiful frame that hides a rival is a failure.

HOW TO WORK
python3 with PIL and numpy (pip install numpy if it is missing), in {S}/work/look_<your key>/. This is visual work and the first attempt is never the best: write a picture, open it with the Read tool, criticise it as the owner would, and go round again, many times. Compare with the references and with the poster.

WHAT TO DELIVER, in {S}/show/ (replace <key> with your key):
  look_<key>_floor.png     768 by 1152: the bottom of the tower: the grid floor, the lava's light, a few rivals, rings
  look_<key>_joust.png     768 by 1152: mid-tower, the instant two lances meet: the impact
  look_<key>_summit.png    768 by 1152: the moon, the gold ring open
  look_<key>_phone.png     768 by 1664: play on a tall phone: the HUD above the playfield (score, round, rings taken out of six, rivals unseated, lives, which the game calls Joust Marks, out of 11, and the wing's stamina), the playfield, and two wing pads below it, one of them pressed
  look_<key>_title.png     768 by 1152: the title screen: the name, a START prompt, the best score
  look_<key>_sheet.png     all five side by side at a reduced size with the direction's name above them, for comparing directions at a glance
and, in {S}/work/look_<key>/recipe.md, the recipe: every step from the composed scene to the finished frame, in order, with every constant, written so that an engineer can build it in Rust without seeing your code; what each step costs each frame; the palette as hex colours; the HUD, wing pads and title laid out in frame pixels; how each kind of rider is made to stand out; and what you tried and rejected, and why.`

const DIRECTIONS = [
  {
    key: 'faithful',
    name: 'The old game, finished',
    brief: `YOUR DIRECTION (key: faithful): "The old game, finished."
Start by reproducing the old game's look exactly: its depth-graded plates (src/render/grade.mjs), its liveries, its rings, and its finishing pass, constant for constant, from the shaders. Match the right halves of the reference pictures. Then add only what its makers would have added with more time and no limits: light that the lava throws up from below, rings that light what is near them, the impact of a joust, a HUD and wing pads drawn in the same hand. Restraint is the point: someone who loves the old game should feel it has been cleaned and lit, not replaced.`,
  },
  {
    key: 'neon',
    name: 'The cabinet',
    brief: `YOUR DIRECTION (key: neon): "The cabinet."
The game's poster come alive: the 1980s arcade at its most glorious. Saturated cyan, gold and red against true black; light that blooms and trails; lances that leave streaks; rings like neon tubes; the picture seen through the glass of a cabinet (scanlines, a soft curve of vignette, the faintest colour fringing), without ever becoming murky or hard to read. The HUD is the marquee of a cabinet; the wing pads are its lit buttons. Bold, but the painted art must still be recognisably itself beneath the light.`,
  },
  {
    key: 'painted',
    name: 'The painted night',
    brief: `YOUR DIRECTION (key: painted): "The painted night."
Cinema, not arcade: atmosphere and light with depth. Haze that thickens with distance so the near pillars and the islands stand forward; warm light from the lava below and cold light from the moon above, meeting on the riders and on the lips of the islands as rim light; soft bloom; shafts of moonlight in the highest screens; and a mood that changes over the climb (ember warmth at the floor, cold cobalt in the middle, violet and silver at the moon). The HUD is quiet and elegant, and the wing pads are barely there until touched. Beautiful, but every rider must still be read in an instant.`,
  },
]

const EXPLORED = {
  type: 'object',
  properties: {
    key: { type: 'string' },
    recipe: { type: 'string', description: 'the path of recipe.md' },
    files: { type: 'array', items: { type: 'string' } },
    pitch: { type: 'string', description: 'the direction in five lines: what it is, its three strongest ideas, its cost, its risk' },
    unfinished: { type: 'string' },
  },
  required: ['key', 'recipe', 'files', 'pitch', 'unfinished'],
}

const JUDGED = {
  type: 'object',
  properties: {
    lens: { type: 'string' },
    scores: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          key: { type: 'string' },
          wow: { type: 'number' },
          fidelity: { type: 'number' },
          clarity: { type: 'number' },
          cost: { type: 'number' },
          comment: { type: 'string' },
        },
        required: ['key', 'wow', 'fidelity', 'clarity', 'cost', 'comment'],
      },
    },
    winner: { type: 'string' },
    take: { type: 'string', description: 'the ideas worth taking from each direction, whichever wins' },
    avoid: { type: 'string', description: 'what must not reach the game, from any direction' },
  },
  required: ['lens', 'scores', 'winner', 'take', 'avoid'],
}

const DECIDED = {
  type: 'object',
  properties: {
    base: { type: 'string' },
    grafted: { type: 'string' },
    lookbook: { type: 'string', description: 'the path of the final look book' },
    files: { type: 'array', items: { type: 'string' } },
    summary: { type: 'string', description: 'the final look in ten lines, for the engineer leading the build' },
    open: { type: 'string', description: 'what is still undecided or unproven' },
  },
  required: ['base', 'grafted', 'lookbook', 'files', 'summary', 'open'],
}

const place = text => text.split('{S}').join(S)

phase('Explore')
const explored = (await parallel(DIRECTIONS.map(direction => () =>
  agent(place([LOOK, direction.brief, 'When you finish, report: your key; the path of your recipe; the files you delivered; your pitch in five lines; and, honestly, what is unfinished or unconvincing.'].join('\n\n')), {
    label: 'look:' + direction.key,
    phase: 'Explore',
    schema: EXPLORED,
  })))).filter(Boolean)

if (explored.length === 0) return { failed: 'no direction was delivered' }
log('directions delivered: ' + explored.map(e => e.key).join(', '))

const LENSES = [
  {
    key: 'owner',
    brief: `YOUR LENS: the owner. You made this game and you love it as it is; you asked for it to be taken to the maximum and to be surprised. For each direction: does it thrill you? Is it still your game, with your art respected? Would you be proud to show it? Be hard to impress and specific about why.`,
  },
  {
    key: 'player',
    brief: `YOUR LENS: the player, on a phone, mid-run, perhaps in sunlight, with thumbs over the wing pads. For each direction: can you find your rider at once? Tell a BOUNDER from a HUNTER from a SHADOW? See the lances, the eggs, the rings, the lava, the lip of each island? Read the HUD in a glance? Shrink the pictures to phone size (about 390 pixels wide) and look again; convert them to grey and look again. Anything that costs a life is a defect.`,
  },
  {
    key: 'engineer',
    brief: `YOUR LENS: the engineer who must build it in Rust on the CPU, 885,000 pixels sixty times a second on a phone, with no graphics card. Read each recipe as a specification. Is every step defined well enough to build? What does it truly cost each frame? What is hiding a full-screen pass, a large blur, or work for every pixel? What could be baked at load instead? What will be hard to make look the same in motion as in a still?`,
  },
]

phase('Judge')
const directionList = explored.map(e => `  ${e.key}: recipe ${e.recipe}; pictures ${e.files.join(', ')}\n    pitch: ${e.pitch}\n    unfinished: ${e.unfinished}`).join('\n')
const judged = (await parallel(LENSES.map(lens => () =>
  agent(place([
    LOOK,
    `YOU ARE NOT AN ART DIRECTOR HERE. YOU ARE A JUDGE.
Three art directors each developed a direction under the brief above. Their work:
${directionList}

${lens.brief}

Look at every picture with the Read tool (the sheets first, then each frame at full size) and at the references and the poster; read every recipe. Then score each direction from 1 to 10 for wow, for fidelity (is it still the game the owner loves), for clarity (can the game be read at a glance) and for cost (10 is cheap for the CPU, 1 is unaffordable), with a comment that says what you saw. Name your winner. Say what is worth taking from each direction whichever wins, and what must not reach the game from any of them. Be exact: name the picture and the place in it.`,
  ].join('\n\n')), { label: 'judge:' + lens.key, phase: 'Judge', schema: JUDGED })))).filter(Boolean)

phase('Decide')
const decided = await agent(place([
  LOOK,
  `YOU ARE THE ART DIRECTOR WHO DECIDES.
Three directions were developed under the brief above, and three judges (the owner, the player, the engineer) have scored them. Your job is the final look of the game: one direction as the base, with the best ideas of the others grafted in, the judges' objections answered, and nothing in it that a CPU cannot afford or that hides the game.

The directions:
${directionList}
Each director's working files (scripts, layers) are in {S}/work/look_<key>/; use them.

The judges:
${JSON.stringify(judged, null, 2)}

Deliver:
 - The final mock frames, made the same way and held to the same standard (look at them, criticise them, go round again): {S}/show/look_final_floor.png, look_final_joust.png, look_final_summit.png, look_final_phone.png, look_final_title.png, and look_final_sheet.png with all five side by side.
 - {S}/work/look_final/lookbook.md, the look book the engineers will build from, complete in itself: the finishing pass step by step with every constant and its cost; how the mood changes over the climb; the palette as hex colours; how each kind of rider, the lances, eggs, rings, lava and island lips are made to stand out; the light each thing throws; the signature moments described frame by frame (two lances meeting, a rival unseated, an egg taken, a ring taken, the gold ring opening and being taken, the player's death, a round clearing); the HUD, wing pads, title, pause and game-over screens laid out in frame pixels, for the tall phone frame and for the 768 by 1152 frame; the motion of things that a still cannot show; and what was rejected, and why.
Report the base you chose, what you grafted, the path of the look book, the files, the look in ten lines, and what is still undecided or unproven.`,
].join('\n\n')), { label: 'decide', phase: 'Decide', schema: DECIDED })

return {
  directions: explored.map(e => ({ key: e.key, pitch: e.pitch, recipe: e.recipe, sheet: S + '/show/look_' + e.key + '_sheet.png' })),
  verdicts: judged.map(j => ({ lens: j.lens, winner: j.winner, scores: j.scores.map(s => `${s.key}: wow ${s.wow}, fidelity ${s.fidelity}, clarity ${s.clarity}, cost ${s.cost}`).join('; ') })),
  decided,
}
