//! Who touched whom, and what came of it.
use super::*;

impl Tick<'_> {
    pub(super) fn jousts(&mut self) {
        if !self.playing() {
            return;
        }
        // Everybody meets the bird as it came, and not as the last joust threw
        // it.
        let me = self.state.player.body;
        for (a, b) in self.contacts() {
            // Whoever was beaten a moment ago is out of it.
            let beaten = self.changes.iter().any(|(id, _)| [a, b].contains(id));
            if beaten || self.died {
                continue;
            }
            if a == PLAYER {
                self.joust(&me, b);
            } else {
                self.clash(a, b);
            }
        }
    }

    /// Who touches whom, in the order of their numbers: the player first, and
    /// then whoever arrived first.
    fn contacts(&self) -> Vec<(i64, i64)> {
        let actors = self.state.actors.iter();
        let mounted = actors.filter(|a| a.life == Life::Mounted);
        let mut riders = vec![(PLAYER, self.state.player.area())];
        riders.extend(mounted.map(|a| (a.id, a.area())));
        let mut contacts = Vec::new();
        for (i, (a, area)) in riders.iter().enumerate() {
            for (b, other) in &riders[i + 1..] {
                if area.overlaps(other) {
                    contacts.push((*a, *b));
                }
            }
        }
        contacts
    }

    /// The player's lance against a rival's.
    fn joust(&mut self, me: &Body, rival: i64) {
        let i = self.index_of(rival);
        match self.verdict(me, i) {
            Verdict::Lost => return self.kill_player(Death::Joust),
            Verdict::Won => self.unseat(i),
            Verdict::Level => {
                self.events.push(Event::JoustClash { a: PLAYER, b: rival });
            }
        }
        let p = &mut self.state.player;
        p.grounded = None;
        throw_apart(&mut p.body, &mut self.state.actors[i].body);
    }

    /// Two rivals only get in each other's way.
    fn clash(&mut self, a: i64, b: i64) {
        let pair = [self.index_of(a), self.index_of(b)];
        let actors = &mut self.state.actors;
        let [one, other] =
            actors.get_disjoint_mut(pair).expect("they are two rivals");
        throw_apart(&mut one.body, &mut other.body);
        self.events.push(Event::JoustClash { a, b });
    }

    /// The higher lance wins, and so does rising straight up.
    fn verdict(&self, me: &Body, rival: usize) -> Verdict {
        let below = me.y - self.state.actors[rival].body.y;
        let mortal = self.state.player.invulnerable == 0;
        if me.rises_straight_up() || below < -LANCE_TIE_BAND {
            Verdict::Won
        } else if below > LANCE_TIE_BAND + PLAYER_GRACE && mortal {
            Verdict::Lost
        } else {
            Verdict::Level
        }
    }

    fn unseat(&mut self, rival: usize) {
        let a = &mut self.state.actors[rival];
        let Actor { id, class, tier, awarded, body: Body { x, y, .. }, .. } =
            *a;
        a.awarded = Some(true);
        self.events.push(Event::JoustWin { rival: id, class, x, y });
        // One that hatched from its egg has been paid for before.
        if awarded != Some(true) {
            self.award(Award::Joust { class, tier }, joust_value(class, tier));
        }
        self.changes.push((id, Change::Unseated));
    }

    fn index_of(&self, rival: i64) -> usize {
        let place = self.state.actors.iter().position(|a| a.id == rival);
        place.expect("a rival in a joust is in the world")
    }
}

enum Verdict {
    Won,
    Lost,
    Level,
}

fn throw_apart(one: &mut Body, other: &mut Body) {
    let to_the_left = short_way(one.x, other.x) >= 0;
    let vx = if to_the_left { -LANCE_BOUNCE_VX } else { LANCE_BOUNCE_VX };
    (one.vx, one.vy) = (vx, LANCE_BOUNCE_VY);
    (other.vx, other.vy) = (-vx, LANCE_BOUNCE_VY);
}

pub(super) fn joust_value(class: Class, tier: i64) -> i64 {
    let base = match class {
        Class::Bounder => 500,
        Class::Hunter => 750,
        Class::Shadow => 1000,
    };
    base + JOUST_TIER_STEP * (tier.max(1) - 1)
}
