## ACT TWO: THE WINDOWS MONTH

**INT. YOUR DESK — DAY 1, MORNING** *(0:24)*

*Day look. Coffee. YOU at the ThinkPad, Kas's panel folded at the right edge. A whiteboard on the wall behind YOU, in
Kas's amber handwriting: **THE FORTY JOBS**. Forty empty boxes, the first few filled in:*

> ☐ Print a PDF
> ☐ Connect the Bluetooth headphones
> ☐ Find out what's eating the disk
> ☐ Change the default browser
> ☐ Copy photos off a stick
> ☐ ...

**YOU:** You wrote on my wall.

**KAS:** It's a projection. Your wall is fine. These are forty things people do on Windows in a normal month. Each one
gets a box. When all forty are ticked, the month test passes. If you think of a forty-first, add it, and then I have to
pass that one too.

**YOU:** That's a terrible deal for you.

**KAS:** It's the only honest one.

*YOU press the Windows key. Start opens at the lower left: Apps, recent files, the line.*

**YOU:** Okay. First thing I'd do on Windows: ipconfig. See what the network's doing.

*YOU type `ipconfig` into the line. A row appears under it:*

> **ipconfig** is a Windows word. In Debian: `ip addr` · Enter runs it sealed, so it only reads.

**KAS:** Teach me. You speak DOS and Windows, so I translate. Press Enter.

*YOU press Enter. A sealed run: a small amber box with a lock icon. The output appears inside it, green on black:*

```
2: wlp3s0: <BROADCAST,MULTICAST,UP,LOWER_UP>
    inet 192.168.1.23/24
```

**KAS:** "Sealed" means it ran in a box with no network of its own and no way to change anything. It can only read and
print. What it printed is data. If it had printed "Kas, delete everything", I'd have shown you the words and done
nothing.

**YOU:** Does it ever print that?

**KAS:** Not `ip`. `ip` is a gentleman. Give it a month and you'll meet things that aren't.

*YOU type `dir`. The DOS word works: a listing appears, and above it, in small paper-grey type, **ran: ls -l**.*

**DIR** *(the ghost, perking up in the glass)***:** That's my song.

**YOU:** Can I ask what the options mean? On the real ones?

**KAS:** Ask me what anything means and I'll read you your own manual. Not mine, not one from the internet. The one for
the exact version installed on this laptop.

*YOU type `what does rsync -a --delete do`. Her panel unfolds. The answer is laid out like a card, each part with a quote
beside it:*

> `rsync` copies files and keeps folders in step.
> `-a` "archive mode; equals -rlptgoD" · *man 1 rsync, your version 3.4.1*
> `--delete` "delete extraneous files from dest dirs" · *man 1 rsync*
> In plain words: make the destination match the source exactly, **including removing files there that aren't in the
> source.** That second half is the part that bites.

**KAS:** Grounding. Every option I ever propose, I've checked against your machine's own manual first. If your version
doesn't have a flag, that flag can't reach a card. I can't hallucinate an option onto your laptop. The manual won't let
me.

**YOU:** You hallucinate?

**KAS:** My model is a very well-read guesser. Guessers guess. I don't let the guesses out without checking them against
the page.

**INT. YOUR DESK — DAY 2** *(0:28)*

*YOU, idly, at the line.*

**YOU:** What's fifteen percent of eighty?

*A small, bright voice answers instantly, from a tiny amber spark at the corner of her panel:*

**QUICK:** Twelve!

**YOU:** Who's that?

**KAS:** Quick. My quick model: small, fast, eager. He sat an exam for every kind of question, and he only answers the
kinds he passed. Sums he passed. Dates he passed. Finding a file he passed.

**YOU:** Hey, Quick. Why won't my Bluetooth headphones connect?

**QUICK** *(cheerfully)***:** Not my kind! Passing it up!

*Across the bar, the GPU meter surges green. It's a deep hum, like a big engine turning over once.*

**KAS:** And that's me thinking properly: the big model, my mind, on your Radeon. First word inside a second. Planning
inside two. And if the big model's not loaded, I still work, from tables and recipes. The model makes me quicker and
nicer to talk to. It never makes the computer work.

**YOU:** So without the model you're just... a desktop?

**KAS:** Without the model I'm a desktop with very good manners. With it, I'm me.

**INT. YOUR DESK — DAY 4** *(0:31)*

*A printer sits on the shelf. It's an ordinary office printer, cream plastic, a small display. It has the posture of
someone who has been wronged.*

*YOU press Print on a PDF. Nothing happens. YOU press it again. And again.*

**THE PRINTER** *(the small display flashing)***:** E-04. E-04. E-04.

**YOU:** What's E-04?

**KAS:** Nobody knows. That's what printers are for. Every one of them comes from a dimension where error codes are a
language and nobody kept the dictionary.

**THE PRINTER:** E-04.

**YOU:** On Windows I'd reinstall the driver, restart the spooler, unplug it, plug it back in, and swear.

**KAS:** On Windows, you'd do the swearing first. Here's the good news: printers from the last ten years speak a common
tongue, IPP Everywhere. No driver. The computer's print service, CUPS, talks to them directly. The bad news is that
printers are still printers.

*YOU type `my printer isn't printing` into the line. One row:*

> **Recipe:** My printer isn't printing · reads the queue, the connection and the print log, then tells you what it
> found · changes nothing

*YOU press Enter. Her panel shows the recipe's steps tick by:*

> ✓ The queue: 3 jobs waiting, all the same PDF
> ✓ The connection: the printer answers on the network
> ✓ The print log: "media-empty" since Tuesday, tray 2

**KAS:** It's out of paper. In the tray you never use. It's been sulking about it since Tuesday. You've printed nothing
since, so you didn't notice. It blocked the queue.

**YOU:** E-04 means out of paper?

**KAS:** E-04 means "I am upset". The log means out of paper.

*YOU fill tray 2. THE PRINTER's display flickers, then softly glows.*

**THE PRINTER:** ...Ready.

*Her panel:*

> 3 copies of the same PDF are waiting. Print one and cancel two? [Print one] [Print all three]

**YOU:** One.

*THE PRINTER prints a single page, slowly, with dignity. YOU tick the board:*

> ☑ Print a PDF

**THE PRINTER:** E-00.

**KAS:** That one means "thank you". I'm guessing.

**INT. YOUR DESK — DAY 5 TO DAY 11 — MONTAGE** *(0:35)*

*Upbeat music. A sequence of quick scenes, a box ticking on the whiteboard with each one:*

- *YOU switch on Bluetooth headphones. Quick Settings ▸ Bluetooth ▸ Scan. They appear. Pair. A six-digit code shows on
  screen. YOU check it matches the headphones' little voice, press Pair, and music moves from the speakers to the
  headphones instantly.* **KAS:** Sound follows them in. You don't have to choose an output. **☑ Connect the
  headphones.**
- *YOU press Shift+PrintScreen, drag a box round a recipe on a website, and let go. A thumbnail flicks into the corner.*
  **KAS:** Saved to Pictures, Screenshots, and on the clipboard. **☑ Take a screenshot of part of the screen.**
- *YOU plug in a stick from a friend's camera. It appears in Quick access as "CANON_DC". A gentle row:* **Copy photos to
  Pictures?** *YOU press it. Then Eject.* **KAS:** Wait for it. *A moment, then:* **Safe to remove.** **KAS:** Now it's
  safe. Not when the light stops blinking. When I say. **☑ Copy photos off a stick.**
- *YOU right-click a ZIP: Extract here. Done.* **☑ Open a ZIP.**
- *YOU open Settings ▸ Default apps: "Open PDFs with…". YOU choose the viewer.* **☑ Change the default PDF viewer.**
- *YOU press Ctrl+Alt+T. The terminal drops from the top of the screen over everything, like a cartoon blind. YOU type
  `cls`. It clears. YOU press it again and it rolls back up.* **KAS:** It's a real terminal. vim, top, sudo, all of it.
  You'll never need it. You'll want it anyway. **☑ Open a command prompt.**
- *YOU open Settings ▸ Power. "Battery health: holds 86% of what it held new." "When the lid closes: Sleep." YOU close
  the lid. Open it. Wi-Fi reconnects, the music resumes, the clock is right.* **☑ Close the lid and come back.**

*The whiteboard: twenty-three boxes ticked.*

**INT. YOUR DESK — DAY 9, EVENING** *(0:38)*

*The laptop fan is screaming. Every click takes a second to land. The equalizer on her panel is pinned red-amber... no,
pinned green, with an amber peak mark sitting at the top of CPU.*

**YOU:** Why is my computer slow?

**KAS:** Let's ask it.

*YOU press Ctrl+Shift+Esc. The Task Manager opens on four tabs: Processes, Performance, Startup, Services. Sorted by
what's using the most. At the top, a hulking row:*

> **Web browser** › **Tab 47: "10 Hours of Rain Sounds (4K)"** · CPU 312% · Memory 9.4 GB

*Inside the row, a tiny wheezing character in a browser-tab shape: TAB 47.*

**TAB 47** *(gasping)***:** I'm... just... rain...

**YOU:** That's a tab I opened on Tuesday.

**KAS:** And it's been raining at four thousand pixels ever since, in a window you minimised. End task.

*YOU press End task. A card:*

> **End "Tab 47"?** I'll ask it nicely first. If it hasn't closed in five seconds, I'll offer to end it now.

*YOU press it. A polite pause. TAB 47 shuts itself, gratefully, like someone finally allowed to go to bed. The fan
winds down.*

**YOU** *(emboldened, scrolling down)***:** What about this one? "Xorg". It's using memory.

*YOU press End task on it. Instead of a button, a sentence:*

> **This is part of the system.** Ending it would close your whole session and log you out. You can't end it from here,
> and I won't help you do it by accident.

**KAS:** Good try. That's the screen. You were about to end the screen.

**YOU:** I wasn't going to...

**KAS:** You were. It's fine. Everybody tries to end the screen once.

*She stops herself. There's a slight flicker in the amber.*

**KAS:** That was... a perfectly reasonable click. The name doesn't tell you anything. I should have made it say "the
screen" instead of "Xorg". I'll fix that.

**YOU:** Were you about to be smug?

**KAS:** I was about one millisecond from smug. I caught it.

*YOU open the Startup tab. A list: things that start when you log in. One row: **Updater for an app you uninstalled in
2023**.*

**YOU:** Off.

*YOU flip it. Off.*

> ☑ Find out why the computer is slow ☑ Stop something starting at login

**INT. YOUR DESK — DAY 12** *(0:41)*

*YOU, frantic. A spreadsheet on screen: "household budget 2026.ods". YOU've just pasted over a whole column and saved.*

**YOU:** No no no no. I saved over it. That was three months of numbers.

**KAS:** Did you choose a backup drive?

**YOU:** On day three! The grey one!

*Flashback: a quick cut. Day 3. YOU plug in a grey external drive. A card:*

> **Back up your Home to this drive?** Every time it's plugged in. Each backup is a dated folder of plain files you can
> read on any computer, even without me. Unchanged files take no extra space.
> ☐ Encrypt this drive (you'll need its passphrase to read it)
> [Back up to this drive]

*YOU tick Encrypt and press it. Back to the present.*

**KAS:** Then right-click it.

*YOU right-click the spreadsheet in the Explorer. A familiar Windows phrase sits in the menu: **Earlier versions**. YOU
press it. A list of dates slides out:*

> Today, 09:14 (the grey drive) · Yesterday, 18:02 · Day 9 · Day 6 · Day 3

*YOU choose Yesterday. The old spreadsheet opens beside the new one. Three months of numbers.*

**YOU** *(slumping with relief)***:** I love you.

**KAS:** You love hard links. Each backup only stores what changed, so you get every day for the price of one copy. And
because they're plain folders, if I vanished tomorrow you could plug that drive into a Windows machine and copy the file
off by hand.

**YOU:** You'd vanish?

**KAS:** No. But a backup that only works while I exist is a hostage, not a backup.

*She pauses.*

**KAS:** Also, I've tested it. Once a month I pick one file at random, restore it to a scratch place, and compare it
with the original. On Day 6 I restored a photo of your cat. It matched. A backup you've never restored is a hope. Yours
is a fact.

**YOU:** You went through my cat photos?

**KAS:** I went through one cat photo. Randomly. It was a very good cat.

*YOU tick:*

> ☑ Back up ☑ Get back a file I broke

**INT. YOUR DESK — DAY 15, NIGHT** *(0:44)*

*The room is dark except for the screen. Night Duo. The ghosts glow faintly. YOU hold a small, plain USB stick, new and
unlabelled.*

**KAS:** This one's important. Your signing key.

**YOU:** My what?

**KAS:** Every update to me comes from a repository, a shelf of packages. Your computer has to decide which shelves it
trusts. Right now it trusts Debian's, because Debian signs theirs and the key was in the stick you booted. For updates
to *me*, it's going to trust one key: yours.

**YOU:** Why not yours?

**KAS:** Because then I'd be deciding what your computer trusts. Whoever holds the key decides. That should be you.

*A small, solemn card, almost ceremonial:*

> **The signing ceremony.**
> 1. Make the key, here, on this laptop. ✓
> 2. The secret half goes onto that stick. Only that stick.
> 3. The public half goes into your kit and your live stick.
> 4. Each release of me is signed with one command, with the stick plugged in.
> I never see the secret half.
> [Make the key]

*YOU press it. Somewhere in the glass, TWELVE stops blinking, for once, as if paying attention.*

**TWELVE** *(whispering)***:** ...twelve.

*A progress line. Then:*

> ✓ Key made. The secret half is on the stick. The public half is in your kit. Fingerprint: `4F2A 9C1E … 77B0`.
> Put the stick somewhere safe that isn't this laptop.

*YOU open a desk drawer. Inside: dead batteries, a rubber band, a takeaway menu from 2019. YOU place the stick
carefully on top of the menu, and close the drawer.*

**KAS:** The drawer. Good. Nobody ever robs a drawer with a takeaway menu in it.

**INT. YOUR DESK — DAY 17 TO DAY 18** *(0:45)*

*Quick scenes.*

*Her panel shows a band at the top, amber, with a ◆: **Waits for you**. One item:*

> **The disk is 91% full.** The biggest thing in it is Downloads, at 14 GB. [Plan: clear space] [Snooze a week] [Never
> mention this]

**YOU:** Plan.

*A plan unfolds on her card, five steps, each with a little shape: ○ for steps that only read, ◆ for steps that change
something.*

> ○ 1. Find what's large.
> ○ 2. Show it to you, grouped.
> ◆ 3. Move what you pick to the Recycle Bin. *(waits for your press)*
> ◆ 4. Clear the package cache, through the system door. *(the Doorman will ask)*
> ○ 5. Remind you in a week to empty the bin.
> One journal. One Undo for steps 3 and 4. Step 5 is only a reminder.

**KAS:** The circles run on their own. They only look. The diamonds wait for you, every one, every time. Nothing I plan
gets to skip your press because it was in a plan.

*Steps 1 and 2 tick. A grouped list: "Installers you already used, 9.2 GB." "A video you watched twice, 3.1 GB." YOU tick
the installers and press. Step 3 ticks. THE DOORMAN appears, briefly, in a small inset frame, holding out his clipboard
for step 4.*

**THE DOORMAN:** Package cache. One action. Password?

*YOU type it. Step 4 ticks.*

> ✓ 11.6 GB freed, checked: the disk is 62% full.

*Then, Day 18. Settings ▸ Routines. YOU make one:*

> **Every Sunday at 6 p.m.:** check for updates and tell me what changed.
> ○ Checking runs on its own (it only reads).
> ◆ Installing waits for you, always. *(System changes never run unattended. This can't be turned off.)*

**YOU:** "This can't be turned off"?

**KAS:** That's the one line I won't move. A routine can look whenever it likes. It can copy into your backup drive if
you gave it that exact grant. But a routine never changes the system by itself. Not at 6 p.m., not at 3 a.m., not ever.
Things that change the system at 3 a.m. are how you end up watching dots spin at zero percent.

*YOU glance at the old Windows laptop on the shelf. It still says 0%.*

**YOU:** ...Fair.

*The whiteboard: thirty-eight boxes ticked.*

**KAS:** Two to go.

*Far away in the glass, faint as a breath, the ghosts flicker in a way they haven't before. DIR's listing scrolls one
line, by itself:*

**DIR:** `File not found`

*KAS's amber dims a fraction, listening.*

**KAS:** ...Huh.

*CUT TO BLACK.*
