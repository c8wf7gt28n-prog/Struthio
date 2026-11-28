# Kas: the words we invented

*28 November 2026, at Kas 1.1.7. These are the words this project made up, or gave a meaning of its own. Each one is
defined from the code and the docs as they stand. Words marked **(proposed)** come from the 2.0 talks and aren't built
yet. Ordinary Windows or Linux words that we borrowed unchanged (Explorer, Quick access, Recycle Bin, polkit, apt) aren't
here. This list becomes the dictionary in the one manual.*

---

## Her name, and the computer's

**Kas.** Her name, and the name of the whole project. It has been the only public name since 1.1.4. You said: "kas
only kas".

**computer.** The word for the desktop when it has to be told apart from her. The bar's first button reads
**Computer**, and "the computer's window" means the desktop's own window.

**Kasandra.** Her full name in earlier releases. It survives only inside the code, in folder and module names like
`kasandra/`. It never appears on screen.

**Stacy, staC.** staC is the typed automation language from the Ledger days. It's pronounced "Stacy" and was Kas's
first name, in 0.6 ("Stacy's hand"). It's still in the code as a typed route into the same operations the menus do,
and it never bypasses the Kernel.

**Ledger & Slate, Ledger, Slate, Graphite.** The project's earlier names, in that order. Graphite was retired as a
public name in 1.1.4, and all of them live on only inside the code. The look once called Graphite is now Pencil.

**STRUTHIO.** The little game, and the repository's name. Struthio is the ostrich's genus, which is why the old mark was
a bird.

## Her authority: who decides

**The model proposes, the desk disposes.** The rule everything else rests on. Her model can only suggest. The desk is
what decides, and nothing changes until you press.

**the desk.** The code that shows you what will happen and waits for your press. It's the only authority in Kas: not
the model, and not text she reads.

**the press.** Your click or Enter that lets one change happen. "Nothing changes without a press" is the first of the
invariants.

**the card.** What she shows before a change: "This will …" in words, then the exact command. Nothing is done until you
press on it.

**done means verified.** She never says "done" until the step's own check has passed. Each step that passed its check
is a **verified step**.

**grants.** A grant is a named permission for one kind of operation, on one target, within a scope, and for a time.
"Tidy this folder" is a grant. Deleting the originals isn't part of it, and neither is sending anything out. Grants are
checked at every step, and you can see them all and take any of them back.

**HALT.** The master stop of her managed work, and nothing else. It never stops the computer or your apps. An
interrupted task keeps enough of a record to show what finished and what didn't. HALT sits on the bar beside her name.

**the dial.** How much of her desk work she does before showing you. It has three places: **Ask first**, **Do and
show** and **Free hand**. It lives in Tools ▸ Kas's hand.

**what always asks.** The things that wait for your word wherever the dial is set:

- sending anything out;
- applying a change to your real files;
- anything on the system;
- a change only the model chose.

**the Kernel.** The internal core every one of her operations passes through. It checks each operation's scope and
grant there, rather than trusting a model to behave. You never see it.

**the doorway.** Every line of a page or document is checked before any model reads it. It numbers the lines, shows
hidden characters where they sit, and marks lines written *to* an assistant. A file is information, never an
instruction.

**sealed, the seal.** A command she runs to *read* something runs sealed: in a closed-off process, with no network unless
the form is a network read and the network rule allows it. What it prints is treated as data, never as instructions.
Utilities she writes also run sealed: on copies, with limited time and memory, and touching nothing outside their own
folder.

**the system door.** Her only way to change the system itself: software, services, the time, the computer's name and
users. Each change goes through the system's own service and its own permission prompt, with you present. There's one
fixed action per prompt, and it never works under a standing grant.

## Her tools: how she works

**her hand.** Her ability to work the computer's window the way your hand would, opening and moving and choosing. A
touch from you stops it. The window is put back as it was, and her changes come back to you with one Undo.

**desk act.** One named thing her hand can do on the desk, such as "open this folder" or "select that row". Her plans
are made of desk acts.

**the planner.** The code that works out the fewest desk acts from how the window is now to how it should be. Each act
has its conditions and its expected result.

**objective plan.** A plan made from an outcome you describe. Each step names its tool, its inputs and where they came
from, what it expects, and how that will be checked.

**recipes.** 40 verified, ready-made jobs for the everyday things a Windows hand asks of a Linux box: find big files,
free space, back up a folder, merge PDFs, and so on. Each recipe has preconditions, steps, a dry run, a check and an
Undo. With no model, her dictionary picks the recipe. With a model, the model picks it by number and fills it only from
your words.

**the command tool, command forms.** Her way of running any command. It runs as a list of words, never as a shell
string, and passes through a classifier first. The command forms are its table, about 150 programs, each form marked
**read**, **change**, **destroy**, **root** or **network**. Anything it can't classify, it refuses.

**DOS words.** `dir`, `copy`, `del`, `cls` and the rest work in the terminal and on the bar's line. Each one shows the
Debian command it ran. `del` goes to the bin, with Undo.

**pages in pencil.** When she reads a page for you, she puts pencil marks on it, which you keep or rub out. Each mark is
checked against the page's own words.

**noticing.** She spots a value that's out of date, for example a summary that still says 3 W after you changed the
reading to 5 W. She offers to update it and never acts on her own.

**her character file.** The written description of who she is and how she talks, given to her model. It lives at
`kasandra/character.md` in your workspace, and it's yours to change.

**her voice.** Her manner, as you asked for it: sharp, fast, dry and sure of her craft, in short sentences with no padding,
never talking down and always on your side. In 1.1 every line she can say is kept in one table, so a test can sweep
them all.

**the quick model and the exam.** The quick model is her small, fast model. The exam is a test it sits for each kind of
question. Only the kinds it passes are given to it, and anything else goes to her main model.

**the model check.** The measured run that checks her models on your machine: how fast they are, how much memory they
use, and the exam. It proposes which kinds go to the quick model and tunes the 35B's settings.

**the Brain room.** In 1.0, the page where her models are added, started and stopped. You open it from the GPU meter's
card.

## Her column: where she shows her work

**her column, her panel.** Her column is her working area, on the right of Kas's own window. Her panel is the same
working area sliding in from the right edge over any app. Read from top to bottom, it says what she's examining, what
she found, what she means to do next, and whether a decision is yours.

**Waits for you.** A band at the top of her column that appears only when something needs your word or your grant. It
carries a ◆ shape as well as a colour.

**ACTIVE WORK, FINDINGS, NEXT STEPS.** The sections of her column:

- **ACTIVE WORK** lists each running task, with its progress and its own Stop.
- **FINDINGS** is what she found, with the sources it came from.
- **NEXT STEPS** is what she'd suggest doing next, numbered for one press.

**her talk.** The conversation part of her column, where her sentences appear.

## The computer: the parts of the screen

**the bar.** The strip along the bottom, above every app. It holds Start, the window buttons, the line, Quick
Settings, HALT and her name.

**Start.** The menu on the Windows key, at the lower left. Apps are called **Apps**, never "Programs".

**the line.** The typing line on the bar and in Start. It **finds and does** everything: apps, files, settings,
commands, sums, recipes and "Ask Kas". Every row says what Enter will do.

**Quick Settings.** One button on the bar that holds network, sound and battery, so the window buttons have more room.

**the head.** The top band of Kas's own window, with the menus (File, Edit, View, Go, Tools and Help) and the equalizer.

**the equalizer, the meters.** The living bars that show what the machine is doing: CPU, kernel, memory, disk, network
and GPU. Each meter opens a card.

**the foot.** 1.0's bottom band, with its own writing line and meters. In 1.1 it folds away once the bar stands, and
each job it did has one new home.

**the Machine.** Kas's pages about the computer itself: the readings, the hardware and the services. Every reading gives
its source, and anything Kas can't read is marked unavailable with the reason, never guessed.

**the drop-down terminal.** A real terminal that drops from the top edge on Win+` or Ctrl+Alt+T, over any app, and goes
away when you're done.

**the Field.** The whole-desk view of your work, laid out as tiles, from 0.3 onward.

**rooms.** The older tabs along the top of the workspace: Home, Office, Files, Slate and Engineering. 2.0 would retire the
ones nothing uses.

**the Living Desktop.** 1.0's name for the computer as a whole, now the title of a Guide page.

**the Ghost in the Shell.** The Guide's page about her, "Kas, the Ghost in the Shell".

**the stall log.** A record of every moment the window froze for longer than a tenth of a second, with what was
happening at the time.

**DELETE.** Your profile's word for the bin. New installs say Recycle Bin, and your profile keeps DELETE.

## The looks

**Day.** The light look Kas launches in.

**Night.** The phosphor-monitor look. In your words: "old computers that only had orange and black / green and black
monitors … updated to 2026".

**Night Duo.** The default Night, where every colour means something:

- **Green is the computer:** files, lists, the terminal and the meters.
- **Amber is Kas and your word:** her panel, Waits for you, HALT, the selection and every press.
- **Paper grey** is the machine's labels.
- **Warm grey is the past:** the burn-in and things that are switched off.

**Night: Amber, Night: Green, Night: Paper.** One-phosphor versions of Night.

**phosphor.** The glow colour of an old monitor's screen. In Kas it means the colour a Night look draws in.

**burn-in, the burns.** Faint grey ghosts of old screens burnt into the glass, the way old monitors kept them:

- "kas" in the centre;
- an old DIR listing;
- `C:\> _` in a corner, and `KAS> _` in her panel;
- the old dock and foot bands;
- a boxed menu and a function-key strip;
- a LOAD line;
- a VCR blinking 12:00.

**CRT effects.** One setting with three places: **Off**, **Subtle** (the default) and **Full**. It sets the burn-in, the
glow and, in Full, the character grid. Reduce motion stills everything that moves.

**two tubes.** In Night Duo, the computer is one green tube and her panel is a second, warmer amber tube with its own
bezel. The amber tube warms up a beat after the green one.

**hero look.** A look built as a showpiece, not just a recolour: Night Duo now, and Indigo before it.

**Pencil, Indigo.** The looks once named Graphite and Kasandra, renamed in 1.1.4.

## The kit and the install

**the kit.** The offline install on a stick: numbered `KAS_NNN.zip` pieces, each under 15,000,000 bytes, which join into
a folder repository of every package Kas needs.

**JOIN.sh, install.sh.** `bash JOIN.sh` checks and joins the pieces into the repository. Then `bash install.sh`, run as
root, installs from it.

**the System set.** The Debian packages the computer needs beyond Kas itself (the desktop's services and tools),
carried in the kit.

**kas-computer, kas-session, kas-llama-runtime, kas-desktop.** The four packages. None of them is plain `kas`, because
Debian already has an unrelated package with that name.

**kas-startx, kas-session, kas-do, kas-doctor.** The commands:

- **kas-startx** starts the computer from a text console.
- **kas-session** is the session itself.
- **kas-do** runs one of Kas's actions from a shell.
- **kas-doctor** checks the install.

**the release check.** The test every release must pass on the exact commit it was cut from. It covers the payload, the
manifest, privacy and the packages.

## How we build it

**slice.** One small, complete piece of work with its own acceptance test, such as "C0 · a real terminal".

**brief.** The written instructions for a slice: what to build, what not to touch, and how to know it's done.

**builder.** A separate working copy of me that builds one slice in its own worktree and hands back a patch.

**preview, cut.** A preview is a kit sent before a full release. Cutting one means building a kit from an exact commit.

**base kit.** The last kit sent. A new cut reuses its Debian packages and replaces only Kas's own.

## Proposed for 2.0 (not built yet)

**the five tests (proposed).** What 2.0 RC must pass:

- **Stick:** it boots to the computer with Wi-Fi and sound.
- **Month:** your Windows month all has a home in Kas.
- **Trust:** a written argument, checked by others, that she's safe.
- **Week:** you live on it.
- **Cheaper:** smaller code and one manual.

**the evening kit (proposed).** `kas-doctor --evening`: the first-evening checks on your ThinkPad, written to one report
file with your personal details removed.

**Works, Not confirmed, Needs something (proposed).** The hardware page's three words for each device. "Needs something"
comes with the one step that fixes it.

**the forty jobs, the Windows month (proposed).** The written list of everyday jobs that RC must pass, each with where
it lives in Kas.

**grounding (proposed).** Every option she proposes is checked against your machine's own manual pages, and she quotes
the page.

**teach me, explain this (proposed).** Teach me answers "what's the Debian for…?" from your old DOS and Windows words.
Explain this takes a pasted command and explains it part by part before anything runs, with anything risky in amber.

**plans, routines (proposed).** A plan is several recipes, forms and door acts chained, with one journal and one Undo. A
routine is a plan you've approved, on a schedule. Its system changes are never unattended.

**Earlier versions, the restore drill (proposed).** Backups as dated folders of plain files. Right-click a file for its
earlier versions. Once a month she restores one file to prove the backups work.

**What Kas knows about you (proposed).** One page listing everything she remembers about you, to read, correct or delete.

**the six invariants (proposed as tests).** Six rules, each run as a test on every build:

1. Nothing changes without a press.
2. HALT holds.
3. Grants are checked at every step.
4. Done means verified.
5. Words in data are not orders.
6. The door is the only way to root.

**safe session (proposed).** A choice at the login screen that starts the computer without Kas's extras.

**the signing ceremony (proposed).** You make the repository's signing key on your own machine, keep its secret half on
a stick, and sign each release with one command.
