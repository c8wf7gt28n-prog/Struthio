# What is on record

What this game does is written down here, and the tests hold it to that, so that
nobody changes it without noticing.

Most of it was first recorded from the game that this one replaces, STRUTHIO
ARCADE 1.9.0, written in JavaScript: it was the proof that this one flies, looks
and remembers as that one did. Since then the rules have been mended. The same
flights, from the same seeds and by the same hands, are on record as they go
now.

| files | what they hold | held to it by |
| --- | --- | --- |
| `*.frames` | five long flights: what was pressed in every tick | `golden.rs`, `flight_golden.rs`, `save_flights.rs` |
| `rules.txt` | what came of these flights, and of some scenes | `golden.rs` |
| `riders.txt` | how every rider held itself in them | `riders_gait.rs` |
| `joust.txt` | who wins a contact, for every pairing of speeds and heights | `joust_rules.rs` |
| `layout.txt` | which islands and rings can be reached from where, and with how few flaps | `tower_layout.rs` |
| `islands.json` | the measurements of the island sheet | `tower_rings.rs` |
| `input/flights.txt` | touches, keys and pads, and the wing beats that this game makes of them | `input_oracle.rs` |
| `props/` | where the eggs and the rings were drawn | `props_placing.rs` |
| `saves/` | what two earlier games had stored, and what this one stores | `save_released.rs`, `screens.rs` |

The hands are an exception. `input/flights.txt` holds what the same fingers, keys
and pads did (the fingers a little lower on the glass, where this game has its
wings), but the answers in it are this game's own: it forgives two thumbs that do
not keep time, and the first game did not. After a deliberate change,
`STRUTHIO_BLESS=1 cargo test --test input_oracle` writes the answers afresh.

## To record it anew

Whoever changes the game on purpose puts it on record as it is then, and looks
at what has changed besides:

    STRUTHIO_BLESS=1 cargo test --release --test golden
    STRUTHIO_BLESS=1 cargo test --release

The first flies the flights, and the second records what is seen in them.

## A flight

`name.frames` is one byte a tick, read by `sim::Input::from_byte`. The seed a
flight starts from is in `tests/record/mod.rs`; who flew it, and how long, is in
`golden.rs`, and so are the scenes.

A line of `rules.txt` is ten seconds of a flight or a scene: the fingerprint of
everything that happened in them and of every state they went through.

## What was stored

A `.stored` file is a storage, one `key<TAB>value` a line. `first_game.stored`
was left by STRUTHIO ARCADE 1.9.0. `released.stored` was left by version 2.0.1
of this game, the last that flew by the old rules: somebody changed the
settings, flew one run to its end, and went away in the middle of the next.
Nobody can make these two again. `this_game.stored` is what this game stores.
