//! The middle of the HUD: the moon that every round is a climb to, which turns
//! with the one in the sky, and the six rings of the round on either side of
//! it, which light up as they are taken. Once the gold ring is out it hangs
//! around the moon here, as it does there.
use super::{Notes, Since};
use crate::art::moon_map;
use crate::art::rings::{BAND_STEPS, RingKind, Rings};
use crate::gfx::{Globe, Stamp, Surface, soft_light};
use crate::sim::state::Climb;

/// The moon is the one in the sky, made so small, and its map with it: that has
/// a column and a row for every pixel of the moon where it faces the viewer.
const RADIUS: f32 = 28.0;
const MAP_SIZE: (usize, usize) = (176, 88);

/// The light around the moon: how far it reaches, and how strong it is, of 255,
/// at rest and by how much more as a beat lands. It has another colour once the
/// gold ring is out.
pub const HALO: usize = 72;
const MOONSHINE: [f32; 2] = [105.0, 75.0];
const MOONLIGHT: u32 = 0x1C6CE0;
const GOLDLIGHT: u32 = 0xF08018;

/// How large a ring of the round is, and how far to the right of the moon each
/// has its place: three are on either side.
const RING_SIDE: usize = 28;
const PLACES: [i32; 6] = [-121, -88, -55, 55, 88, 121];
/// From the middle of the moon to the far side of the last ring.
pub const REACH: i32 = PLACES[5] + RING_SIDE as i32 / 2;
/// The light of a ring that is lit, and as much more as one just taken has, of
/// 255.
const RING_LIGHT: u32 = 60;
const TAKEN_LIGHT: u32 = 195;
/// Ticks for which a ring just taken is seen to be.
const RING_TICKS: u32 = 40;
/// The gold ring turns by a step every so many ticks.
const BAND_TICKS: usize = 5;

pub struct Round {
    moon: Globe,
    halo: Surface,
    /// A ring still to take, and one that is lit.
    rings: [Surface; 2],
    ring_light: Surface,
    /// The gold ring at every step of its turn.
    gold: [Surface; BAND_STEPS],
    /// The climb as it was last seen, and since each ring was taken.
    climb: Climb,
    taken: [Since; PLACES.len()],
    /// Ticks the gold ring has turned for.
    age: usize,
}

impl Round {
    /// Makes the pictures out of the tower's own `rings`.
    pub fn new(rings: &Rings) -> Round {
        let (columns, rows) = MAP_SIZE;
        Round {
            moon: Globe::new(moon_map().resized(columns, rows), RADIUS),
            halo: soft_light(HALO),
            rings: [&rings.locked, &rings.of(RingKind::Cyan).bands[0]]
                .map(|ring| ring.resized(RING_SIDE, RING_SIDE)),
            ring_light: soft_light(RING_SIDE),
            gold: rings.of(RingKind::Gold).bands.clone(),
            climb: Climb::round(1, 0),
            taken: [Since::LONG_AGO; PLACES.len()],
            age: 0,
        }
    }

    pub fn begin(&mut self, climb: Climb) {
        (self.climb, self.taken) = (climb, [Since::LONG_AGO; PLACES.len()]);
    }

    pub fn tick(&mut self, climb: Climb) {
        let new = climb.ring_mask & !self.climb.ring_mask;
        for (ring, since) in self.taken.iter_mut().enumerate() {
            since.tick(new >> ring & 1 == 1);
        }
        self.climb = climb;
        self.age += 1;
    }

    /// Draws it around the middle of the moon, which is at (`x`, `y`).
    pub fn draw(&self, frame: &mut Surface, (x, y): (i32, i32), notes: &Notes) {
        let open = self.climb.gold_open();
        let shine = (MOONSHINE[0] + MOONSHINE[1] * notes.beat) as u32;
        let moonlight = if open { GOLDLIGHT } else { MOONLIGHT };
        let light = Stamp::LIGHT.tinted(moonlight, shine);
        frame.stamp_centred(&self.halo, (x, y), light);
        self.moon.draw(frame, (x, y), notes.moon_turn);
        if open {
            let age = if notes.lively { self.age } else { 0 };
            let band = &self.gold[age / BAND_TICKS % BAND_STEPS];
            frame.stamp_centred(band, (x, y), Stamp::OVER);
        }

        for (ring, aside) in PLACES.into_iter().enumerate() {
            let place = (x + aside, y);
            let taken = self.climb.ring_mask >> ring & 1 == 1;
            if taken {
                let news = self.taken[ring].fresh(RING_TICKS);
                let shine = RING_LIGHT + TAKEN_LIGHT * news / 255;
                let light = Stamp::LIGHT.tinted(MOONLIGHT, shine);
                frame.stamp_centred(&self.ring_light, place, light);
            }
            let ring = &self.rings[usize::from(taken)];
            frame.stamp_centred(ring, place, Stamp::OVER);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Pixel;
    use crate::gfx::colour::{BLACK, unpack};
    use crate::view::backdrop::Backdrop;

    const STILL: Notes = Notes {
        beat: 0.0,
        moon_turn: 0.0,
        lively: false,
        touch: false,
        pausable: false,
        to_beat: None,
    };
    const MIDDLE: (i32, i32) = (200, 50);

    fn begun(climb: Climb) -> Round {
        let mut round = Round::new(&Rings::load());
        round.begin(climb);
        round
    }

    fn drawn(round: &Round) -> Surface {
        let mut frame = Surface::filled(400, 120, BLACK);
        round.draw(&mut frame, MIDDLE, &STILL);
        frame
    }

    fn climbing(ring_mask: i64) -> Climb {
        Climb { ring_mask, ..crate::sim::State::new(7).climb }
    }

    /// The columns in which two pictures differ.
    fn changed(a: &Surface, b: &Surface) -> Vec<i32> {
        (0..400)
            .filter(|x| (0..120).any(|y| a.at(*x, y) != b.at(*x, y)))
            .map(|x| x as i32)
            .collect()
    }

    /// Whether a pixel is land, and not sea.
    fn is_gold(pixel: Pixel) -> bool {
        let [red, _, blue, _] = unpack(pixel);
        red > blue
    }

    #[test]
    fn the_moon_shows_the_same_lands_as_the_one_in_the_sky() {
        let (backdrop, round) = (Backdrop::load(), begun(climbing(0)));
        for turn in [0.0, 0.25, 0.5, 0.75] {
            let sky = backdrop.moon(turn);
            let larger = sky.width() as f32 / (2 * round.moon.reach()) as f32;
            let mut small = Surface::filled(80, 80, BLACK);
            round.moon.draw(&mut small, (40, 40), turn);
            let (mut land, mut alike) = (0, 0);
            for (x, y) in (20..60).flat_map(|y| (20..60).map(move |x| (x, y))) {
                let gold = is_gold(small.at(x, y));
                let [x, y] = [x, y].map(|at| {
                    let from_the_middle = (at as f32 - 39.5) * larger;
                    (from_the_middle + sky.width() as f32 / 2.0) as usize
                });
                land += i32::from(gold);
                alike += i32::from(gold == is_gold(sky.at(x, y)));
            }
            assert!((200..1400).contains(&land), "{land} of 1600 are land");
            assert!(alike > 1400, "{alike} of 1600 are alike");
        }
    }

    #[test]
    fn a_ring_taken_lights_up_in_its_own_place() {
        let none = drawn(&begun(climbing(0)));
        for (ring, aside) in PLACES.into_iter().enumerate() {
            let columns = changed(&none, &drawn(&begun(climbing(1 << ring))));
            let place = MIDDLE.0 + aside;
            let (first, last) = (columns[0], columns[columns.len() - 1]);
            assert!(
                ((first + last) / 2 - place).abs() <= 2,
                "ring {ring}: {first} to {last}, not around {place}"
            );
        }
    }

    #[test]
    fn the_gold_ring_comes_out_around_the_moon_once_all_six_are_taken() {
        let (five, six) = (
            drawn(&begun(climbing(0b01_1111))),
            drawn(&begun(climbing(0b11_1111))),
        );
        let top = MIDDLE.1 as usize - 32;
        assert_ne!(five.at(200, top), six.at(200, top));
    }

    #[test]
    fn a_ring_taken_is_news_for_a_moment_and_a_run_begun_is_none() {
        let mut round = begun(climbing(0b11));
        assert!(round.taken.iter().all(|since| since.0 > RING_TICKS));
        round.tick(climbing(0b111));
        assert_eq!(round.taken[2].0, 0);
        assert!(round.taken[1].0 > RING_TICKS);
        assert_ne!(drawn(&round), {
            (0..RING_TICKS).for_each(|_| round.tick(climbing(0b111)));
            drawn(&round)
        });
    }
}
