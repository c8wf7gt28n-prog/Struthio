//! The islands against the old game. The table below was written by the old
//! game itself: which master each island wears, mirrored or not, and how many
//! frame rows its decoration and its body take. The paint on them is newer.
use struthio::art::islands::Islands;
use struthio::sim::tower::ISLANDS;

/// One island as the old game drew it.
struct Old {
    id: &'static str,
    look: usize,
    mirror: bool,
    /// Frame rows above the walkable top, and from it down.
    decoration: usize,
    depth: usize,
}

const fn old(
    id: &'static str,
    look: usize,
    mirror: bool,
    decoration: usize,
    depth: usize,
) -> Old {
    Old { id, look, mirror, decoration, depth }
}

/// An island is made as wide as its lip, whose painted ends are finer now than
/// they were, so its height may come out this many rows different.
const ROWS_APART: usize = 2;

#[rustfmt::skip] // one island a line, as the old game printed them
const OLD: [Old; 43] = [
    old("GROUND", 0, false, 101, 114),
    old("T01", 5, false, 115, 106),
    old("T02", 4, true, 116, 106),
    old("T03", 7, false, 105, 109),
    old("T04", 2, true, 99, 100),
    old("T05", 1, false, 117, 105),
    old("T06", 9, false, 144, 118),
    old("T07", 3, true, 129, 92),
    old("T08", 7, true, 97, 101),
    old("T09", 6, false, 102, 99),
    old("T10", 2, false, 103, 104),
    old("T11", 4, true, 116, 106),
    old("T12", 1, false, 117, 105),
    old("T13", 3, true, 129, 92),
    old("T14", 6, false, 106, 103),
    old("T15", 7, true, 105, 109),
    old("T16", 2, true, 103, 104),
    old("T17", 6, true, 106, 103),
    old("T18", 3, false, 129, 92),
    old("T19", 9, true, 157, 129),
    old("T20", 2, false, 99, 100),
    old("T21", 5, true, 111, 102),
    old("T22", 4, false, 116, 106),
    old("T23", 1, true, 113, 101),
    old("T24", 7, false, 101, 105),
    old("T25", 3, true, 129, 92),
    old("T26", 1, false, 117, 105),
    old("T27", 8, true, 133, 117),
    old("T28", 4, false, 116, 106),
    old("T29", 6, true, 106, 103),
    old("T30", 9, false, 151, 123),
    old("T31", 6, false, 102, 99),
    old("T32", 2, true, 99, 100),
    old("T33", 5, false, 106, 98),
    old("T34", 4, true, 112, 102),
    old("T35", 7, false, 97, 101),
    old("T36", 1, true, 113, 101),
    old("T37", 8, false, 133, 117),
    old("T38", 3, true, 119, 85),
    old("T39", 2, false, 103, 104),
    old("T40", 6, true, 102, 99),
    old("T41", 3, false, 129, 92),
    old("T42", 9, true, 151, 123),
];

#[test]
fn every_island_wears_the_master_the_old_game_gave_it() {
    for (island, old) in ISLANDS.iter().zip(&OLD) {
        assert_eq!(
            (island.id, island.look, island.mirror),
            (old.id, old.look, old.mirror)
        );
    }
}

#[test]
fn every_island_is_cut_as_the_old_game_cut_it() {
    let islands = Islands::load();
    for (number, old) in OLD.iter().enumerate() {
        let art = islands.art(number);
        let decoration = art.offset[1].unsigned_abs() as usize;
        let depth = art.cutout.height() - decoration;
        assert!(
            decoration.abs_diff(old.decoration) <= ROWS_APART,
            "{}: {decoration} rows of decoration",
            old.id
        );
        assert!(
            depth.abs_diff(old.depth) <= ROWS_APART,
            "{}: {depth} rows of body",
            old.id
        );
    }
}
