//! The bill of the cover, and how a bird shuts it. The artist painted it
//! wide open in a laugh. The lower bill is a lid, hinged on the line of the
//! mouth from its near corner to the hook of the upper bill. As it shuts,
//! each column of the mouth at right angles to that line grows shorter: the
//! rim rides up under the upper bill, the tongue goes in behind it, and the
//! feathers that the open mouth hid come into view. Nobody painted those, so
//! they are a piece of the forehead, let in without a seam.
use super::*;

/// The near corner of the mouth, and the hook of the upper bill.
const CORNER: V = v3(594., 259., 0.);
const HOOK: V = v3(662., 296., 0.);
/// The outside of the lower bill's rim, from the near corner of the mouth
/// round the chin and up to the hook.
const RIM: [(f64, f64); 19] = [
    (589., 257.5),
    (588.5, 266.),
    (590.5, 276.),
    (592.5, 290.),
    (594.5, 304.),
    (596.5, 316.),
    (598.5, 326.5),
    (601.5, 336.),
    (607., 341.5),
    (614., 344.),
    (620., 344.5),
    (627., 343.5),
    (632.5, 339.5),
    (637.5, 333.),
    (642.5, 326.),
    (649.5, 318.),
    (656.5, 310.),
    (662.5, 303.),
    (667., 297.5),
];
/// The underside of the upper bill, from the near corner to the hook.
const PALATE: [(f64, f64); 14] = [
    (592., 258.5),
    (596., 260.5),
    (603., 263.),
    (611., 266.),
    (618., 268.5),
    (626., 271.),
    (633., 273.),
    (640., 275.5),
    (645., 278.),
    (650., 281.),
    (653., 284.),
    (657., 289.5),
    (660., 294.),
    (662., 295.5),
];

/// How thick the shut lower bill shows under the upper one.
const THICK: f64 = 7.5;
/// The dark line left between the two.
const LINE: f64 = 1.5;
/// How much of the bottom of a column of the mouth is rim.
const RIM_DEEP: f64 = 13.;
/// How far along the mouth the shut lower bill ends, short of the hook.
const END: f64 = 70.;
/// How much shorter the inside of the mouth looks when the lid has tipped
/// all the way up.
const TIPPED: f64 = 0.35;
/// How far past the rim its shadow reaches on the feathers.
const SHADOW: f64 = 5.;
/// The middle of the open mouth, and of the feathers let in behind it: the
/// forehead's, between the eyes.
const THROAT: V = v3(625., 300., 0.);
const FOREHEAD: V = v3(667., 192., 0.);
/// The forehead is the smaller of the two, so its feathers go in this much
/// larger.
const LARGER: f64 = 1.25;

/// The line of the mouth: a step along it, and a step down from it.
fn axes() -> (V, V) {
    let along = (HOOK - CORNER).unit();
    (along, v3(-along.y, along.x, 0.))
}

/// The open mouth, measured from its own line: how far along from the near
/// corner, and how far below.
struct Mouth {
    rim: Vec<(f64, f64)>,
    palate: Vec<(f64, f64)>,
}

impl Mouth {
    fn get() -> &'static Self {
        static MOUTH: OnceLock<Mouth> = OnceLock::new();
        MOUTH.get_or_init(|| {
            let measured = |edge: &[(f64, f64)]| -> Vec<(f64, f64)> {
                edge.iter().map(|&(x, y)| beside(v3(x, y, 0.))).collect()
            };
            let rim = measured(&RIM);
            // The roof runs the whole length of the floor.
            let mut palate = vec![rim[0]];
            palate.extend(measured(&PALATE));
            palate.push(rim[rim.len() - 1]);
            Self { rim, palate }
        })
    }
    /// The columns the mouth has: from the near corner's to the hook's.
    fn span(&self) -> (f64, f64) {
        (self.rim[0].0, self.rim[self.rim.len() - 1].0)
    }
    /// The roof and the floor of the open mouth in one column.
    fn column(&self, along: f64) -> (f64, f64) {
        (level(&self.palate, along), level(&self.rim, along))
    }
}

/// How far below the line of the mouth an edge runs in one column.
fn level(edge: &[(f64, f64)], along: f64) -> f64 {
    let i = edge
        .partition_point(|point| point.0 <= along)
        .clamp(1, edge.len() - 1);
    let (a, b) = (edge[i - 1], edge[i]);
    a.1 + (b.1 - a.1) * sat((along - a.0) / (b.0 - a.0))
}

/// A point of the cover, measured from the line of the mouth.
fn beside(p: V) -> (f64, f64) {
    let (along, down) = axes();
    ((p - CORNER).dot(along), (p - CORNER).dot(down))
}

/// How far a point of the cover lies from the outside of the rim.
fn off_the_rim(p: V) -> f64 {
    let corner = |&(x, y): &(f64, f64)| v3(x, y, 0.);
    RIM.windows(2)
        .map(|side| {
            let (a, b) = (corner(&side[0]), corner(&side[1]));
            let along = sat((p - a).dot(b - a) / (b - a).dot(b - a));
            (p - mix(a, b, along)).norm()
        })
        .fold(f64::INFINITY, f64::min)
}

/// Whether the open bill hides the feathers at a point of the cover, or
/// casts its shadow on them.
fn hidden(p: V) -> bool {
    let mouth = Mouth::get();
    let (along, below) = beside(p);
    let (low, high) = mouth.span();
    let (roof, floor) = mouth.column(along);
    along > low && along < high && below > roof && (below < floor || off_the_rim(p) < SHADOW)
}

/// What shows at a point of the cover once the bill is shut by `shut`, from
/// 0 as it was painted to 1: the point of the cover to look at, and how much
/// of the throat behind the open bill shows there instead.
pub(super) fn lid(uv: V, shut: f64) -> (V, f64) {
    if shut <= 0. || !hidden(uv) {
        return (uv, 0.);
    }
    let (along, below) = beside(uv);
    let mouth = Mouth::get();
    let (low, _) = mouth.span();
    let (roof, floor) = mouth.column(along);
    let deep = floor - roof;
    // The lid's rim, in this column: as deep as it was painted, and as it
    // shows when shut.
    let painted = (deep - LINE).clamp(0., RIM_DEEP);
    let thick = (THICK * smooth((along - low) / 14.) * smooth((END - along) / 16.))
        .min((deep - LINE).max(0.));
    let risen = shut * (deep - LINE - thick).max(0.);
    let edge = floor - risen;
    if below > edge {
        // Below the lid. Past where the rim was, its shadow lifts off the
        // feathers as it leaves.
        let bared = if below > floor {
            smooth(risen / 3.)
        } else {
            1.
        };
        return (uv, bared);
    }
    let rim = painted + shut * (thick - painted);
    let from = if below > edge - rim {
        floor - (edge - below) * painted / rim.max(1e-9)
    } else {
        // The tongue rides up with the rim, and the roof of the mouth goes
        // in behind the upper bill.
        (floor - painted - (edge - rim - below) / (1. - TIPPED * shut)).max(roof)
    };
    let (step, down) = axes();
    (CORNER + step * along + down * from, 0.)
}

/// The texels the throat can take its colour from when they lie beside it:
/// feathers, and not the bill or the soft edge around it.
fn neighbourly() -> &'static [bool] {
    static FEATHERS: OnceLock<Vec<bool>> = OnceLock::new();
    FEATHERS.get_or_init(|| {
        let bill = SelfMask::build(marks::BILL);
        (0..WIDTH * HEIGHT)
            .map(|i| {
                let beside = [i - WIDTH - 1, i - WIDTH, i - WIDTH + 1, i - 1, i, i + 1]
                    .into_iter()
                    .chain([i + WIDTH - 1, i + WIDTH, i + WIDTH + 1]);
                let inland = i > WIDTH && i + WIDTH + 1 < WIDTH * HEIGHT;
                !inland || beside.into_iter().all(|near| bill[near] == 0)
            })
            .collect()
    })
}

/// Where on the cover the feathers for a point of the throat come from.
fn forehead(p: V) -> V {
    FOREHEAD + (p - THROAT) * (1. / LARGER)
}

/// A layer of the cover at a point between its texels.
fn between(layer: &[u8], p: V) -> V {
    let (x, y) = (p.x - 0.5, p.y - 0.5);
    let (u, v) = (x - x.floor(), y - y.floor());
    let at =
        |right: usize, down: usize| texel(layer, (y as usize + down) * WIDTH + x as usize + right);
    mix(mix(at(0, 0), at(1, 0), u), mix(at(0, 1), at(1, 1), u), v)
}

/// The feathers behind the open bill, which the cover does not show.
pub(super) struct Throat {
    left: usize,
    top: usize,
    wide: usize,
    texels: Vec<V>,
}

impl Throat {
    /// The throat of a bird that wears the cover in the colours of `dressed`.
    pub(super) fn of(dressed: &[u8]) -> Self {
        let centre = |i: usize| v3((i % WIDTH) as f64 + 0.5, (i / WIDTH) as f64 + 0.5, 0.);
        let bare: Vec<usize> = (0..WIDTH * HEIGHT).filter(|&i| hidden(centre(i))).collect();
        let [left, top, right, bottom] = around(
            bare.iter()
                .map(|&i| ((i % WIDTH) as i32, (i / WIDTH) as i32)),
        )
        .map(|side| side as usize);
        let wide = right - left + 1;
        let place = |i: usize| (i / WIDTH - top) * wide + i % WIDTH - left;
        let donor = |i: usize| between(dressed, forehead(centre(i)));
        // Lay the forehead's feathers in, then ease the difference at the
        // edge away across the patch, so that it meets the feathers around
        // it in their own colour. (Pérez, Gangnet and Blake, "Poisson image
        // editing", 2003.) Only feathers are neighbours of the throat: the
        // upper bill lies over it.
        let mut texels: Vec<V> = (0..wide * (bottom - top + 1))
            .map(|k| texel(dressed, (top + k / wide) * WIDTH + left + k % wide))
            .collect();
        let mut off = vec![V::default(); texels.len()];
        let mut joined = vec![false; texels.len()];
        for &i in &bare {
            joined[place(i)] = true;
        }
        for &i in &bare {
            for near in [i - 1, i + 1, i - WIDTH, i + WIDTH] {
                if !joined[place(near)] && neighbourly()[near] {
                    joined[place(near)] = true;
                    off[place(near)] = texel(dressed, near) - donor(near);
                }
            }
        }
        for _ in 0..600 {
            for &i in &bare {
                let mut sum = V::default();
                let mut count = 0.;
                for near in [i - 1, i + 1, i - WIDTH, i + WIDTH] {
                    if joined[place(near)] {
                        sum = sum + off[place(near)];
                        count += 1.;
                    }
                }
                // Over-relax: the patch settles in a tenth of the sweeps.
                let settled = sum * (1. / f64::max(count, 1.));
                off[place(i)] = off[place(i)] + (settled - off[place(i)]) * 1.8;
            }
        }
        for &i in &bare {
            texels[place(i)] = donor(i) + off[place(i)];
        }
        Self {
            left,
            top,
            wide,
            texels,
        }
    }
    /// The throat at a point the open bill hides.
    pub(super) fn sample(&self, uv: V) -> V {
        let (x, y) = (uv.x - 0.5 - self.left as f64, uv.y - 0.5 - self.top as f64);
        let (i, j) = (x as usize, y as usize);
        let (u, v) = (x - i as f64, y - j as f64);
        let at = |i: usize, j: usize| self.texels[j * self.wide + i];
        mix(
            mix(at(i, j), at(i + 1, j), u),
            mix(at(i, j + 1), at(i + 1, j + 1), u),
            v,
        )
    }
}

#[test]
fn the_mouth_is_measured_one_column_at_a_time() {
    // Both edges run one way along the line of the mouth, so that a column
    // meets each of them once, and the floor lies below the roof.
    let mouth = Mouth::get();
    for edge in [&mouth.rim, &mouth.palate] {
        assert!(edge.windows(2).all(|pair| pair[0].0 < pair[1].0));
    }
    let (low, high) = mouth.span();
    let mut deepest: f64 = 0.;
    for step in 1..200 {
        let (roof, floor) = mouth.column(low + (high - low) * f64::from(step) / 200.);
        assert!(floor > roof, "the mouth is shut at step {step}");
        deepest = deepest.max(floor - roof);
    }
    assert!((deepest - 73.4).abs() < 0.5, "the mouth is {deepest} deep");
}

#[test]
fn a_shutting_bill_shows_the_mouth_in_order() {
    // Down a column, from the upper bill to the lid's edge, the lid shows
    // the mouth from top to bottom and never the same place twice. Its edge
    // is the rim's edge, and below it the throat is bare. Shut, it shows no
    // more than its rim and a line.
    let (low, high) = Mouth::get().span();
    let (step, down) = axes();
    for shut in [0.25, 0.5, 0.75, 1.] {
        for column in 1..160 {
            let along = low + (high - low) * f64::from(column) / 160.;
            let (roof, floor) = Mouth::get().column(along);
            let seen = |below: f64| {
                let (at, bared) = lid(CORNER + step * along + down * below, shut);
                ((at - CORNER).dot(down), bared)
            };
            let rungs = 400;
            let rung = (floor - roof) / f64::from(rungs);
            let mut last = roof;
            let mut lidded = 0;
            for below in (1..rungs).map(|i| roof + rung * f64::from(i)) {
                let (from, bared) = seen(below);
                if bared > 0. {
                    assert!(
                        bared == 1. && (from - below).abs() < 1e-9,
                        "a veil at {along}, {below}"
                    );
                    continue;
                }
                assert!(
                    from >= last - 1e-9 && from <= floor + 1e-9,
                    "the mouth folds at {along}, {below}, shut {shut}"
                );
                (last, lidded) = (from, lidded + 1);
            }
            let shown = f64::from(lidded) * rung;
            if shown + 2. * rung < floor - roof && !(shut == 1. && along > END - 1.) {
                // The lid has risen: its edge is the rim's outer edge.
                let (mut on, mut off) = (roof + shown, roof + shown + 2. * rung);
                for _ in 0..40 {
                    let middle = (on + off) / 2.;
                    if seen(middle).1 > 0. {
                        off = middle;
                    } else {
                        on = middle;
                    }
                }
                let short = floor - seen(on).0;
                assert!(
                    short < 1e-3,
                    "the rim is cut {short} short at {along}, shut {shut}"
                );
            }
            assert!(
                shut < 1. || shown < THICK + LINE + 0.5,
                "a gape of {shown} at {along}"
            );
        }
    }
}

#[test]
fn an_open_bill_is_the_painted_one() {
    for (x, y) in [(600., 300.), (625., 310.), (650., 300.), (620., 343.)] {
        let uv = v3(x, y, 0.);
        assert!(hidden(uv));
        let (seen, bared) = lid(uv, 0.);
        assert!((seen - uv).norm() == 0. && bared == 0.);
    }
    // The upper bill and the eyes are nobody's to move.
    for (x, y) in [(640., 250.), (580., 212.), (694., 265.), (560., 300.)] {
        let uv = v3(x, y, 0.);
        assert!(!hidden(uv) && (lid(uv, 1.).0 - uv).norm() == 0.);
    }
}

#[test]
fn the_throat_is_feathers_and_meets_the_feathers_round_it() {
    let cover = Cover::get();
    let throat = Throat::of(&cover.texels);
    let centre = |i: usize| v3((i % WIDTH) as f64 + 0.5, (i / WIDTH) as f64 + 0.5, 0.);
    // How far apart two texels side by side are: across the throat's edge
    // with the bill shut, and in the feathers just outside it.
    let (mut seam, mut seams) = (0., 0.);
    let (mut grain, mut grains) = (0., 0.);
    for i in (0..WIDTH * HEIGHT).filter(|&i| hidden(centre(i))) {
        let p = centre(i);
        // What is let in was feathers, and clear of both eyes.
        let from = forehead(p);
        let feathers = cover.marks.feather[from.y as usize * WIDTH + from.x as usize];
        assert!(
            feathers > 0.9,
            "no feather for {p:?} at {from:?}: {feathers}"
        );
        assert!(expression::open_eye(from.x, from.y) == 0.);
        // Nothing of the bill's orange or the mouth's red is left.
        let c = throat.sample(p);
        assert!(c.x - c.z < 100., "the bill shows through at {p:?}: {c:?}");
        let shown = mix(texel(&cover.texels, i), c, lid(p, 1.).1);
        for (near, beyond) in [(i - 1, i - 2), (i + 1, i + 2), (i - WIDTH, i - 2 * WIDTH)]
            .into_iter()
            .chain([(i + WIDTH, i + 2 * WIDTH)])
        {
            if hidden(centre(near)) || !neighbourly()[near] || !neighbourly()[beyond] {
                continue;
            }
            seam += (shown - texel(&cover.texels, near)).norm();
            grain += (texel(&cover.texels, near) - texel(&cover.texels, beyond)).norm();
            (seams, grains) = (seams + 1., grains + 1.);
        }
    }
    // The step across the edge is no more than the feathers' own grain.
    let (seam, grain) = (seam / seams, grain / grains);
    assert!(
        seams > 150. && seam < 1.5 * grain,
        "a seam of {seam} in a grain of {grain}"
    );
}
