//! The rings: the six of a round, cyan, and the gold ring at the moon.
//!
//! A ring is a turning band over a breathing halo, with sparks in orbit
//! around it. It arrives in a shockwave that closes on it, and when it is
//! taken it bursts: the band swells and is gone, two shockwaves open and
//! sparks fly. `Rings::load` paints every picture that takes, once.
//! `Ring::live` and `Ring::burst` then say what is drawn where: pictures in the
//! order they are laid down, each with the frame pixels it fills.
//!
//! ```
//! use struthio::art::rings::{RING_BURST_TICKS, RingKind, Rings};
//! use struthio::gfx::Surface;
//! use struthio::gfx::colour::BLACK;
//!
//! let rings = Rings::load();
//! let ring = rings.of(RingKind::Cyan);
//! let mut frame = Surface::filled(300, 300, BLACK);
//! // A cyan ring long since arrived, centred on the frame, at tick 40.
//! for placed in ring.live((150, 150), 40, 1000) {
//!     placed.draw(&mut frame);
//! }
//! assert_ne!(frame.at(150, 121), BLACK, "the band passes over the middle of the ring");
//! assert!(ring.burst((150, 150), RING_BURST_TICKS).is_empty(), "the burst is over");
//! ```
//!
//! A ring at rest is drawn exactly as it was painted: its band is 72 frame
//! pixels across, its halo 96, and its sparks are painted at the sizes they
//! are shown. Only in the 22 ticks of an arrival or a burst do pictures grow
//! and shrink, and then `Placed::onto` is not the size of the picture and
//! the picture is stretched to fit, as the old game stretched it.
use super::{Placed, in_turn};
use crate::gfx::{Rect, Surface};
use fire::{BAND_ACROSS, Flame, HALO_ACROSS};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

mod fire;
mod paint;

/// The two colourings of a ring.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RingKind {
    /// One of the six rings of a round.
    Cyan,
    /// The gold ring at the moon.
    Gold,
}

/// Both rings, painted once.
pub struct Rings {
    cyan: Ring,
    gold: Ring,
    /// The band of a ring of the round that cannot be taken yet, dark and
    /// still. The gold ring is not there until it can be.
    pub locked: Surface,
}

/// The pictures of one ring.
pub struct Ring {
    /// The band at each step of its turn.
    pub bands: [Surface; BAND_STEPS],
    /// The halo, from its faintest to its brightest.
    pub halos: [Surface; 4],
    /// The shockwave, as it fades.
    pub shocks: [Surface; 4],
    /// A spark in orbit around the ring at rest: small, larger and largest.
    pub orbiting: [Surface; 3],
    /// A spark that closes in as the ring arrives, as it shrinks.
    pub arriving: [Surface; 3],
    /// A spark thrown out when the ring is taken, as it shrinks.
    pub bursting: [Surface; 3],
}

/// The band turns through this many pictures, and then is where it began:
/// its eight segments have each moved on to the next one's place.
pub const BAND_STEPS: usize = 10;
/// The shockwave is painted this many pixels across and stretched to the size
/// it has reached: twice as fine as the old game painted it, since it is shown
/// at up to 276.
const SHOCK_ACROSS: usize = 192;

impl Rings {
    /// Paints every picture. It takes a few hundredths of a second.
    pub fn load() -> Rings {
        Rings {
            cyan: Ring::paint(&fire::CYAN),
            gold: Ring::paint(&fire::GOLD),
            locked: fire::paint_band(&fire::LOCKED, 0),
        }
    }

    /// The pictures of a ring of this kind.
    pub fn of(&self, kind: RingKind) -> &Ring {
        match kind {
            RingKind::Cyan => &self.cyan,
            RingKind::Gold => &self.gold,
        }
    }
}

/// A ring takes this many ticks to arrive.
pub const RING_INTRO_TICKS: i64 = 22;
/// A ring that is taken bursts for this many ticks.
pub const RING_BURST_TICKS: i64 = 22;
/// The six rings of a round do not turn in step: each is drawn with its tick
/// this many ticks ahead of the ring before it.
pub const RING_STAGGER_TICKS: i64 = 9;

/// The band holds each step of its turn for this many ticks.
const BAND_HELD: i64 = 3;
/// The halo of a ring at rest breathes in and out through these of its
/// pictures, and holds each for so many ticks.
const BREATH: [usize; 8] = [0, 1, 2, 3, 3, 2, 1, 0];
const BREATH_HELD: i64 = 8;
/// Three sparks go round a ring at rest, a third of the way apart, and a third
/// of their twinkling: how far each is ahead of the first, in radians and in
/// ticks.
const IN_ORBIT: [(f64, i64); 3] =
    [(0.0, 0), (TAU / 3.0, 5), (2.0 * TAU / 3.0, 11)];
/// They go this many frame pixels from its centre, and this many radians
/// further in each tick.
const ORBIT_RADIUS: f64 = 43.5;
const ORBIT_PER_TICK: f64 = 0.045;
/// They twinkle through these of their pictures, and hold each for so many
/// ticks.
const TWINKLE: [usize; 4] = [0, 1, 2, 1];
const TWINKLE_HELD: i64 = 4;
/// The sparks of an arrival turn this many radians in each tick.
const ARRIVAL_PER_TICK: f64 = 0.02;
/// The band of a burst is there for a third of it, and its sparks are smaller
/// from third to third.
const THIRD_OF_A_BURST: i64 = RING_BURST_TICKS / 3;
/// The band swells by so many frame pixels in each tick,
const SWELL_PER_TICK: f64 = 9.6;
/// and the second shockwave opens this many ticks behind the first.
const SECOND_BEHIND: i64 = 3;

impl Ring {
    fn paint(flame: &Flame) -> Ring {
        let spark = |(across, reach)| fire::paint_spark(flame, across, reach);
        Ring {
            bands: std::array::from_fn(|step| fire::paint_band(flame, step)),
            halos: [0.34, 0.48, 0.62, 0.78]
                .map(|strength| fire::paint_halo(flame, strength)),
            shocks: [1.0, 0.72, 0.46, 0.22].map(|strength| {
                fire::paint_shock(flame, SHOCK_ACROSS, strength)
            }),
            orbiting: [(12, 3.2), (17, 5.2), (21, 7.2)].map(spark),
            arriving: [(15, 7.2), (15, 5.2), (15, 3.2)].map(spark),
            bursting: [(24, 7.2), (18, 5.2), (12, 3.2)].map(spark),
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
        (x, y): (i32, i32),
        tick: i64,
        age: i64,
    ) -> Vec<Placed<'_>> {
        let centre = [f64::from(x), f64::from(y)];
        if (0..RING_INTRO_TICKS).contains(&age) {
            self.as_it_arrives(centre, tick, age)
        } else {
            self.at_rest(centre, tick)
        }
    }

    /// A ring being taken, `age` ticks after it was, first picture to last.
    /// Before the taking and from `RING_BURST_TICKS` after it, nothing.
    pub fn burst(&self, (x, y): (i32, i32), age: i64) -> Vec<Placed<'_>> {
        if (0..RING_BURST_TICKS).contains(&age) {
            self.as_it_bursts([f64::from(x), f64::from(y)], age)
        } else {
            vec![]
        }
    }

    /// A ring at rest: the halo, the sparks that are passing behind, the
    /// band, and the sparks that are passing in front.
    fn at_rest(&self, centre: [f64; 2], tick: i64) -> Vec<Placed<'_>> {
        let halo = &self.halos[*in_turn(&BREATH, BREATH_HELD, tick)];
        let band = in_turn(&self.bands, BAND_HELD, tick);
        let mut behind = vec![centred(halo, centre)];
        let mut in_front = vec![centred(band, centre)];
        for (farther, later) in IN_ORBIT {
            let twinkle = in_turn(&TWINKLE, TWINKLE_HELD, tick + later);
            let angle = tick as f64 * ORBIT_PER_TICK + farther;
            let place = around(centre, angle, ORBIT_RADIUS);
            // The lower half of its orbit is on the near side of the ring.
            let near = angle.sin() > 0.0;
            let side = if near { &mut in_front } else { &mut behind };
            side.push(centred(&self.orbiting[*twinkle], place));
        }
        behind.extend(in_front);
        behind
    }

    /// A ring that began to arrive `age` ticks ago: the halo and the band
    /// spring open, a shockwave closes on them and fades, and four sparks close
    /// in with it.
    fn as_it_arrives(
        &self,
        centre: [f64; 2],
        tick: i64,
        age: i64,
    ) -> Vec<Placed<'_>> {
        let along = age as f64 / RING_INTRO_TICKS as f64;
        // It is open before the shockwave has closed on it, and its halo is
        // there from the first.
        let open = spring((along * 1.35).min(1.0)).max(0.08);
        let band = in_turn(&self.bands, BAND_HELD, tick);
        let shock = once_through(&self.shocks, RING_INTRO_TICKS, age);
        let mut drawn = vec![
            sized(&self.halos[3], HALO_ACROSS as f64 * open.max(0.4), centre),
            sized(band, BAND_ACROSS as f64 * open, centre),
            sized(shock, between(240.0, 84.0, along), centre),
        ];
        let spark = once_through(&self.arriving, RING_INTRO_TICKS, age);
        drawn.extend([0.5, 1.5, 2.5, 3.5].map(|corner| {
            let angle = corner * FRAC_PI_2 + tick as f64 * ARRIVAL_PER_TICK;
            centred(spark, around(centre, angle, between(123.0, 33.0, along)))
        }));
        drawn
    }

    /// A ring taken `age` ticks ago: the band swells and is gone, one shockwave
    /// opens at once and a second behind it, and eight sparks fly out, every
    /// other one a little askew and not so far.
    fn as_it_bursts(&self, centre: [f64; 2], age: i64) -> Vec<Placed<'_>> {
        let mut drawn = Vec::new();
        if age < THIRD_OF_A_BURST {
            let across = BAND_ACROSS as f64 + age as f64 * SWELL_PER_TICK;
            drawn.push(sized(&self.bands[age as usize], across, centre));
        }
        let gone = slowing(age, RING_BURST_TICKS);
        let shock = once_through(&self.shocks, RING_BURST_TICKS, age);
        drawn.push(sized(shock, between(90.0, 276.0, gone), centre));
        if age >= SECOND_BEHIND {
            let age = age - SECOND_BEHIND;
            let ticks = RING_BURST_TICKS - SECOND_BEHIND;
            let shock = once_through(&self.shocks[1..], ticks, age);
            let across = between(78.0, 198.0, slowing(age, ticks));
            drawn.push(sized(shock, across, centre));
        }
        let third = (age / THIRD_OF_A_BURST).min(2) as usize;
        let spark = &self.bursting[third];
        drawn.extend((0..8).map(|spoke| {
            let (askew, far) =
                if spoke % 2 == 0 { (0.0, 144.0) } else { (0.2, 120.0) };
            let angle = f64::from(spoke) * FRAC_PI_4 + askew;
            centred(spark, around(centre, angle, between(30.0, far, gone)))
        }));
        drawn
    }
}

/// A picture made `across` frame pixels wide and high, its middle at a place.
fn sized(picture: &Surface, across: f64, [x, y]: [f64; 2]) -> Placed<'_> {
    let across = across.round();
    let corner = |middle: f64| (middle - across / 2.0).round() as i32;
    let onto = Rect::new(corner(x), corner(y), across as i32, across as i32);
    Placed { picture, onto }
}

/// A picture at its own size, its middle at a place.
fn centred(picture: &Surface, middle: [f64; 2]) -> Placed<'_> {
    sized(picture, picture.width() as f64, middle)
}

/// The place that is so far from a centre, at an angle.
fn around([x, y]: [f64; 2], angle: f64, radius: f64) -> [f64; 2] {
    [x + angle.cos() * radius, y + angle.sin() * radius]
}

/// The one of a row of pictures that is shown at an age, when the row is gone
/// through once in so many ticks.
fn once_through(row: &[Surface], ticks: i64, age: i64) -> &Surface {
    &row[(row.len() as i64 * age / ticks) as usize]
}

fn between(from: f64, to: f64, along: f64) -> f64 {
    from + (to - from) * along
}

/// From 0 to 1 in so many ticks, fast at first and ever more slowly.
fn slowing(age: i64, ticks: i64) -> f64 {
    1.0 - (1.0 - age as f64 / ticks as f64).powi(2)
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
    use std::collections::BTreeSet;

    #[test]
    fn the_second_wave_of_a_taken_ring_opens_a_little_behind_the_first() {
        let rings = Rings::load();
        for age in 0..RING_BURST_TICKS {
            let taken = rings.gold.burst((0, 0), age);
            let waves = taken
                .iter()
                .filter(|placed| placed.picture.width() == SHOCK_ACROSS)
                .count();
            let opened = if age < SECOND_BEHIND { 1 } else { 2 };
            assert_eq!(waves, opened, "{age} ticks after it was taken");
        }
    }

    #[test]
    fn the_sparks_around_a_ring_twinkle_one_after_another() {
        let rings = Rings::load();
        for tick in 0..100 {
            let at_rest = rings.cyan.live((0, 0), tick, RING_INTRO_TICKS);
            let sizes: BTreeSet<i32> = at_rest
                .iter()
                .map(|placed| placed.onto.w)
                .filter(|across| *across < BAND_ACROSS as i32)
                .collect();
            assert!(sizes.len() > 1, "all three are alike at tick {tick}");
        }
    }
}
