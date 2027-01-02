//! What a moment of the run looks like beyond the world itself: the jolt of a
//! hit and the light it throws, the sparks and feathers that fly, and the
//! points rising from where they were won.
//!
//! Here every event of the rules is given to its moment. What a moment throws
//! into the air is told in `moments`, and how each of those things flies and
//! looks in the modules after it.
mod air;
mod cast;
mod jolt;
mod law;
mod lights;
mod luck;
mod moments;
mod points;
mod scraps;
mod shapes;
mod sparks;
mod throwing;

use super::shot::Shot;
use crate::art::riders::{Feathers, Livery, PLAYERS_OWN};
use crate::gfx::Surface;
use crate::sim::State;
use crate::sim::event::{Award, Event};
use crate::sim::state::Flap;
use air::{Air, Sight};
use cast::{Cast, Jouster, middle_at, ring_at};
use jolt::{Hit, Jolt};
use luck::Luck;
use shapes::Shapes;

/// Everything that is in the air after the moments of a run.
pub struct Effects {
    air: Air,
    jolt: Jolt,
    luck: Luck,
    shapes: Shapes,
    /// The colours of the player's bird.
    plumage: Feathers,
    /// How much of a tick went by at the last one: less than the whole in slow
    /// motion.
    pace: f32,
}

impl Effects {
    /// All is ready, and nothing is in the air yet.
    pub fn load() -> Effects {
        Effects {
            air: Air::default(),
            jolt: Jolt::default(),
            luck: Luck::default(),
            shapes: Shapes::draw(),
            plumage: PLAYERS_OWN,
            pace: 1.0,
        }
    }

    /// The player's bird loses feathers of these colours.
    pub fn dress_player(&mut self, plumage: &Feathers) {
        self.plumage = *plumage;
    }

    /// Nothing is in the air: for a run that begins.
    pub fn clear(&mut self) {
        self.air = Air::default();
        self.jolt = Jolt::default();
    }

    /// Takes in what happened in a tick of the run, which left it as `state`.
    pub fn take_in(&mut self, events: &[Event], state: &State) {
        let cast = Cast::of(state, self.plumage);
        let Cast { player, feet, .. } = cast;
        let above = cast.overhead(events);
        // The points for a rival that is blasted come just before the blast.
        let mut blasted = player.feathers;
        for event in events {
            match *event {
                Event::Score { award: Award::Blast { class }, .. } => {
                    blasted = Livery::of(class).feathers()
                }
                Event::Score { award, amount } => {
                    self.award(award, amount, above)
                }
                Event::Flap(flap) => self.wing_beat(flap, feet),
                Event::FlapChord => self.wing_beat(Flap::Straight, feet),
                Event::Dart(side) => self.dive(side, player.at),
                Event::PlayerDeath(cause) => self.die(player, cause),
                Event::Check { .. } => self.reach_refuge(feet),
                Event::JoustClash { a, b } => {
                    self.clash(cast.rider(a), cast.rider(b))
                }
                Event::JoustWin { rival, .. } => {
                    self.unseat(player, cast.rider(rival))
                }
                Event::EggTaken { actor, chain } => {
                    self.take_egg(cast.rider(actor).at, chain)
                }
                Event::Hatch { actor } => self.hatch(cast.rider(actor).at),
                Event::Ring { order, .. } => {
                    if let Some(ring) = state.rules().ring(order) {
                        self.take_ring(ring_at(ring));
                    }
                }
                Event::GoldRingOpen { .. } => self.open_gold_ring(),
                Event::GoldRing => self.take_gold_ring(),
                Event::Blast { x, y, armed, amount, .. } => {
                    let victim =
                        Jouster { at: middle_at(x, y), feathers: blasted };
                    self.blast(victim, armed, amount);
                }
                _ => {}
            }
        }
    }

    /// A tick passes: everything in the air moves on, and what is spent goes.
    /// In slow motion less than a tick does, by its `pace`; but a blow is felt
    /// at full strength even then.
    pub fn tick(&mut self, pace: f32) {
        self.pace = pace;
        self.air.tick(pace);
        self.jolt.tick();
    }

    /// How far the picture of the world is knocked off its place, in frame
    /// pixels.
    pub fn jolt(&self) -> [i32; 2] {
        self.jolt.offset()
    }

    /// Draws what is in the air over the world already drawn. The wide light of
    /// a blow is left out unless it may be `flashing`.
    pub fn draw(&self, frame: &mut Surface, shot: &Shot, flashing: bool) {
        let mut sight = Sight {
            frame,
            shapes: &self.shapes,
            zero: shot.row(0) as f32,
            clear_from: shot.playfield.y,
            lag: self.pace * (1.0 - shot.share as f32),
        };
        self.air.draw(&mut sight, flashing);
    }
}

#[cfg(test)]
mod tests {
    use super::law::way;
    use super::scraps::Scrap;
    use super::*;
    use crate::gfx::colour::BLACK;
    use crate::gfx::{Point, Rect};
    use crate::sim::event::Death;
    use crate::sim::state::{self, Actor, Body, Class, Ghost, Life, Side};
    use crate::view::camera::View;
    use crate::view::places::Places;

    /// The start of a run, with a rival of each class in the air.
    fn joust() -> State {
        let mut state = State::new(7);
        let body = Body { x: 40 * 256, ..state.player.body };
        let rival = |id, class| Actor {
            id,
            kind: state::Kind::Rival,
            class,
            ghost: Ghost::Blinky,
            tier: 1,
            life: Life::Mounted,
            body,
            facing: 1,
            plan: crate::sim::rivals::Plan::default(),
            timer: 0,
            rng_draws: 0,
            awarded: None,
        };
        state.actors = vec![
            rival(2, Class::Bounder),
            rival(3, Class::Hunter),
            rival(4, Class::Shadow),
        ];
        state
    }

    fn after(events: &[Event], state: &State) -> Effects {
        let mut effects = Effects::load();
        effects.take_in(events, state);
        effects
    }

    /// What is in the air, on a frame that is black otherwise.
    fn seen(effects: &Effects, state: &State, flashing: bool) -> Surface {
        let places = Places::of(state, None, View::centred_on(state));
        let playfield = Rect::new(0, 100, 768, 1152);
        let mut frame = Surface::filled(768, 1400, BLACK);
        let shot = Shot {
            places: &places,
            share: 1.0,
            ghost: None,
            playfield,
            beat: 0.0,
            lively: true,
            scanlines: false,
        };
        effects.draw(&mut frame, &shot, flashing);
        frame
    }

    #[test]
    fn a_quiet_run_leaves_nothing_in_the_air() {
        let state = joust();
        let effects = after(&[Event::RespawnScheduled], &state);
        assert!(
            seen(&effects, &state, true)
                .pixels()
                .iter()
                .all(|pixel| *pixel == BLACK)
        );
        assert_eq!(effects.jolt(), [0, 0]);
    }

    #[test]
    fn a_landing_raises_dust_on_both_sides_and_jolts_for_three_ticks() {
        let mut effects = Effects::load();
        effects.land(&joust());
        let sides: Vec<bool> = effects
            .air
            .dust
            .iter()
            .map(|(dust, _)| dust.throw.speed[0] > 0.0)
            .collect();
        assert!(sides.contains(&true) && sides.contains(&false));
        assert_eq!(effects.jolt(), [3, 0]);
        (0..3).for_each(|_| effects.tick(1.0));
        assert_eq!(effects.jolt(), [0, 0]);
    }

    #[test]
    fn a_win_jolts_hard_at_first_then_softly_then_not_at_all() {
        let mut effects = after(
            &[Event::JoustWin { rival: 3, class: Class::Hunter }],
            &joust(),
        );
        assert_eq!(effects.jolt(), [6, 0]);
        let jolts: Vec<[i32; 2]> = (0..9)
            .map(|_| {
                effects.tick(1.0);
                effects.jolt()
            })
            .collect();
        assert_eq!(jolts[0], [-6, 6]);
        assert_eq!(
            jolts[2],
            [3, 3],
            "after three ticks the jolt is the soft one"
        );
        assert_eq!(jolts[7], [0, 0], "and after eight it is over");
    }

    #[test]
    fn a_soft_hit_does_not_cut_a_hard_one_short() {
        let mut effects = after(&[Event::PlayerDeath(Death::Joust)], &joust());
        effects.tick(1.0);
        effects.take_in(&[Event::JoustClash { a: 0, b: 2 }], &joust());
        assert_eq!(effects.jolt(), [-6, 6], "it is at its second step");
    }

    #[test]
    fn a_rival_struck_down_loses_its_own_feathers_away_from_the_winner() {
        let mut state = joust();
        let me = state.player.body;
        state.actors[2].body = Body { x: me.x + 20 * 256, ..me };
        let effects = after(
            &[Event::JoustWin { rival: 4, class: Class::Shadow }],
            &state,
        );
        let feathers = Livery::of(Class::Shadow).feathers();
        let scraps: Vec<&Scrap> =
            effects.air.scraps.iter().map(|(scrap, _)| scrap).collect();
        assert!(
            !scraps.is_empty()
                && scraps.iter().all(|scrap| scrap.is_of(&feathers))
        );
        let drift: f32 = scraps.iter().map(|scrap| scrap.speed()[0]).sum();
        assert!(drift > 0.0, "the rival was to the right of the player");
    }

    #[test]
    fn lances_that_meet_across_the_seam_shine_on_the_seam() {
        let mut state = joust();
        state.player.body.x = 246 * 256;
        state.actors[0].body = Body { x: 2 * 256, ..state.player.body };
        let effects = after(&[Event::JoustClash { a: 0, b: 2 }], &state);
        let (gleam, _) =
            effects.air.gleams.iter().next().expect("steel on steel gleams");
        let [player, rival] = [state.player.body, state.actors[0].body]
            .map(|body| middle_at(body.x, body.y));
        assert_eq!(
            way(player, gleam.at)[0],
            way(gleam.at, rival)[0],
            "it is halfway between them"
        );
        assert_eq!(way(player, gleam.at)[0], 18.0);
    }

    #[test]
    fn a_ring_shines_where_it_hung() {
        let state = joust();
        for order in 1..=6 {
            let effects = after(&[Event::Ring { order, count: 1 }], &state);
            let shines: Vec<Point> =
                effects.air.gleams.iter().map(|(gleam, _)| gleam.at).collect();
            assert_eq!(
                shines,
                [ring_at(state.rules().rings[order as usize - 1])]
            );
        }
    }

    #[test]
    fn a_blasted_rival_loses_the_feathers_of_its_class_and_an_egg_none() {
        let state = joust();
        let blast = |armed| Event::Blast {
            actor: 3,
            x: 9000,
            y: 9000,
            armed,
            amount: 750,
        };
        let points = Event::Score {
            award: Award::Blast { class: Class::Bounder },
            amount: 750,
        };
        let effects = after(&[points, blast(true)], &state);
        let feathers = Livery::of(Class::Bounder).feathers();
        assert!(effects.air.scraps.iter().count() > 0);
        assert!(
            effects.air.scraps.iter().all(|(scrap, _)| scrap.is_of(&feathers))
        );
        assert_eq!(
            effects.air.points.iter().count(),
            1,
            "its points are told once"
        );
        assert_eq!(after(&[blast(false)], &state).air.scraps.iter().count(), 0);
    }

    #[test]
    fn slow_motion_slows_what_is_in_the_air() {
        let (won, state) =
            ([Event::JoustWin { rival: 3, class: Class::Hunter }], joust());
        let (mut full, mut slow) = (after(&won, &state), after(&won, &state));
        full.tick(1.0);
        (0..4).for_each(|_| slow.tick(0.25));
        slow.pace = 1.0;
        assert!(
            seen(&full, &state, true) == seen(&slow, &state, true),
            "four quarters of a tick are a tick"
        );
    }

    #[test]
    fn the_wide_light_of_a_blow_is_for_those_who_do_not_mind_it() {
        let state = joust();
        let mut effects = after(&[Event::PlayerDeath(Death::Joust)], &state);
        (0..2).for_each(|_| effects.tick(1.0));
        let lit = |flashing| {
            seen(&effects, &state, flashing)
                .pixels()
                .iter()
                .filter(|pixel| **pixel != BLACK)
                .count()
        };
        assert!(lit(true) > 4 * lit(false) && lit(false) > 1000);
    }

    #[test]
    fn wherever_it_is_everything_can_be_drawn_and_is_gone_in_the_end() {
        let state = joust();
        let mut effects = after(
            &[
                Event::GoldRing,
                Event::PlayerDeath(Death::Lava),
                Event::Dart(Side::Left),
                Event::Hatch { actor: 2 },
                Event::Score { award: Award::Ring { order: 1 }, amount: 250 },
                Event::Blast {
                    actor: 4,
                    x: -90_000,
                    y: 900_000,
                    armed: true,
                    amount: 750,
                },
            ],
            &state,
        );
        for tick in 0..140 {
            if tick % 10 == 0 {
                seen(&effects, &state, true);
            }
            effects.tick(1.0);
        }
        assert!(
            seen(&effects, &state, true)
                .pixels()
                .iter()
                .all(|pixel| *pixel == BLACK)
        );
    }
}
