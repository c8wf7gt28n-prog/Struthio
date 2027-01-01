//! Bind the 67 authored poses to the ten birds, and the drawings between
//! them that a gesture passes through, and transform all local
//! surfaces into the same camera space before depth testing.
use super::*;
mod costume;
mod head;
mod wings;
#[derive(Debug)]
struct Pose {
    pitch: f64,
    yaw: f64,
    roll: f64,
    bob: f64,
    flap: f64,
    spread: f64,
    bank: f64,
    look: f64,
    tilt: f64,
    gape: f64,
    stride: f64,
    lift: f64,
    tail: f64,
    blink: bool,
    ground: bool,
    hit: bool,
}
impl Pose {
    /// The first 57 poses serve locomotion, combat and impacts. The ten
    /// later poses are gestures shared by the flight and portrait banks.
    fn new(id: i32) -> Self {
        debug_assert!((0..67).contains(&id));
        let mut pose = Self {
            pitch: 0.0,
            yaw: 0.49,
            roll: 0.0,
            bob: 0.0,
            flap: -0.05,
            spread: 0.0,
            bank: 0.0,
            look: 0.39,
            tilt: 0.0,
            gape: 0.47,
            stride: 0.0,
            lift: 0.0,
            tail: 0.0,
            blink: false,
            ground: true,
            hit: false,
        };
        if id >= 57 {
            match id {
                57 => {
                    pose.bob = 0.44;
                    pose.tilt = 0.042;
                    pose.gape = 0.05;
                }
                58 => {
                    pose.bob = 2.1;
                    pose.tilt = 0.115;
                    pose.look = 0.59;
                    pose.blink = true;
                    pose.gape = 0.04;
                    pose.tail = 0.14;
                }
                59 => {
                    pose.bob = -0.78;
                    pose.spread = 0.35;
                    pose.flap = 0.52;
                    pose.tilt = -0.143;
                    pose.look = 0.47;
                    pose.gape = 0.95;
                    pose.tail = -0.087;
                }
                60 => {
                    pose.bob = -0.12;
                    pose.tilt = -0.072;
                    pose.look = 0.642;
                    pose.spread = 0.06;
                    pose.gape = 0.178;
                }
                61 => {
                    pose.bob = 3.45;
                    pose.pitch = 0.108;
                    pose.tilt = -0.18;
                    pose.spread = 0.30;
                    pose.flap = 0.13;
                    pose.gape = 0.07;
                    pose.tail = 0.15;
                }
                62 => {
                    pose.ground = false;
                    pose.lift = 0.7;
                    pose.spread = 0.98;
                    pose.flap = 0.259;
                    pose.pitch = -0.102;
                    pose.tilt = 0.048;
                    pose.look = 0.395;
                    pose.gape = 0.71;
                    pose.tail = 0.091;
                }
                63 => {
                    pose.ground = false;
                    pose.lift = 0.90;
                    pose.spread = 1.0;
                    pose.flap = 0.925;
                    pose.pitch = -0.045;
                    pose.tilt = -0.102;
                    pose.look = 0.43;
                    pose.gape = 1.05;
                    pose.tail = -0.12;
                }
                64 => {
                    pose.ground = false;
                    pose.lift = 1.0;
                    pose.spread = 1.0;
                    pose.flap = -0.67;
                    pose.pitch = 0.066;
                    pose.tilt = -0.15;
                    pose.look = 0.452;
                    pose.gape = 0.84;
                    pose.tail = 0.086;
                }
                65 => {
                    pose.ground = false;
                    pose.lift = 0.86;
                    pose.spread = 1.0;
                    pose.flap = 0.58;
                    pose.pitch = -0.055;
                    pose.tilt = -0.137;
                    pose.look = 0.49;
                    pose.blink = true;
                    pose.gape = 1.01;
                }
                66 => {
                    pose.bob = 1.48;
                    pose.pitch = 0.365;
                    pose.tilt = 0.36;
                    pose.look = 0.236;
                    pose.spread = 0.079;
                    pose.gape = 0.24;
                    pose.tail = 0.14;
                }
                _ => unreachable!("unknown gallery pose"),
            }
            return pose;
        }
        if id < 4 {
            pose.bob = f64::sin(f64::from(id) * PI / 2.0) * 1.3;
            pose.look += 0.05 * f64::from(id);
            pose.tilt = -0.03 * f64::from(id);
            pose.blink = id == 3;
            return pose;
        }
        pose.ground = false;
        pose.spread = 1.0;
        pose.lift = 1.0;
        pose.look = 0.31;
        if id < 16 {
            let f = id - 4;
            let sweep: [f64; 12] = [
                0.18, 0.49, 0.79, 0.99, 0.94, 0.60, 0.05, -0.54, -0.89, -0.67, -0.05, 0.59,
            ];
            pose.flap = sweep[f as usize];
            pose.spread = f64::min(1.0, 0.59 + 0.16 * f64::from(f));
            pose.pitch = 0.08 - 0.13 * f64::cos(f64::from(f) * PI / 6.0);
            pose.tilt = -pose.pitch * 0.5;
            pose.bob = 1.25 * f64::sin(f64::from(f - 1) * PI / 6.0);
            pose.tail = -pose.flap * 0.16;
            pose.gape = 0.4 + 0.55 * sat(pose.flap);
        } else if id <= 24 {
            let t = (id - 16) % 3;
            pose.flap = 0.25 + 0.09 * f64::from(t);
            pose.pitch = 0.085;
            if id >= 19 {
                pose.pitch = -0.12 - 0.115 * f64::from(t);
                pose.flap = 0.33 + 0.23 * f64::from(t);
                pose.tilt = 0.08;
                pose.gape = 0.55;
            }
            if id >= 22 {
                pose.pitch = 0.27 + 0.135 * f64::from(t);
                pose.flap = 0.35 + 0.16 * f64::from(t);
                pose.tilt = -0.17;
                pose.tail = 0.12;
            }
        } else if id <= 30 {
            let dir = if id < 28 { -1.0 } else { 1.0 };
            let t = f64::from((id - 25) % 3);
            pose.pitch = 0.20;
            pose.bank = dir * (0.69 - 0.21 * t);
            pose.roll = pose.bank * 0.25;
            pose.flap = 0.25;
            pose.yaw += dir * 0.15;
            pose.look -= dir * 0.13;
        } else if id <= 38 {
            pose.ground = true;
            let a = f64::from(id - 31) * PI / 4.0;
            pose.pitch = 0.19;
            pose.tilt = -0.12;
            pose.stride = f64::sin(a);
            pose.lift = f64::cos(a);
            pose.bob = 1.0 - 1.65 * f64::abs(pose.stride);
            pose.flap = 0.10 + 0.18 * f64::sin(2.0 * a);
            pose.spread = 0.2;
            pose.tail = 0.11 * f64::sin(2.0 * a);
        } else if id <= 41 {
            let t = id - 39;
            pose.pitch = -0.1 - 0.06 * f64::from(t);
            pose.flap = if t == 0 {
                0.55
            } else if t == 1 {
                0.97
            } else {
                -0.29
            };
            pose.lift = f64::from(t) * 0.5;
            pose.gape = 0.8;
        } else if id <= 44 {
            pose.ground = true;
            pose.lift = 0.0;
            let t = id - 42;
            pose.bob = if t == 1 { 3.0 } else { 1.0 };
            pose.pitch = if t == 1 { 0.13 } else { -0.05 };
            pose.spread = 1.0 - 0.36 * f64::from(t);
            pose.flap = 0.69 - 0.39 * f64::from(t);
            pose.blink = t == 1;
        } else if id <= 47 {
            pose.flap = if id == 45 {
                0.77
            } else if id == 46 {
                0.58
            } else {
                0.41
            };
            pose.pitch = 0.05;
            pose.gape = 0.37;
        } else if id <= 49 {
            pose.ground = true;
            pose.lift = 0.0;
            pose.spread = 0.35;
            pose.flap = 0.11;
            pose.yaw = if id == 48 { 0.74 } else { 0.92 };
            pose.look = 0.06;
            pose.bob = 1.5;
        } else if id <= 51 {
            pose.pitch = if id == 50 { 0.37 } else { 0.46 };
            pose.tilt = -0.26;
            pose.spread = 0.42;
            pose.flap = 0.18;
            pose.tail = 0.15;
            pose.look = 0.15;
            pose.gape = if id == 51 { 0.82 } else { 0.24 };
        } else if id <= 53 {
            pose.pitch = if id == 52 { -0.39 } else { -0.17 };
            pose.tilt = -0.14;
            pose.flap = if id == 52 { 0.37 } else { 0.66 };
            pose.bank = 0.37;
            pose.gape = 1.0;
            pose.blink = id == 52;
            pose.hit = true;
        } else {
            pose.pitch = f64::from(id - 54) * PI * 2.0 / 3.0 + 0.44;
            pose.spread = 0.34;
            pose.flap = 0.27;
            pose.blink = true;
            pose.gape = 0.95;
            pose.bob = -3.0;
            pose.hit = true;
        }

        pose
    }
}
#[derive(Debug)]
pub(super) struct Bird {
    pose: Pose,
    role: Role,
    frame: i32,
    pilot: bool,
    baby: bool,
    enemy: bool,
    boss: bool,
    white: V,
    gold: V,
    foot: V,
    plum: V,
    shade: V,
    light: V,
    scale: f64,
    skull: f64,
    nod: f64,
    breath: f64,
    tufts: f64,
    head: bool,
    // Body, costume and breast feathers share this local frame. The neck
    // and shoulder joints use its dimensions before rotation into flight.
    trunk: bool,
    length: f64,
    girth: f64,
    face_size: f64,
    neck: V,
}
impl Bird {
    pub(super) fn grounded(&self) -> bool {
        self.pose.ground
    }
    pub(super) fn new(role: Role, frame: i32) -> Self {
        // The horizontal fit is applied in model space. A folded wing
        // follows this fit, but the tip still reaches full span in flight.
        let (plum, shade, light, skull, length, girth, face_size, temperament) = match role {
            Pidgin => (0x959ec8, 0x303664, 0xf2f1ff, 24.06, 0.72, 0.69, 0.846, 1.0),
            Crumb => (0xd28948, 0x773539, 0xffc56b, 23.30, 0.69, 0.66, 0.836, 0.71),
            Pepper => (0xe2443d, 0x660f29, 0xff8a64, 21.50, 0.76, 0.74, 0.855, 1.12),
            Dusk => (0x7955ad, 0x342256, 0xe5a0de, 22.30, 0.76, 0.73, 0.850, 1.21),
            Watcher => (0x75769a, 0x41365f, 0xddd4fd, 21.00, 1.00, 1.00, 1.000, 0.58),
            CartKing => (0x90849f, 0x51405d, 0xd7d4e8, 21.70, 1.00, 1.00, 1.000, 0.69),
            Doorkeeper => (0x786997, 0x302047, 0xe5c5f2, 21.00, 1.00, 1.00, 1.000, 1.17),
            Captain => (0x625b79, 0x2e2747, 0xc0c2de, 21.00, 1.00, 1.00, 1.000, 0.83),
            Veteran => (0x88859e, 0x555275, 0xfff9ee, 21.70, 1.00, 1.00, 1.000, 0.56),
            Messenger => (0xf8f2ee, 0x9f94c1, 0xfffaf3, 26.00, 0.70, 0.67, 0.839, 1.30),
        };
        let pilot = role == Pidgin;
        let baby = role == Messenger;
        let enemy = matches!(role, Crumb | Pepper | Dusk);
        let boss = matches!(role, Watcher | CartKing | Doorkeeper | Captain | Veteran);
        let neck = v3(
            (if baby {
                5.8
            } else if pilot {
                6.34
            } else {
                8.6
            }) + if matches!(frame, 50 | 51) { 3.0 } else { 0.0 },
            if baby {
                -10.59
            } else if pilot {
                -13.57
            } else if enemy {
                -12.17
            } else {
                -12.2
            },
            0.0,
        );
        let mut bird = Self {
            pose: Pose::new(frame),
            role,
            frame,
            pilot,
            baby,
            enemy,
            boss,
            white: rgb(0xfff9ed),
            gold: rgb(0xffb321),
            foot: rgb(0xff7912),
            plum: rgb(plum),
            shade: rgb(shade),
            light: rgb(light),
            scale: if baby {
                0.842
            } else if boss {
                0.93
            } else {
                1.0
            },
            skull,
            nod: 0.0,
            breath: 0.0,
            tufts: 0.0,
            head: false,
            trunk: false,
            length,
            girth,
            face_size,
            neck,
        };
        if (54..=56).contains(&frame) {
            bird.scale *= 0.93;
        }
        if bird.pilot || bird.baby {
            let curiosity = if bird.baby { 1.22 } else { 1.0 };
            // A slight cock of the head towards the player. The neck stays in
            // body space while the face, bill and pupils pivot as one solid.
            bird.nod = curiosity
                * (if bird.pose.hit {
                    0.0
                } else if bird.pose.ground {
                    0.114
                } else {
                    0.046 - 0.084 * bird.pose.flap
                });
            bird.pose.look += if bird.frame >= 48 { 0.092 } else { 0.152 };
            if bird.frame < 4 {
                let turn: [f64; 4] = [0.0, 0.067, 0.136, 0.098];
                let rise: [f64; 4] = [-0.26, -1.13, -0.12, 0.92];
                bird.pose.look += turn[bird.frame as usize];
                bird.neck.y += rise[bird.frame as usize] * curiosity;
                bird.nod += if bird.frame == 2 {
                    0.09
                } else if bird.frame == 3 {
                    -0.065
                } else {
                    0.0
                };
                bird.pose.gape = if bird.frame == 1 {
                    0.176
                } else if bird.frame == 2 {
                    0.54
                } else if bird.frame == 3 {
                    0.28
                } else {
                    0.05
                };
            } else if (42..=44).contains(&bird.frame) {
                bird.neck.y += if bird.frame == 43 {
                    2.5
                } else if bird.frame == 44 {
                    0.70
                } else {
                    0.0
                };
                bird.pose.gape = if bird.frame == 42 { 0.29 } else { 0.04 };
            } else if (16..39).contains(&bird.frame) {
                bird.pose.gape =
                    0.17 + 0.19 * f64::abs(bird.pose.stride) + 0.14 * f64::abs(bird.pose.bank);
            } else if bird.frame < 16 {
                bird.pose.gape = 0.23 + 0.64 * sat(bird.pose.flap);
            }

            if bird.baby {
                bird.pose.look += 0.062;
            }
        } else {
            bird.pose.look += 0.085;
            if !bird.pose.hit {
                bird.pose.gape *= 0.78;
            }
        }
        // The cast shares an armature. Offset the hang of the head, amount of
        // breast lift, folded wing extension and rhythm of the crest by character.
        if bird.frame >= 57 {
            bird.pose.look += if bird.pilot {
                0.176
            } else if bird.baby {
                0.22
            } else if bird.enemy {
                0.136
            } else {
                0.105
            };
            if bird.frame == 57 {
                bird.nod = 0.125 * temperament;
            }
            if bird.frame == 58 {
                bird.nod = -0.105 * temperament;
                bird.neck.x -= 3.6;
                bird.neck.y += 3.24;
                bird.pose.pitch = 0.045;
            }
            if bird.frame == 59 {
                bird.nod = 0.119 * temperament;
                bird.neck.y -= 0.45;
            }
            if bird.frame == 60 {
                bird.nod = 0.37 * temperament;
                bird.neck.x -= 1.36;
                bird.neck.y += 0.4;
            }
            if bird.frame == 61 {
                bird.neck.x += 1.13;
                bird.neck.y += 1.8;
                bird.nod = -0.10;
            }
            if bird.frame == 62 {
                bird.nod = -0.124 * temperament;
                bird.neck.x -= 2.16;
            }
            if bird.frame == 63 || bird.frame == 64 || bird.frame == 65 {
                bird.nod = 0.126 * temperament;
            }
            if bird.frame == 66 {
                bird.neck.y += 5.25;
                bird.neck.x += 2.6;
                bird.nod = -0.1;
            }
        } else if !bird.pilot && !bird.baby {
            let manners_turn: [f64; 4] = [-0.035, 0.07, 0.167, 0.125];
            if bird.frame < 4 {
                bird.nod = temperament
                    * (if bird.frame == 3 {
                        -0.09
                    } else if bird.frame == 2 {
                        0.23
                    } else {
                        0.021
                    });
                bird.pose.look += manners_turn[bird.frame as usize] * temperament;
                bird.pose.gape = if bird.frame == 0 {
                    0.108
                } else if bird.frame == 1 {
                    0.207
                } else if bird.frame == 2 {
                    0.694
                } else {
                    0.12
                };
                bird.neck.y += if bird.frame == 1 {
                    -1.45 * temperament
                } else if bird.frame == 3 {
                    1.52
                } else {
                    0.0
                };
                bird.pose.flap += if bird.frame == 1 {
                    0.08 * temperament
                } else {
                    0.0
                };
            } else if !bird.pose.hit {
                bird.nod = (0.05 - 0.102 * bird.pose.flap) * temperament;
            }
        }

        if bird.frame == 0
            || bird.frame == 1
            || bird.frame == 2
            || bird.frame == 3
            || bird.frame == 57
            || bird.frame == 58
        {
            bird.pose.spread = 0.055;
            bird.pose.tail = if bird.frame == 1 {
                -0.073
            } else if bird.frame == 2 {
                0.041
            } else if bird.frame == 58 {
                0.131
            } else {
                0.0
            };
            bird.pose.bob = if bird.frame == 0 {
                0.0
            } else if bird.frame == 1 {
                -0.62
            } else if bird.frame == 3 {
                0.78
            } else {
                bird.pose.bob
            };
        }
        if (4..=15).contains(&bird.frame) {
            bird.pose.look += if bird.pilot { 0.07 } else { 0.042 };
            bird.pose.tilt -= 0.048 * sat(bird.pose.flap);
            bird.nod += 0.052 * temperament * f64::sin(f64::from(bird.frame - 4) * PI / 6.0);
        }
        if (39..=41).contains(&bird.frame) {
            if bird.frame == 39 {
                bird.pose.pitch = 0.053;
                bird.neck.y += 2.45;
                bird.neck.x -= 0.8;
                bird.pose.tilt = -0.15;
                bird.pose.gape = 0.13;
                bird.pose.spread = 0.685;
                bird.pose.flap = 0.402;
            }
            if bird.frame == 40 {
                bird.pose.pitch = -0.116;
                bird.neck.y -= 0.9;
                bird.pose.gape = 0.54;
            }
            if bird.frame == 41 {
                bird.pose.pitch = -0.095;
                bird.pose.tilt = 0.067;
                bird.pose.gape = 0.72;
            }
        }
        if (42..=44).contains(&bird.frame) {
            if bird.frame == 42 {
                bird.pose.gape = 0.366;
                bird.pose.tilt = -0.062;
            }
            if bird.frame == 43 {
                bird.neck.y += 1.1;
                bird.neck.x -= 1.2;
                bird.pose.gape = 0.145;
                bird.pose.tail = 0.111;
            }
            if bird.frame == 44 {
                bird.neck.y -= 1.55;
                bird.pose.gape = 0.315;
                bird.pose.look += 0.06;
            }
        }
        if bird.frame == 53 {
            bird.pose.look += 0.116;
            bird.pose.tilt = -0.03;
            bird.nod = -0.15;
        }
        if (54..=56).contains(&bird.frame) {
            bird.scale *= 0.96;
        }
        // Follow the shoulder with a smaller motion at the top of the head.
        if bird.pilot || bird.baby {
            bird.pose.look += 0.096;
            bird.nod *= 0.78;
            if bird.frame == 0 || bird.frame == 1 {
                bird.pose.gape = if bird.frame == 0 { 0.41 } else { 0.22 };
            }
            if bird.frame == 60 {
                bird.pose.gape = 0.5;
            }
            if bird.frame == 2 {
                bird.pose.gape = 0.92;
            }
            if bird.frame == 43 {
                bird.pose.gape = 0.29;
            }
        }
        if (4..16).contains(&bird.frame) {
            bird.pose.look += 0.054;
            bird.neck.y += 0.84 * bird.pose.flap;
            bird.neck.x += 0.55 * bird.pose.flap;
        }
        if bird.frame == 39 {
            bird.pose.bob += 1.13;
        }
        if bird.frame == 44 {
            bird.pose.gape = 0.38;
        }
        if bird.pilot || bird.baby {
            bird.pose.gape *= 0.93;
            if bird.frame == 59 {
                bird.pose.look += 0.102;
                bird.nod = if bird.pilot { -0.113 } else { 0.17 };
            }
            if bird.frame == 60 {
                bird.nod *= 0.91;
            }
        }
        if bird.role == Doorkeeper && bird.frame == 61 {
            bird.nod = 0.24;
            bird.pose.tilt += 0.25;
        }
        if bird.role == CartKing && bird.frame == 59 {
            bird.pose.tilt -= 0.103;
        }
        if bird.role == Pepper && bird.frame == 60 {
            bird.pose.look += 0.091;
        }
        if bird.role == Watcher && bird.frame == 60 {
            bird.pose.look += 0.117;
        }
        // Lift the head into a longer neck, preserving gaze and head tilt.
        if !bird.boss {
            bird.neck.x *= 0.85;
            bird.neck.y -= if bird.baby { 4.1 } else { 3.5 };
        }
        bird.breath = if bird.frame == 1 {
            0.048
        } else if bird.frame == 3 {
            -0.012
        } else if bird.frame == 58 {
            0.048
        } else if bird.frame == 61 {
            0.066
        } else if bird.frame == 43 {
            0.068
        } else if bird.frame == 40 {
            -0.027
        } else {
            0.0
        };
        bird.tufts = f64::clamp(
            bird.pose.flap * 0.9
                + bird.pose.stride * 0.67
                + (if bird.frame == 43 {
                    2.0
                } else if bird.frame == 44 {
                    -1.65
                } else if bird.frame == 58 {
                    1.2
                } else if bird.frame == 61 {
                    1.7
                } else {
                    0.0
                }),
            -2.0,
            2.0,
        );
        bird
    }
    fn axis(&self, mut v: V) -> V {
        if self.trunk {
            v = v * v3(self.length, 1.0, self.girth);
        }
        if self.head {
            v = v.roll(self.nod).yaw(self.pose.look).pitch(self.pose.tilt) * self.face_size;
        }
        v.roll(self.pose.roll)
            .pitch(self.pose.pitch)
            .yaw(self.pose.yaw)
            * self.scale
    }
    fn world(&self, mut q: V) -> V {
        if self.trunk {
            q = q * v3(self.length, 1.0, self.girth);
        }
        if self.head {
            q = q.roll(self.nod).yaw(self.pose.look).pitch(self.pose.tilt) * self.face_size
                + self.neck;
        }
        q.roll(self.pose.roll)
            .pitch(self.pose.pitch)
            .yaw(self.pose.yaw)
            * self.scale
            + v3(
                48.0,
                52.0 + self.pose.bob
                    + (1.0 - self.scale) * (if self.pose.ground { 26.0 } else { 6.0 })
                    + (if self.baby { 1.65 } else { 0.0 }),
                0.0,
            )
    }
    #[allow(clippy::too_many_arguments)]
    fn egg(
        &self,
        studio: &mut Studio,
        q: V,
        a: f64,
        b: f64,
        c: f64,
        color: V,
        mat: Finish,
        angle: f64,
        turn: f64,
    ) {
        studio.ellipsoid(
            self.world(q),
            self.axis((X * a).pitch(angle).yaw(turn)),
            self.axis((Y * b).pitch(angle).yaw(turn)),
            self.axis((Z * c).yaw(turn)),
            color,
            mat,
        );
    }
    fn ball(&self, studio: &mut Studio, q: V, rad: f64, color: V, mat: Finish) {
        self.egg(studio, q, rad, rad, rad, color, mat, 0.0, 0.0);
    }
    #[allow(clippy::too_many_arguments)]
    fn span(
        &self,
        studio: &mut Studio,
        a: V,
        b: V,
        wide: f64,
        deep: f64,
        color: V,
        mat: Finish,
        pole: V,
    ) {
        let d = b - a;
        let u = d.unit();
        let mut v = u.cross(pole);
        if v.norm() < 0.02 {
            v = u.cross(X);
        }
        v = v.unit();
        let w = u.cross(v);
        studio.ellipsoid(
            self.world((a + b) * 0.5),
            self.axis(d * 0.5),
            self.axis(v * wide),
            self.axis(w * deep),
            color,
            mat,
        );
    }
    // A quadratic sweep of overlapping sections for eyelids, ribbons and piping.
    #[allow(clippy::too_many_arguments)]
    fn arc(
        &self,
        studio: &mut Studio,
        a: V,
        b: V,
        c: V,
        ra: f64,
        rb: f64,
        color: V,
        mat: Finish,
        n: i32,
    ) {
        for i in 0..=n {
            let t = f64::from(i) / f64::from(n);
            self.ball(
                studio,
                mix(mix(a, b, t), mix(b, c, t), t),
                ra + (rb - ra) * t,
                color,
                mat,
            );
        }
    }
    fn pilot_action(&self) -> painting::Action {
        let pose = &self.pose;
        painting::Action {
            frame: self.frame,
            grounded: pose.ground,
            flap: pose.flap,
            spread: pose.spread,
            bank: pose.bank,
            bob: pose.bob,
            stride: pose.stride,
            lift: pose.lift,
            pitch: pose.pitch,
            tilt: pose.tilt,
            tail: pose.tail,
            nod: self.nod,
            blink: if pose.blink { 1. } else { 0. },
            wave: if self.frame == 59 { 1. } else { 0. },
            bow: if self.frame == 66 { 0.15 } else { 0. },
        }
    }
    /// The bird as the toy rig models it.
    fn modelled(&mut self, studio: &mut Studio, scale: usize) -> Vec<u8> {
        self.feet(studio);
        self.tail(studio);
        self.trunk = !self.boss;
        studio.fitted = self.trunk;
        self.body(studio);
        self.trunk = false;
        studio.fitted = false;
        self.wing(studio, -1.0);
        self.wing(studio, 1.0);
        self.face(studio);
        studio.paint(self.grounded(), scale)
    }
}

/// The poses that were authored one by one.
const AUTHORED: i32 = 67;
/// The drawings that lie between two authored poses: the pose it sets out
/// from, the one it arrives at, and how far along it is. A gesture passes
/// through them on its way in and on its way out, and a bird between two
/// strokes of its wings rides through them as its climb turns into its fall.
/// On a sheet they follow the authored poses, in this order.
pub(super) const PASSING: [(i32, i32, f64); 16] = [
    // A wave of the near wing goes up in two steps,
    (0, 59, 0.34),
    (0, 59, 0.72),
    // a peck and a crouch go down in one.
    (0, 66, 0.5),
    (0, 61, 0.5),
    // From its steepest climb to its steepest fall a bird is drawn in seven
    // poses, and goes from each to the next in two steps.
    (21, 20, 1. / 3.),
    (21, 20, 2. / 3.),
    (20, 19, 1. / 3.),
    (20, 19, 2. / 3.),
    (19, 17, 1. / 3.),
    (19, 17, 2. / 3.),
    (17, 22, 1. / 3.),
    (17, 22, 2. / 3.),
    (22, 23, 1. / 3.),
    (22, 23, 2. / 3.),
    (23, 24, 1. / 3.),
    (23, 24, 2. / 3.),
];
/// Every drawing a bird has in flight.
pub(super) const DRAWINGS: i32 = AUTHORED + PASSING.len() as i32;

/// What Pidgin does in a drawing, and every other bird after it.
pub(super) fn action(drawing: i32) -> painting::Action {
    let authored = |pose| Bird::new(Pidgin, pose).pilot_action();
    if drawing < AUTHORED {
        return authored(drawing);
    }
    let (from, to, along) = PASSING[(drawing - AUTHORED) as usize];
    authored(from).toward(&authored(to), along)
}

/// One drawing of a bird, in a square `96 * scale` pixels on a side.
pub(super) fn cell(role: Role, drawing: i32, studio: &mut Studio, scale: usize) -> Vec<u8> {
    if painting::painted(role) {
        // Every bird flies Pidgin's strokes, each from its own plate.
        return action(drawing).draw(role, 96 * scale, studio.samples() / scale);
    }
    Bird::new(role, drawing).modelled(studio, scale)
}
