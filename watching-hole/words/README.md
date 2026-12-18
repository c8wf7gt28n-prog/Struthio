# Writing for Kasandra

Keep the first version of an entry. If Kas learns something else, give her a margin.

## Three people at the glass

Kas tests a suspicion with whatever is in reach. Let her try it before she explains it. She can miss a stitch, dislike what she learns or make a joke at her own expense. Keep the observer outside her head. When the narration says what she did, it should be something someone watching the glass could see or hear.

Eight already knows her way around. She can tell Kas where to put the key, arrange a bed and take the mickey out of her before breakfast. A note can finish a conversation from three rooms ago.

Ten has been waiting long enough. Give her the first question about the ticket. When someone assumes she needs carrying, let her hand them her coat. Check every line at the ferry once with Eight aboard and once without her.

## Four voices

**Under the picture** she can afford 14 words. Give her something worth saying aloud.

> Same word. Leave the room. Leave the lamp on.

**In her own hand** she can take 72. A small practical experiment gives her room to think.

> I can draw the room with the lamp in it. I can draw the room with the lamp out. I keep trying to draw where I'd be standing to tell the difference.

**On a found paper** the building allows 120 words. A record of who paid for an hour, who signed for a spoon or where a pair of boots was returned can give away more than an explanation.

> The owner asked that the blanket be left open on the bench so that the person coming to fold it would have something to do.

The 16 papers form one mystery. The kitchen note explains the turned corner. The time sheet at the hatch leaves the maker of the bed unaccounted for. Keep that uncertainty when editing.

**The night post** carries private letters between the people who keep the building running. The writer has at most 120 words. Kasandra can reply in 72. Each exchange can be found first or last. A name, an ordinary task and one detail that troubles the writer can carry an entire letter.

> I owe you the price of a crossing. You were on the bow when we cast off. By the time I got my pole out of the mud you were up on the bank holding the painter.

Read all 16 in the standalone book under **Found papers → Night post**. In the game, visit a night deck to learn two words and recover its district's letter to connect all six words to the correspondence. The in-game book reflects what was known at the selected turn.

## The Night Ferry

Select **The Night Ferry** in the dictionary or the line builder. The fare opens the first pair. The three pairs at the piers can arrive in any order. Kas gets each when she listens, so the notebook can never answer the cabin puzzle for her. The last two pairs belong to meeting the passenger and finishing the crossing. Both endings share the same words. Keep the notes true for either one.

> I offered her my arm. She put her coat on it.

## The Fourth Place

The plank opens the first pair of words. Each object at the table opens another pair when it reaches the right guest. Kas can set the four places in any order. Each noun carries a new note back to an earlier page. Both words must be known for that link to appear.

Try **The Fourth Place → boat → New note on “fare”**. Read the first lines about the boatman who showed a child exactly where half a fare would take her. The open note below them is in Kas's own hand, written a crossing later.

> I put my finger down in the exact middle of the plate. She brought the boat alongside and held it quite still against my nail till I was ready to come back.

## The Deep End

Try **The Deep End → eyelet** after looking inside the left shoe. When the water goes down, return to this word. **Full** and **Empty** hold the camera by the ladder. Read the margin added by **print**. A later margin in Eight’s company returns to the same eyelet.

The six pairs follow the shoe, valve, sleepers, booth, crossing and return to the water. Both choices have the crossing. The first refill unlocks the last pair. They stay with Kas when she opens the passage again. Select a turn before that swim in History to see the earlier book. The new paper at the booth belongs to the attendant.

## Service doors

Take an impression, exchange settings, travel by a service passage or have Kas mind the lamp for an hour. Each earns an independent word pair. The room under the lamp is always Warm Wall, from a different angle for each pair. Return after the flood or after setting all four places to compare pictures. The service passage has its own paper.

Try **rub** after Kas has minded the lamp. If both memories are present she has written a second ending to the story of the dog.

## The Hours Between

Eight lends Kas a way of measuring time. A visit can leave something on a table or on the step. A tree can put out a leaf while nobody is watching. In History, each turn carries only the words and comparisons Kas has earned by then.

Under **The Second Cup** open **slat** and compare **Catch** with **Closed**. The reader stays outside the shutter. **Open** appears after a quiet wait. If you interrupted her on another occasion, go to **fasten** for Kas's account of the knock. Come back to **chip** when she knows a greeting.

Under **Salt Orchard** try **leaf** at several stages of growth. The first four pictures return to the same trough. **Pear** makes a small change to a shopping list in **inside**. Both words must be available to see it. If Eight has a share, read the new entry under **In her hand**.

The standalone book includes all paths and all 16 new illustrations. In the embedded reader the same pictures come from the game's one-bit originals, using the book's two ink colours.

## Sources

Edit the tab-separated tables here. The alphabetical table at the root is an export. The stable key for each piece of writing is its ID. Use printable ASCII, one record per line, literal tab separators, no surrounding spreadsheet quotes. Keep the headings and ID order.

| Source | Editing convention |
| --- | --- |
| readings.tsv | 64 separately authored readings. Unique pairs of two entry IDs. Both words must be known. Up to seven title words, fourteen speech words and eighty-eight notebook words |
| afterthoughts.tsv | A third complement and a third independent ending for every verb in builder order. Check all 54 combinations by ear |
| rooms.tsv | r00 through r15 correspond to the numeric rooms. Each has noun a and verb b |
| districts.tsv | d01 through d16 follow the district order. One word pair per district, shared across its 31 rooms |
| night.tsv | n01 through n48 follow the same district order, with Dispatch, Pumpworks and Lodgings in each district. One word pair per 32-room deck |
| address.tsv | a00 through a05 pair a noun with a verb for the saucer, four bridges and ticket window |
| address_builders.tsv | Six sets of complements and endings for the Second Address verbs |
| ferry.tsv | f00 through f05 follow the fare, Whisper Vault, Weir Gardens, Bell Foundry, the passenger and the choice. Each has noun a and verb b |
| ferry_builders.tsv | Two complements and two independent endings for each of the six ferry verbs |
| table.tsv | t00 through t04 pair the table and each of its four settings with a noun and a verb |
| table_builders.tsv | Two complements and two endings for each supper verb |
| table_margins.tsv | Each new noun ID points back to an older word. Read the new note after the old one |
| deep.tsv | b01 through b06 for The Deep End, h01 through h04 for the service doors. Each pairs a noun and verb |
| deep_builders.tsv | Two complements and two endings for each new verb |
| deep_gates.tsv | Each row grants two words at the selected turn. The last two columns choose a plate for the noun and the verb |
| deep_views.tsv | Captions and image descriptions keyed to the 24 new plates. The reader compares matching angles when later memories are available |
| deep_margins.tsv | Each noun adds one note to another word when both are known |
| deep_papers.tsv | Two papers for the booth and the service passage |
| hours.tsv | Four noun and verb pairs for the visits and four for the Salt Orchard |
| hours_builders.tsv | Two complements and two endings for each new verb |
| hours_gates.tsv | Two words per row and an illustration for each |
| hours_marks.tsv | Additional history bits that open a note or picture with no extra word count |
| hours_views.tsv | Reader captions, button text and accessible descriptions for plates 313 to 328. A tilde marks an additional history bit |
| hours_echoes.tsv | Nine notes in Kasandra's hand. Each requires a marked event and an available entry |
| hours_margins.tsv | Eight cross-references to earlier words |
| hours_papers.tsv | Two recovered papers about a repair and a school plot |
| letters.tsv | l01 through l16 follow the district order. Each row contains a short title, a letter and Kasandra's reply. Use a vertical bar to start a paragraph |
| earned.tsv | e00 through e15 are event words |
| events.tsv | Conditions read from game/game.c at the selected history turn. A min test compares against a threshold. A mask test looks for a set bit. Art indices refer to the packed plates, with bell progress drawn by the engine |
| documents.tsv | One found paper per inner room. A vertical bar starts a paragraph |
| margins.tsv | The id is an event word. The entry column points to an older word. Both have to be available before the new handwriting appears |
| builders.tsv | Two complements and two independent afterthoughts per local verb. Add the preposition to the complement if the verb needs one |
| night_builders.tsv | The same columns for the 48 night verbs. Use the deck ID without the a or b suffix |

The forms field uses vertical bars. Nouns take singular and plural. Verbs use base, third-person singular present, simple past, past participle and the -ing form in order. Repeat identical forms to keep the positions stable. For instance, `grind|grinds|ground|ground|grinding`. The reading desk displays each spelling once. An adjective can take one form or three degrees.

## Try an edit

Change the second ending of r00 in builders.tsv. Read it beside all three complements and after each of the six openings. A good ending can follow a plan, a habit or a memory. If an ending says the action has already succeeded, it may sound wrong after “I can”.

Run these commands from the project root.

```sh
make words
make html
make browser-test
```

The first command needs Python 3, Make and a C11 compiler. It checks every combination, compiles the portable text, and decodes each row for comparison. The second also needs Node.js and Zig or Clang with wasm-ld. It rebuilds both offline pages from the new writing and game art. Keep the included sample saves in place. The optional last step needs Chromium and Playwright.

Edits go to the build directory. The HTML files are written at the project root. Run `python3 tools/release.py ../new-transfer` after the build to package the game with its embedded reader. The standalone word book is in 03-Source when you request the complete set.

## Words and storage

The natural-language dictionary is the set of headwords, forms, definitions and passages. The concordance lists words that occur in the prose and which passages use them. The compact bank has a separate dictionary of repeated byte sequences. They can be whole words, parts of words or phrases. See [the bank format](FORMAT.md).

The compiled directory in the release holds snapshots. To use fresh results after changes, use the files in build. The 6,210 line previews are assembled when requested from 115 verbs, six openings, three complements and three endings. Only the reusable pieces go into the bank.

No handset measurements are implied. The browser uses the structured text directly. The C reader can fetch a single text row without loading the entire expanded story into a buffer.
