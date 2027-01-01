//! Rivals, as the pilot sees them: whom to beware of, and whom to come down on.
use super::hands::FAST_FALL;
use super::sight::{self, Spot};
use super::{Course, Pilot, Purpose};
use crate::sim::State;
use crate::sim::rules::{BIRD, PIXEL};
use crate::sim::state::{Body, Life, Player, Side};
use std::ops::RangeInclusive;

/// A rival as the pilot sees it: where it seems to be, and its speed.
pub(super) struct Rival {
    spot: Spot,
    vx: i64,
    vy: i64,
}

impl Pilot {
    /// Every rival in the saddle.
    pub(super) fn rivals(&mut self, state: &State) -> Vec<Rival> {
        let mounted = state.actors.iter().filter(|a| a.life == Life::Mounted);
        mounted.map(|a| self.judge(&a.body)).collect()
    }

    /// Where a rival seems to be: its height is easy to get wrong.
    fn judge(&mut self, rival: &Body) -> Rival {
        let most = self.habits.misjudgement_px;
        let wrong = self.draw(2 * most + 1) - most;
        let spot = Spot::of(rival).moved(0, wrong);
        Rival { spot, vx: rival.vx, vy: rival.vy }
    }
}

/// The shimmer after a respawn keeps it safe; with more of it left than this
/// it does not give way to anyone.
const SAFE_SHIMMER_TICKS: i64 = 30;
/// With less wing than this it keeps what is left: no fighting.
pub(super) const WINDED_BEATS: i64 = 6;
/// A joust is only surely won from this many pixels above the rival, for it may
/// yet beat its wings.
const SURE_HEIGHT_PX: i64 = 6;
/// A rival coming down can be met by rising straight up, with this much sky
/// above clear of islands.
const UPPERCUT_HEADROOM_PX: i64 = 16;
/// Giving way, it flies this far to the side.
const GIVE_WAY_PX: i64 = 48;

impl Pilot {
    /// What to do about the first joust coming that is not surely won.
    pub(super) fn beware(
        &self,
        state: &State,
        me: Spot,
        rivals: &[Rival],
    ) -> Option<Course> {
        let player = &state.player;
        let safe = player.invulnerable > SAFE_SHIMMER_TICKS;
        if safe || player.wing < WINDED_BEATS {
            return None;
        }
        let danger = rivals
            .iter()
            .filter_map(|rival| Meeting::foreseen(me, &player.body, rival))
            .filter(|meeting| meeting.below < SURE_HEIGHT_PX)
            .min_by_key(|meeting| meeting.in_ticks)?;
        let roofed = sight::roofed(state, me, UPPERCUT_HEADROOM_PX);
        if self.habits.uppercuts && !roofed {
            return Some(Course::to(Purpose::Uppercut, me));
        }
        let away = if danger.across > 0 { -GIVE_WAY_PX } else { GIVE_WAY_PX };
        Some(Course::to(Purpose::GiveWay, me.moved(away, 0)))
    }
}

/// It sees a joust coming this many ticks ahead, if nobody beats a wing.
const FORESIGHT_TICKS: i64 = 24;
/// Two birds touch when their middles are as close as a bird is wide and high,
/// and a pixel more for what rounding hides. Across, a near miss counts too,
/// because rivals steer.
const NEAR_MISS_PX: i64 = 6;
const TOUCH_ACROSS_PX: i64 = BIRD.right - BIRD.left + 1 + NEAR_MISS_PX;
const TOUCH_HEIGHT_PX: i64 = BIRD.bottom - BIRD.top + 1;

/// A joust that is coming, and where the rival will be then: so many pixels to
/// the right of the pilot, and so many below it.
struct Meeting {
    in_ticks: i64,
    across: i64,
    below: i64,
}

impl Meeting {
    /// The first moment, soon, in which the two would touch.
    fn foreseen(me: Spot, player: &Body, rival: &Rival) -> Option<Meeting> {
        let (across, below) = (me.across(rival.spot), me.below(rival.spot));
        let (vx, vy) = (rival.vx - player.vx, rival.vy - player.vy);
        (0..=FORESIGHT_TICKS)
            .map(|in_ticks| Meeting {
                in_ticks,
                across: across + vx * in_ticks / PIXEL,
                below: below + vy * in_ticks / PIXEL,
            })
            .find(Meeting::touching)
    }

    fn touching(&self) -> bool {
        self.across.abs() <= TOUCH_ACROSS_PX
            && self.below.abs() <= TOUCH_HEIGHT_PX
    }
}

/// Rivals no further across than this, and between so far above (negative) and
/// so far below, are worth a strike.
const STRIKE_ACROSS_PX: i64 = 60;
const STRIKE_BELOW_PX: RangeInclusive<i64> = -16..=50;
/// A strike comes in this far above the rival's lance...
const STRIKE_HEIGHT_PX: i64 = 8;
/// ...and only when the joust is sure. Until then the pilot rises where it
/// is, straight up, to this far above the rival.
const RISE_ABOVE_PX: i64 = 12;
/// It aims as far across as the rival will be this many ticks on.
const LEAD_TICKS: i64 = 8;

/// The course to come down on a rival from above, if it lies right for one.
pub(super) fn strike(player: &Player, rival: &Rival) -> Option<Course> {
    let me = Spot::of(&player.body);
    let (across, below) = (me.across(rival.spot), me.below(rival.spot));
    if across.abs() > STRIKE_ACROSS_PX || !STRIKE_BELOW_PX.contains(&below) {
        return None;
    }
    if below < SURE_HEIGHT_PX {
        let higher = Spot { x: me.x, y: rival.spot.y - RISE_ABOVE_PX };
        return Some(Course::to(Purpose::Reach, higher));
    }
    let lead = (rival.vx * LEAD_TICKS).div_euclid(PIXEL);
    let aim = rival.spot.moved(lead, -STRIKE_HEIGHT_PX);
    let dart = dart_side(player, across, below);
    Some(Course { dart, ..Course::to(Purpose::Reach, aim) })
}

/// A dart dives well on a rival this far below.
const DART_BELOW_PX: RangeInclusive<i64> = 20..=44;

/// The side to dart down, with a rival that far across and below: the rules'
/// own dart finds it there, in the cone under the bird.
fn dart_side(player: &Player, across: i64, below: i64) -> Option<Side> {
    // On its feet it cannot dive, and falling fast it does already.
    let can_dive = player.grounded.is_none() && player.body.vy < FAST_FALL;
    let in_cone =
        DART_BELOW_PX.contains(&below) && across != 0 && across.abs() <= below;
    (can_dive && in_cone).then_some(Side::of(across))
}
