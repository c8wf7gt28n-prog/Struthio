# The Watching Hole · Take your story with you

Before opening a sample or moving to another device, choose **Saves → Back up everything**. Keep the dated `.whb` file with your copy of **The-Watching-Hole.html**. The game files and your own playthrough are separate. Download a new backup whenever you want to keep a later turn.

| What to keep | What to choose | How to open it |
|---|---|---|
| Game history, your written margins, the away clock setting, the fraction of a minute already counted and the Night Post route preference | Saves → Back up everything | Saves → Restore backup |
| Game history alone, including Kas’s decisions and the state of the rooms | Saves → Export save | Saves → Load save file |

Both exports capture the present, even while you’re reading an earlier turn. Anyone with a full backup can read your margins. Keep it private.

## Coming from an older edition

Players 0.19.0 through 0.21.0 share the version 17 tape slot and the WHB1 backup format. Download a backup in the old player and restore it in the new player, even if both seem to see the same story. The Loupe does not add any data to a tape. The new renderer draws your earlier turns using the same room history.

If 0.19.0 can see the previous edition’s local save and has no save of its own yet, it copies that story and its margins into a separate slot. The earlier record stays in place. Browsers can give each HTML file its own storage. Before moving files, open your old player. If you’re in History, choose **Live** so the book includes your latest turns. Use **Saves → Export save** for a `.whs` tape and **Our story → Save book** for a readable copy of your writing. A `.whs` restores game history alone. The illustrated book is for reading.

The `.whb` format first appears in 0.19.0. Keep this edition with its backups. The Long Years uses version 17 tapes, including all four years of watches and your thumbprints. A story before the calendar may still use an earlier tape version.

## Restore a copy

1. Open the extracted HTML player offline. Use one tab.
2. Choose **Saves → Restore backup**, then select the `.whb` file. The game checks it and plays its history in a separate engine. Check the turn, day, location, margin count and settings. Kas’s private moments stay covered.
3. Choose **Back up current run** if you want to keep both stories. **Cancel** leaves your game as it was.
4. Choose **Restore this backup** to replace the current run. The away clock picks up at the moment of import. A month spent in a folder adds no time to Kas’s day.

**Saves → Recover previous run** offers one step back after a successful full restore. It keeps the previous run in memory until the next full restore, reload or close. Recovering swaps the two copies. Download a file for lasting protection.

In a **Session only** preview, a restore changes this open page alone. Export again before closing. A damaged file, failed local write or conflicting tab leaves your current run in place. If another tab saved first, export the run you have on screen before reloading.

## WHB1 format

The format uses little-endian unsigned integers and a maximum file size of 100,000 bytes.

| Offset | Length | Content |
|---|---|---|
| 0 | 4 | ASCII `WHB1` |
| 4 | 4 | Number of tape bytes, N |
| 8 | N | Unchanged `.whs` tape, 16 to 40,016 bytes |
| 8 + N | Remaining bytes except final four | UTF-8 JSON in the order below |
| Final four | 4 | CRC-32/ISO-HDLC of all preceding bytes |

The JSON object uses JavaScript `JSON.stringify` with no extra whitespace. Keys in order are `saved` (export time in Unix milliseconds), `realTime` (boolean), `carry` (integer milliseconds from 0 through 59,999), `deepPost` (boolean) and `notes` (an array of up to 48 unique turn and text pairs). Each turn runs from 0 to the final turn inclusive. A line has 1 to 14 words and up to 140 UTF-16 code units. The engine verifies the inner tape’s checksum, version, actions and final state. The checksums detect damage. They provide no encryption or proof of authorship.

After building the player, run `node tests/backup.js` with Playwright and Chromium available. The optional `CHROMIUM` environment variable selects a browser executable.
