//! Who wears what. Every bird is Pidgin's painting. This lists what each
//! one changes: the colour of its feathers, of the shimmer at its neck and
//! of its vest, a crest, a head of its own, and how its lids rest.
use super::*;
use colour::{Curve, Hues};
use crest::{Spare, Tuft};
use expression::Lids;
use heads::Head;

pub(super) struct Casting {
    feathers: Option<Curve>,
    shimmer: Option<Hues>,
    vest: Option<Hues>,
    crest: &'static [Tuft],
    head: Option<Head>,
    /// None for a boss: it looks out of its portrait's eyes, which do not blink.
    lids: Option<Lids>,
}

/// A rival's feathers: Pidgin's greys through three curves, keeping a hint
/// of the lavender and cream his own feathers have.
const fn plumage(gain: [f64; 3], bend: [f64; 3]) -> Option<Curve> {
    Some(Curve {
        gain,
        bend,
        hint: 0.12,
    })
}

const fn tuft(spare: Spare, base: (f64, f64), turn: f64, scale: f64) -> Tuft {
    Tuft {
        spare,
        base,
        turn,
        scale,
        wide: 1.,
        flip: false,
        shade: 1.,
    }
}

/// Crumb's curl, like a quail's: the loose feather, leaning over the bill.
const CURL: [Tuft; 1] = [Tuft {
    wide: 1.9,
    shade: 0.8,
    ..tuft(Spare::Plume, (628., 168.), -62., 0.86)
}];
/// Pepper's crest: the tail's fan, swept back from the crown.
const CREST: [Tuft; 1] = [tuft(Spare::Fan, (620., 158.), -112., 0.85)];
/// Dusk's two tufts, one over each brow.
const EARS: [Tuft; 2] = [
    tuft(Spare::Fan, (590., 172.), -128., 0.50),
    Tuft {
        flip: true,
        ..tuft(Spare::Fan, (668., 160.), -64., 0.46)
    },
];

/// A boss: its portrait's head, feathers toward the grey of that head, and
/// a vest in the colour of its portrait's sunburst.
const fn boss(
    sitter: usize,
    from: (f64, f64),
    onto: (f64, f64),
    scale: f64,
    turn: f64,
    grey: [f64; 3],
    vest: Hues,
) -> Casting {
    Casting {
        feathers: Some(Curve::tone(grey)),
        shimmer: None,
        vest: Some(vest),
        crest: &[],
        head: Some(Head {
            sitter,
            from,
            onto,
            scale,
            turn,
        }),
        lids: None,
    }
}

pub(super) const fn of(role: Role) -> Casting {
    match role {
        Pidgin => Casting {
            feathers: None,
            shimmer: None,
            vest: None,
            crest: &[],
            head: None,
            lids: Some(Lids::OPEN),
        },
        // Tan with a cream chest, a green vest and a curl.
        Crumb => Casting {
            feathers: plumage([1., 0.97, 0.93], [0.62, 1., 1.75]),
            shimmer: Some(Hues {
                hue: 32.,
                spread: 0.08,
                richer: 0.62,
                brighter: 1.12,
            }),
            vest: Some(Hues::dyed(128., 0.85, 0.72)),
            crest: &CURL,
            head: None,
            lids: Some(Lids::OPEN),
        },
        // Red with a chest of embers, a charcoal vest, a crest and a frown.
        Pepper => Casting {
            feathers: plumage([1., 0.80, 0.76], [0.44, 2., 2.3]),
            shimmer: Some(Hues {
                hue: 22.,
                spread: 0.14,
                richer: 1.3,
                brighter: 1.1,
            }),
            vest: Some(Hues::dyed(250., 0.22, 0.34)),
            crest: &CREST,
            head: None,
            lids: Some(Lids {
                rest: 0.16,
                frown: 0.34,
            }),
        },
        // Violet with a moonlit chest, a midnight vest, two tufts and heavy lids.
        Dusk => Casting {
            feathers: plumage([0.86, 0.70, 1.], [1.35, 1.75, 0.92]),
            shimmer: Some(Hues {
                hue: 196.,
                spread: 0.22,
                richer: 0.9,
                brighter: 1.,
            }),
            vest: Some(Hues::dyed(236., 0.75, 0.30)),
            crest: &EARS,
            head: None,
            lids: Some(Lids {
                rest: 0.34,
                frown: 0.,
            }),
        },
        Watcher => boss(
            0,
            (212., 172.),
            (626., 240.),
            1.02,
            12.,
            [0.907, 0.994, 1.14],
            Hues::dyed(232., 0.92, 0.42),
        ),
        CartKing => boss(
            1,
            (214., 146.),
            (628., 246.),
            1.08,
            20.,
            [0.902, 0.929, 1.006],
            Hues::dyed(22., 1., 1.22),
        ),
        Doorkeeper => boss(
            2,
            (228., 152.),
            (626., 240.),
            1.06,
            9.,
            [0.701, 0.75, 0.86],
            Hues::dyed(174., 1., 0.92),
        ),
        Captain => boss(
            3,
            (226., 176.),
            (626., 244.),
            1.04,
            7.,
            [0.655, 0.655, 0.738],
            Hues::dyed(352., 1., 1.),
        ),
        Veteran => boss(
            4,
            (226., 150.),
            (626., 244.),
            1.04,
            20.,
            [1.155, 1.19, 1.209],
            Hues::dyed(278., 0.9, 0.9),
        ),
        // White with a pearl chest and a pink vest.
        Messenger => Casting {
            feathers: plumage([1., 1., 1.], [0.42, 0.44, 0.42]),
            shimmer: Some(Hues {
                hue: 300.,
                spread: 0.5,
                richer: 0.42,
                brighter: 1.18,
            }),
            vest: Some(Hues::dyed(338., 0.62, 1.12)),
            crest: &[],
            head: None,
            lids: Some(Lids::OPEN),
        },
    }
}

impl Casting {
    /// The colour a feather of the cover's colour `c` has on this bird.
    fn feather(&self, c: V, how_much: f64) -> V {
        match &self.feathers {
            Some(curve) => mix(c, curve.worn(c), how_much),
            None => c,
        }
    }
    /// The cover in this bird's colours.
    fn dressed(&self, cover: &Cover) -> Vec<u8> {
        if self.feathers.is_none() && self.shimmer.is_none() && self.vest.is_none() {
            return cover.texels.clone();
        }
        let marks = &cover.marks;
        let mut paint = Vec::with_capacity(cover.texels.len());
        for i in 0..WIDTH * HEIGHT {
            let mut c = texel(&cover.texels, i);
            if let Some(vest) = &self.vest {
                c = mix(c, vest.worn(c), marks.cloth[i].into());
            }
            if let Some(shimmer) = &self.shimmer {
                c = mix(c, shimmer.worn(c), marks.shimmer[i].into());
            }
            c = self.feather(c, marks.feather[i].into());
            paint.extend([c.x, c.y, c.z].map(|channel| channel.round().clamp(0., 255.) as u8));
        }
        paint
    }
    /// The bird's plate: the dressed cover for its limbs, and for its body
    /// the same with its crest and its head.
    pub(super) fn plate(&self) -> Plate {
        let cover = Cover::get();
        let limbs = self.dressed(cover);
        let mut body = limbs.clone();
        let mut coverage = cover.coverage.clone();
        let mut extent = cover.extent;
        let matte = &mut coverage[Body as usize];
        for tuft in self.crest {
            // A spare feather stands clear of neck, cloth and eyes.
            tuft.plant(cover, &mut body, matte, |c| {
                self.feather(c, colour::feathery(c, 1.))
            });
        }
        if let Some(head) = &self.head {
            head.set(&mut body, matte);
        }
        if !self.crest.is_empty() || self.head.is_some() {
            let inked = (0..WIDTH * HEIGHT)
                .filter(|&i| matte[i] > 0)
                .map(|i| ((i % WIDTH) as i32, (i / WIDTH) as i32));
            extent[Body as usize] = around(inked);
        }
        Plate {
            // A crest stands on the forehead, where the throat's feathers
            // come from, so they are taken from under it.
            throat: self.lids.map(|_| bill::Throat::of(&limbs)),
            body,
            limbs,
            coverage,
            extent,
            lids: self.lids,
            feathers: self.feathers,
        }
    }
}

#[test]
fn pidgin_wears_the_cover_as_it_was_painted() {
    let cover = Cover::get();
    let plate = of(Pidgin).plate();
    assert!(plate.body == cover.texels && plate.limbs == cover.texels);
    assert!(plate.coverage == cover.coverage && plate.extent == cover.extent);
}

#[test]
fn each_bird_has_its_own_feathers_and_vest() {
    let cover = Cover::get();
    let wing = 300 * WIDTH + 200;
    let panel = 440 * WIDTH + 400;
    let trim = 451 * WIDTH + 631;
    let seen: Vec<(V, V)> = CAST
        .into_iter()
        .map(|role| {
            let plate = of(role).plate();
            // Gold trim is nobody's to change.
            assert!(
                (texel(&plate.limbs, trim) - texel(&cover.texels, trim)).norm() < 3.,
                "{role:?} wears other trim"
            );
            (texel(&plate.limbs, wing), texel(&plate.limbs, panel))
        })
        .collect();
    let boss = |index: usize| matches!(index, 4..=8);
    for (a, one) in seen.iter().enumerate() {
        for (b, other) in seen.iter().enumerate().skip(a + 1) {
            assert!(
                (one.1 - other.1).norm() > 24.,
                "{:?} and {:?} share a vest",
                CAST[a],
                CAST[b]
            );
            // The bosses are pigeons, grey like Pidgin. The rest are told by their feathers.
            if !(boss(a) || a == 0) || !(boss(b) || b == 0) {
                assert!(
                    (one.0 - other.0).norm() > 24.,
                    "{:?} and {:?} share feathers",
                    CAST[a],
                    CAST[b]
                );
            }
        }
    }
}

#[test]
fn a_bird_keeps_its_limbs_clear_of_its_head() {
    // A boss's whiskers reach over the far wing. They are the body's to
    // show. The wing reads its own layer and flaps clear of them.
    let cover = Cover::get();
    for role in CAST {
        let plate = of(role).plate();
        let bare = Casting {
            crest: &[],
            head: None,
            ..of(role)
        }
        .plate();
        assert!(plate.limbs == bare.limbs, "{role:?}");
        for part in [DistantWing, Tail, RightFoot, LeftFoot, Wing] {
            assert!(plate.coverage[part as usize] == cover.coverage[part as usize]);
        }
    }
}
