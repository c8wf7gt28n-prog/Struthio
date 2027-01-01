//! A face in another mood. The sheets show every pose with the face of the
//! cover: eyes wide and the bill open in a laugh. To make a bird blink or
//! shut its bill in any pose, the game lays a small piece of the same face
//! over the drawing, turned and scaled as the pose carries the body. A piece
//! is a box of the cover painted in a mood. It is clear wherever the mood
//! changes nothing, so it leaves no edge on the drawing under it.
use super::*;

/// What a face is doing, each from 0 as the bird wears it at rest to 1.
#[derive(Clone, Copy)]
pub(crate) struct Mood {
    /// How far the lids have blinked shut.
    pub lids: f64,
    /// How far the bill has shut.
    pub bill: f64,
}

impl Mood {
    pub(crate) const REST: Self = Self { lids: 0., bill: 0. };
}

impl Plate {
    /// The body at a point of the cover, in a mood.
    pub(super) fn face(&self, uv: V, mood: Mood) -> Option<(V, f64)> {
        let (mut col, alpha) = self.sample(Body, uv)?;
        if let Some(throat) = &self.throat {
            let (seen, bared) = bill::lid(uv, mood.bill);
            if bared > 0. {
                col = mix(col, throat.sample(uv), bared);
            } else if mood.bill > 0. {
                col = self.sample(Body, seen).map_or(col, |(moved, _)| moved);
            }
        }
        if let Some(lids) = &self.lids {
            let shut = lids.shut(mood.lids);
            if shut > 0. {
                col = expression::eyelids(uv.x, uv.y, col, shut, lids.frown, &self.feathers);
            }
        }
        Some((col, alpha))
    }
}

/// Texels of a piece to a pixel of the cover: what a standing portrait
/// shows of it, and twice what a flight cell does.
pub(crate) const DETAIL: f64 = 0.506;
/// Samples of the cover to a texel, each way.
const FINE: usize = 4;
/// Clear texels round every piece. The game halves the sheet, and for a
/// small screen halves it again, and one clear texel must be left.
const MARGIN: usize = 4;
/// The birds that look out of Pidgin's face.
pub(crate) const FACES: [Role; 5] = [Pidgin, Crumb, Pepper, Dusk, Messenger];

/// A mood's change to one part of the face.
pub(crate) struct Piece {
    pub name: &'static str,
    mood: Mood,
    /// Where on the cover to look for the change: left, top, right, bottom.
    within: [f64; 4],
}

const NEAR_EYE: [f64; 4] = [526., 162., 643., 307.];
const FAR_EYE: [f64; 4] = [643., 162., 728., 307.];
const BILL: [f64; 4] = [570., 240., 690., 362.];
/// All of it: both eyes and the bill.
#[cfg(test)]
const FACE: [f64; 4] = [526., 162., 728., 362.];
const fn lids(name: &'static str, lids: f64, within: [f64; 4]) -> Piece {
    Piece {
        name,
        mood: Mood { lids, bill: 0. },
        within,
    }
}
const fn bill(name: &'static str, bill: f64) -> Piece {
    Piece {
        name,
        mood: Mood { lids: 0., bill },
        within: BILL,
    }
}
/// Two stages of a blink for each eye, which can wink alone, and three of
/// a closing bill.
pub(crate) const PIECES: [Piece; 7] = [
    lids("near-half", 0.5, NEAR_EYE),
    lids("near-shut", 1., NEAR_EYE),
    lids("far-half", 0.5, FAR_EYE),
    lids("far-shut", 1., FAR_EYE),
    bill("bill-ajar", 1. / 3.),
    bill("bill-half", 2. / 3.),
    bill("bill-shut", 1.),
];

/// A box of the cover's texels at `DETAIL`: left, top, right, bottom.
type Frame = [usize; 4];

/// A piece as one bird wears it, over the frame it was looked for in: the
/// colour of each texel, and how much the mood changes it.
struct Study {
    frame: Frame,
    texels: Vec<(V, f64)>,
}

impl Piece {
    fn study(&self, role: Role) -> Study {
        let art = plate(role);
        let [left, top, right, bottom] = self.within.map(|side| side * DETAIL);
        let frame = [
            left.floor() as usize,
            top.floor() as usize,
            right.ceil() as usize,
            bottom.ceil() as usize,
        ];
        let wide = frame[2] - frame[0];
        let mut texels = Vec::with_capacity(wide * (frame[3] - frame[1]));
        for v in frame[1]..frame[3] {
            for u in frame[0]..frame[2] {
                let (mut moody, mut resting, mut cover) = (V::default(), V::default(), 0.);
                for sample in 0..FINE * FINE {
                    let fine = |texel: usize, step: usize| {
                        (texel as f64 + (step as f64 + 0.5) / FINE as f64) / DETAIL
                    };
                    let uv = v3(fine(u, sample % FINE), fine(v, sample / FINE), 0.);
                    let (Some(mood), Some(rest)) =
                        (art.face(uv, self.mood), art.face(uv, Mood::REST))
                    else {
                        continue;
                    };
                    moody = moody + mood.0 * mood.1;
                    resting = resting + rest.0 * rest.1;
                    cover += mood.1;
                }
                let samples = (FINE * FINE) as f64;
                let change = if cover > 0. {
                    let apart = (moody - resting) * (1. / cover);
                    apart.x.abs().max(apart.y.abs()).max(apart.z.abs())
                } else {
                    0.
                };
                texels.push((
                    moody * (1. / cover.max(1e-9)),
                    smooth((change - 2.5) / 7.5) * cover / samples,
                ));
            }
        }
        // The change reaches a texel further than it can be seen to, and
        // fades out there.
        let spread = |texels: &[(V, f64)], blend: &dyn Fn(&[f64]) -> f64| -> Vec<(V, f64)> {
            (0..texels.len())
                .map(|i| {
                    let (x, y) = ((i % wide) as i32, (i / wide) as i32);
                    let near: Vec<f64> = (0..9)
                        .filter_map(|k| {
                            let (x, y) = (x + k % 3 - 1, y + k / 3 - 1);
                            let inside = (0..wide as i32).contains(&x)
                                && (0..(texels.len() / wide) as i32).contains(&y);
                            inside.then(|| texels[y as usize * wide + x as usize].1)
                        })
                        .collect();
                    (texels[i].0, blend(&near))
                })
                .collect()
        };
        let texels = spread(&texels, &|near| near.iter().copied().fold(0., f64::max));
        let texels = spread(&texels, &|near| {
            near.iter().sum::<f64>() / near.len() as f64
        });
        Study { frame, texels }
    }
}

/// Where a piece lies: on the cover, in its pixels, and on the sheet.
pub(crate) struct Place {
    pub cover: [f64; 4],
    pub sheet: [usize; 2],
}

/// The sheet of moods: every piece of every face, a row to a bird.
pub(crate) struct Moods {
    pub wide: usize,
    pub high: usize,
    /// From one bird's row down to the next.
    pub row: usize,
    pub rgba: Vec<u8>,
    pub places: Vec<Place>,
}

impl Moods {
    pub(crate) fn paint() -> Self {
        let studies: Vec<Vec<Study>> = PIECES
            .iter()
            .map(|piece| FACES.into_iter().map(|role| piece.study(role)).collect())
            .collect();
        // One box for all the birds: whatever the mood changes on any of them.
        let frames: Vec<Frame> = studies
            .iter()
            .map(|birds| {
                let [left, top, ..] = birds[0].frame;
                let wide = birds[0].frame[2] - left;
                let changed = birds.iter().flat_map(|study| {
                    (0..study.texels.len())
                        .filter(|&i| study.texels[i].1 > 0.5 / 255.)
                        .map(|i| (i % wide + left, i / wide + top))
                });
                let mut frame = [usize::MAX, usize::MAX, 0, 0];
                for (u, v) in changed {
                    frame = [
                        frame[0].min(u),
                        frame[1].min(v),
                        frame[2].max(u + 1),
                        frame[3].max(v + 1),
                    ];
                }
                assert!(frame[0] < frame[2], "a mood that changes nothing");
                // A margin, and a size that halves twice.
                let [left, top] = [frame[0] - MARGIN, frame[1] - MARGIN];
                let grown =
                    |low: usize, high: usize| low + (high + MARGIN - low).next_multiple_of(4);
                [left, top, grown(left, frame[2]), grown(top, frame[3])]
            })
            .collect();
        let row = frames.iter().map(|f| f[3] - f[1]).max().unwrap();
        let wide: usize = frames.iter().map(|f| f[2] - f[0]).sum();
        let high = row * FACES.len();
        let mut rgba = vec![0u8; wide * high * 4];
        let mut places = Vec::new();
        let mut across = 0;
        for (birds, frame) in studies.iter().zip(&frames) {
            for (bird, study) in birds.iter().enumerate() {
                let within = study.frame;
                for v in frame[1]..frame[3] {
                    for u in frame[0]..frame[2] {
                        // A box may reach past where the change was looked for.
                        let inside = (within[0]..within[2]).contains(&u)
                            && (within[1]..within[3]).contains(&v);
                        let (colour, change) = if inside {
                            study.texels[(v - within[1]) * (within[2] - within[0]) + u - within[0]]
                        } else {
                            (V::default(), 0.)
                        };
                        let at = ((bird * row + v - frame[1]) * wide + across + u - frame[0]) * 4;
                        rgba[at..at + 4].copy_from_slice(&[
                            colour.x.round() as u8,
                            colour.y.round() as u8,
                            colour.z.round() as u8,
                            (255. * change).round() as u8,
                        ]);
                    }
                }
            }
            places.push(Place {
                cover: [
                    frame[0] as f64 / DETAIL,
                    frame[1] as f64 / DETAIL,
                    (frame[2] - frame[0]) as f64 / DETAIL,
                    (frame[3] - frame[1]) as f64 / DETAIL,
                ],
                sheet: [across, 0],
            });
            across += frame[2] - frame[0];
        }
        Self {
            wide,
            high,
            row,
            rgba,
            places,
        }
    }
}

#[test]
fn a_face_at_rest_is_the_plate() {
    // No mood, no change: the sheets are drawn through the same door.
    for role in FACES {
        let art = plate(role);
        for (x, y) in [
            (580., 212.),
            (694., 265.),
            (620., 300.),
            (640., 250.),
            (560., 330.),
        ] {
            let uv = v3(x, y, 0.);
            let plain = art.sample(Body, uv).unwrap().0;
            let resting = art.face(uv, Mood::REST).unwrap().0;
            let lidded =
                art.lids.is_some_and(|lids| lids.rest > 0.) && expression::open_eye(x, y) > 0.;
            assert!(
                lidded || (plain - resting).norm() == 0.,
                "{role:?} at {x}, {y}"
            );
        }
    }
}

#[test]
fn the_moods_fit_their_sheet() {
    let moods = Moods::paint();
    assert_eq!(moods.rgba.len(), moods.wide * moods.high * 4);
    assert!(moods.wide % 4 == 0 && moods.row % 4 == 0);
    for (piece, place) in PIECES.iter().zip(&moods.places) {
        let [wide, high] =
            [place.cover[2], place.cover[3]].map(|side| (side * DETAIL).round() as usize);
        assert!(wide % 4 == 0 && high % 4 == 0 && place.sheet[0] % 4 == 0);
        for bird in 0..FACES.len() {
            let alpha = |u: usize, v: usize| {
                moods.rgba[((bird * moods.row + v) * moods.wide + place.sheet[0] + u) * 4 + 3]
            };
            // Clear at the edge, and changed somewhere within.
            let mut changed = 0;
            for v in 0..high {
                for u in 0..wide {
                    let edge =
                        u < MARGIN - 1 || v < MARGIN - 1 || u + MARGIN > wide || v + MARGIN > high;
                    assert!(
                        !edge || alpha(u, v) == 0,
                        "{} spills at {u}, {v}",
                        piece.name
                    );
                    changed += usize::from(alpha(u, v) > 200);
                }
            }
            assert!(
                changed > 40,
                "{} changes {changed} texels of bird {bird}",
                piece.name
            );
        }
    }
}

#[test]
fn no_pose_covers_the_face() {
    // The game lays a mood over the finished drawing, so a wing across the
    // face would end up under it. The sleeve shows that the measure can
    // see a wing: the near one lies over it in every pose.
    const SLEEVE: [f64; 4] = [340., 330., 440., 430.];
    for frame in 0..67 {
        let act = crate::rig::Bird::new(Pidgin, frame).pilot_action();
        assert!(act.in_view(FACE) == 1., "pose {frame} covers the face");
        assert!(act.in_view(SLEEVE) < 0.8, "pose {frame} bares the sleeve");
    }
}
