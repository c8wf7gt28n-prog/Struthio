//! The rings: the six of a round, cyan, and the gold ring at the moon.
//!
//! A ring is a turning band over a breathing halo, with sparks in orbit
//! around it. It arrives in a shockwave that closes on it, and when it is
//! taken it bursts: the band swells and is gone, two shockwaves open and
//! sparks fly. The old game painted the pictures with code when it loaded,
//! and `Rings::load` paints the same ones; `Rings::load_in` paints them as
//! the game shows them now. `Rings::live` and `Rings::burst` then say what is
//! drawn where: pictures in the order they are laid down, each with the frame
//! pixels it fills.
//!
//! ```
//! use struthio::art::rings::{RING_BURST_TICKS, RingKind, Rings};
//! use struthio::gfx::colour::BLACK;
//! use struthio::gfx::{Rect, Surface};
//!
//! let rings = Rings::load();
//! let mut frame = Surface::filled(300, 300, BLACK);
//! // A cyan ring long since arrived, centred on the frame, at tick 40.
//! for placed in rings.live(RingKind::Cyan, (150, 150), 40, 1000) {
//!     placed.draw(&mut frame, Rect::new(0, 0, 300, 300));
//! }
//! assert_ne!(frame.at(150, 121), BLACK, "the band passes over the middle of the ring");
//! assert!(rings.burst(RingKind::Cyan, (150, 150), RING_BURST_TICKS).is_empty(), "the burst is over");
//! ```
//!
//! A ring at rest is drawn exactly as it was painted: its band is 72 frame
//! pixels across, its halo 96, and its sparks are painted at the sizes they
//! are shown. Only in the 22 ticks of an arrival or a burst do pictures grow
//! and shrink, and then `Placed::onto` is not the size of the picture and
//! the picture is stretched to fit, as the old game stretched it.
//!
//! In the old game the rings are drawn behind the eggs and the riders, and a
//! burst in front of every ring.
use super::look::Look;
use crate::gfx::{Rect, Stamp, Surface};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

mod fire;
mod paint;
mod pictures;

pub use super::props::Placed;
use fire::Light;
use pictures::{BAND_ACROSS, HALO_ACROSS, Tone};

/// The two colourings of a ring.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RingKind {
    /// One of the six rings of a round.
    Cyan,
    /// The gold ring at the moon.
    Gold,
}

impl RingKind {
    pub const ALL: [RingKind; 2] = [RingKind::Cyan, RingKind::Gold];
}

/// How strong a halo or a shockwave is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Strength {
    Faint,
    Soft,
    Strong,
    Full,
}

impl Strength {
    pub const ALL: [Strength; 4] =
        [Strength::Faint, Strength::Soft, Strength::Strong, Strength::Full];
    /// How bright the halo's glow is at each strength, of 1.
    const OF_A_HALO: [f64; 4] = [0.34, 0.48, 0.62, 0.78];
    /// How opaque the shockwave is at each strength, of 1.
    const OF_A_SHOCK: [f64; 4] = [0.22, 0.46, 0.72, 1.0];
}

/// The three sizes of a spark's star.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SparkSize {
    Small,
    Medium,
    Large,
}

impl SparkSize {
    pub const ALL: [SparkSize; 3] =
        [SparkSize::Small, SparkSize::Medium, SparkSize::Large];
}

/// What a spark is doing, which decides how large its picture is painted.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spark {
    /// One of the three in orbit around a ring at rest.
    Orbiting,
    /// One of the four that close in as a ring arrives.
    Arriving,
    /// One of the eight thrown out when a ring is taken.
    Bursting,
}

impl Spark {
    pub const ALL: [Spark; 3] =
        [Spark::Orbiting, Spark::Arriving, Spark::Bursting];

    /// How many frame pixels across the spark's picture is: the size it is
    /// shown at.
    const fn across(self, size: SparkSize) -> usize {
        const ACROSS: [[usize; 3]; 3] =
            [[12, 17, 21], [15, 15, 15], [12, 18, 24]];
        ACROSS[self as usize][size as usize]
    }
}

/// One of a ring's pictures.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RingPicture {
    /// The band at one step of its turn. The steps come round again after
    /// `BAND_STEPS`.
    Band {
        step: usize,
    },
    /// The band of a ring that cannot be taken yet, dark and still.
    Locked,
    Halo(Strength),
    Shock(Strength),
    Spark(Spark, SparkSize),
}

impl RingPicture {
    /// Every picture a ring has.
    pub fn all() -> impl Iterator<Item = RingPicture> {
        let bands = (0..BAND_STEPS).map(|step| RingPicture::Band { step });
        let sparks = Spark::ALL.into_iter().flat_map(|spark| {
            SparkSize::ALL.map(|size| RingPicture::Spark(spark, size))
        });
        bands
            .chain([RingPicture::Locked])
            .chain(Strength::ALL.map(RingPicture::Halo))
            .chain(Strength::ALL.map(RingPicture::Shock))
            .chain(sparks)
    }
}

/// The band turns through this many pictures, and then is where it began:
/// its eight segments have each moved on to the next one's place.
pub const BAND_STEPS: usize = 10;
/// A ring takes this many ticks to arrive.
pub const RING_INTRO_TICKS: i64 = 22;
/// A ring that is taken bursts for this many ticks.
pub const RING_BURST_TICKS: i64 = 22;
/// The six rings of a round do not turn in step: the old game drew each
/// with its tick this many ticks ahead of the ring before it
/// (`tick + RING_STAGGER_TICKS * order`, for the ring taken `order`th, from 1).
pub const RING_STAGGER_TICKS: i64 = 9;

/// The band holds each step of its turn for this many ticks.
const BAND_STEP_TICKS: i64 = 3;

/// The halo of a ring at rest breathes in and out through these, one every
/// eight ticks.
const BREATH: [Strength; 8] = [
    Strength::Faint,
    Strength::Soft,
    Strength::Strong,
    Strength::Full,
    Strength::Full,
    Strength::Strong,
    Strength::Soft,
    Strength::Faint,
];

/// The sparks in orbit twinkle through these sizes, one every four ticks.
const TWINKLE: [SparkSize; 4] =
    [SparkSize::Small, SparkSize::Medium, SparkSize::Large, SparkSize::Medium];

/// A shockwave fades through these as it travels.
const FADING: [Strength; 4] =
    [Strength::Full, Strength::Strong, Strength::Soft, Strength::Faint];

/// Sparks shrink through these as they close in or fly out.
const SHRINKING: [SparkSize; 3] =
    [SparkSize::Large, SparkSize::Medium, SparkSize::Small];

/// The shockwave is painted this many pixels across and stretched to the
/// size it has reached: twice as fine as the old game painted it, since it
/// is shown at up to 276.
const SHOCK_ACROSS: usize = 192;
/// Sparks orbit a ring at rest this many frame pixels from its centre,
const ORBIT_RADIUS: f64 = 43.5;
/// this many radians further round each tick.
const ORBIT_PER_TICK: f64 = 0.045;
/// The arriving sparks turn this many radians each tick.
const ARRIVAL_TURN_PER_TICK: f64 = 0.02;

/// One ring's pictures in one colouring.
struct Set {
    bands: [Surface; BAND_STEPS],
    locked: Surface,
    halos: [Surface; 4],
    shocks: [Surface; 4],
    sparks: [[Surface; 3]; 3],
}

impl Set {
    fn paint(kind: RingKind, look: Look) -> Set {
        let (bands, locked, halos, tone) = match look {
            Look::Painted => {
                let (tone, glow) = (Tone::live(kind), pictures::glow(kind));
                (
                    std::array::from_fn(|step| {
                        pictures::paint_band(&tone, step)
                    }),
                    pictures::paint_band(&Tone::locked(kind), 0),
                    Strength::OF_A_HALO
                        .map(|strength| pictures::paint_halo(glow, strength)),
                    tone,
                )
            }
            Look::Shown => {
                let light = Light::live(kind);
                (
                    std::array::from_fn(|step| fire::paint_band(&light, step)),
                    fire::paint_band(&Light::locked(kind), 0),
                    Strength::OF_A_HALO
                        .map(|strength| fire::paint_halo(&light, strength)),
                    light.tone(),
                )
            }
        };
        Set {
            bands,
            locked,
            halos,
            shocks: Strength::OF_A_SHOCK.map(|strength| {
                pictures::paint_shock(SHOCK_ACROSS, &tone, strength)
            }),
            sparks: Spark::ALL.map(|spark| {
                SparkSize::ALL.map(|size| {
                    pictures::paint_spark(spark.across(size), &tone, size)
                })
            }),
        }
    }
}

/// Every picture of the rings, painted once.
pub struct Rings {
    sets: [Set; 2],
}

impl Rings {
    /// Paints every picture as the old game painted it. It takes a few
    /// milliseconds.
    pub fn load() -> Rings {
        Rings::load_in(Look::Painted)
    }

    /// Paints every picture in this look.
    pub fn load_in(look: Look) -> Rings {
        Rings { sets: RingKind::ALL.map(|kind| Set::paint(kind, look)) }
    }

    /// One picture of a ring.
    pub fn picture(&self, kind: RingKind, picture: RingPicture) -> &Surface {
        let set = &self.sets[kind as usize];
        match picture {
            RingPicture::Band { step } => &set.bands[step % BAND_STEPS],
            RingPicture::Locked => &set.locked,
            RingPicture::Halo(strength) => &set.halos[strength as usize],
            RingPicture::Shock(strength) => &set.shocks[strength as usize],
            RingPicture::Spark(spark, size) => {
                &set.sparks[spark as usize][size as usize]
            }
        }
    }

    /// A ring that is there to be taken, first picture to last.
    ///
    /// `centre` is its centre in frame pixels. `tick` is the clock it turns,
    /// breathes and twinkles to (see `RING_STAGGER_TICKS`). `age` is how many
    /// ticks ago its arrival began: through the first `RING_INTRO_TICKS` it
    /// springs open inside a closing shockwave, and at any other age,
    /// before or after, it is at rest. The six rings of a round arrive
    /// together when the round begins, the gold ring when it opens.
    pub fn live(
        &self,
        kind: RingKind,
        centre: (i32, i32),
        tick: i64,
        age: i64,
    ) -> Vec<Placed<'_>> {
        let mut ring = Layout::new(self, kind, centre);
        if (0..RING_INTRO_TICKS).contains(&age) {
            ring.arriving(tick, age as f64 / RING_INTRO_TICKS as f64);
        } else {
            ring.resting(tick);
        }
        ring.placed
    }

    /// A ring that cannot be taken yet: its faintest halo and its dark band.
    pub fn locked(
        &self,
        kind: RingKind,
        centre: (i32, i32),
    ) -> Vec<Placed<'_>> {
        let mut ring = Layout::new(self, kind, centre);
        ring.put(RingPicture::Halo(Strength::Faint), CENTRED);
        ring.put(RingPicture::Locked, CENTRED);
        ring.placed
    }

    /// A ring being taken, `age` ticks after it was, first picture to last.
    /// Before the taking and from `RING_BURST_TICKS` after it, nothing.
    pub fn burst(
        &self,
        kind: RingKind,
        centre: (i32, i32),
        age: i64,
    ) -> Vec<Placed<'_>> {
        let mut ring = Layout::new(self, kind, centre);
        if (0..RING_BURST_TICKS).contains(&age) {
            ring.bursting(age);
        }
        ring.placed
    }
}

/// No distance from the ring's centre.
const CENTRED: (f64, f64) = (0.0, 0.0);

/// The pictures of one ring, gathered in the order they are drawn.
struct Layout<'a> {
    rings: &'a Rings,
    kind: RingKind,
    centre: (f64, f64),
    placed: Vec<Placed<'a>>,
}

impl<'a> Layout<'a> {
    fn new(rings: &'a Rings, kind: RingKind, centre: (i32, i32)) -> Layout<'a> {
        Layout {
            rings,
            kind,
            centre: (f64::from(centre.0), f64::from(centre.1)),
            placed: Vec::new(),
        }
    }

    /// Places a picture at its own size, its middle `offset` from the ring's
    /// centre.
    fn put(&mut self, picture: RingPicture, offset: (f64, f64)) {
        let across = self.rings.picture(self.kind, picture).width() as f64;
        self.stretch(picture, across, offset);
    }

    /// Places a picture `across` frame pixels wide and high, its middle
    /// `offset` from the ring's centre.
    fn stretch(
        &mut self,
        picture: RingPicture,
        across: f64,
        offset: (f64, f64),
    ) {
        let picture = self.rings.picture(self.kind, picture);
        let across = across.round().max(1.0);
        let corner = |centre: f64, offset: f64| {
            (centre + offset - across / 2.0).round() as i32
        };
        let onto = Rect::new(
            corner(self.centre.0, offset.0),
            corner(self.centre.1, offset.1),
            across as i32,
            across as i32,
        );
        self.placed.push(Placed { picture, onto, how: Stamp::OVER });
    }

    /// A ring at rest: the halo, the sparks that are passing behind, the
    /// band, and the sparks that are passing in front.
    fn resting(&mut self, tick: i64) {
        let orbiting: [((f64, f64), RingPicture); 3] =
            std::array::from_fn(|spark| {
                let (sin, cos) = (tick as f64 * ORBIT_PER_TICK
                    + spark as f64 * (TAU / 3.0))
                    .sin_cos();
                let size = TWINKLE
                    [((tick >> 2) + spark as i64 * 2).rem_euclid(4) as usize];
                (
                    (cos * ORBIT_RADIUS, sin * ORBIT_RADIUS),
                    RingPicture::Spark(Spark::Orbiting, size),
                )
            });
        // A spark in the lower half of its orbit is on the near side of the
        // ring.
        let passing = |in_front: bool| {
            orbiting
                .into_iter()
                .filter(move |((_, down), _)| (*down > 0.0) == in_front)
        };
        self.put(
            RingPicture::Halo(BREATH[(tick >> 3).rem_euclid(8) as usize]),
            CENTRED,
        );
        passing(false).for_each(|(offset, spark)| self.put(spark, offset));
        self.put(band_at(tick), CENTRED);
        passing(true).for_each(|(offset, spark)| self.put(spark, offset));
    }

    /// A ring arriving, `along` its arrival from 0 to 1: the halo and the
    /// band spring open, a shockwave closes on them and fades, and four
    /// sparks close in with it.
    fn arriving(&mut self, tick: i64, along: f64) {
        let scale = spring((along * 1.35).min(1.0)).max(0.08);
        self.stretch(
            RingPicture::Halo(Strength::Full),
            HALO_ACROSS as f64 * scale.max(0.4),
            CENTRED,
        );
        self.stretch(band_at(tick), BAND_ACROSS as f64 * scale, CENTRED);
        self.stretch(
            RingPicture::Shock(FADING[stage(along, 4)]),
            240.0 - 156.0 * along,
            CENTRED,
        );
        let spark =
            RingPicture::Spark(Spark::Arriving, SHRINKING[stage(along, 3)]);
        let radius = 90.0 * (1.0 - along) + 33.0;
        for corner in 0..4 {
            let (sin, cos) = (f64::from(corner) * FRAC_PI_2
                + FRAC_PI_4
                + tick as f64 * ARRIVAL_TURN_PER_TICK)
                .sin_cos();
            self.put(spark, (cos * radius, sin * radius));
        }
    }

    /// A ring taken `age` ticks ago: the band swells for seven ticks, one
    /// shockwave opens at once and a second three ticks behind it, and eight
    /// sparks fly out, every other one a little askew and not so far.
    fn bursting(&mut self, age: i64) {
        let eased = |ticks: i64, of: i64| {
            1.0 - (1.0 - ticks as f64 / of as f64).powi(2)
        };
        let along = age as f64 / RING_BURST_TICKS as f64;
        let reach = eased(age, RING_BURST_TICKS);
        if age < 7 {
            self.stretch(
                RingPicture::Band { step: age as usize },
                BAND_ACROSS as f64 + age as f64 * 9.6,
                CENTRED,
            );
        }
        self.stretch(
            RingPicture::Shock(FADING[stage(along, 4)]),
            90.0 + reach * 186.0,
            CENTRED,
        );
        if age > 3 {
            let late = (age - 3) as f64 / (RING_BURST_TICKS - 3) as f64;
            let fading = FADING[(1 + stage(late, 3)).min(3)];
            self.stretch(
                RingPicture::Shock(fading),
                78.0 + eased(age - 3, RING_BURST_TICKS - 3) * 120.0,
                CENTRED,
            );
        }
        let size = SHRINKING[(age / 7).min(2) as usize];
        for spoke in 0..8 {
            let askew = spoke % 2 == 1;
            let (sin, cos) = (f64::from(spoke) * FRAC_PI_4
                + if askew { 0.2 } else { 0.0 })
            .sin_cos();
            let radius = 30.0 + reach * if askew { 90.0 } else { 114.0 };
            self.put(
                RingPicture::Spark(Spark::Bursting, size),
                (cos * radius, sin * radius),
            );
        }
    }
}

/// The step of its turn the band has reached at a tick.
fn band_at(tick: i64) -> RingPicture {
    RingPicture::Band {
        step: tick.div_euclid(BAND_STEP_TICKS).rem_euclid(BAND_STEPS as i64)
            as usize,
    }
}

/// Which of `stages` equal stages something `along` its way (0 to 1) is in.
fn stage(along: f64, stages: usize) -> usize {
    ((along * stages as f64) as usize).min(stages - 1)
}

/// From 0 to 1, overshooting a little before it settles: how a ring springs
/// open.
fn spring(along: f64) -> f64 {
    const OVERSHOOT: f64 = 1.9;
    let back = along - 1.0;
    1.0 + (OVERSHOOT + 1.0) * back.powi(3) + OVERSHOOT * back.powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::decode;
    use crate::gfx::surface::unpack;

    /// The old game's four shockwaves of each kind, strongest first, are on
    /// this row of its recorded sheet.
    const SHOCKS_ROW: usize = 240;

    #[test]
    fn a_shock_painted_at_the_old_size_is_the_shock_the_old_game_painted() {
        let sheet =
            decode(include_bytes!("../../../tests/golden/props/sheet.webp"));
        for (set, kind) in RingKind::ALL.into_iter().enumerate() {
            for (column, strength) in
                Strength::OF_A_SHOCK.into_iter().rev().enumerate()
            {
                let shock =
                    pictures::paint_shock(96, &Tone::live(kind), strength);
                for (i, &ours) in shock.pixels().iter().enumerate() {
                    let theirs = sheet.at(
                        (set * 4 + column) * 96 + i % 96,
                        SHOCKS_ROW + i / 96,
                    );
                    let apart = unpack(ours)
                        .into_iter()
                        .zip(unpack(theirs))
                        .map(|(a, b)| a.abs_diff(b))
                        .max();
                    assert!(
                        apart <= Some(1),
                        "the {kind:?} shock of strength {strength} at pixel {i}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_finer_shock_is_the_same_wave() {
        let tone = Tone::live(RingKind::Cyan);
        let (old, fine) = (
            pictures::paint_shock(96, &tone, 1.0),
            pictures::paint_shock(SHOCK_ACROSS, &tone, 1.0),
        );
        let weight = |picture: &Surface| {
            picture
                .pixels()
                .iter()
                .map(|&pixel| f64::from(pixel >> 24))
                .sum::<f64>()
        };
        let ratio = weight(&fine) / weight(&old);
        assert!(
            (ratio - 4.0).abs() < 0.04,
            "twice as fine is four times the paint, not {ratio} times"
        );
    }
}
