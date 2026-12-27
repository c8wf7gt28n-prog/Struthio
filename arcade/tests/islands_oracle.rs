//! The islands against the old game. The table below was written by the old
//! game itself: its layout (which master each island
//! wears, mirrored or not, and how many frame rows its decoration and its
//! body take) and, from its own bake coloured by its own shader, three pixels
//! of every island.
use struthio::art::islands::Islands;
use struthio::gfx::surface::unpack;
use struthio::sim::tower::ISLANDS;

/// One island as the old game drew it.
struct Old {
    id: &'static str,
    look: usize,
    mirror: bool,
    /// Frame rows above the walkable top, and from it down.
    decoration: usize,
    depth: usize,
    /// Pixels of the picture: the column from the left end of the lip, the
    /// row from the top, then red, green, blue and alpha, the colour
    /// multiplied by the alpha. The third is where the island palette
    /// changes the painted colour most.
    probes: [[usize; 6]; 3],
}

const fn old(
    id: &'static str,
    look: usize,
    mirror: bool,
    decoration: usize,
    depth: usize,
    probes: [[usize; 6]; 3],
) -> Old {
    Old { id, look, mirror, decoration, depth, probes }
}

/// The old game summed in doubles and this one in singles, so now and then a
/// byte lands one step away, and the palette can stretch that step a little.
const STEPS_APART: usize = 3;

/// The sheet's solid paint decodes a few steps short of solid, and the old
/// game drew it so; here paint this solid or more is made wholly solid.
const SOLID_ALPHA: usize = 240;

#[rustfmt::skip] // one island a line, as the old game printed them
const OLD: [Old; 43] = [
    old("GROUND", 0, false, 101, 114, [[384, 111, 51, 60, 32, 252], [256, 158, 0, 74, 132, 252], [646, 86, 244, 104, 43, 247]]),
    old("T01", 5, false, 115, 106, [[84, 125, 212, 148, 58, 252], [56, 168, 0, 84, 152, 245], [153, 110, 228, 94, 36, 242]]),
    old("T02", 4, true, 116, 106, [[81, 126, 155, 120, 34, 253], [54, 169, 0, 108, 161, 238], [36, 100, 230, 93, 34, 249]]),
    old("T03", 7, false, 105, 109, [[81, 115, 113, 66, 2, 253], [54, 159, 1, 33, 54, 182], [126, 96, 232, 96, 38, 247]]),
    old("T04", 2, true, 99, 100, [[75, 109, 19, 51, 45, 252], [50, 149, 1, 23, 34, 96], [22, 90, 236, 102, 44, 243]]),
    old("T05", 1, false, 117, 105, [[78, 127, 28, 51, 49, 252], [52, 169, 0, 18, 30, 76], [132, 106, 235, 95, 35, 246]]),
    old("T06", 9, false, 144, 118, [[132, 154, 25, 86, 118, 252], [88, 203, 0, 1, 2, 3], [165, 109, 242, 106, 48, 248]]),
    old("T07", 3, true, 129, 92, [[75, 139, 147, 107, 21, 253], [50, 175, 0, 10, 14, 24], [25, 120, 221, 91, 36, 240]]),
    old("T08", 7, true, 97, 101, [[75, 107, 59, 57, 15, 253], [50, 147, 0, 52, 92, 227], [60, 79, 233, 117, 67, 246]]),
    old("T09", 6, false, 102, 99, [[69, 112, 31, 55, 46, 252], [46, 151, 0, 1, 1, 2], [21, 95, 216, 90, 37, 234]]),
    old("T10", 2, false, 103, 104, [[78, 113, 185, 133, 29, 252], [52, 155, 0, 1, 2, 3], [132, 94, 237, 100, 41, 245]]),
    old("T11", 4, true, 116, 106, [[81, 126, 155, 120, 34, 253], [54, 169, 0, 108, 161, 238], [36, 100, 230, 93, 34, 249]]),
    old("T12", 1, false, 117, 105, [[78, 127, 28, 51, 49, 252], [52, 169, 0, 18, 30, 76], [132, 106, 235, 95, 35, 246]]),
    old("T13", 3, true, 129, 92, [[75, 139, 147, 107, 21, 253], [50, 175, 0, 10, 14, 24], [25, 120, 221, 91, 36, 240]]),
    old("T14", 6, false, 106, 103, [[72, 116, 30, 55, 46, 252], [48, 157, 0, 1, 1, 2], [34, 93, 233, 96, 37, 245]]),
    old("T15", 7, true, 105, 109, [[81, 115, 62, 59, 14, 253], [54, 159, 0, 52, 82, 212], [35, 96, 232, 96, 38, 247]]),
    old("T16", 2, true, 103, 104, [[78, 113, 19, 51, 45, 252], [52, 155, 1, 16, 23, 65], [23, 94, 237, 100, 41, 245]]),
    old("T17", 6, true, 106, 103, [[72, 116, 6, 52, 70, 252], [48, 157, 1, 27, 55, 201], [109, 93, 233, 96, 37, 245]]),
    old("T18", 3, false, 129, 92, [[75, 139, 60, 70, 37, 252], [50, 175, 0, 4, 8, 11], [124, 120, 221, 91, 36, 240]]),
    old("T19", 9, true, 157, 129, [[144, 167, 39, 65, 79, 252], [96, 221, 0, 0, 0, 0], [107, 119, 240, 106, 48, 248]]),
    old("T20", 2, false, 99, 100, [[75, 109, 186, 133, 28, 252], [50, 149, 0, 1, 2, 4], [127, 90, 236, 102, 44, 243]]),
    old("T21", 5, true, 111, 102, [[81, 121, 147, 118, 61, 252], [54, 162, 1, 168, 216, 236], [32, 100, 229, 107, 54, 244]]),
    old("T22", 4, false, 116, 106, [[81, 126, 102, 100, 56, 253], [54, 169, 0, 165, 230, 248], [125, 100, 230, 93, 34, 249]]),
    old("T23", 1, true, 113, 101, [[75, 123, 50, 63, 47, 253], [50, 163, 1, 45, 73, 199], [22, 102, 234, 95, 35, 244]]),
    old("T24", 7, false, 101, 105, [[78, 111, 113, 66, 2, 253], [52, 153, 2, 47, 74, 205], [121, 92, 228, 95, 38, 248]]),
    old("T25", 3, true, 129, 92, [[75, 139, 147, 107, 21, 253], [50, 175, 0, 10, 14, 24], [25, 120, 221, 91, 36, 240]]),
    old("T26", 1, false, 117, 105, [[78, 127, 28, 51, 49, 252], [52, 169, 0, 18, 30, 76], [132, 106, 235, 95, 35, 246]]),
    old("T27", 8, true, 133, 117, [[114, 143, 1, 3, 10, 253], [76, 191, 4, 205, 242, 250], [52, 105, 241, 98, 36, 249]]),
    old("T28", 4, false, 116, 106, [[81, 126, 102, 100, 56, 253], [54, 169, 0, 165, 230, 248], [125, 100, 230, 93, 34, 249]]),
    old("T29", 6, true, 106, 103, [[72, 116, 6, 52, 70, 252], [48, 157, 1, 27, 55, 201], [109, 93, 233, 96, 37, 245]]),
    old("T30", 9, false, 151, 123, [[138, 161, 25, 86, 118, 252], [92, 212, 0, 1, 2, 3], [175, 116, 237, 104, 47, 245]]),
    old("T31", 6, false, 102, 99, [[69, 112, 31, 55, 46, 252], [46, 151, 0, 1, 1, 2], [21, 95, 216, 90, 37, 234]]),
    old("T32", 2, true, 99, 100, [[75, 109, 19, 51, 45, 252], [50, 149, 1, 23, 34, 96], [22, 90, 236, 102, 44, 243]]),
    old("T33", 5, false, 106, 98, [[78, 116, 213, 150, 59, 252], [52, 155, 0, 78, 145, 246], [24, 94, 222, 93, 38, 233]]),
    old("T34", 4, true, 112, 102, [[78, 122, 155, 120, 34, 253], [52, 163, 0, 109, 161, 238], [127, 99, 219, 97, 44, 232]]),
    old("T35", 7, false, 97, 101, [[75, 107, 113, 66, 2, 253], [50, 147, 3, 68, 100, 219], [89, 79, 233, 117, 67, 246]]),
    old("T36", 1, true, 113, 101, [[75, 123, 50, 63, 47, 253], [50, 163, 1, 45, 73, 199], [22, 102, 234, 95, 35, 244]]),
    old("T37", 8, false, 133, 117, [[114, 143, 2, 8, 21, 252], [76, 191, 0, 0, 0, 0], [175, 105, 241, 98, 36, 249]]),
    old("T38", 3, true, 119, 85, [[69, 129, 142, 105, 21, 253], [46, 161, 0, 16, 23, 37], [23, 110, 227, 94, 37, 238]]),
    old("T39", 2, false, 103, 104, [[78, 113, 185, 133, 29, 252], [52, 155, 0, 1, 2, 3], [132, 94, 237, 100, 41, 245]]),
    old("T40", 6, true, 102, 99, [[69, 112, 6, 52, 71, 252], [46, 151, 1, 32, 69, 216], [116, 95, 216, 90, 37, 234]]),
    old("T41", 3, false, 129, 92, [[75, 139, 60, 70, 37, 252], [50, 175, 0, 4, 8, 11], [124, 120, 221, 91, 36, 240]]),
    old("T42", 9, true, 151, 123, [[138, 161, 39, 65, 79, 252], [92, 212, 0, 0, 0, 0], [100, 116, 237, 104, 47, 245]]),
];

#[test]
fn every_island_wears_the_master_the_old_game_gave_it() {
    for (island, old) in ISLANDS.iter().zip(&OLD) {
        assert_eq!((island.id, island.look, island.mirror), (old.id, old.look, old.mirror));
    }
}

#[test]
fn every_island_is_cut_as_the_old_game_cut_it() {
    let islands = Islands::load();
    for (number, old) in OLD.iter().enumerate() {
        let art = islands.art(number);
        assert_eq!(art.offset[1], -(old.decoration as i64), "{}: rows of decoration", old.id);
        assert_eq!(art.cutout.height(), old.decoration + old.depth, "{}: rows in all", old.id);
    }
}

#[test]
fn every_island_is_the_colour_the_old_game_showed() {
    let painted =
        |[red, green, blue, alpha]: [usize; 4]| [red, green, blue].map(|channel| channel * 255 / alpha.max(1));
    let islands = Islands::load();
    for (number, old) in OLD.iter().enumerate() {
        let (art, picture) = (islands.art(number), islands.art(number).picture());
        for [column, row, theirs @ ..] in old.probes {
            let ours = unpack(picture.at(column + art.offset[0].unsigned_abs() as usize, row)).map(usize::from);
            let apart = painted(ours).iter().zip(painted(theirs)).map(|(ours, theirs)| ours.abs_diff(theirs)).max();
            assert!(
                apart <= Some(STEPS_APART),
                "{} at ({column}, {row}): {ours:?}, the old game showed {theirs:?}",
                old.id
            );
            let solidity = if theirs[3] >= SOLID_ALPHA { 255 } else { theirs[3] };
            assert!(
                ours[3].abs_diff(solidity) <= 1,
                "{} at ({column}, {row}): {ours:?}, the old game showed {theirs:?}",
                old.id
            );
        }
    }
}
