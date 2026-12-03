# Kas, the full desktop: a twenty-minute talk

*3 December 2026. You looked at what Kas was and said it didn't feel like a desktop you knew. You sent a mock-up and
decided: one desktop, the whole screen, the three trees as one rail, and Kas as part of the desktop. This is my plan
for building it. Read aloud it runs about twenty minutes.*

---

## 0:00 · What changes, in one sentence

Until now Kas has been an app: a big window, with your computer inside it. From now on, **Kas is the computer**: the
whole screen is the desktop, your apps float on it, and she lives on it with you.

That's the change. Everything else in this talk is how to build it without breaking what already works.

## 1:30 · Why you're right

When you sat down at Kas on the ThinkPad, you saw a window: menus across the top, a file tree, panes and her column. It
was capable, but it read as *a program*. Windows never feels like that. On Windows the desktop is the floor. You walk
on it, put things down, pick them up. The taskbar and Start are part of the floor, not a program you opened.

Your mock-up has that feeling. The wallpaper is a room. The windows are objects on the table. The rail on the left is
the furniture, always there. And Kas isn't behind a tab. She's in the room, talking.

There's a second reason, and it's about her. In a panel, an assistant is a feature. On the desktop, she's a presence.
That's what you've wanted from the start: the super power of the machine, not a pane inside it.

## 3:00 · The screen, top to bottom

Here's the layout I'll build, piece by piece.

**The wallpaper is the scene.** It's yours to choose. Every look is built to sit over a picture, with dark glass so
anything bright behind it doesn't hurt reading.

**The top right: clock and status.** The time and date; Wi-Fi and sound as small icons you can click; and the meter
tiles, CPU, GPU, RAM and disk, each a small dark glass tile with its number and a sparkline of the last minute. The
equalizer from the old window lives on as these tiles. Click a tile and the Task Manager opens on that resource.

**The top left: the corner cards.** Your idea. When you minimize an app, it doesn't shrink into the bottom bar. It
becomes a small glowing card in the top-left corner, its icon and its name, stacked neatly. Click a card and the app
floats back. It's a "set aside" pile you can always see. If the pile grows long, it folds into a "+3 more" card.

**The left edge: the rail.** One master navigation, always on the desktop, in three groups:

- **Machine:** Home, Desktop, Documents, Downloads, Music, Pictures, Videos, and your drives (C:, D: for the stick).
  This is where your files live.
- **Cabinet:** Apps, Projects, Games and Media: the things you open and work on.
- **Settings:** Appearance, Network, Sound, Power, Bluetooth, Printers, System and About: the computer itself.

Click a folder and the Explorer opens as a glass window. Click "Apps" and you get your apps. Click "Network" and you
get the Network page. The rail folds to icons when you want more room, and comes back with one click.

**The right edge: Kas.** No box and no column border. Her words appear as floating bubbles, amber edges on dark glass,
drifting up as the conversation grows. At the top, small: "Kas", with her state in a word and a shape: **quiet**,
**thinking**, **waiting for you**, or **held**. When something needs your press, a card floats in with its two buttons,
and it glows until you answer. When she has nothing to say, the edge is almost empty. She doesn't fill silence.

**The bottom: Start and the line.** On the left, **Start** on the Windows key. Beside it, the line, wide across the
screen, saying "Ask Kas, or type a command". It does what the line does now: finds apps and files, runs DOS words,
does sums and asks her. And on the far right of the bar, **HALT**, always visible, with its word.

**The windows: glass.** Every app, GIMP, Firefox, the Explorer, the terminal, gets the same frame: dark, slightly
translucent, rounded, with a soft glowing edge on the window you're using. The title bar has the three buttons a
Windows hand expects: minimize, maximize and close, in that order, on the right.

## 7:30 · What goes, and what stays

**What goes:**

- Kas's big window, with its head, panes and foot.
- Day and Night as separate worlds. There's one desktop now. You'll still be able to choose a palette and a wallpaper,
  but it's one design.
- The room tabs, the old rooms, and the duplicate ways of doing things. This is the "retire the old" pillar of 2.0,
  arriving early, and that's a good thing.

**What stays, untouched:**

- The rules. The card is the contract. Nothing changes without your press. HALT stops her and nothing else. Grants are
  named in plain words. Done means verified. The system door asks the system's own password.
- Her recipes, the command tool, the DOS words, the real terminal, the Explorer, the Task Manager plan, backups: all
  of it, now as windows on the desktop.
- Her character: sharp, dry, on your side.

I'd also keep one thing from Night, if you want it: the phosphor burns as a **wallpaper style**. Green and amber ghosts
on black, behind the glass. It's an option, not a mode.

## 9:00 · How it's built underneath

Here's the honest engineering, in plain words.

**Fluxbox stays as the window manager.** It's small, fast and already proven on your ThinkPad. It moves and stacks
the windows. Kas draws everything around them.

**A compositor gives the glass.** Fluxbox can't do transparency, shadows or rounded corners by itself. A standard
Debian program called **picom** does, and it's built for exactly this setup. It needs graphics acceleration, so the
first job is fixing the X crash properly, so your Radeon runs at full strength instead of the safe mode we used to get
her started.

**Kas's desktop becomes a set of layers, not one window:**

- the wallpaper layer, at the bottom;
- the rail, the top bar and the bottom bar: thin "dock" windows that Fluxbox keeps above everything and never covers;
- Kas's edge, another dock on the right;
- the corner cards, a small dock at the top left.

Apps then fill the space between those, and maximize to it, exactly like Windows keeps apps above the taskbar.

**Minimizing to cards** works by Kas watching the window list. Fluxbox already tells her when an app is minimized. She
draws its card, and puts it back when you click.

None of this is exotic. It's how desktops like this are made. The work is in making it feel finished.

## 11:30 · The order I'd build it in

Each step ends in a kit you can install and live on. No step leaves you with a broken computer.

**Step 1: a healthy machine.** This comes first, and needs me inside the ThinkPad:

- the X crash fixed properly, acceleration back;
- the Radeon's Vulkan driver installed, so her brain runs on the GPU;
- Wi-Fi under NetworkManager, with power saving off;
- the clock synced;
- the Windows key reaching Start;
- the brain loading from the Brain room, so she answers you.

**Step 2: the glass and the frame.** picom on; dark glass windows with rounded corners and glowing edges; the title
bar buttons in Windows order. Your apps start looking like the mock-up straight away.

**Step 3: the top and the bottom.** The top right: clock, Wi-Fi, sound and the meter tiles, reading your real sensors
this time. The bottom: Start, the wide line and HALT.

**Step 4: the rail.** Machine, Cabinet and Settings as one rail on the left; every item opens its window; it folds to
icons.

**Step 5: Kas on the desktop.** Her edge on the right, the bubbles, the state word, the floating cards with their two
buttons. Everything she does today, moved out of the old column onto the desktop.

**Step 6: the corner cards.** Minimize to the top left, click to bring it back, the "+3 more" fold.

**Step 7: the old window retired.** Once every job has a home on the new desktop, the old window goes, and with it a
large share of the old code. That's the cheaper test from the 2.0 talk.

Steps 2 to 4 could land together in one release if the graphics fix goes smoothly.

## 15:00 · What I need from you

Four things:

1. **Get me inside the ThinkPad.** The QR sign-in, then `claude remote-control`. Step 1 is where I'm most useful in
   person, and every later step goes faster when I can see your real screen and your real sensors.
2. **Your wallpaper.** Pick the picture you want as the room. It stays on your machine, not in the project.
3. **The palette.** Your mock-up is neon magenta and cyan. Kas's own colours have been green and amber, with the rule
   that amber means her and your word. I'd suggest: **amber stays "Kas and your word"**, cyan for the computer's
   selections and links, and the glow colours come from your wallpaper. But it's your desktop.
4. **The name for the look,** or just "Kas", since it's now the only one.

## 16:30 · What I'll protect while we change everything

The big risk with a redesign is losing what was right. So these stay fixed, and the tests keep them fixed:

- **Readability over beauty.** Glass is pretty, but every word stays at least 4.5 to 1 against what's behind it, and
  the backing darkens automatically over a bright wallpaper.
- **Every colour has a word or a shape,** so nobody needs colour to understand state.
- **Keyboard first.** Every part of the rail, the bars and her cards can be reached without a mouse.
- **Speed.** Glass and glow must never make the desktop stall. The stall log judges, as before.
- **No picture of her.** She's present through words and light, not a face.
- **Her name is Kas,** and internal words stay inside the code.

## 18:00 · What it'll feel like

You'll turn on the ThinkPad and see your room: a city at night, or whatever you choose. The rail on the left with your
folders. The time at the top right, the meters breathing quietly. GIMP open on the left, your pictures on the right,
glass with the city glowing through. One thing set aside as a card in the corner. At the right edge, a small word:
"Kas, quiet". You type at the bottom, "show me my system", and the answer floats up beside you: CPU, GPU, RAM, in
words and numbers. You ask her to tidy your downloads, and a card floats in with two buttons. You press one.

It feels like your computer, and she feels like she's in it with you.

## 19:30 · Close

That's the plan: one desktop, the whole screen, one rail, glass windows, and Kas on the desktop where she belongs. The
model proposes. The desk disposes. And now the desk is the whole screen.

Get me in, and let's start with step 1.
