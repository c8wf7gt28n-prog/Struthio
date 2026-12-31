//! Standalone, offline regression checks for the generator.
//! Run with rustc --edition=2021 --test -O main.rs -o check && ./check

use super::*;

#[test]
fn bank_order_and_portrait_gaps_match_runtime() {
    let mut flight = 0;
    let mut faces = 0;
    for (index, role) in CAST.into_iter().enumerate() {
        assert_eq!(role as usize, index);
        let poses = Bank::Flight.poses(role);
        assert_eq!(poses, (0..67).enumerate().collect::<Vec<_>>());
        flight += poses.len();
        let portraits = Bank::Face.poses(role);
        faces += portraits.len();
        for (slot, frame) in portraits {
            assert_eq!(frame, GALLERY[slot]);
            assert!(
                matches!(frame, 0 | 1 | 3 | 42 | 57 | 59..=61 | 63..=65)
                    || matches!(
                        (role, frame),
                        (Doorkeeper | Veteran, 58) | (Captain, 62) | (Bounder, 66)
                    )
            );
        }
    }
    assert_eq!((flight, faces), (670, 114));
}

fn cell(studio: &mut Studio, role: Role, frame: i32) -> Vec<u8> {
    studio.clear();
    let mut bird = Bird::new(role, frame);
    let bytes = bird.cell(studio, 2);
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
    // 192-pixel flight cell. The tolerances allow small libm differences.
    // The bosses stand in Pidgin's painted body. Their mattes are stored
    // with loss, which is the twentieth of a pixel between his width and theirs.
    let widths = [
        86.59, 96.02, 96.34, 95.09, 86.65, 86.65, 86.65, 86.65, 86.65, 89.02,
    ];
    let mut studio = Studio::new(8);
    for (role, expected) in CAST.into_iter().zip(widths) {
        let rgba = cell(&mut studio, role, 0);
        let alpha: u32 = rgba[124 * 192 * 4..144 * 192 * 4]
            .chunks_exact(4)
            .map(|p| u32::from(p[3]))
            .sum();
        let width = f64::from(alpha) / (20.0 * 255.0);
        assert!(
            (width - expected).abs() < 0.04,
            "{role:?} now measures {width}"
        );
        let last = rgba.chunks_exact(4).rposition(|p| p[3] > 0).unwrap();
        assert_eq!(last / 192, 173, "shifted toes for {role:?}");
    }
}

#[test]
fn wing_stroke_bank_and_hit_keep_their_coverage_and_color() {
    // The totals are from the 6.0 portrait revision and unchanged 5.4
    // raw renders. They exercise feathers, facial expressions and banking.
    let mut studio = Studio::new(8);
    for (role, frame, reference) in [
        (Pidgin, 8, [892234, 804427, 865402, 1524737]),
        (Pidgin, 53, [856291, 776146, 840586, 1474547]),
        (Messenger, 27, [1786747, 1725012, 1916969, 2691764]),
        (Hunter, 59, [1917706, 979408, 1049078, 3022578]),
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
fn all_painted_poses_fit_cells_and_keep_contacts() {
    // Crowns, whiskers and a headband's tails reach beyond Pidgin's own
    // head. They too must stay clear of the cell's edge in every pose.
    let mut studio = Studio::new(8);
    for role in CAST.into_iter().filter(|&role| painting::painted(role)) {
        for frame in 0..67 {
            let art = cell(&mut studio, role, frame);
            let last = art
                .chunks_exact(4)
                .rposition(|p| p[3] > 0)
                .expect("empty painted pose");
            if Bird::new(role, frame).grounded() {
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
fn a_boss_differs_from_pidgin_only_in_its_plate() {
    // Same strokes, same body: below the neck the two silhouettes agree.
    let mut studio = Studio::new(8);
    for frame in [0, 7, 30, 42, 55, 59, 66] {
        let hero = cell(&mut studio, Pidgin, frame);
        let boss = cell(&mut studio, CartKing, frame);
        let low = |art: &[u8]| -> Vec<bool> {
            art[4 * 192 * 150..]
                .chunks_exact(4)
                .map(|p| p[3] > 128)
                .collect()
        };
        let apart = low(&hero)
            .into_iter()
            .zip(low(&boss))
            .filter(|(a, b)| a != b)
            .count();
        assert!(
            apart < 24,
            "pose {frame}: {apart} pixels apart below the neck"
        );
    }
}
