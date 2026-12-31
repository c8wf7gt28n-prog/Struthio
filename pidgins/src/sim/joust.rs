//! Lances and eggs. Contacts are half-open boxes in whole 1/256 pixels: a
//! bird fills [8,21) by [14,25) of its picture. An egg is caught by a wider
//! box, [5,24) by [5,26), which takes in the shell one sees, though it
//! lands on the narrow box of its foot.
use super::{
    data::Flight,
    event::Event,
    state::{across, Body, Class, Life, Pilot, Rival, UNIT, WIDTH},
    Fate, Turn,
};

const JOUST_SCORE: i64 = 500;
const EGG_SCORE: i64 = 500;
/// Three lances fell a boss, and each of the first two leaves it reeling.
const BOSS_HITS: i64 = 3;
const STAGGER: i64 = 84;

fn touching(a: &Body, b: &Body) -> bool {
    across(a.x, b.x).abs() < 13 * UNIT && (b.y - a.y).abs() < 11 * UNIT
}
fn catches(bird: &Body, egg: &Body) -> bool {
    let dy = egg.y - bird.y;
    across(bird.x, egg.x).abs() < 16 * UNIT && dy > -12 * UNIT && dy < 20 * UNIT
}
/// Part two birds that met `dx` apart and send each back the way it came.
fn bounce(k: &Flight, left: &mut Body, right: &mut Body, dx: i64) {
    let side = if dx >= 0 { 1 } else { -1 };
    let overlap = (13 * UNIT + 1 - dx.abs()).max(0);
    left.x = (left.x - side * ((overlap + 1) / 2)).rem_euclid(WIDTH);
    right.x = (right.x + side * (overlap / 2)).rem_euclid(WIDTH);
    left.vx = -side * k.lance_bounce_vx;
    right.vx = side * k.lance_bounce_vx;
    left.vy = k.lance_bounce_vy;
    right.vy = k.lance_bounce_vy;
}
fn recoil(k: &Flight, pilot: &mut Pilot, rival: &mut Rival, dx: i64) {
    bounce(k, &mut pilot.body, &mut rival.body, dx);
    pilot.grounded_platform_id = None;
}
/// Where two lances met, in pixels.
fn meeting(a: &Body, b: &Body, dx: i64) -> (i64, i64) {
    (
        (a.x + dx / 2).rem_euclid(WIDTH) / UNIT + 14,
        (a.y + b.y) / (2 * UNIT) + 18,
    )
}

impl Turn<'_> {
    pub(super) fn joust(&mut self) {
        if !self.can_collect() {
            return;
        }
        let k = &self.game.flight;
        let room = self.arena.as_room().is_some();
        let pilot = &self.state.player;
        // Both wings at once is a lance held high.
        let climbing =
            pilot.body.vy < 0 && pilot.body.vx == 0 && pilot.grounded_platform_id.is_none();

        // Every pair that overlaps is noted before the first blow, then
        // settled in order of arrival, looking again each time in case an
        // earlier bounce has parted them.
        let mut rivals = std::mem::take(&mut self.state.actors);
        let mut mounted: Vec<_> = (0..rivals.len()).collect();
        mounted.retain(|&i| rivals[i].lifecycle == Life::Mounted);
        mounted.sort_unstable_by_key(|&i| rivals[i].id);
        let mut contacts = Vec::new();
        for &i in &mounted {
            if touching(&pilot.body, &rivals[i].body) {
                contacts.push((None, i));
            }
        }
        for (slot, &i) in mounted.iter().enumerate() {
            for &j in &mounted[slot + 1..] {
                if touching(&rivals[i].body, &rivals[j].body) {
                    contacts.push((Some(i), j));
                }
            }
        }
        let mut beaten = Vec::new();
        for (other, j) in contacts {
            if beaten.contains(&j) || other.is_some_and(|i| beaten.contains(&i)) {
                continue;
            }
            if let Some(i) = other {
                let [a, b] = rivals.get_disjoint_mut([i, j]).expect("two rivals");
                if touching(&a.body, &b.body) {
                    let dx = across(a.body.x, b.body.x);
                    let (x, y) = meeting(&a.body, &b.body, dx);
                    bounce(k, &mut a.body, &mut b.body, dx);
                    let (a, b) = (a.id, b.id);
                    self.events.push(Event::JoustClash { a, b, x, y });
                }
                continue;
            }
            let pilot = &mut self.state.player;
            let rival = &mut rivals[j];
            if !touching(&pilot.body, &rival.body) {
                continue;
            }
            let id = rival.id;
            let dx = across(pilot.body.x, rival.body.x);
            let (x, y) = meeting(&pilot.body, &rival.body, dx);
            let clash = Event::JoustClash { a: 0, b: id, x, y };
            // The higher lance wins, and level lances part.
            let dy = pilot.body.y - rival.body.y;
            let tie = k.lance_tie_band;
            let boss = rival.class == Class::Boss;
            let reeling = boss && self.state.boss.hurt > 0;
            if !reeling && !climbing && dy > tie + k.player_grace && pilot.invulnerable_ticks == 0 {
                self.state.actors = rivals;
                return self.pilot_falls();
            }
            if reeling || (!climbing && dy >= -tie) {
                recoil(k, pilot, rival, dx);
                self.events.push(clash);
                continue;
            }
            let (x, y) = (rival.body.x / UNIT + 14, rival.body.y / UNIT + 18);
            if boss {
                self.state.boss.hits += 1;
                let hits = self.state.boss.hits;
                let remaining = (BOSS_HITS - hits).max(0);
                self.events.push(Event::BossHit {
                    rival: id,
                    hits,
                    remaining,
                    x,
                    y,
                });
                if hits < BOSS_HITS {
                    // It reels, comes back a tier harder, and the duel's
                    // clock starts its round again.
                    self.state.boss.hurt = STAGGER;
                    if let Some(lair) = self.arena.as_lair() {
                        self.state.world.set_clock(lair.duel_starts);
                    }
                    rival.tier = (rival.tier + 1).min(5);
                    recoil(k, pilot, rival, dx);
                    rival.body.vx *= 2;
                    rival.body.vy = 3 * k.lance_bounce_vy;
                    self.score(JOUST_SCORE / 2);
                    continue;
                }
            }
            beaten.push(j);
            let class = rival.class;
            self.events.push(Event::JoustWin {
                rival: id,
                class,
                x,
                y,
            });
            // In a room a rival pays for its first fall only.
            if !room || rival.joust_awarded != Some(true) {
                self.score(JOUST_SCORE);
            }
            if room {
                rival.joust_awarded = Some(true);
            }
            self.fates
                .push((id, if boss { Fate::Gone } else { Fate::Unseated }));
            self.boss_beaten |= boss;
            recoil(k, &mut self.state.player, rival, dx);
        }

        // A rider thrown clear cannot be caught for its first six ticks.
        let soonest = self.game.timers.dismount_minimum - 6;
        for rival in &rivals {
            let airborne = rival.lifecycle == Life::Dismounted;
            if airborne && rival.timer > soonest {
                continue;
            }
            if (airborne || rival.lifecycle == Life::Egg)
                && catches(&self.state.player.body, &rival.body)
            {
                self.fates.push((rival.id, Fate::Gone));
                self.events.push(Event::Egg {
                    actor: rival.id,
                    airborne,
                    x: rival.body.x / UNIT + 14,
                    y: rival.body.y / UNIT + 15,
                });
                self.score(EGG_SCORE);
            }
        }
        self.state.actors = rivals;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::data::Campaign;

    #[test]
    fn contacts_wrap_at_both_edges_and_stop_at_the_edge_of_the_box() {
        let mut pilot = Body::at([255, 20]);
        let mut rival = Body::at([12, 20]);
        assert!(!touching(&pilot, &rival));
        assert!(catches(&pilot, &rival));
        rival.x = 12 * UNIT - 1;
        assert!(touching(&rival, &pilot));
        let dx = across(pilot.x, rival.x);
        bounce(&Campaign::authored().flight, &mut pilot, &mut rival, dx);
        assert!(!touching(&pilot, &rival));
        assert_eq!(pilot.vx, -rival.vx);
    }
}
