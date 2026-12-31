//! The 3.9.2 Encore exposure sheet carried into PIDGINS 4.0.
//! Times are seconds since selection or tap, independent of simulation ticks.

// Each row in the portrait index corresponds to a logical flight pose. Codes 197
// and 201 are only painted in the Aisle Captain and Bounder columns.
const POSES: [u8; 14] = [
    0, 1, 6, 124, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201,
];
const SIGNATURE: [u8; 10] = [195, 201, 196, 192, 195, 194, 193, 197, 193, 194];
const DURATION: f32 = 1.56;

// Each pair is the exclusive end time and logical pose, in atlas column order.
#[rustfmt::skip]
const HELLO: [&[(f32, u8)]; 10] = [
    &[(0.10,196),(0.30,194),(0.41,1),(0.72,194),(0.90,6),(1.09,0),(1.56,195)],
    &[(0.18,201),(0.27,0),(0.42,201),(0.53,196),(0.72,198),(0.84,199),(0.94,124),(1.21,194),(1.56,195)],
    &[(0.12,196),(0.33,198),(0.51,200),(0.68,199),(0.80,124),(1.14,194),(1.56,195)],
    &[(0.16,192),(0.32,195),(0.46,192),(0.61,0),(0.88,194),(1.06,6),(1.56,195)],
    &[(0.15,195),(0.29,196),(0.45,198),(0.62,199),(0.73,124),(0.96,194),(1.14,6),(1.56,195)],
    &[(0.16,196),(0.38,194),(0.48,1),(0.75,194),(0.92,124),(1.08,6),(1.56,195)],
    &[(0.13,1),(0.37,196),(0.65,193),(0.80,196),(1.15,194),(1.56,195)],
    &[(0.13,196),(0.31,197),(0.47,198),(0.58,199),(0.69,124),(1.12,194),(1.56,195)],
    &[(0.19,193),(0.32,192),(0.45,0),(0.92,194),(1.14,6),(1.56,195)],
    &[(0.10,196),(0.22,198),(0.33,199),(0.45,124),(0.56,198),(0.72,200),(0.84,199),(0.93,124),(1.21,194),(1.56,195)],
];

// Takeoff, landing and maximum height as a percentage of the portrait.
#[rustfmt::skip]
const HOPS: [&[(f32, f32, f32)]; 10] = [
    &[], &[(0.53,0.84,6.)], &[(0.12,0.68,10.)], &[], &[(0.29,0.62,6.)],
    &[], &[], &[(0.13,0.58,8.)], &[], &[(0.10,0.33,6.),(0.45,0.84,11.)],
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Heart {
    pub dy: f32,
    pub scale: f32,
    pub opacity: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Frame {
    pub row: usize,
    pub lift: f32,
    pub contact: f32,
    pub heart: Option<Heart>,
}

fn idle(role: usize, elapsed: f32) -> u8 {
    let t = elapsed % (3.5 + role as f32 * 0.095);
    if t < 0.76 {
        195
    } else if t < 1.61 {
        0
    } else if t < 1.67 {
        192
    } else if t < 1.74 {
        6
    } else if t < 2.26 {
        0
    } else if t < 2.54 {
        SIGNATURE[role]
    } else if t < 2.76 {
        1
    } else if t < 2.97 && role == 1 {
        201
    } else {
        0
    }
}

/// Sample both clocks directly. A second tap restarts only the greeting. Its
/// final frame hands the portrait back to the still-running idle clock.
pub(super) fn frame(
    role: usize,
    now: f32,
    selected: f32,
    started: Option<f32>,
    motion: bool,
) -> Frame {
    let mut rise = 0.;
    let mut heart = None;
    let code = if !motion {
        if started.is_some() {
            heart = Some(Heart {
                dy: 0.,
                scale: 1.,
                opacity: 1.,
            });
            194
        } else {
            195
        }
    } else if let Some(start) = started.filter(|&s| now >= s && now < s + DURATION) {
        let age = now - start;
        for &(takeoff, landing, height) in HOPS[role] {
            if age > takeoff && age < landing {
                let t = (age - takeoff) / (landing - takeoff);
                rise = 4. * height * t * (1. - t);
            }
        }
        if age >= 0.19 {
            heart = Some(Heart {
                dy: (30. - age * 61.) * 0.01,
                scale: ((age - 0.18) * 6.).clamp(0., 1.),
                opacity: ((DURATION - age) * 3.).clamp(0., 1.),
            });
        }
        HELLO[role]
            .iter()
            .find(|&&(end, _)| age < end)
            .map_or(195, |&(_, pose)| pose)
    } else {
        idle(role, (now - selected).max(0.))
    };
    Frame {
        row: POSES
            .iter()
            .position(|&pose| pose == code)
            .expect("portrait row"),
        lift: rise * 0.01,
        contact: 1. - rise * 0.069,
        heart,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_greetings_at_60_hz_use_painted_cells_and_land() {
        // All ten portrait banks share this 14-row index. Validate the compact
        // contact sheet so the test need not hold ten full-size HD banks.
        const CELL: u32 = 128;
        let portraits = ::image::open(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/art/birds/icons.webp"
        ))
        .unwrap()
        .into_rgba8();
        assert_eq!(portraits.dimensions(), (CELL * 10, CELL * 14));
        let mut tested = [[false; 14]; 10];
        let mut verify = |role: usize, row: usize| {
            if !tested[role][row] {
                let ink = (0..CELL)
                    .map(|y| {
                        (0..CELL)
                            .filter(|x| {
                                portraits.get_pixel(CELL * role as u32 + x, CELL * row as u32 + y)
                                    [3]
                                    > 128
                            })
                            .count()
                    })
                    .sum::<usize>();
                assert!(ink > 1400, "empty portrait at column {role} row {row}");
                tested[role][row] = true;
            }
        };
        for (role, expected) in [0, 1, 1, 0, 1, 0, 0, 1, 0, 2].into_iter().enumerate() {
            let mut hops = 0;
            let mut in_air = false;
            for tick in 1..=101 {
                let now = tick as f32 / 60.;
                let f = frame(role, now, 0., Some(0.), true);
                verify(role, f.row);
                if !in_air && f.lift > 0. {
                    hops += 1
                }
                in_air = f.lift > 0.;
                assert_eq!(f.contact < 1., in_air);
                assert_eq!(f.heart.is_some(), (0.19..DURATION).contains(&now));
                if now >= DURATION {
                    assert_eq!(f, frame(role, now, 0., None, true))
                }
            }
            assert_eq!(hops, expected, "role {role}");
            for tick in 0..=270 {
                verify(role, frame(role, tick as f32 / 60., 0., None, true).row)
            }
        }
    }

    #[test]
    fn greetings_switch_at_exact_end_times_and_resume_idle() {
        for (role, exposures) in HELLO.iter().enumerate() {
            let mut start = 0.;
            for &(end, code) in *exposures {
                assert!(end > start);
                for t in [start, end - 0.0001] {
                    assert_eq!(POSES[frame(role, t, 0., Some(0.), true).row], code);
                }
                start = end;
            }
            assert_eq!(start, DURATION);
            assert_eq!(
                frame(role, DURATION, 0., Some(0.), true),
                frame(role, DURATION, 0., None, true)
            );
            assert_eq!(idle(role, 2.4), SIGNATURE[role]);
            assert_eq!(idle(role, 3.5 + role as f32 * 0.095), 195);
            let retry = frame(role, 2., 0., Some(2.), true);
            assert_eq!(retry, frame(role, 0., 0., Some(0.), true));
            assert_eq!(
                frame(role, 3.56, 0., Some(2.), true),
                frame(role, 3.56, 0., None, true)
            );
        }
    }

    #[test]
    fn messenger_jumps_twice_and_the_heart_fades() {
        let sample = |t| frame(9, t, 0., Some(0.), true);
        assert!((sample(0.215).lift - 0.06).abs() < 1e-6);
        assert_eq!(sample(0.4).lift, 0.);
        assert!((sample(0.645).lift - 0.11).abs() < 1e-6);
        assert!((sample(0.645).contact - 0.241).abs() < 1e-6);
        assert!(sample(0.189).heart.is_none());
        assert!((sample(0.19).heart.unwrap().scale - 0.06).abs() < 1e-6);
        assert_eq!(sample(0.4).heart.unwrap().scale, 1.);
        assert!((sample(1.46).heart.unwrap().opacity - 0.3).abs() < 1e-6);
    }

    #[test]
    fn reduced_motion_toggles_static_wave_and_heart_for_every_bird() {
        for role in 0..10 {
            for now in [0., 0.5, 1.55, 16.] {
                let idle = frame(role, now, 0., None, false);
                assert_eq!((POSES[idle.row], idle.heart, idle.lift), (195, None, 0.));
                let wave = frame(role, now, 0., Some(0.), false);
                assert_eq!((POSES[wave.row], wave.lift, wave.contact), (194, 0., 1.));
                assert_eq!(
                    wave.heart,
                    Some(Heart {
                        dy: 0.,
                        scale: 1.,
                        opacity: 1.
                    })
                );
            }
        }
    }
}
