//! The pilot's hands: every tick they keep the course its mind has set.
use super::sight::Spot;
use super::{Detour, Pilot, Purpose};
use crate::sim::Input;
use crate::sim::rules::{FLAP_COOLDOWN, MAX_FALL};
use crate::sim::state::{Flap, Player, Side};

impl Pilot {
    /// The input of this tick: the stick, the wings and perhaps a dart.
    pub(super) fn keep_course(&mut self, player: &Player) -> Input {
        let (me, aim) = (Spot::of(&player.body), self.course.aim);
        let (across, below) = (me.across(aim), me.below(aim));
        self.step_off(player, across, below);
        self.steer(player, across);
        let beats = self.beats(player, below);
        self.detour = self.detour.and_then(Detour::a_tick_on);
        let flap = match self.stick {
            None => Flap::Straight,
            Some(Side::Left) => Flap::Left,
            Some(Side::Right) => Flap::Right,
        };
        Input {
            left: self.stick == Some(Side::Left),
            right: self.stick == Some(Side::Right),
            flap: beats.then_some(flap),
            chord: false,
            dart: self.course.dart.take(),
        }
    }
}

/// It steps off an island for an aim that is further below than this, and less
/// than so far to one side...
const STEP_OFF_BELOW_PX: i64 = 8;
const STEP_OFF_ACROSS_PX: i64 = 30;
/// ...and holds the stick to that side for this long.
const STEP_OFF_TICKS: i64 = 40;

impl Pilot {
    /// Sets off for one end of the island it stands on, when what it wants is
    /// underneath.
    fn step_off(&mut self, player: &Player, across: i64, below: i64) {
        let over_the_aim = player.grounded.is_some()
            && below > STEP_OFF_BELOW_PX
            && across.abs() < STEP_OFF_ACROSS_PX;
        let resting = self.course.purpose == Purpose::Rest;
        if over_the_aim && !resting && self.detour.is_none() {
            let side = Side::of(across);
            self.detour = Some(Detour { side, ticks: STEP_OFF_TICKS });
        }
    }
}

impl Detour {
    /// What is left of it a tick later, if anything.
    fn a_tick_on(self) -> Option<Detour> {
        let ticks = self.ticks - 1;
        (ticks > 0).then_some(Detour { ticks, ..self })
    }
}

/// This close is near enough: it lets go of the stick, and climbs no further.
const NEAR_ENOUGH_PX: i64 = 3;

impl Pilot {
    /// Moves the stick to where it is wanted, unless it was moved only just
    /// now.
    fn steer(&mut self, player: &Player, across: i64) {
        if self.course.purpose == Purpose::Uppercut {
            // Let go at once: the next wing beat then stops the bird dead.
            (self.stick, self.grip) = (None, 0);
            return;
        }
        self.grip -= 1;
        let wanted = self.wanted_side(player, across);
        if wanted != self.stick && self.grip <= 0 {
            (self.stick, self.grip) = (wanted, self.habits.grip_ticks);
        }
    }

    /// The side to fly to, with the aim that far across.
    fn wanted_side(&self, player: &Player, across: i64) -> Option<Side> {
        let side = Side::of(across);
        match (self.course.purpose, self.detour, self.course.way) {
            (Purpose::Rest, ..) if player.grounded.is_some() => None,
            (Purpose::GiveWay, ..) => (across != 0).then_some(side),
            (_, Some(detour), _) => Some(detour.side),
            (_, None, Some(way)) => Some(way),
            _ => (across.abs() > NEAR_ENOUGH_PX).then_some(side),
        }
    }
}

// Speeds are in subpixels a tick.
/// It beats its wings to climb until it rises this fast: gently, so that each
/// beat goes far, but briskly on a long climb...
const CLIMB_SPEED: i64 = 260;
const LONG_CLIMB_SPEED: i64 = 440;
const LONG_CLIMB_PX: i64 = 40;
/// ...and to break a fall faster than this when the aim is just below.
pub(super) const FAST_FALL: i64 = 520;
const JUST_BELOW_PX: i64 = 20;
/// On a detour it lets itself sink no faster than this.
const DETOUR_FALL: i64 = 300;
/// Giving way, it keeps its wings beating until it rises this fast: every
/// sideways beat is a shove out of the rival's path.
const GIVE_WAY_SPEED: i64 = 100;

impl Pilot {
    /// Whether the wings beat: when it falls faster than it lets itself, and
    /// they are ready.
    fn beats(&mut self, player: &Player, below: i64) -> bool {
        let mut wanted = player.body.vy > self.fall_allowed(player, below);
        if self.course.purpose == Purpose::Uppercut {
            // No rhythm to keep: the wings beat the moment they can, and only a
            // straight beat stops the drift that would spoil it.
            self.beats_in = player.flap_cooldown;
            wanted |= !player.body.rises_straight_up();
        }
        self.beats_in -= 1;
        let beats = wanted && self.beats_in <= 0;
        if beats {
            self.beats_in =
                FLAP_COOLDOWN + self.draw(self.habits.late_ticks + 1);
        }
        beats
    }

    /// The fastest it lets itself fall, with the aim that far below. Less than
    /// nothing is a climb, and with `MAX_FALL` the wings stay still: nothing
    /// falls faster.
    fn fall_allowed(&self, player: &Player, below: i64) -> i64 {
        match self.course.purpose {
            Purpose::Uppercut => -CLIMB_SPEED,
            Purpose::GiveWay => -GIVE_WAY_SPEED,
            Purpose::Rest if player.grounded.is_some() => MAX_FALL,
            _ if below < -LONG_CLIMB_PX => -LONG_CLIMB_SPEED,
            _ if below < -NEAR_ENOUGH_PX => -CLIMB_SPEED,
            _ if self.detour.is_some() => DETOUR_FALL,
            _ if (1..JUST_BELOW_PX).contains(&below) => FAST_FALL,
            _ => MAX_FALL,
        }
    }
}
