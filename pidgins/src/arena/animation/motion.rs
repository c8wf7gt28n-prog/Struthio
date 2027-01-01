//! How a bird moves. The rules say where a bird is and how fast it goes, and
//! here its body answers. Every tick each part of its figure follows where
//! it is wanted, at a pace of its own: the wings lead, and come down on the
//! tick of the beat; the body rides on them; the head steadies itself
//! against the body; the tail and the feet come after. Nothing is picked
//! from a list of drawings, so no pose is ever swapped for the next.
use super::*;
use crate::art::STRIDE;
use macroquad::prelude::{vec2, Vec2};

/// The ticks a wing takes to come down in a beat, and the ticks from its
/// start by which it is raised again for the next. The rules let a pilot
/// beat its wings every seven ticks.
const DOWN: i64 = 3;
const RAISED: i64 = 7;
/// The ticks a bird that leaps from a perch takes to get its wings up,
/// before they come down.
const WIND_UP: i64 = 2;
/// How far through its stroke a wing is at the top of one, and as a bird
/// rides on between two.
const TOP: f32 = 0.06;
const GLIDE: f32 = 0.40;
/// The parts of the way a wing goes in a tick: down in a beat, up again
/// after it, and to where it rides on.
const STRIKE: f32 = 0.55;
const RECOVER: f32 = 0.42;
const EASE: f32 = 0.16;
/// How far the body rides up on a stroke, in pixels of the painting.
const HEAVE: f32 = 14.;
/// The beat of a bird that the room holds in the air: its ticks, and how
/// far to either side of the stroke it was drawn at its wings go.
const HOVER: (usize, f32) = (16, 0.28);
/// The speed of a bird that runs as fast as the rules let it, in pixels a
/// tick.
const HURRY: f32 = 393. / 256.;
/// The shortest and the longest step of a bird on its feet, as the studio
/// measures a stride, and the fewest ticks a pair of steps takes.
const STEP: (f32, f32) = (0.8, 1.7);
const SCURRY: f32 = 9.;
/// How far a pigeon's head holds back between two thrusts as it walks, in
/// pixels of the painting.
const BOB: f32 = 22.;

/// How fast the parts of a figure that swing are moving.
#[derive(Clone, Copy, Default)]
pub(super) struct Pace {
    air: f32,
    chest: Vec2,
    turn: f32,
    head: f32,
    crane: Vec2,
    tail: f32,
    tuck: f32,
    fold: f32,
    open: f32,
    wave: f32,
}

/// How a part follows where it is wanted: the part of the way there it is
/// pulled each tick, and the part of its speed it loses. One that loses all
/// of its speed never swings past, and one that keeps some does.
#[derive(Clone, Copy)]
struct Follow(f32, f32);

impl Follow {
    fn carry(self, at: &mut f32, speed: &mut f32, to: f32) {
        *speed += (to - *at) * self.0 - *speed * self.1;
        *at += *speed;
    }
}

const BODY: Follow = Follow(0.30, 0.62);
const ON_FEET: Follow = Follow(0.30, 0.90);
const ON_WING: Follow = Follow(0.60, 1.);
/// How a staged bird comes round from one drawing to the next, and leaves
/// its feet for one or comes down on them. One that is let go comes to
/// itself as gently, for as many ticks.
const POSED: (Follow, i64) = (Follow(0.14, 0.58), 12);
const HEAD: Follow = Follow(0.30, 0.65);
const TAIL: Follow = Follow(0.20, 0.42);
const FEET: Follow = Follow(0.22, 0.50);
const FOLDING: Follow = Follow(0.12, 0.62);
const WAVING: Follow = Follow(0.28, 0.72);

/// How long a bird's steps are at a speed in pixels a tick, as the studio
/// measures a stride.
fn reach(speed: f32) -> f32 {
    interp(STEP.0, STEP.1, smooth(speed / HURRY))
}

/// How many pairs of steps a bird takes over a stretch of ground, in 256ths
/// of a pixel. A step is as long as the ground it covers, so a foot that is
/// set down stays where it was put, until the bird hurries more than its
/// legs can.
pub(super) fn stepped(stretch: i64, s: &Sample) -> f64 {
    let speed = s.vx.abs() as f32 / 256.;
    // A foot goes a stride ahead and a stride behind, and there and back.
    let pair = 4. * STRIDE * reach(speed) * diameter(s.role) / 96.;
    stretch as f64 / 256. / f64::from(pair.max(speed * SCURRY))
}

impl Track {
    /// What a bird on its feet is doing: the drawing of the studio's that
    /// it holds itself as.
    pub(super) fn stance(&self, reduced: bool) -> usize {
        let s = self.last;
        if reduced || s.vx.abs() > 20 {
            0
        } else if s.perk() && s.reaction_age < 14 && !s.cue {
            // It greets a prize with a wave of the wing.
            CHEEP
        } else if self.ready(&s) {
            READY
        } else if s.tick - self.land < 22 {
            0
        } else {
            perch(s.role, (s.tick - self.still) as usize + s.offset)
        }
    }

    /// The figure a bird on its feet is after.
    fn afoot(&self, reduced: bool) -> Figure {
        let s = self.last;
        let gesture = self.stance(reduced);
        let mut figure = Figure {
            // Its feet are down, and its wings are ready to come up.
            down: 1.,
            stroke: TOP,
            spread: 0.6,
            head: match gesture {
                TILT => -0.2,
                PECK => 0.25,
                CHEEP => -0.1,
                _ => 0.,
            },
            ..Pose::painted(gesture, false).figure
        };
        if s.vx.abs() > 20 {
            let speed = s.vx.abs() as f32 / 256.;
            let (hurry, through) = (smooth(speed / HURRY), self.run.fract() as f32);
            let swing = (TAU * through).sin();
            // The near foot swings forward through the first step of a
            // pair, lifted, and stands through the second.
            figure.stride = reach(speed) * (1. - 4. * (through - 0.5).abs());
            figure.step = swing;
            // The body leans into its walk, and bobs over each step.
            figure.chest += vec2(3. * figure.stride, 3. - 7. * swing.abs());
            figure.turn += 0.065 + 0.05 * hurry;
            figure.fold = 0.10 + 0.10 * hurry;
            if !reduced {
                // The head holds still over the ground, and is thrust on.
                let held = (2. * through).fract();
                let bob = if held < 0.6 {
                    0.5 - held / 0.6
                } else {
                    smooth((held - 0.6) / 0.4) - 0.5
                };
                figure.crane.x = BOB / (1. + 2. * hurry) * bob;
            }
        }
        figure
    }

    /// How near a bird in the air has come down to a perch, from 0 to 1.
    fn near(&self) -> f32 {
        let s = self.last;
        if s.vy > 0 {
            smooth(1. - s.gap / 30.)
        } else {
            0.
        }
    }

    /// Where the wings of a bird in the air are wanted in their stroke, and
    /// the part of the way there they go in a tick. A beat brings them down
    /// at once and raises them again for the next. Between beats they ride
    /// on: low while the bird still rises on its stroke, and the further it
    /// falls, the higher the air holds them.
    fn wings(&self, reduced: bool) -> (f32, f32) {
        let s = self.last;
        let t = s.tick;
        // A bird that leaps from a perch gets its wings up first.
        let leapt = self.flap <= self.launch && t - self.launch < WIND_UP + RAISED;
        let age = if s.victory {
            t.rem_euclid(12)
        } else if leapt {
            t - self.launch - WIND_UP
        } else {
            t - self.flap
        };
        let fall = s.vy as f32 / 256.;
        if s.tumble {
            (0.38, RECOVER)
        } else if age < 0 || (DOWN..RAISED).contains(&age) {
            (TOP, RECOVER)
        } else if age < DOWN {
            (1., STRIKE)
        } else if s.vy < -360 && s.vx.abs() < 140 && !reduced {
            // Between the strokes of a climb straight up they keep
            // fluttering.
            (0.5 + 0.4 * (TAU * t as f32 / 6.).sin(), STRIKE)
        } else if s.vy >= 650 && self.near() == 0. {
            // It stoops with them half shut.
            (0.43, RECOVER)
        } else {
            let riding = GLIDE + 0.08 * smooth(-fall / 2.) - 0.28 * smooth(fall / 2.6);
            (interp(riding, TOP, self.near()), EASE)
        }
    }

    /// The figure a bird in the air is after.
    fn aloft(&self, reduced: bool) -> Figure {
        let s = self.last;
        let t = s.tick;
        let fall = s.vy as f32 / 256.;
        let (rising, sinking, near) = (smooth(-fall / 2.), smooth(fall / 2.6), self.near());
        let rolled = (t - self.roll) as f32 / ROLL as f32;
        let bank = if t - self.hurt < 12 {
            0.37
        } else if (0.0..1.).contains(&rolled) {
            // It rolls through a turn about.
            s.facing as f32 * 0.69 * (PI * rolled).sin()
        } else {
            0.
        };
        Figure {
            air: 1.,
            turn: UPRIGHT + self.lean.1,
            chest: STANDING,
            stroke: self.wings(reduced).0,
            lag: 0.,
            spread: if s.tumble {
                0.34
            } else if s.vy >= 650 && near == 0. {
                0.42
            } else {
                1.
            },
            bank,
            tuck: 1.,
            // It lets its feet down to land, and a little to strike.
            down: near.max(if s.poised { 0.25 } else { 0. }),
            // What a bird lands with: its wings still out.
            fold: 0.69,
            open: 0.52,
            wave: 0.,
            far: 1.,
            // The air lifts the tail of a bird that falls, and it fans it
            // down to brake.
            tail: 0.45 * sinking - 0.8 * near,
            stride: 0.,
            step: 0.,
            // It looks where it is going.
            head: 0.10 * sinking - 0.07 * rising + 0.10 * near,
            crane: Vec2::ZERO,
        }
    }

    /// The figure the bird is after: the drawing it is staged as, or else
    /// how it would hold itself if nothing more happened to it.
    pub(super) fn wanted(&self, reduced: bool) -> Figure {
        let s = self.last;
        match s.scripted {
            Some(frame) => Pose::painted(frame, false).figure,
            None if s.grounded => self.afoot(reduced),
            None => self.aloft(reduced),
        }
    }

    /// It comes down on a perch: the harder, the deeper it dips, and the
    /// wider it still has its wings.
    pub(super) fn alight(&mut self, hard: f32) {
        self.pace.chest.y += 20. * hard;
        self.pace.tail += 0.25 * hard;
        self.figure.1.open = (0.40 + 0.25 * hard).min(0.7);
    }

    /// Carry the figure a tick on.
    pub(super) fn carry(&mut self, reduced: bool) {
        let s = self.last;
        // A staged bird goes after its drawing, at the pace of its parts.
        let free = s.scripted.is_none();
        let mut aim = self.wanted(reduced);
        let flying = aim.air > 0.5;
        // One that the room holds in the air beats its wings about the
        // drawing's to stay there.
        let hovering = s.held && flying && !reduced;
        if hovering {
            let beat = (s.tick as usize + s.offset) % HOVER.0;
            let sway = HOVER.1 * (TAU * beat as f32 / HOVER.0 as f32).sin();
            aim.stroke = (aim.stroke + sway).clamp(0., 1.);
        }
        // Wings that beat carry the rest of the bird with them.
        let beating = free || hovering;
        let (was, mut now, mut pace) = (self.figure.1, self.figure.1, self.pace);
        // A drawing may have a bird in the air that stands, or on its feet
        // in the air. It takes its time between one and the other.
        let posed = !free || s.tick - self.released < POSED.1;
        if posed {
            POSED.0.carry(&mut now.air, &mut pace.air, aim.air);
        } else {
            now.air += (aim.air - now.air) * 0.5;
            pace.air = 0.;
        }

        // The wings lead. They come down hard and rise at their ease, and
        // the hands trail the arms by as much as they move.
        let pull = match (free, flying) {
            (true, true) => self.wings(reduced).1,
            _ => RECOVER,
        };
        now.stroke += (aim.stroke - now.stroke) * pull;
        let swept = now.stroke - was.stroke;
        let trail = if beating {
            (swept * if swept > 0. { 3.5 } else { 6. }).clamp(-1., 1.) * aim.air
        } else {
            aim.lag
        };
        now.lag += (trail - now.lag) * 0.7;
        now.spread += (aim.spread - now.spread) * 0.4;
        now.bank += (aim.bank - now.bank) * 0.4;

        // The body rides up on a stroke, and sinks back as the wings rise.
        let heave = if beating { HEAVE * now.lag } else { 0. };
        BODY.carry(&mut now.chest.x, &mut pace.chest.x, aim.chest.x);
        BODY.carry(&mut now.chest.y, &mut pace.chest.y, aim.chest.y - heave);
        // Its lean in the air is a swing already, which the body keeps up
        // with. From one drawing to the next it comes round at its ease.
        let turning = match (posed, flying) {
            (true, _) => POSED.0,
            (false, true) => ON_WING,
            (false, false) => ON_FEET,
        };
        turning.carry(&mut now.turn, &mut pace.turn, aim.turn);

        // The head turns as the bird means it to, at its ease. Against the
        // swings of the body it holds its own at once, and comes round
        // after them.
        HEAD.carry(&mut self.nod, &mut pace.head, aim.head);
        self.poise += (now.turn - self.poise) * 0.12;
        let held = if reduced {
            0.
        } else {
            0.85 * (self.poise - now.turn)
        };
        now.head = (self.nod + held).clamp(-0.5, 0.5);
        HEAD.carry(&mut now.crane.x, &mut pace.crane.x, aim.crane.x);
        HEAD.carry(&mut now.crane.y, &mut pace.crane.y, aim.crane.y);

        // The tail and the feet come last, and swing past where they are
        // going. A stroke pumps them down.
        let pumped = if beating && flying {
            now.lag.max(0.)
        } else {
            0.
        };
        TAIL.carry(&mut now.tail, &mut pace.tail, aim.tail - pumped);
        FEET.carry(&mut now.tuck, &mut pace.tuck, aim.tuck - 0.8 * pumped);
        if !posed {
            let reaching = if aim.down > now.down { 0.35 } else { 0.2 };
            now.down += (aim.down - now.down) * reaching;
        } else if now.air < 0.02 {
            // A drawing of a bird on its feet does not say that they are
            // down. One that has come to stand has them under it.
            now.down = 1.;
        } else if aim.down < now.down {
            now.down += (aim.down - now.down) * 0.2;
        }
        // And one that comes down at its ease swings its legs under it
        // as it does, and no sooner.
        // A foot on the ground stays where it was set: the stride of a
        // walking bird is told by the ground it has covered. One that
        // stops brings its feet together at its ease.
        let walking = s.grounded && s.vx.abs() > 20;
        now.stride += (aim.stride - now.stride) * if walking { 1. } else { 0.6 };
        now.step += (aim.step - now.step) * 0.6;

        if !posed && flying {
            // It will land with its wings as the air leaves them.
            (now.fold, now.open, now.wave, now.far) = (aim.fold, aim.open, aim.wave, aim.far);
            (pace.fold, pace.open, pace.wave) = (0., 0., 0.);
        } else {
            FOLDING.carry(&mut now.fold, &mut pace.fold, aim.fold);
            FOLDING.carry(&mut now.open, &mut pace.open, aim.open);
            WAVING.carry(&mut now.wave, &mut pace.wave, aim.wave);
            // The far wing shows for as long as it is held out.
            let shown = if now.open > 0.12 { 1. } else { aim.far };
            now.far += (shown - now.far) * 0.3;
        }
        (self.figure, self.pace) = ((was, now), pace);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{pilot, stand, state};
    use super::*;
    use crate::pilot::{Flap, PilotInput, Wing};
    use crate::sim::Rules;

    /// A flight of the rules' own, flown from a script with a letter for
    /// each tick, as the motion lab reads one: what the rules said of the
    /// pilot at the end of each tick, and how it held itself.
    fn flown(script: &[(char, usize)], reduced: bool) -> Vec<(Sample, Pose)> {
        let mut rules = Rules::authored();
        let mut s = rules.begin();
        let mut cast = Cast {
            reduced,
            ..Cast::default()
        };
        let letters = script
            .iter()
            .flat_map(|&(letter, ticks)| std::iter::repeat_n(letter, ticks));
        letters
            .map(|letter| {
                let (left, right) = (Some(Wing::Left), Some(Wing::Right));
                let (steer, flap) = match letter {
                    'u' => (None, Some(Flap::Climb)),
                    'a' => (left, Some(Flap::Bank(Wing::Left))),
                    'd' => (right, Some(Flap::Bank(Wing::Right))),
                    'l' => (left, None),
                    'r' => (right, None),
                    _ => (None, None),
                };
                let input = PilotInput {
                    steer,
                    flap,
                    dart: None,
                    held: steer.is_some(),
                };
                let events = rules.tick(&mut s, &input);
                let act = rules.arena(&s).act;
                cast.sample(&s, act, |_| None, &events);
                let track = cast.pilot().expect("the pilot flies");
                // A tick begins as the last one ended.
                assert_eq!(track.pose(0., reduced).figure, track.figure.0);
                (track.last, track.pose(1., reduced))
            })
            .collect()
    }

    /// Off a deck, along the room with a beat every ten ticks, down onto
    /// the next deck, a walk each way, and a climb straight up.
    const FLIGHT: [(char, usize); 22] = [
        ('.', 20),
        ('d', 1),
        ('.', 9),
        ('d', 1),
        ('.', 9),
        ('d', 1),
        ('.', 9),
        ('d', 1),
        ('.', 50),
        ('a', 1),
        ('.', 8),
        ('a', 1),
        ('.', 8),
        ('a', 1),
        ('.', 90),
        ('r', 44),
        ('l', 44),
        ('.', 20),
        ('u', 1),
        ('.', 11),
        ('u', 1),
        ('.', 120),
    ];

    #[test]
    fn a_beat_brings_the_wings_down_in_its_own_tick() {
        let flight = flown(&FLIGHT, false);
        let mut beats = 0;
        for t in 1..flight.len() - 8 {
            let (now, pose) = flight[t];
            let (before, last) = flight[t - 1];
            // A beat in the air. One that lifts a bird off a perch raises
            // its wings first.
            if now.flap_at != now.tick || before.grounded {
                continue;
            }
            beats += 1;
            let (stroke, was) = (pose.figure.stroke, last.figure.stroke);
            assert!(stroke - was > 0.25, "tick {t}: from {was} to {stroke}");
            // The hands trail the arms down, and the wings are down two
            // ticks on, and up again for the next beat.
            assert!(pose.figure.lag > 0.5, "tick {t}: {}", pose.figure.lag);
            let down = flight[t + 2].1.figure.stroke;
            let (raised, rising) = (flight[t + 6].1.figure, flight[t + 4].1.figure.lag);
            assert!(down > 0.85, "tick {t}: down to {down}");
            assert!(raised.stroke < 0.3, "tick {t}: up to {}", raised.stroke);
            assert!(rising < -0.3, "tick {t}: the hands trail by {rising}");
            // The body rides up on the stroke, and the tail pumps down.
            let over = |measure: fn(&Figure) -> f32| {
                let least = flight[t..t + 6]
                    .iter()
                    .map(|(_, pose)| measure(&pose.figure));
                least.fold(f32::INFINITY, f32::min) - measure(&last.figure)
            };
            assert!(
                over(|f| f.chest.y) < -4.,
                "tick {t}: {}",
                over(|f| f.chest.y)
            );
            assert!(over(|f| f.tail) < -0.2, "tick {t}: {}", over(|f| f.tail));
        }
        assert_eq!(beats, 6);
    }

    #[test]
    fn every_beat_of_a_flurry_is_a_whole_stroke() {
        // As fast as the rules let a pilot beat its wings.
        let taps: Vec<(char, usize)> = std::iter::once(('.', 20))
            .chain((0..6).flat_map(|_| [('u', 1), ('.', 6)]))
            .collect();
        let flight = flown(&taps, false);
        let strokes: Vec<f32> = flight.iter().map(|(_, pose)| pose.figure.stroke).collect();
        for beat in 1..6 {
            let at = 20 + 7 * beat;
            assert_eq!(flight[at].0.flap_at, flight[at].0.tick);
            let down = strokes[at..at + 3].iter().copied().fold(0., f32::max);
            assert!(down > 0.85, "beat {beat}: {strokes:?}");
            // The leap from the deck raised the wings first, which left
            // the first stroke in the air less room.
            let raised = if beat == 1 { 0.4 } else { 0.3 };
            assert!(strokes[at - 1] < raised, "beat {beat}: {strokes:?}");
        }
    }

    #[test]
    fn no_part_of_a_bird_jumps_from_one_tick_to_the_next() {
        for reduced in [false, true] {
            let flight = flown(&FLIGHT, reduced);
            let (mut wings, mut rest) = (0f32, 0f32);
            for pair in flight.windows(2) {
                let (a, b) = (pair[0].1.figure, pair[1].1.figure);
                let moved = a.apart(&b);
                (wings, rest) = (wings.max(moved.0), rest.max(moved.1));
                let t = pair[1].0.tick;
                // Of the box a bird is posed in, which is 96 across.
                assert!(moved.0 < 40., "tick {t}: its wings move {}", moved.0);
                assert!(moved.1 < 5., "tick {t}: it moves {}", moved.1);
            }
            // And it does move: a stroke is as fast as that.
            assert!(wings > 12. && rest > 2., "{wings} {rest}");
        }
    }

    #[test]
    fn a_bird_at_rest_stands_as_it_was_painted() {
        let (mut s, mut cast) = (state(), Cast::default());
        stand(&mut s);
        // Until its breath shows, and the first gesture of its own.
        for t in 0..20 {
            let figure = pilot(&mut cast, &mut s, t, &[]).figure;
            let moved = figure.apart(&Figure::painted(0));
            assert!(moved.0 < 0.01 && moved.1 < 0.01, "tick {t}: {moved:?}");
        }
    }

    #[test]
    fn a_bird_lets_its_feet_down_to_land_and_trails_them_when_it_has_left() {
        let flight = flown(&FLIGHT, false);
        let mut landings = 0;
        for t in 40..flight.len() - 12 {
            let (now, pose) = flight[t];
            let before = flight[t - 1].0;
            if now.grounded && !before.grounded {
                landings += 1;
                // Its feet were under it before they touched, and its
                // wings are out as it comes down.
                let (reached, wings) = (flight[t - 1].1.figure.down, pose.figure.open);
                assert!(reached > 0.75, "tick {t}: let down {reached}");
                assert!(wings > 0.3, "tick {t}: wings open {wings}");
            }
            if !now.grounded && before.grounded {
                let trailing = flight[t + 10].1.figure.down;
                assert!(pose.figure.down > 0.5 && trailing < 0.1, "tick {t}");
            }
        }
        assert!(landings >= 3);
    }

    #[test]
    fn a_walking_bird_sets_its_feet_down_and_leaves_them_there() {
        let flight = flown(&FLIGHT, false);
        let stood = Figure::painted(0).feet();
        // Where a foot is on the ground of the room, in pixels, if it is
        // down and the bird is well into its walk.
        let set = |(s, pose): &(Sample, Pose), foot: usize| {
            let at = pose.figure.feet()[foot];
            let down = s.grounded && s.vx.abs() > 300 && (at.y - stood[foot].y).abs() < 0.05;
            down.then(|| s.x as f32 / 256. + s.facing as f32 * at.x * diameter(0) / 96.)
        };
        let mut steps = [0, 0];
        for four in flight.windows(4) {
            for (foot, steps) in steps.iter_mut().enumerate() {
                // Between the tick it is set down in and the one it is
                // picked up in, a foot is left behind by the body.
                let [Some(_), Some(from), Some(to), Some(_)] =
                    [0, 1, 2, 3].map(|i| set(&four[i], foot))
                else {
                    continue;
                };
                *steps += 1;
                let went = across(four[1].0.x, four[2].0.x).abs() as f32 / 256.;
                let slid = distance(to - from).abs();
                assert!(
                    slid < 0.2 * went,
                    "tick {}: {slid} of {went}",
                    four[2].0.tick
                );
            }
        }
        // Both feet take their turns on the ground.
        assert!(steps[0] >= 5 && steps[1] >= 5, "{steps:?}");
    }

    #[test]
    fn the_head_holds_against_a_swing_of_the_body() {
        let swing = |reduced: bool| {
            let (mut s, mut cast) = (state(), Cast::default());
            cast.reduced = reduced;
            s.player.body.vx = 300;
            let flight: Vec<Figure> = (0..70)
                .map(|t| {
                    // One beat, at the sixtieth tick of a level flight.
                    s.player.flap_cooldown = (67 - t).clamp(0, 7) * i64::from(t >= 60);
                    pilot(&mut cast, &mut s, t, &[]).figure
                })
                .collect();
            let most = |measure: fn(&Figure) -> f32| {
                let swung = flight[60..66]
                    .iter()
                    .map(|f| measure(f) - measure(&flight[59]));
                swung.fold(0., |most: f32, swung| most.max(swung.abs()))
            };
            (most(|f| f.turn), most(|f| f.turn + f.head))
        };
        // A beat rocks the body back. The head stays where it was looking
        // at first, and comes round after the body at its ease.
        let (body, head) = swing(false);
        assert!(body > 0.04 && head < 0.6 * body, "{body} {head}");
        // Where motion is reduced the head is carried as the body goes.
        let (body, head) = swing(true);
        assert!((head - body).abs() < 1e-4, "{body} {head}");
    }
}
