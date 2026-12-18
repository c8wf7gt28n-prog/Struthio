# Room atlas

Edit these CSVs to change the geography and inspection text used by the current game. The native kernel receives room definitions and typed links through the generated atlas.h. The browser uses the same room IDs, connections, view keys and captions through atlas.json.

From the project root, run the first command to check the authored rooms. The second also builds the expanded atlas.

```sh
python3 world/tools/validate_world.py world/data
python3 world/tools/validate_world.py world/data --expand --header build/atlas.h --json build/atlas.json
```

## The sixteen story rooms

- rooms.csv assigns a stable ID, code, name, sector number, view count and optional systems. Use a vertical bar between systems. The kernel supports names up to 23 bytes. The authoring format uses ASCII. Sectors A1 through A4, B1 through B6, C1 through C4 and D1 through D2 take indices 0 through 15 in that order.
- views.csv has one row for each index from zero to the room's view count less one. Write a short observation that holds across all story states. Use a different key for each camera in a room. The browser can show a caption for a new detail even when the same artwork stays on screen.
- edges.csv lists both directions of every door, lift, ladder and crawlspace. A separate pipe, drain, sound path, observation or memory link can connect the same pair. Those links describe the space. The story applies heat, flooding, power and observation effects to groups defined in rooms.csv.
- The open field defines baseline connectivity. The story checks additional conditions for the service lift, last stair and district entrances when you play.
- Keep the IDs and view indices stable when changing a caption. Code and saved commands refer to those numbers.

## The outer districts

The expanded atlas adds 496 procedurally generated rooms. Each district uses one row of districts.csv for its name and vocabulary. The two captions at each site come from the paired templates in observations.csv with the district's own material, fixtures, tool and small objects. There are 31 template pairs reused across 16 districts. The route generator uses a fixed order for each district, so a rebuild preserves its geography.

Each district occupies five rows of six sites and a single site on the sixth row. The row numbers and positions below start at zero. A district's first site connects to the story room with the same district index. Site 29 leads to site 0 of the next district, with a return passage. Site 30 is a dead end below site 24.

The kernel ID equals 16 + 31 × district + site. Display codes use one-based numbers. For instance, R01-01 is ID 16, while R16-31 is ID 511.

Every district has 30 connecting passages plus five extra links that form loops. Each passage has a return route. The first 512 rooms have 609 two-way passages and eight additional system or memory links, totaling 1,226 directed edges.

## Below the districts

Each R district has a ladder at its first site. Follow it down to Dispatch, then Pumpworks, then Lodgings. All three landings are at the first site of their deck. A deck has 32 sites arranged in four rows of eight. Each deck gets a different connected maze with five loops. Doors only link orthogonal neighbours on the same deck.

| Deck | Codes for Chalk Quay | First room ID | Sector in Chalk Quay |
| --- | --- | ---: | ---: |
| Dispatch | N01-01 to N01-32 | 512 | 32 |
| Pumpworks | N01-33 to N01-64 | 544 | 33 |
| Lodgings | N01-65 to N01-96 | 576 | 34 |

For zero-based district, deck and site numbers, the room ID is `512 + 96 * district + 32 * deck + site`. The sector is `32 + 3 * district + deck`. The last address is N16-96, room 2,047. Each deck has 36 two-way doors. Counting all 48 ladders and all earlier passages, the full atlas has 2,048 rooms, 4,778 directed links and 5,651 views. The generator appends the new rooms and links after the earlier 512-room layout so the old numbering and neighbour order remain stable.

### Writing a room

Edit the 96 rows of **night_sites.csv** to change the room titles and the three lines of an observation. The stair always comes first in each set of 32 rows. The remaining 31 entries rotate together from district to district. The vista introduces something, the detail rewards taking a closer look and the reverse shows what was behind Kas or on the other side of the object.

The motifs in **night_motifs.csv** follow the same order as **districts.csv**. A first name, occupation, emblem and familiar smell turn up on different floors of the same district. In Chalk Quay the ferryman, gull and smell of tar recur. The Remittances desk has a money order for Eda covering six minutes. Down in Lodgings, Soft Corner turns up Eda's name against six minutes of work and a little pocket stitched into a bedspread.

Use the column names in braces, such as `{first}` or `{job}`. Keep a noun singular after an article and a sound source plural after `the {sounds}`. District materials such as `{residue}` are also available. The room title has to fit with the longest district prefix, a space and a total of at most 23 characters. Check the full expansion after changing a motif. It tests every rendered caption against the 70-character limit.
