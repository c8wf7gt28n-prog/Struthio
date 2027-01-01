//! The painting in parts, for a game that moves them itself. A sheet holds
//! the six parts of one bird's plate, each in a box of its own: on the cover
//! they lie over one another where they meet. Every bird's sheet is laid out
//! alike, so the game keeps one set of meshes for the whole flock.
use super::*;

/// Texels of a sheet to a pixel of the cover. The largest phone shows a
/// bird at a third of the cover's size.
pub(crate) const DETAIL: f64 = 0.5;
/// Samples of the cover to a texel, each way.
const FINE: usize = 2;
/// Clear texels round every part. A small screen shows a sheet at a half or
/// a quarter of its size, and a part must not pick up its neighbour there.
const MARGIN: usize = 4;
/// The side of a sheet. It is a power of two, which the oldest browsers need
/// of a texture that is to be shown smaller than it is.
pub(crate) const SIDE: usize = 512;

/// The names the game knows the parts by, in the order they are painted.
pub(crate) const NAMES: [&str; 6] = [
    "distant-wing",
    "tail",
    "right-foot",
    "left-foot",
    "body",
    "wing",
];

/// Where a part lies: its box on the cover, in the cover's pixels, and the
/// corner of that box on the sheet.
pub(crate) struct Place {
    pub cover: [f64; 4],
    pub sheet: [usize; 2],
}

/// A box of the cover's texels at `DETAIL`: left, top, right, bottom.
type Frame = [usize; 4];

/// The box that holds a part on every bird: a crest or a head of its own
/// makes a body larger than Pidgin's.
fn frame(part: Part) -> Frame {
    let mut all = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
    for role in CAST {
        let [left, top, right, bottom] = plate(role).extent[part as usize];
        all = [
            all[0].min(left),
            all[1].min(top),
            all[2].max(right),
            all[3].max(bottom),
        ];
    }
    let low = |side: i32| (f64::from(side.max(0)) * DETAIL).floor() as usize;
    let high = |side: i32, most: usize| {
        ((f64::from(side) * DETAIL).ceil() as usize).min((most as f64 * DETAIL) as usize)
    };
    [
        low(all[0]),
        low(all[1]),
        high(all[2], WIDTH),
        high(all[3], HEIGHT),
    ]
}

/// The sheet's layout: the parts on shelves, the tallest first.
pub(crate) fn layout() -> [Place; 6] {
    let frames = ORDER.map(frame);
    let size = |i: usize| {
        let [left, top, right, bottom] = frames[i];
        (right - left + 2 * MARGIN, bottom - top + 2 * MARGIN)
    };
    let mut tallest_first: Vec<usize> = (0..ORDER.len()).collect();
    tallest_first.sort_by_key(|&i| std::cmp::Reverse(size(i).1));
    let mut corners = [[0; 2]; 6];
    let (mut across, mut down, mut shelf) = (0, 0, 0);
    for i in tallest_first {
        let (wide, high) = size(i);
        if across + wide > SIDE {
            (across, down, shelf) = (0, down + shelf, 0);
        }
        corners[i] = [across + MARGIN, down + MARGIN];
        across += wide;
        shelf = shelf.max(high);
        assert!(
            across <= SIDE && down + shelf <= SIDE,
            "the parts do not fit a sheet: {frames:?}"
        );
    }
    std::array::from_fn(|i| {
        let [left, top, right, bottom] = frames[i];
        Place {
            cover: [
                left as f64 / DETAIL,
                top as f64 / DETAIL,
                (right - left) as f64 / DETAIL,
                (bottom - top) as f64 / DETAIL,
            ],
            sheet: corners[i],
        }
    })
}

/// One bird's sheet, as RGBA. A texel that no part covers is clear. The
/// face is the one the bird wears at rest.
pub(crate) fn paint(role: Role, places: &[Place; 6]) -> Vec<u8> {
    let art = plate(role);
    let mut rgba = vec![0u8; SIDE * SIDE * 4];
    for (part, place) in ORDER.into_iter().zip(places) {
        let [left, top, wide, high] = place.cover;
        let [across, down] = place.sheet;
        let columns = (wide * DETAIL).round() as usize;
        let rows = (high * DETAIL).round() as usize;
        for row in 0..rows {
            for column in 0..columns {
                let mut sum = V::default();
                let mut cover = 0.;
                for sample in 0..FINE * FINE {
                    let within = |texel: usize, k: usize| {
                        (texel as f64 + (k as f64 + 0.5) / FINE as f64) / DETAIL
                    };
                    let uv = v3(
                        left + within(column, sample % FINE),
                        top + within(row, sample / FINE),
                        0.,
                    );
                    let seen = if part == Body {
                        art.face(uv, moods::Mood::REST)
                    } else {
                        art.sample(part, uv)
                    };
                    if let Some((colour, alpha)) = seen {
                        sum = sum + colour * alpha;
                        cover += alpha;
                    }
                }
                if cover <= 0. {
                    continue;
                }
                let colour = sum * (1. / cover);
                let at = ((down + row) * SIDE + across + column) * 4;
                rgba[at..at + 4].copy_from_slice(&[
                    colour.x.round() as u8,
                    colour.y.round() as u8,
                    colour.z.round() as u8,
                    (255. * cover / (FINE * FINE) as f64).round() as u8,
                ]);
            }
        }
    }
    rgba
}

#[test]
fn every_part_has_a_box_of_its_own_on_the_sheet() {
    let places = layout();
    let boxes: Vec<[usize; 4]> = places
        .iter()
        .map(|place| {
            let [across, down] = place.sheet;
            let wide = (place.cover[2] * DETAIL).round() as usize;
            let high = (place.cover[3] * DETAIL).round() as usize;
            [
                across - MARGIN,
                down - MARGIN,
                across + wide + MARGIN,
                down + high + MARGIN,
            ]
        })
        .collect();
    for (i, a) in boxes.iter().enumerate() {
        assert!(a[2] <= SIDE && a[3] <= SIDE, "part {i} is on the sheet");
        for b in &boxes[..i] {
            let apart = a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1];
            assert!(apart, "part {i} lies clear of the others");
        }
    }
}

#[test]
fn a_sheet_shows_the_plate_and_nothing_between_its_parts() {
    let places = layout();
    for role in [Pidgin, Watcher] {
        let sheet = paint(role, &places);
        let art = plate(role);
        let mut inked = [0usize; 6];
        for (i, (part, place)) in ORDER.into_iter().zip(&places).enumerate() {
            let [left, top, wide, high] = place.cover;
            let [across, down] = place.sheet;
            for row in 0..(high * DETAIL) as usize {
                for column in 0..(wide * DETAIL) as usize {
                    let texel = &sheet[((down + row) * SIDE + across + column) * 4..][..4];
                    inked[i] += usize::from(texel[3] > 0);
                    // The middle of a texel that is wholly the part's shows
                    // the plate's own colour there.
                    let uv = v3(
                        left + (column as f64 + 0.5) / DETAIL,
                        top + (row as f64 + 0.5) / DETAIL,
                        0.,
                    );
                    if texel[3] < 255 || part == Body {
                        continue;
                    }
                    let (colour, _) = art.sample(part, uv).expect("a covered texel");
                    let seen = v3(texel[0].into(), texel[1].into(), texel[2].into());
                    assert!((colour - seen).norm() < 40., "part {i} at {column},{row}");
                }
            }
        }
        assert!(inked.iter().all(|&texels| texels > 400), "{inked:?}");
        let all = sheet.chunks_exact(4).filter(|texel| texel[3] > 0).count();
        assert_eq!(all, inked.iter().sum::<usize>(), "ink outside every box");
    }
}
