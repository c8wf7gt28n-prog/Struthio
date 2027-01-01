//! A fallen rider, its egg, and the rival that hatches from it.
use super::*;

impl Tick<'_> {
    pub(super) fn take_eggs(&mut self) {
        if !self.playing() {
            return;
        }
        let me = self.state.player.area();
        let taken = |a: &&Actor| a.life == Life::Egg && me.overlaps(&a.area());
        let eggs: Vec<i64> =
            self.state.actors.iter().filter(taken).map(|a| a.id).collect();
        for actor in eggs {
            self.changes.push((actor, Change::Gone));
            // Every egg in a row is worth more than the last, up to the fourth.
            let before = self.state.egg_chain as usize;
            let value = EGG_CHAIN[before.min(EGG_CHAIN.len() - 1)];
            self.state.egg_chain += 1;
            let chain = self.state.egg_chain;
            self.events.push(Event::EggTaken { actor, chain });
            self.award(Award::Egg { chain }, value);
        }
    }

    /// Whoever has reached the end of one life begins the next.
    pub(super) fn grow_up(&mut self) {
        for a in &mut self.state.actors {
            if a.awarded.is_none() && a.life.unseated() {
                a.awarded = Some(true);
            }
            if a.timer != 0 {
                continue;
            }
            let actor = a.id;
            match a.life {
                Life::Mounted | Life::Dismounted => {}
                Life::Spawning => {
                    (a.life, a.plan) = (Life::Mounted, Plan::default());
                    self.events.push(Event::Mount { actor });
                }
                Life::Egg => {
                    (a.life, a.timer) = (Life::Hatching, HATCHING);
                    self.events.push(Event::Hatch { actor });
                }
                Life::Hatching => {
                    (a.life, a.timer) = (Life::Remounting, REMOUNTING);
                }
                Life::Remounting => {
                    (a.life, a.kind) = (Life::Mounted, Kind::Rival);
                    (a.body.vx, a.body.vy) = (0, 0);
                    a.plan = Plan::default();
                    self.events.push(Event::Remount { actor });
                }
            }
        }
    }

    /// Makes the changes that were asked for while everybody was moving.
    pub(super) fn make_changes(&mut self) {
        for (id, change) in std::mem::take(&mut self.changes) {
            let found = self.state.actors.iter().position(|a| a.id == id);
            let Some(i) = found else { continue };
            let a = &mut self.state.actors[i];
            match change {
                Change::Unseated => {
                    (a.life, a.kind) = (Life::Dismounted, Kind::Rider);
                    a.timer = DISMOUNT_MINIMUM;
                }
                Change::BecomesEgg => {
                    (a.life, a.kind) = (Life::Egg, Kind::Egg);
                    a.timer = self.rules.egg_ticks;
                    a.body.vx = 0;
                }
                Change::Gone => {
                    self.state.actors.remove(i);
                }
            }
        }
    }
}

/// The speed that takes a falling rider or egg to the nearest island below that
/// it can still reach, so that eggs are laid where they can be fetched.
pub(super) fn fall_steer(
    body: &Body,
    bounds: &Bounds,
    world: &[Platform],
) -> i64 {
    let feet = body.y + bounds.bottom * PIXEL;
    let middle = body.x + (bounds.left + bounds.right) * PIXEL / 2;
    let mut below: Vec<(i64, i64)> = world
        .iter()
        .map(|p| (p.rect[1] * PIXEL - feet, way_over(middle, p)))
        .filter(|(fall, _)| *fall >= 0)
        .collect();
    below.sort_by_key(|(fall, way)| (*fall, way.abs()));
    for (fall, way) in below {
        let ticks = ticks_to_fall(fall, body.vy);
        if way.abs() <= ticks * MAX_AIR_SPEED {
            return way / ticks;
        }
    }
    body.vx
}

/// A falling rider aims this far inside an island's edge.
const EDGE_MARGIN_PX: i64 = 5;

/// How far to go sideways from `middle` to be well over an island: not at all,
/// if it is over it already.
fn way_over(middle: i64, island: &Platform) -> i64 {
    let [x, _, w, _] = island.rect;
    let margin = EDGE_MARGIN_PX.min(w / 4) * PIXEL;
    let to_left = short_way(middle, x * PIXEL + margin);
    let to_right = short_way(middle, (x + w) * PIXEL - margin);
    if to_left <= 0 && to_right >= 0 {
        0
    } else if to_left.abs() <= to_right.abs() {
        to_left
    } else {
        to_right
    }
}

/// No fall in the tower takes as many ticks as this.
const LONGEST_FALL: i64 = 400;

/// The ticks a body moving at `vy` takes to come down by `height`: one at the
/// least.
fn ticks_to_fall(height: i64, mut vy: i64) -> i64 {
    let (mut ticks, mut fallen) = (0, 0);
    while fallen < height && ticks < LONGEST_FALL {
        vy = (vy + GRAVITY).min(MAX_FALL);
        fallen += vy;
        ticks += 1;
    }
    ticks.max(1)
}
