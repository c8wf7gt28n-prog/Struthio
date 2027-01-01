//! Standalone, offline regression checks for the generator.
//! Run with rustc --edition=2021 --test -O main.rs -o check && ./check

use super::*;

#[test]
fn bank_order_matches_runtime() {
    for (index, role) in CAST.into_iter().enumerate() {
        assert_eq!(role as usize, index);
    }
    assert_eq!(
        Bank::Flight.poses(),
        (0..DRAWINGS).enumerate().collect::<Vec<_>>()
    );
    // The films ask for a speaker's face by its place in the gallery, so no
    // bird may lack one.
    assert_eq!(
        Bank::Face.poses(),
        GALLERY.into_iter().enumerate().collect::<Vec<_>>()
    );
    assert_eq!(
        (CAST.len() * DRAWINGS as usize, CAST.len() * GALLERY.len()),
        (830, 140)
    );
}

fn cell(studio: &mut Studio, role: Role, frame: i32) -> Vec<u8> {
    studio.clear();
    let bytes = rig::cell(role, frame, studio, 2);
    assert_eq!(bytes.len(), 192 * 192 * 4);
    for (i, pixel) in bytes.chunks_exact(4).enumerate() {
        if matches!(i % 192, 0 | 191) || matches!(i / 192, 0 | 191) {
            assert_eq!(pixel[3], 0, "edge spill for {role:?}, pose {frame}");
        }
    }
    bytes
}

#[test]
fn every_bird_keeps_its_width_and_toe_line() {
    // Mean opaque width in the standing pose, over rows 124–143 of the
    // 192-pixel flight cell. The tolerance allows small libm differences.
    // Every bird stands in Pidgin's painted body, so one width serves all.
    let mut studio = Studio::new(8);
    for role in CAST {
        let rgba = cell(&mut studio, role, 0);
        let alpha: u32 = rgba[124 * 192 * 4..144 * 192 * 4]
            .chunks_exact(4)
            .map(|p| u32::from(p[3]))
            .sum();
        let width = f64::from(alpha) / (20.0 * 255.0);
        assert!(
            (width - 86.59).abs() < 0.04,
            "{role:?} now measures {width}"
        );
        let last = rgba.chunks_exact(4).rposition(|p| p[3] > 0).unwrap();
        assert_eq!(last / 192, 173, "shifted toes for {role:?}");
    }
}

const MESSENGER_27: [i32; 4] = [1149385, 891687, 890208, 1402437];
const PEPPER_59: [i32; 4] = [1761764, 922923, 701893, 2590687];
const DUSK_3: [i32; 4] = [1042015, 835605, 1155492, 2368900];
const CRUMB_42: [i32; 4] = [1786685, 1592259, 1006450, 2751376];
const VETERAN_7: [i32; 4] = [1151990, 890891, 965119, 1608301];

#[test]
fn wing_stroke_bank_and_hit_keep_their_coverage_and_color() {
    // Pidgin's totals are from the 6.0 portrait revision and unchanged
    // since. The others are from the first painted cast. They exercise
    // feathers, crests, a boss's head, lids at rest and shut, and banking.
    let mut studio = Studio::new(8);
    for (role, frame, reference) in [
        (Pidgin, 8, [892234, 804427, 865402, 1524737]),
        (Pidgin, 53, [856291, 776146, 840586, 1474547]),
        (Messenger, 27, MESSENGER_27),
        (Pepper, 59, PEPPER_59),
        (Dusk, 3, DUSK_3),
        (Crumb, 42, CRUMB_42),
        (Veteran, 7, VETERAN_7),
    ] {
        let rgba = cell(&mut studio, role, frame);
        let mut sums = [0_i32; 4];
        for p in rgba.chunks_exact(4) {
            for (v, c) in sums.iter_mut().zip(p) {
                *v += i32::from(*c);
            }
        }
        for (value, expected) in sums.into_iter().zip(reference) {
            assert!(
                value.abs_diff(expected) < 500,
                "{role:?} pose {frame} now sums to {sums:?}"
            );
        }
    }
}
#[test]
fn every_pose_fits_its_cell_and_keeps_its_contacts() {
    // Crowns, whiskers, crests and a headband's tails reach beyond
    // Pidgin's own head. They too must stay clear of the cell's edge.
    let mut studio = Studio::new(8);
    for role in CAST {
        for frame in 0..DRAWINGS {
            let art = cell(&mut studio, role, frame);
            let last = art
                .chunks_exact(4)
                .rposition(|p| p[3] > 0)
                .expect("empty painted pose");
            if rig::action(frame).grounded {
                assert_eq!(
                    last / 192,
                    173,
                    "changed foot contact for {role:?}, pose {frame}"
                );
            }
            if matches!(frame, 7 | 63) {
                let mut spread = 0..0;
                for x in 0..192 {
                    if (0..192).any(|y| art[4 * (x + y * 192) + 3] > 128) {
                        if spread.is_empty() {
                            spread.start = x;
                        }
                        spread.end = x + 1;
                    }
                }
                assert!(
                    (130..=134).contains(&spread.len()),
                    "unexpected tip-to-tip width for {role:?}, pose {frame}"
                );
            }
        }
    }
}

#[test]
fn every_bird_flies_pidgins_strokes() {
    // Same strokes, same body: in every upright pose all silhouettes
    // agree below the neck. Tumbling turns a crown downward.
    let mut studio = Studio::new(8);
    let low = |art: &[u8]| -> Vec<bool> {
        art[4 * 192 * 150..]
            .chunks_exact(4)
            .map(|p| p[3] > 128)
            .collect()
    };
    for frame in [0, 7, 30, 42, 59, 66] {
        let hero = low(&cell(&mut studio, Pidgin, frame));
        for role in CAST {
            let other = low(&cell(&mut studio, role, frame));
            let apart = hero.iter().zip(&other).filter(|(a, b)| a != b).count();
            assert!(
                apart < 24,
                "{role:?}, pose {frame}: {apart} pixels apart below the neck"
            );
        }
    }
}

#[test]
fn a_gesture_passes_through_drawings_of_their_own() {
    // Count the pixels in which two drawings disagree about where the bird
    // is. A drawing on the way from one pose to another is plainly neither
    // of them, and has not gone further than the pose it is on its way to.
    // Of two steps of one gesture the later has left the start further
    // behind and has the end nearer.
    let mut studio = Studio::new(8);
    let mut shape = |drawing| -> Vec<bool> {
        cell(&mut studio, Pidgin, drawing)
            .chunks_exact(4)
            .map(|p| p[3] > 128)
            .collect()
    };
    let apart = |a: &[bool], b: &[bool]| a.iter().zip(b).filter(|(a, b)| a != b).count();
    let mut steps = std::collections::BTreeMap::new();
    for (drawing, (from, to, along)) in (67..).zip(rig::PASSING) {
        assert!(0. < along && along < 1.);
        let (start, between, end) = (shape(from), shape(drawing), shape(to));
        let whole = apart(&start, &end);
        let (left, right) = (apart(&start, &between), apart(&between, &end));
        assert!(
            left.min(right) * 8 > whole && left < whole,
            "drawing {drawing}: {left} from pose {from}, {right} from pose {to}, {whole} between them"
        );
        if let Some((before, after)) = steps.insert((from, to), (left, right)) {
            assert!(
                left > before && right < after,
                "drawing {drawing} does not go on from the one before it"
            );
        }
    }
    assert_eq!(steps.len(), 3 + 6);
    assert_eq!(rig::DRAWINGS, 67 + 16);
}
