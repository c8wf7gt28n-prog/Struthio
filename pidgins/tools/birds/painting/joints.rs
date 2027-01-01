//! Use one rigid transform from the crown to the hem, and hinge the wings
//! at the armholes. All dimensions are in the original painting's pixels.
use super::*;
const CHEST: V = v3(super::CHEST[0], super::CHEST[1], 0.);
const LEFT: V = v3(380., 354., 0.);
const RIGHT: V = v3(612., 436., 0.);
const FAR_HIP: V = v3(293., 569., 0.);
const NEAR_HIP: V = v3(251., 515., 0.);
// Tailor each wing in its local frame. The painting shows the underside
// of the far fan and the top of the near one at very different scales.
const NEAR_FIT: f64 = 0.76;
const FAR_FIT: f64 = 0.68;
const RUMP: V = v3(259., 459., 0.);
/// How far down a cell of 96 the toes of a standing bird rest.
const TOE_LINE: f64 = 87.;
/// Units of a cell to a pixel of the painting, for a bird on its feet.
const STANDING: f64 = 0.1265;
/// The turn that stands a foot of the painting, which trails in flight, on
/// the ground.
const STANCE: f64 = -1.819;
pub(super) struct Skeleton<'a> {
    action: &'a Action,
    origin: V,
    /// Where the chest rests in the cell while the stroke heaves it about.
    seat: V,
    scale: f64,
    angle: f64,
    contact: [V; 2],
    stroke: f64,
    lag: f64,
    bind: bool,
}

impl<'a> Skeleton<'a> {
    pub(super) fn new(p: &'a Action) -> Self {
        let bind = p.frame == 63 || p.frame == 7 && p.flap >= 0.984;
        let cycle = (4..=15).contains(&p.frame);
        let lag = if p.frame == 7 {
            p.stride
        } else if cycle {
            ((p.frame - 7) as f64 * PI / 6.).sin()
        } else {
            0.
        };
        let stroke = if bind {
            0.
        } else {
            sat((0.99 - p.flap) / 1.89)
        };
        let (angle, origin, seat, scale) = if p.grounded {
            let tilt = -0.596 + 0.46 * p.pitch + 0.18 * p.tilt + 0.24 * p.nod + p.bow;
            let chest = v3(
                48. + 1.1 * p.stride,
                51.24 + 0.28 * p.bob + 11. * (tilt + 0.58).max(0.),
                0.,
            );
            (tilt, chest, chest, STANDING)
        } else if (54..=56).contains(&p.frame) {
            (p.pitch, v3(48., 48., 0.), v3(48., 48., 0.), 0.078)
        } else {
            // Both the cycle and its continuous preview have zero pitch and
            // heave at the crest. The angular velocity is continuous there.
            let tilt = if bind {
                0.
            } else if cycle {
                0.029 * lag - 0.017 * stroke
            } else {
                0.52 * p.pitch + 0.11 * p.bank
            };
            let heave = if bind {
                0.
            } else if cycle {
                -1.15 * lag - 0.12 * stroke
            } else {
                p.bob * 0.74
            };
            (tilt, v3(44., 49.1 + heave, 0.), v3(44., 49.1, 0.), 0.085)
        };
        let mut rig = Self {
            action: p,
            origin,
            seat,
            scale,
            angle,
            contact: [V::default(); 2],
            stroke,
            lag,
            bind,
        };
        if p.grounded {
            for (i, (part, hip, s)) in [(LeftFoot, NEAR_HIP, 1.), (RightFoot, FAR_HIP, -1.)]
                .into_iter()
                .enumerate()
            {
                let ankle = rig.project(hip);
                let ext = part
                    .outline()
                    .iter()
                    .map(|&(x, y)| rig.toe(v3(x.into(), y.into(), 0.) - hip).y)
                    .fold(0., f64::max);
                let lift = if (31..=38).contains(&p.frame) {
                    (p.lift * s).max(0.) * 3.7
                } else {
                    0.
                };
                rig.contact[i] = v3(
                    ankle.x + 2.92 + s * 0.35 + s * p.stride * 4.4,
                    TOE_LINE - ext - lift,
                    0.,
                );
            }
        }
        rig
    }
    /// How the pose carries the body: its turn from the attitude of the
    /// illustration, where the chest rests in the cell, the scale of the
    /// painting there, and how far down from its rest the chest is.
    pub(super) fn carriage(&self) -> [f64; 5] {
        let heave = self.origin.y - self.seat.y;
        debug_assert!(self.origin.x == self.seat.x);
        [self.angle, self.seat.x, self.seat.y, self.scale, heave]
    }
    /// The pose as the game's own skeleton takes it, which moves the parts
    /// of the painting itself: every length in the cover's pixels, and a
    /// choice this skeleton makes by the number of a drawing told outright.
    /// A bird in the air is drawn smaller in its cell than one on its feet,
    /// to fit a spread wing in. The game shows every drawing as large as a
    /// standing bird, grown about the middle of its cell, and `zoom` says
    /// by how much. The chest is told as it lies then, from the middle of
    /// a standing bird's toe line.
    pub(super) fn figure(&self) -> Vec<(&'static str, f64)> {
        let a = self.action;
        let middle = v3(48., 48., 0.);
        let chest = (self.origin - middle) * (1. / self.scale)
            + (middle - v3(48., TOE_LINE, 0.)) * (1. / STANDING);
        let on = |told: bool| if told { 1. } else { 0. };
        let perched = |told: f64, aloft: f64| if a.grounded { told } else { aloft };
        let landing = (42..=44).contains(&a.frame);
        let running = (31..=38).contains(&a.frame);
        vec![
            ("zoom", STANDING / self.scale),
            ("air", on(!a.grounded)),
            ("turn", self.angle),
            ("x", chest.x),
            ("y", chest.y),
            // The wings of a bird in the air. Folded at its sides on a
            // perch, they are as far down as a stroke takes them.
            ("stroke", perched(1., self.stroke)),
            ("lag", perched(0., self.lag)),
            ("spread", perched(0., a.spread)),
            ("bank", perched(0., a.bank)),
            // Bound to the painting, a bird trails its feet as painted.
            ("tuck", perched(0., if self.bind { 1. } else { a.lift })),
            // The wings of a bird on its feet. One that comes down to its
            // feet has them open.
            ("fold", perched(a.flap, -0.05)),
            ("open", perched(on(landing) * 0.52 * a.spread, 0.52)),
            ("wave", perched(on(a.frame == 59) * a.wave, 0.)),
            ("far", perched(on(matches!(a.frame, 42 | 43)), 1.)),
            ("tail", perched(a.tail, 0.)),
            ("stride", perched(a.stride, 0.)),
            ("step", perched(on(running) * a.lift, 0.)),
            ("blink", a.blink),
        ]
    }
    /// How far below its hip each foot reaches when it stands, the near
    /// one first, in the cover's pixels.
    pub(super) fn toes() -> [f64; 2] {
        [(LeftFoot, NEAR_HIP), (RightFoot, FAR_HIP)].map(|(part, hip)| {
            part.outline()
                .iter()
                .map(|&(x, y)| (v3(x.into(), y.into(), 0.) - hip).pitch(STANCE).y)
                .fold(0., f64::max)
        })
    }
    /// Where the pose carries a point of a part, from the chest, in the
    /// cover's pixels.
    pub(super) fn carried(&self, part: Part, p: V) -> V {
        (self.deform(part, p).0 - self.origin) * (1. / self.scale)
    }
    fn project(&self, p: V) -> V {
        self.origin + (p - CHEST).pitch(self.angle) * self.scale
    }
    fn toe(&self, leg: V) -> V {
        leg.pitch(STANCE) * self.scale
    }
    fn wing_fit(&self, near: bool) -> f64 {
        if near {
            NEAR_FIT
        } else {
            FAR_FIT
        }
    }
    // Motion reference: Shen et al., Biomimetics 9 (2024) 555, §3.
    // The sizes and bend amplitudes below are authored for this character.
    fn recovery(&self) -> f64 {
        // The hand folds on the way up. Peak flex follows the middle
        // of recovery and eases to zero at both ends of the stroke.
        let r = (-self.lag).max(0.);
        r * r * (1. + 0.41 * (1. - 2. * self.stroke))
    }
    fn wing(&self, p: V, near: bool) -> (V, f64) {
        let a = self.action;
        let pivot = if near { LEFT } else { RIGHT };
        let side = if near { -1. } else { 1. };
        let rel = p - pivot;
        let beat = sat(self.stroke + side * a.bank * 0.175);
        let mut offset = V::default();
        let mut axis = 0.;
        let (tilt, yaw, roll) = if a.grounded {
            let open = if a.frame == 59 && near {
                a.wave
            } else if (42..=44).contains(&a.frame) {
                0.52 * a.spread
            } else {
                0.
            };
            if near {
                let rest = -0.942 - 0.052 * a.flap;
                axis = -0.33 * (1. - open);
                let reach = if a.frame == 59 {
                    0.60 + 0.54 * (a.flap - 0.7)
                } else {
                    -0.13
                };
                (rest + (reach - rest) * open, -1.00 + 0.255 * open, 0.035)
            } else {
                offset = v3(-90., -68., 0.);
                (0.78 - 1.1 * open, 1.09 - 0.44 * open, -0.16)
            }
        } else {
            let folded = 1. - smooth((a.spread - 0.14) / 0.43);
            if near {
                (
                    -0.96 * beat - 0.40 * folded,
                    0.27 * beat + 0.57 * folded,
                    0.08 * beat,
                )
            } else {
                offset = v3(-76. * beat, -82. * beat, 0.);
                (
                    1.36 * beat + 0.44 * folded,
                    -0.606 * (beat * PI * 0.835).sin()
                        - 0.57 * folded
                        - 0.91 * self.angle.clamp(0., 0.35),
                    0.085 * beat,
                )
            }
        };
        // The flight feathers trail the wrist. Only the hand can flex,
        // so the inner coverts pivot together without twisting the sleeve.
        let wrist = if near {
            v3(-196., -10., 0.)
        } else {
            v3(183., -92., 0.)
        };
        let local = rel - wrist;
        let outer = smooth((side * local.x + 27.) / 73.);
        let lag = side * (-0.085 * self.lag + 0.033 * beat) * outer;
        let flex = self.recovery();
        let hand = wrist
            + local
                .pitch(lag + side * 0.125 * flex * outer)
                .yaw(-side * 0.52 * flex * outer);
        let yaw = yaw - side * 0.145 * flex;
        let limb = if near && a.grounded {
            hand.pitch(axis).yaw(yaw).pitch(tilt).roll(roll)
        } else {
            hand.pitch(tilt).yaw(yaw).roll(roll)
        } * self.wing_fit(near)
            + offset;
        let anchor = self.project(pivot);
        let bank = if a.grounded { 0. } else { self.angle };
        let point = anchor + limb.pitch(bank) * self.scale;
        (point, 1. - 0.065 * beat * outer)
    }
    pub(super) fn deform(&self, part: Part, p: V) -> (V, f64) {
        let a = self.action;
        if self.bind {
            let q = match part {
                Wing => LEFT + (p - LEFT) * self.wing_fit(true),
                DistantWing => RIGHT + (p - RIGHT) * self.wing_fit(false),
                _ => p,
            };
            return (self.project(q), 1.);
        }
        let out = match part {
            Wing | DistantWing => return self.wing(p, part == Wing),
            Body => self.project(p),
            Tail => {
                let tip = if a.grounded {
                    0.38 + 0.3 * a.tail
                } else {
                    0.12 * self.stroke + 0.09 * self.lag
                };
                self.project(RUMP + (p - RUMP).pitch(tip))
            }
            LeftFoot | RightFoot => {
                let near = part == LeftFoot;
                let hip = if near { NEAR_HIP } else { FAR_HIP };
                let d = p - hip;
                if a.grounded {
                    self.contact[usize::from(!near)] + self.toe(d)
                } else {
                    let s = if near { 1. } else { -1. };
                    self.project(
                        hip + d.pitch(
                            0.18 * (1. - a.lift) + 0.074 * s * self.stroke + 0.07 * self.lag,
                        ),
                    )
                }
            }
        };
        (out, 1.)
    }
}

#[test]
fn pose_changes_preserve_anatomy() {
    // Check in 3D before projection. Apparent span may decrease when the
    // wing banks away from us, but the humerus must retain its length.
    for id in 0..crate::rig::DRAWINGS {
        let action = crate::rig::action(id);
        let rig = Skeleton::new(&action);
        for (part, points) in [
            (
                Body,
                [
                    v3(583., 219., 0.),
                    v3(685., 265., 0.),
                    v3(622., 338., 0.),
                    v3(511., 521., 0.),
                ],
            ),
            (
                Wing,
                [
                    LEFT,
                    LEFT - X * 64.,
                    LEFT - Y * 29.,
                    LEFT - X * 129. + Y * 15.,
                ],
            ),
            (
                DistantWing,
                [
                    RIGHT,
                    RIGHT + X * 49.,
                    RIGHT + Y * 37.,
                    RIGHT + X * 114. - Y * 53.,
                ],
            ),
        ] {
            for a in points {
                for b in points {
                    let delta = rig.deform(part, a).0 - rig.deform(part, b).0;
                    let fit = match part {
                        Wing => NEAR_FIT,
                        DistantWing => FAR_FIT,
                        _ => 1.,
                    };
                    let error = (delta.norm() / rig.scale - (a - b).norm() * fit).abs();
                    assert!(error < 1e-8, "pose {id} changed a rigid span by {error}");
                }
            }
        }
    }
}

#[test]
fn wing_landmarks_keep_their_length_as_the_hand_folds() {
    // Follow shoulder, elbow, wrist and wingtip on both sides in 3D.
    // Check the projected span separately so foreshortening stays visible.
    let mut widths = [0.; 24];
    for (i, width) in widths.iter_mut().enumerate() {
        let phase = 2. * PI * i as f64 / 24.;
        let mut a = crate::rig::action(7);
        a.flap = 0.051 + 0.949 * phase.cos();
        a.stride = phase.sin();
        let rig = Skeleton::new(&a);
        for (part, root, wrist, tip, fit, sign) in [
            (
                Wing,
                LEFT,
                v3(184., 344., 0.),
                v3(54., 200., 0.),
                NEAR_FIT,
                -1.,
            ),
            (
                DistantWing,
                RIGHT,
                v3(795., 344., 0.),
                v3(979., 63., 0.),
                FAR_FIT,
                1.,
            ),
        ] {
            let pose = |p| rig.deform(part, p).0;
            let elbow = mix(root, wrist, 0.5);
            for [a, b] in [[root, elbow], [elbow, wrist], [wrist, tip]] {
                let measured = (pose(a) - pose(b)).norm() / rig.scale;
                assert!(
                    (measured - (a - b).norm() * fit).abs() < 1e-7,
                    "changed joint length on frame {i}"
                );
            }
            *width += sign * pose(tip).x;
        }
    }
    assert!(
        widths[18] < widths[6] * 0.94,
        "wing tips should fold in on the return"
    );
}
