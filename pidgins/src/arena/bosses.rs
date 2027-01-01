//! A boss: its name on a card, the way it comes in, its challenge, and the
//! beat of its duel.
use super::*;
use crate::story::RIVALS;

// Read the AI decision tick. The stored world clock is one tick ahead of
// the heading lock, so reading it directly would telegraph a dash too early.
#[derive(Clone, Copy)]
pub(super) struct Beat {
    part: usize,
    q: f32,
    remaining: i32,
}
impl Beat {
    /// The drawing a boss holds itself as in this part of its challenge, if
    /// it is not flying as any bird does.
    fn pose(self, i: usize, reduced: bool) -> Option<usize> {
        let Beat { part, q, remaining } = self;
        if reduced {
            return match part {
                1 => Some(196),
                2 => Some(168),
                4 => Some(175),
                _ => None,
            };
        }
        let wind = [
            [195, 195, 196, 196, 35, 38],
            [194, 198, 199, 198, 199, 35],
            [200, 192, 201, 201, 35, 38],
            [197, 35, 197, 35, 196, 198],
            [193, 193, 192, 196, 196, 198],
        ];
        let rush = [
            [8, 14, 162, 168, 168, 162],
            [8, 168, 20, 8, 168, 20],
            [198, 8, 168, 162, 20, 197],
            [162, 168, 197, 162, 168, 197],
            [198, 14, 168, 162, 168, 168],
        ];
        let settle = [
            [199, 195, 195, 197],
            [198, 194, 200, 199],
            [192, 193, 200, 198],
            [197, 192, 197, 196],
            [199, 199, 192, 195],
        ];
        Some(match part {
            0 if remaining <= 7 => [197, 194, 195, 198, 192][i],
            1 => wind[i][((q * 6.) as usize).min(5)],
            2 => rush[i][((q * 6.) as usize).min(5)],
            3 if q < 0.63 => settle[i][((q / 0.63 * 4.) as usize).min(3)],
            3 => 44,
            4 if remaining > 77 => 172,
            4 if remaining > 70 => 175,
            4 if q < 0.53 => settle[i][((q / 0.53 * 4.) as usize).min(3)],
            _ => return None,
        })
    }
}
/// The drawing the boss of this lair holds itself as just now, if it is
/// staged: as it comes in, and in the parts of its challenge that have it
/// in one.
pub(super) fn scripted(s: &State, c: &sim::Arena, reduced: bool) -> Option<usize> {
    let i = (c.act - 1).clamp(0, 4) as usize;
    if let Some(lair) = c.as_lair().filter(|_| s.boss.phase == Showdown::Transition) {
        let age = s.world.clock() - lair.entrance.place_actors_at;
        return Some(ENTRANCES[i][((arrival(age as f32, reduced) * 5.) as usize).min(4)]);
    }
    boss_beat(s, c).pose(i, reduced)
}
/// The drawings each boss passes through as it comes in.
const ENTRANCES: [[usize; 5]; 5] = [
    [195, 196, 8, 22, 197],
    [194, 198, 99, 112, 200],
    [201, 193, 192, 198, 195],
    [197, 168, 168, 195, 196],
    [199, 193, 198, 195, 196],
];
/// How far through its entrance a boss is at an age in ticks, from 0 to 1.
/// Where motion is reduced it is there at once.
fn arrival(age: f32, reduced: bool) -> f32 {
    if reduced {
        1.
    } else {
        (age / 42.).clamp(0., 1.)
    }
}
pub(super) fn boss_beat(s: &State, c: &sim::Arena) -> Beat {
    const REST: Beat = Beat {
        part: 0,
        q: 0.,
        remaining: i32::MAX,
    };
    let duel = s.player.flies() && s.boss.phase == Showdown::Duel;
    let Some(lair) = c.as_lair().filter(|_| duel) else {
        return REST;
    };
    let hurt = s.boss.hurt;
    if hurt > 0 {
        return Beat {
            part: 4,
            q: 1. - hurt as f32 / 84.,
            remaining: hurt as i32,
        };
    }
    let round = sim::Round::of_act(c.act).parts;
    let elapsed = s.world.clock() - 1 - lair.duel_starts;
    let mut t = elapsed.max(0) % round.iter().sum::<i64>();
    for (part, ticks) in round.into_iter().enumerate() {
        if t < ticks {
            return Beat {
                part,
                q: t as f32 / ticks as f32,
                remaining: (ticks - t) as i32,
            };
        }
        t -= ticks;
    }
    REST
}

impl View<'_> {
    /// The boss by name, and its word before the duel. The card hangs in the
    /// room, behind the birds: no pilot is lost under it.
    pub(super) fn name_card(&self, s: &State, c: &sim::Arena) {
        let entrance = c.as_lair().filter(|_| s.boss.phase == Showdown::Transition);
        let Some(lair) = entrance else {
            return;
        };
        // In within a tenth of a second, and out again as the duel opens.
        let time = s.world.clock() as f32 + self.tick.fract();
        let shown = if self.still {
            1.
        } else {
            smooth(time / 6.).min(smooth((lair.duel_starts as f32 - time) / 10.))
        };
        let y = self.top + K * self.row(1. / 3.) + 6. * (1. - shown);
        panel(
            16.,
            y - 45.,
            358.,
            90.,
            23.,
            navy().with_alpha(0.96 * shown),
        );
        let name = RIVALS[self.stage.min(4)];
        self.art
            .text(name, 195., y - 16., 25., gold().with_alpha(shown));
        let word = self.art.story.taunt(s.boss.milestone);
        let ink = WHITE.with_alpha(shown);
        self.art
            .type_at(&self.art.body, word, 195., y + 16., 15., ink, 335.);
    }
    // The five entrances follow distinct paths while steering is locked.
    // Their arcs are in screen space. Simulation spawn positions stay fixed.
    pub(super) fn enter_boss(&self, role: usize, pos: Vec2, age: f32, pose: Pose) {
        let i = role - 4;
        let u = arrival(age, self.still);
        let e = smooth(u / 0.84);
        let arc = (PI * e).sin();
        let side = (TAU * e).sin();
        let rem = 1. - e;
        let dx = [
            99. * rem,
            88. * rem - 8. * arc,
            -24. * rem + 20. * side,
            141. * rem - 26. * arc,
            19. * rem,
        ][i];
        let dy = [
            69. * rem + 23. * arc,
            18. * (2.4 * PI * e).sin().abs() * rem,
            82. * rem + 18. * arc,
            51. * rem,
            115. * rem - 6. * arc,
        ][i];
        let x = pos.x + 15. + dx;
        let feet = self.y(pos.y + 25.) - dy;
        let size = diameter(role) + arc * if i == 4 { 13. } else { 6. };
        self.art.flying_bird(
            role,
            pose,
            x * K,
            self.top + center_y(feet, size) * K,
            size * K,
        );
        if !self.still {
            for j in 0..3 {
                let q = ((u - 0.54 - j as f32 * 0.048) * 3.3).clamp(0., 1.);
                self.icon(
                    "egg7",
                    x + 12. * (j as f32 - 1.),
                    feet - 8. - 11. * q,
                    7. * (PI * q).sin(),
                );
            }
        }
    }

    /// What flies round a boss in its challenge.
    pub(super) fn challenge(&self, i: usize, x: f32, y: f32, d: f32, beat: Beat) {
        if self.still {
            return;
        }
        let q = beat.q;
        match beat.part {
            1 => {
                let pressure = smooth(q);
                self.icon(&format!("light{i}"), x, y, 43. + pressure * 24.);
                for j in 0..3 {
                    let a = TAU * j as f32 / 3. + q * [1.6, 4., -2.1, 3., -3.][i];
                    let r = 31. - 14. * pressure;
                    self.icon(
                        &format!("token{i}"),
                        x + d * r * a.cos(),
                        y + r * 0.61 * a.sin(),
                        6. + 3.8 * (q * PI).sin(),
                    );
                }
            }
            2 => {
                let pulse = (PI * q * [2., 4., 2., 4., 3.][i]).sin();
                let w = if i == 4 { 71. } else { 58. }
                    * (1. - (1. - (q * 5.).min(1.)).powi(2))
                    * (0.91 + 0.09 * pulse);
                self.stamp(
                    &format!("wake{i}"),
                    x - d * (8. + w * 0.5),
                    y + 2.,
                    w * d,
                    24. + 3. * pulse,
                    0.,
                    1.,
                );
                let count = if i == 4 { 5 } else { 3 };
                for j in 0..count {
                    let k = (q * 2. + j as f32 / count as f32) % 1.;
                    self.icon(
                        &format!("token{i}"),
                        x - d * (14. + w * k),
                        y + (if j % 2 == 0 { -1. } else { 1. }) * (8. + 8. * k),
                        9. * (k * PI).sin(),
                    );
                }
            }
            4 => {
                self.icon("light0", x, y, 46. + 4. * (q * 12.).sin());
                for side in [-1., 1.] {
                    let v = (q * 14. + side).sin();
                    self.icon("token0", x + side * (23. + 2. * v), y - 6. * v, 8.);
                }
            }
            _ => {}
        }
    }

    pub(super) fn crest(&self, s: &State, x: f32, cy: f32, d: f32, beat: Beat) {
        if !(0.0..256.).contains(&x) {
            return;
        }
        let charging = matches!(beat.part, 1 | 2);
        let x = x.clamp(
            if charging && d < 0. { 46. } else { 18. },
            if charging && d > 0. { 210. } else { 238. },
        );
        let pilot = place(&s.player.body);
        let py = self.y(pilot.y + 10.);
        let separation = distance(x - pilot.x - 15.).abs();
        let lift = (cy - py).min((58. - separation) * 2.).clamp(0., 31.);
        let y = if cy < 40. {
            cy + 29.
        } else {
            (cy - 29. - lift).max(10.)
        };
        self.stamp("clasp", x, y, 33., 12., 0., 1.);
        for j in 0..3 - s.boss.hits as i32 {
            self.icon("gem", x + (j - 1) as f32 * 9., y, 8.2);
        }
        if charging {
            let w = if beat.part == 1 {
                19. + 8. * beat.q
            } else {
                23.
            };
            self.stamp(
                &format!("dart{}", self.stage.min(4)),
                x + d * 30.,
                y,
                d * w,
                w * 0.74,
                0.,
                1.,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn challenger_uses_the_decision_tick_and_holds_each_hit_drawing_for_seven_ticks() {
        let rules = sim::Rules::authored();
        let mut s = rules.challenge(0);
        s.boss.phase = Showdown::Duel;
        s.player.invulnerable_ticks = 0;
        let c = rules.arena(&s);
        let starts = c.as_lair().unwrap().duel_starts;
        // Between the parts of its challenge it flies as any bird does.
        for (age, drawing) in [
            (52, None),
            (53, Some(197)),
            (59, Some(197)),
            (60, Some(195)),
            (83, Some(38)),
            (84, Some(8)),
            (120, Some(199)),
            (173, Some(44)),
            (174, None),
        ] {
            s.world.set_clock(starts + 1 + age);
            assert_eq!(boss_beat(&s, &c).pose(0, false), drawing, "tick {age}");
            assert_eq!(scripted(&s, &c, false), drawing);
        }
        for (remaining, drawing) in [
            (84, Some(172)),
            (78, Some(172)),
            (77, Some(175)),
            (71, Some(175)),
            (70, Some(195)),
            (1, None),
        ] {
            s.boss.hurt = remaining;
            let beat = boss_beat(&s, &c);
            assert_eq!(beat.pose(0, false), drawing);
            assert_eq!(beat.pose(0, true), Some(175));
        }
    }
}
