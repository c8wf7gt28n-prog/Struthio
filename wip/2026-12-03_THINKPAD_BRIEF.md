# Brief for the Claude session on the ThinkPad: tonight's build

*Paste all of this into the ThinkPad session. It continues from your REPORT.md.*

---

You're continuing on my ThinkPad. You've already fixed Vulkan, the clock and the Windows key, and found that the X
crash is a Kas bug in Qt's dock layout. Tonight, please build what follows, **in this order**, and stop at whatever
point the night ends.

## The ground rules

1. **Work on the installed program, carefully.** Kas lives in `/usr/lib/graphite` (Python and Qt). Before you touch a
   file, copy the original to `~/kas-lab/backup/` with the same path. After each change, write a patch:
   `diff -u backup/FILE /usr/lib/graphite/FILE > ~/kas-lab/patches/NN-name.patch`. The patches are how these fixes
   get into Kas's real repository later, so every change needs one.
2. **Test before you call anything done.** Run Kas's own tests for what you touched, offscreen:
   `cd /usr/lib/graphite && QT_QPA_PLATFORM=offscreen HOME=$(mktemp -d) python3 -B -m unittest tests_integrated.test_NAME`.
   Then I'll try it on screen.
3. **Root:** you have temporary sudo. Tell me before anything that changes the system outside `/usr/lib/graphite` and
   `~/kas-lab`. At the very end, remove `/etc/sudoers.d/90-kas-lab`. I'll change the root password myself.
4. **Kas's rules don't change:**
   - Her public name is **Kas**. Never "Kasandra", "Graphite" or "staC" on screen. It's "**Apps**", never "Programs".
   - **No picture of Kas,** ever. My wallpapers stay on my machine and aren't part of Kas.
   - Every colour also has a word or a shape.
   - The model proposes, the desk disposes: nothing changes without my press. Every card has two buttons. HALT stops
     her work and nothing else.
5. Keep `~/kas-lab/REPORT.md` up to date as you go: what you changed, the patch name, what you tested, and what's
   left.

## Part A: Kas 1.1.8, the fixes (do these first)

1. **The dock crash.** You found it in `QDockAreaLayoutInfo::next` on a deleted dock. Suspect `system_dock_qt.py`, which
   deletes a dock that "can't stand" while it may still be in the main window's layout. Fix it properly: remove it
   from the layout with `removeDockWidget`, then `deleteLater`, never a plain delete. Check every other place that
   deletes or reparents a `QDockWidget`. Then try X **without** `/etc/X11/xorg.conf.d/20-kas-safe.conf`, by moving it
   to `~/kas-lab/backup/`, with `PYTHONFAULTHANDLER=1`, so acceleration comes back. Tell me before you do this,
   because it restarts my screen.
2. **Held work must speak.** When work is held, the Brain room and her answers show `WORK_HELD_USE_EXPLICIT_RESUME`.
   Replace that everywhere I can see it with plain words: "Held. Press Resume on the bar to continue." A model load
   while held should say so, not do nothing.
3. **The Brain room must say why.** "Choose model file…" should never sit silently. Show every step and every refusal
   (held, on battery, a brain change already running) in plain words.
4. **The backend.** Make sure Kas uses Vulkan by default when a Vulkan device answers.
5. **The Windows key** fix you made: make it part of Kas's own Fluxbox key settings (whatever `kas-session` installs),
   not just my personal file.

## Part B: the full desktop, first steps (only after Part A works)

This is my new design, and it becomes the only desktop. **The whole screen is the desktop.** The wallpaper is the
room, and apps float on it as windows. It's amber and teal on near-black: amber is Kas and my word, teal is the
computer.

Build these steps only. Each one must leave me with a working computer:

1. **Glass.** Install `picom` (ask me first). Configure dark translucent windows with rounded corners, soft shadows
   and a glowing edge on the active window. Start it from Kas's session. Title bar buttons in Windows order:
   minimize, maximize, close.
2. **The top bar.** A thin dock across the top that apps never cover, holding:
   - on the right, the clock and date, then Wi-Fi and sound icons, then thin meter sparklines for CPU, GPU, RAM and
     disk, read from real sensors (`/proc`, `/sys/class/drm/*/device/gpu_busy_percent`);
   - on the left, **app pills**: one rounded pill per running or minimized app, with its icon and name. Click to raise
     or restore. Minimizing an app keeps its pill there.
3. **The rail** (if time allows): one master navigation down the left edge, always on the desktop, as a lined tree.
   - **Machine:** Home, Desktop, Documents, Downloads, Music, Pictures, Videos and the drives.
   - **Cabinet:** Apps, Projects, Games, Media.
   - **Settings:** Appearance, Network, Sound, Power, System, About.

   Each item opens its window.

**Not tonight:** moving Kas onto the right edge of the desktop, and retiring the old window. Those come next.

When you stop, leave me a short summary at the top of REPORT.md: what's done, what's tested, what's left, and the
list of patches.
