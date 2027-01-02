//! Rivals far away are retired, and new ones fly in.
use super::*;

impl Tick<'_> {
    /// Whoever is too far from the player is quietly taken out of the world.
    pub(super) fn departures(&mut self) {
        let here = self.state.player.body.y;
        let mut lost_one = false;
        self.state.actors.retain(|a| {
            let near = (a.body.y - here).abs() <= DESPAWN_DISTANCE * PIXEL;
            if !near {
                lost_one |= a.armed();
                self.events.push(Event::Despawn { actor: a.id });
            }
            near
        });
        if lost_one {
            let climb = &mut self.state.climb;
            climb.cooldown = climb.cooldown.max(self.rules.fill_gap);
        }
    }

    /// A new rival flies in, when its time has come and there is room for it.
    pub(super) fn arrivals(&mut self) {
        let climb = &mut self.state.climb;
        let waiting = !climb.go || climb.hold > 0 || self.locked;
        if waiting || !self.state.player.active() {
            return;
        }
        if climb.cooldown > 0 {
            climb.cooldown -= 1;
            return;
        }
        let spared = i64::from(climb.mercy >= MERCY_AFTER);
        let cap = (self.rules.cap - spared).max(FEWEST_RIVALS);
        if self.state.actors.len() as i64 >= cap {
            return;
        }
        match arrival_point(self.state) {
            Some(arrival) => self.spawn(arrival),
            None => self.state.climb.cooldown = ARRIVAL_PUT_OFF,
        }
    }

    fn spawn(&mut self, Arrival { x, y, from_above, draw }: Arrival) {
        let class = class_for(y, &self.rules, draw);
        let one_more = i64::from(altitude(y) >= 2.0 / 3.0);
        let s = &mut *self.state;
        let id = s.next_actor_id;
        let manner = Manner::ALL[(id % 4) as usize];
        s.next_actor_id += 1;
        s.climb.cooldown = self.rules.fill_gap;
        s.actors.push(Actor {
            id,
            kind: Kind::Rival,
            class,
            manner,
            tier: (self.rules.tier + one_more).min(HIGHEST_TIER),
            life: Life::Mounted,
            body: Body {
                x: x * PIXEL,
                y: y * PIXEL,
                vx: 0,
                vy: if from_above { ARRIVAL_FALL } else { ARRIVAL_RISE },
            },
            facing: if x < WORLD_WIDTH / 2 { 1 } else { -1 },
            plan: Plan::default(),
            timer: 0,
            awarded: false,
        });
        self.events.push(Event::Spawn { actor: id, class, manner, from_above });
    }
}

/// How fast a new rival falls or rises into the picture.
const ARRIVAL_FALL: i64 = 192;
const ARRIVAL_RISE: i64 = -320;
/// So many places are tried for a new rival...
const ARRIVAL_TRIES: i64 = 6;
/// ...and if none will do, it is put off for so many ticks.
const ARRIVAL_PUT_OFF: i64 = 12;
/// No rival appears closer than this above or below an island...
const AIR_PX: i64 = 6;
/// ...and the ground lets none appear lower than this.
const LOWEST_ARRIVAL: i64 = GROUND_Y - AIR_PX - BIRD.bottom;

struct Arrival {
    x: i64,
    y: i64,
    from_above: bool,
    draw: u32,
}

/// Somewhere clear of islands and more than a screen from the player, so that
/// a rival is never seen to appear.
fn arrival_point(s: &mut State) -> Option<Arrival> {
    let here = s.player.body.y.div_euclid(PIXEL);
    let room_above = here - ARRIVAL_FAR >= CEILING_Y;
    let room_below = here + ARRIVAL_FAR <= LOWEST_ARRIVAL;
    let rng = &mut s.rng;
    let from_above = match (room_above, room_below) {
        (false, false) => return None,
        (true, true) => rng::next(rng) & 1 == 0,
        (above, _) => above,
    };
    let farther = i64::from(rng::next(rng)) % (ARRIVAL_FAR - ARRIVAL_NEAR + 1);
    let distance = ARRIVAL_NEAR + farther;
    let y = if from_above { here - distance } else { here + distance };
    let clear = |x: &i64| {
        let bird = Area::of(x * PIXEL, y * PIXEL, &BIRD);
        !s.platforms.iter().any(|p| bird.overlaps(&with_air(p)))
    };
    let x =
        (0..ARRIVAL_TRIES).map(|_| i64::from(rng::next(rng) & 255)).find(clear);
    let draw = rng::next(rng);
    x.map(|x| Arrival { x, y, from_above, draw })
}

/// An island with the air above and below it in which no rival may appear.
fn with_air(island: &Platform) -> Area {
    let [x, y, w, h] = island.rect;
    Area::rect([x, y - AIR_PX, w, h + 2 * AIR_PX])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wherever_the_player_is_the_ground_leaves_room_for_a_rival() {
        let mut state = State::new(1);
        state.platforms = [state.platforms[GROUND]; ISLAND_COUNT];
        for here in CEILING_Y..GROUND_Y {
            state.player.body.y = here * PIXEL;
            for _ in 0..1000 {
                let arrival = arrival_point(&mut state);
                assert!(arrival.is_some(), "the player is at {here}");
            }
        }
    }
}
