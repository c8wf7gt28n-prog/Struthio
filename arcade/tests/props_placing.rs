//! What is drawn where, and when, is what the old game drew: the live, the
//! locked and the bursting ring over a spread of ticks and ages, and the whole
//! life of an egg, a hatching, a fallen rider and an arrival. Every line of
//! `golden/props/placing.txt` is one such moment: the pictures the old game
//! drew, furthest first, each with its left, top, width and height in the old
//! screen's pixels.
use struthio::art::Placed;
use struthio::art::props::{EggFrame, Props};

use struthio::art::rings::{
    RING_BURST_TICKS, RING_INTRO_TICKS, Ring, RingKind, Rings,
};

use struthio::gfx::Surface;
use struthio::sim::state::{Actor, Body, Class, Kind, Life, Manner};

const ORACLE: &str = include_str!("golden/props/placing.txt");
/// Frame pixels to each pixel of the old screen.
const SCALE: f64 = 3.0;
/// The oracle's rings are centred here on the old screen,
const OLD_CENTRE: (i32, i32) = (128, 192);
/// which is here on the frame.
const CENTRE: (i32, i32) = (OLD_CENTRE.0 * 3, OLD_CENTRE.1 * 3);
/// A picture is placed on whole pixels, so it may be half a pixel from where
/// the old game put it; and the oracle wrote its numbers to four places.
const NEAR_ENOUGH: f64 = 0.5 + 1e-3;
/// Where these tests put the rider's cell; the oracle's is at the origin.
const CELL: (i32, i32) = (300, 400);

/// One moment the oracle recorded: what it was, its three numbers, and what was
/// drawn.
struct Moment<'a> {
    what: &'a str,
    numbers: [i64; 3],
    drawn: Vec<Drawn<'a>>,
}

/// One picture the old game drew: its name, and its left, top, width and
/// height.
struct Drawn<'a> {
    name: &'a str,
    quad: [f64; 4],
}

fn moments() -> impl Iterator<Item = Moment<'static>> {
    ORACLE.lines().map(|line| {
        let (head, drawn) =
            line.split_once(" :").expect("a moment and what was drawn");
        let mut head = head.split(' ');
        let what = head.next().expect("what the moment is of");
        let numbers: Vec<i64> = head.map(number).collect();
        let drawn = drawn
            .split('|')
            .map(str::trim)
            .filter(|quad| !quad.is_empty())
            .map(|quad| {
                let (name, numbers) =
                    quad.split_once(' ').expect("a name and a quad");
                let numbers: Vec<f64> = numbers
                    .split(' ')
                    .map(|number| number.parse().expect("a number"))
                    .collect();
                Drawn {
                    name,
                    quad: numbers.try_into().expect("left, top, width, height"),
                }
            });
        Moment {
            what,
            numbers: numbers.try_into().expect("three numbers"),
            drawn: drawn.collect(),
        }
    })
}

const KINDS: [RingKind; 2] = [RingKind::Cyan, RingKind::Gold];

/// A number of a moment. A ring's kind is told by the old game's name for
/// its colouring, and read as its place in `KINDS`.
fn number(word: &str) -> i64 {
    match word {
        "MAGENTA" => 0,
        "GREEN" => 1,
        _ => word.parse().expect("a number"),
    }
}

/// The glint in an open egg was a small square of light, and is a star now:
/// only its middle is where it was.
const GLINT: &str = "swatch:ringLight";

/// Asserts that `placed` fills, to the nearest pixel, the old quad moved by
/// `origin`.
fn assert_fills(
    placed: &Placed,
    drawn: &Drawn,
    origin: (i32, i32),
    moment: &str,
) {
    let [left, top, width, height] = drawn.quad.map(|old| old * SCALE);
    let onto = placed.onto;
    let middle =
        |corner: i32, across: i32| f64::from(corner) + f64::from(across) / 2.0;
    let larger = if drawn.name == GLINT {
        [0.0; 2]
    } else {
        [f64::from(onto.w) - width, f64::from(onto.h) - height]
    };
    let apart = [
        middle(onto.x - origin.0, onto.w) - (left + width / 2.0),
        middle(onto.y - origin.1, onto.h) - (top + height / 2.0),
        larger[0],
        larger[1],
    ];
    assert!(
        apart.iter().all(|apart| apart.abs() <= NEAR_ENOUGH),
        "{moment}: {} is at {onto:?}, not {:?}",
        drawn.name,
        drawn.quad
    );
}

/// The picture of a ring that the old game's name for it means. `sparks` are
/// those the ring has at that moment, from the smallest to the largest.
fn ring_picture<'a>(
    ring: &'a Ring,
    name: &str,
    sparks: [&'a Surface; 3],
) -> &'a Surface {
    let (name, frame) = name.split_once(':').unwrap_or((name, "0"));
    let frame: usize = frame.parse().expect("a frame");
    match name {
        "band" => &ring.bands[frame],
        "locked" => &ring.locked,
        "halo" => &ring.halos[frame],
        "shock" => &ring.shocks[frame],
        "spark" => sparks[frame],
        _ => panic!("the oracle drew {name}"),
    }
}

fn assert_ring(
    ring: &Ring,
    placed: &[Placed],
    moment: &Moment,
    sparks: [&Surface; 3],
) {
    let told = format!("{} {:?}", moment.what, moment.numbers);
    assert_eq!(placed.len(), moment.drawn.len(), "{told}: how many pictures");
    for (placed, drawn) in placed.iter().zip(&moment.drawn) {
        assert!(
            std::ptr::eq(
                placed.picture,
                ring_picture(ring, drawn.name, sparks)
            ),
            "{told}: the picture drawn for {}",
            drawn.name
        );
        assert_fills(placed, drawn, (0, 0), &told);
    }
}

#[test]
fn a_ring_to_be_taken_is_drawn_as_the_old_game_drew_it() {
    let rings = Rings::load();
    let mut seen = 0;
    for moment in moments().filter(|moment| moment.what == "live") {
        let [kind, tick, age] = moment.numbers;
        let ring = rings.of(KINDS[kind as usize]);
        let [large, medium, small] = &ring.arriving;
        let sparks = if age < RING_INTRO_TICKS {
            [small, medium, large]
        } else {
            ring.orbiting.each_ref()
        };
        assert_ring(ring, &ring.live(CENTRE, tick, age), &moment, sparks);
        seen += 1;
    }
    assert!(seen > 300, "the oracle holds {seen} moments of a live ring");
}

#[test]
fn a_ring_being_taken_bursts_as_the_old_game_burst_it() {
    let rings = Rings::load();
    let mut ages = Vec::new();
    for moment in moments().filter(|moment| moment.what == "burst") {
        let [kind, _, age] = moment.numbers;
        let ring = rings.of(KINDS[kind as usize]);
        let [large, medium, small] = &ring.bursting;
        let sparks = [small, medium, large];
        assert_ring(ring, &ring.burst(CENTRE, age), &moment, sparks);
        ages.push(age);
    }
    assert!(
        (0..=RING_BURST_TICKS).all(|age| ages.contains(&age)),
        "the oracle holds every age of a burst"
    );
    assert!(
        rings.of(RingKind::Gold).burst(CENTRE, -1).is_empty(),
        "a ring not yet taken has no burst"
    );
}

#[test]
fn a_locked_ring_is_drawn_as_the_old_game_would_have_drawn_it() {
    let rings = Rings::load();
    for moment in moments().filter(|moment| moment.what == "locked") {
        let ring = rings.of(KINDS[moment.numbers[0] as usize]);
        // Its faintest halo, and the band with the light gone out of it.
        let placed = [&ring.halos[0], &ring.locked].map(|picture| {
            let half = picture.width() as i32 / 2;
            Placed::at(picture, (CENTRE.0 - half, CENTRE.1 - half))
        });
        assert_ring(ring, &placed, &moment, ring.orbiting.each_ref());
    }
}

#[test]
fn a_ring_at_rest_is_never_stretched() {
    let rings = Rings::load();
    for tick in -40..400 {
        let ring =
            rings.of(RingKind::Cyan).live((97, 1013), tick, RING_INTRO_TICKS);
        assert!(
            ring.iter().all(|placed| !placed.is_stretched()),
            "at tick {tick}"
        );
    }
    assert!(
        rings
            .of(RingKind::Cyan)
            .live((97, 1013), 0, 3)
            .iter()
            .any(Placed::is_stretched),
        "an arriving ring grows"
    );
}

#[test]
fn a_ring_whose_arrival_has_not_begun_is_simply_there() {
    let rings = Rings::load();
    let onto = |age| {
        rings
            .of(RingKind::Gold)
            .live(CENTRE, 50, age)
            .iter()
            .map(|placed| placed.onto)
            .collect::<Vec<_>>()
    };
    assert_eq!(onto(-7), onto(RING_INTRO_TICKS));
}

fn actor(life: Life, id: i64, timer: i64) -> Actor {
    Actor {
        id,
        kind: Kind::Egg,
        class: Class::Bounder,
        manner: Manner::Chaser,
        tier: 0,
        life,
        body: Body::default(),
        facing: 1,
        plan: struthio::sim::rivals::Plan::default(),
        timer,
        rng_draws: 0,
        awarded: None,
    }
}

/// The picture the old game's name for it means. The old game had one pair of
/// tilted eggs; an egg about to hatch now rocks in a pair that keeps its
/// cracks.
fn prop<'a>(props: &'a Props, name: &str, life: Life) -> &'a Surface {
    match (name, life) {
        ("egg:INTACT", _) => props.egg(EggFrame::Whole),
        ("egg:CRACK1", _) => props.egg(EggFrame::FirstCrack),
        ("egg:CRACK2", _) => props.egg(EggFrame::SecondCrack),
        ("egg:OPEN", _) => props.egg(EggFrame::Open),
        ("egg:TILT_L", Life::Egg) => props.egg(EggFrame::RockLeft),
        ("egg:TILT_R", Life::Egg) => props.egg(EggFrame::RockRight),
        ("egg:TILT_L", _) => props.egg(EggFrame::TiltLeft),
        ("egg:TILT_R", _) => props.egg(EggFrame::TiltRight),
        (GLINT, _) => &props.glint,
        _ => match name.split_once(':') {
            Some(("shimmer", flicker)) => {
                &props.shimmers[flicker.parse::<usize>().expect("a flicker")]
            }
            _ => panic!("the oracle drew {name}"),
        },
    }
}

/// Checks every moment the oracle recorded of actors living the life `what`,
/// and returns how many there were.
fn assert_life(what: &str, life: Life) -> usize {
    let props = Props::load();
    let moments = moments().filter(|moment| moment.what == what);
    moments
        .map(|moment| {
            let [id, timer, tick] = moment.numbers;
            let told =
                format!("{what} {id}, {timer} ticks left, at tick {tick}");
            let placed = props.shown_for(&actor(life, id, timer), CELL, tick);
            assert_eq!(
                placed.len(),
                moment.drawn.len(),
                "{told}: how many pictures"
            );
            for (placed, drawn) in placed.iter().zip(&moment.drawn) {
                assert!(
                    std::ptr::eq(
                        placed.picture,
                        prop(&props, drawn.name, life)
                    ),
                    "{told}: the picture for {}",
                    drawn.name
                );
                assert!(
                    !placed.is_stretched(),
                    "{told}: {} is stretched",
                    drawn.name
                );
                assert_fills(placed, drawn, CELL, &told);
            }
        })
        .count()
}

#[test]
fn an_egg_cracks_and_rocks_through_its_whole_life_as_it_did() {
    assert_eq!(
        assert_life("EGG", Life::Egg),
        361 + 151,
        "a first round's egg and a late round's, tick by tick"
    );
}

#[test]
fn a_hatching_egg_stands_open_with_a_glint_rising_in_it() {
    assert_eq!(assert_life("HATCHING", Life::Hatching), 2 * 61);
    let props = Props::load();
    let glints = |timer| {
        props
            .shown_for(&actor(Life::Hatching, 1, timer), CELL, 2)
            .get(1)
            .map(|glint| glint.onto.y)
    };
    assert_eq!(glints(40), None, "too early for the glint");
    assert!(glints(30) > glints(1), "the glint rises as the hatching ends");
}

#[test]
fn a_fallen_rider_on_foot_is_an_egg_that_rocks() {
    assert_eq!(assert_life("DISMOUNTED", Life::Dismounted), 2 * 31);
}

#[test]
fn a_rider_arrives_and_remounts_in_a_shimmer_that_blinks_out() {
    assert!(assert_life("SPAWNING", Life::Spawning) > 150);
    assert!(assert_life("REMOUNTING", Life::Remounting) > 90);
}

#[test]
fn the_shimmers_come_round_again() {
    let props = Props::load();
    let arriving = actor(Life::Spawning, 1, 60);
    let round = 4 * props.shimmers.len() as i64;
    for tick in 0..round {
        let now = props.shown_for(&arriving, CELL, tick);
        let then = props.shown_for(&arriving, CELL, tick + round);
        assert!(std::ptr::eq(now[0].picture, then[0].picture));
        let next = props.shown_for(&arriving, CELL, tick + 4);
        assert!(!std::ptr::eq(now[0].picture, next[0].picture));
    }
}

#[test]
fn a_mounted_rival_has_no_prop() {
    assert!(
        Props::load()
            .shown_for(&actor(Life::Mounted, 3, 0), CELL, 9)
            .is_empty()
    );
}
