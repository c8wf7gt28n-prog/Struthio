//! The pilot's mind: what it makes of the screen each time it looks.
use super::jousts::{WINDED_BEATS, strike};
use super::sight::{self, Spot};
use super::{Course, Detour, Pilot, Progress, Purpose};
use crate::sim::State;
use crate::sim::state::{Actor, Life, Side};

/// When its mind wanders, it misses this many looks at the screen.
const LAPSE_LOOKS: i64 = 2;

impl Pilot {
    /// Takes in the screen and sets a course.
    pub(super) fn look(&mut self, state: &State) {
        self.looks_in = self.ticks_to_next_look();
        let me = Spot::of(&state.player.body);
        let ring = sight::next_ring(state, me);
        self.follow_progress(me, ring);
        self.mind_the_wing(state.player.wing);
        self.course = self.choose(state, me, ring);
        self.course.way = sight::way_round(state, me, self.course.aim);
    }

    fn ticks_to_next_look(&mut self) -> i64 {
        let reaction = self.habits.reaction_ticks;
        let wandering = self.draw(100) < self.habits.lapses_percent;
        let lapse = if wandering { LAPSE_LOOKS * reaction } else { 0 };
        reaction + self.draw(reaction / 2) + lapse
    }
}

/// So long without getting nearer the ring, and it leaves rivals and eggs
/// alone.
const PATIENCE_TICKS: i64 = 240;
/// So long, and it strays to one side, for luck...
const STUCK_TICKS: i64 = 360;
/// ...for this long, and by chance for some part of so much longer.
const STRAY_TICKS: i64 = 50;
const STRAY_MORE_TICKS: i64 = 60;
/// The count then goes on from here, so the next time it strays sooner.
const UNSTUCK_TICKS: i64 = 200;
/// Getting nearer by no more than this is not progress.
const PROGRESS_PX: i64 = 2;

impl Pilot {
    /// Notes whether it has come nearer the ring. When it has not for too
    /// long, it strays.
    fn follow_progress(&mut self, me: Spot, ring: Spot) {
        let distance = me.distance(ring);
        let so_far = &mut self.progress;
        if ring != so_far.ring || distance < so_far.nearest_px - PROGRESS_PX {
            *so_far = Progress { ring, nearest_px: distance, stalled_ticks: 0 };
        }
        if so_far.stalled_ticks > STUCK_TICKS && self.detour.is_none() {
            // From here on any way out is progress.
            so_far.nearest_px = distance;
            so_far.stalled_ticks = UNSTUCK_TICKS;
            self.stray();
        }
    }

    /// Flies off to one side for a while, whatever is there.
    fn stray(&mut self) {
        let side = if self.draw(2) == 0 { Side::Left } else { Side::Right };
        let ticks = STRAY_TICKS + self.draw(STRAY_MORE_TICKS);
        self.detour = Some(Detour { side, ticks });
    }
}

/// With less wing than this it looks for somewhere to land, and rests there...
const TIRED_BEATS: i64 = 20;
/// ...until it has this much again.
const RESTED_BEATS: i64 = 48;
/// A tired bird counts on climbing no more than this for each beat it can
/// spare.
const CLIMB_PX_A_BEAT: i64 = 8;
/// With the ring this close, strikes and eggs can wait.
const RING_IN_HAND_PX: i64 = 30;

impl Pilot {
    /// Rests when it is tired, until it is rested.
    fn mind_the_wing(&mut self, wing: i64) {
        if wing >= RESTED_BEATS {
            self.resting = false;
        } else if wing < TIRED_BEATS && !self.resting {
            self.resting = true;
            // Its patience starts afresh.
            self.progress = Progress::default();
        }
    }

    /// What matters most: a joust that might be lost, then its breath, then
    /// the ring, with whatever can be had on the way.
    fn choose(&mut self, state: &State, me: Spot, ring: Spot) -> Course {
        let player = &state.player;
        let rivals = self.rivals(state);
        if let Some(course) = self.beware(state, me, &rivals) {
            return course;
        }
        if self.resting {
            self.detour = None;
            let climb = (player.wing - WINDED_BEATS) * CLIMB_PX_A_BEAT;
            let perch = sight::perch(state, me, ring, climb);
            return Course::to(Purpose::Rest, perch);
        }
        let to_the_ring = Course::to(Purpose::Reach, ring);
        let impatient = self.progress.stalled_ticks > PATIENCE_TICKS;
        if impatient || me.distance(ring) < RING_IN_HAND_PX {
            return to_the_ring;
        }
        let strikes = rivals.iter().filter_map(|rival| strike(player, rival));
        let eggs = state.actors.iter().filter_map(|actor| fetch(me, actor));
        strikes
            .chain(eggs)
            .min_by_key(|course| me.distance(course.aim))
            .unwrap_or(to_the_ring)
    }
}

/// Eggs this near are fetched.
const EGG_ACROSS_PX: i64 = 80;
const EGG_HEIGHT_PX: i64 = 70;

/// The course to an egg, or to a falling rider, who becomes one on landing.
fn fetch(me: Spot, actor: &Actor) -> Option<Course> {
    let egg = Spot::of(&actor.body);
    let wanted = matches!(actor.life, Life::Egg | Life::Dismounted);
    let near = me.across(egg).abs() <= EGG_ACROSS_PX
        && me.below(egg).abs() <= EGG_HEIGHT_PX;
    (wanted && near).then(|| Course::to(Purpose::Reach, egg))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pilot::Skill;
    use crate::sim::{Input, step};

    #[test]
    fn tired_it_stands_until_its_wings_are_fresh() {
        let (mut state, mut pilot) =
            (State::new(2), Pilot::new(Skill::Steady, 2));
        state.player.wing = TIRED_BEATS - 1;
        let mut rested_at = None;
        for tick in 0..400 {
            let input = pilot.fly(&state);
            if input != Input::default() {
                rested_at = Some((tick, state.player.wing));
                break;
            }
            step(&mut state, &input);
        }
        let (_, wing) = rested_at.expect("it takes off again in the end");
        assert!(wing >= RESTED_BEATS, "it took off with only {wing} wing");
    }
}
