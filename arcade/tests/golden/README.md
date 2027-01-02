# What the first STRUTHIO ARCADE did

This game replaces one written in JavaScript, STRUTHIO ARCADE 1.9.0, and
promises to fly, look and remember as that one did. The promise is kept by
recordings: that game's own code was run, and what it did was written down
here. The tests hold this game to it.

The recordings are finished: that game will never change. It is still in this
repository's history, and so are the scripts that recorded it:

    git show 07f1b1c:arcade/tests/golden/record.mjs

| files | what they hold | held to it by |
| --- | --- | --- |
| `*.frames`, `*.chain`, `*.seen` | whole flights: the input of every tick, the digest of the state every 600 ticks, and what happened how often | `golden.rs`, `flight_golden.rs`, `save_flights.rs` |
| `scenes/` | short flights from saves arranged to reach what no new run can | `golden.rs` |
| `joust.txt` | who wins a contact, for every pairing of speeds and heights | `joust_rules.rs` |
| `layout.txt` | which islands and rings can be reached from where, and with how few flaps | `tower_layout.rs` |
| `islands.json` | the measurements of the island sheet | `tower_rings.rs` |
| `input/flights.txt` | touches, keys and pads, and the wing beats they made | `input_oracle.rs` |
| `props/` | the eggs and rings as they were painted, and where each was drawn; some lines are written anew, see below | `art/rings/fire/old.rs`, `props_placing.rs` |
| `saves/` | what was left in storage at some moments, and the states it was read back as | `save_old_game.rs` |

One thing is meant to be different: this game forgives two thumbs that do not
keep time, and the first did not. `input_oracle.rs` therefore flies its
recordings with no grace, and `two_thumbs.rs` says what the grace does.

## What has been mended since

In `props/placing.txt`, `burst` lines three ticks after the taking have a second
wave: the first game left out its first moment. In the `live` lines of a ring at
rest the sparks twinkle one after another: in the first game two of the three
were always alike.

## A flight

A flight starts from a seed and is three files:

- `name.frames`: one byte a tick, read by `sim::Input::from_byte`;
- `name.chain`: `seed N`, `shielded 0` or `1`, then the link of the digest
  chain after every 600 ticks and after the last. In a shielded flight the
  bird's lives and its shimmer are topped up before every tick, so that it can
  climb for ten rounds;
- `name.seen`: `LABEL count` a line, for everything that happened.

A scene is one file: `save` (the record, exactly as it was stored), `frames`
(the input bytes, in hex), and `chain` and `seen` as in a flight.

## A save

A `.stored` file is a storage: one `key<TAB>value` a line. `expected.tsv` says
what each must be read as: name, seat, status, slot, tick, the digest of the
state, and its digest 2400 ticks later.

`written_by_rust.stored` goes the other way: it is what this game writes, byte
for byte, and the first game has read it back to the same states. After a
deliberate change of format, `STRUTHIO_BLESS=1 cargo test --test save_old_game`
writes it afresh; the first game would then have to be shown it again, with
`check.mjs` from the history.
