//! Where the rings may hang, held against all ten ring sets. A ring is in
//! the play column, clear of every island's rock and spires wherever that
//! island drifts or bobs, well away from the gold ring and from the other
//! rings of its round; and a round's rings are spread up the whole tower.
use struthio::pilot::{Pilot, Skill};
use struthio::save::json::Json;
use struthio::sim::event::Event;
use struthio::sim::physics::short_way;
use struthio::sim::rules::BIRD;

use struthio::sim::tower::{
    Axis, CEILING_Y, GOLD_RING, GROUND_Y, ISLANDS, Island, RING_SETS, Swing,
    TOP_Y,
};

use struthio::sim::{State, step};

/// The width of each island master's lip on the art sheet, in sheet pixels,
/// by look (1 to 9): an island is drawn so that its lip is as wide as it is.
const LIP_WIDTH: [f64; 9] =
    [158.0, 154.0, 146.0, 163.0, 167.0, 133.0, 162.0, 228.0, 264.0];
/// Half a ring's height on screen, in world pixels (the world is drawn twice as
/// tall as it is wide).
const RING_HALF_HEIGHT: f64 = 6.0;

type RingSet = [[i64; 2]; 6];

/// The part of the world an island's picture covers, wherever it moves.
struct Painted {
    left: f64,
    right: f64,
    top: f64,
    /// The underside of its rock.
    bottom: f64,
    /// The tips of its spires.
    spires: f64,
    width: f64,
}

/// A master's height, the row of its walkable top and the rows of spires above
/// it, in sheet pixels.
fn master(look: usize) -> [f64; 3] {
    let sheet = Json::read(include_str!("golden/islands.json"))
        .expect("the island sheet's notes are JSON");
    let masters = sheet
        .field("masters")
        .and_then(Json::list)
        .expect("with a list of masters");
    let id = format!("STD_0{look}");
    let master = masters
        .iter()
        .find(|m| m.field("id").and_then(Json::text) == Some(&id))
        .expect("one for every look");
    ["h", "capTop", "topDecorRows"].map(|key| {
        master
            .field(key)
            .and_then(Json::number)
            .expect("measured in whole pixels") as f64
    })
}

fn painted(island: &Island) -> Painted {
    let [x, y, width, _] = island.rect.map(|n| n as f64);
    let [height, cap_top, spire_rows] = master(island.look);
    let (sway, bob) = match island.swing {
        None => (0.0, 0.0),
        Some(Swing { axis: Axis::Across, reach, .. }) => (reach as f64, 0.0),
        Some(Swing { axis: Axis::Down, reach, .. }) => (0.0, reach as f64),
    };
    let scale = width / LIP_WIDTH[island.look - 1] / 2.0;
    Painted {
        left: x - sway,
        right: x + width + sway,
        top: y - bob,
        bottom: y + (height - cap_top) * scale + bob,
        spires: y - spire_rows * scale - bob,
        width,
    }
}

/// Two spans of the world's 256 px share a column, one way round or the other.
fn columns_meet(a: (f64, f64), b: (f64, f64)) -> bool {
    [-256.0, 0.0, 256.0].iter().any(|turn| a.0 + turn < b.1 && a.1 + turn > b.0)
}

/// The shorter way round between two columns.
fn across(a: i64, b: i64) -> f64 {
    (((a - b + 384) % 256) - 128).abs() as f64
}

/// Everything wrong with these ring sets; nothing, if they keep the rules.
fn problems(sets: &[RingSet]) -> Vec<String> {
    let islands: Vec<(&Island, Painted)> = ISLANDS
        .iter()
        .filter(|island| island.look > 0)
        .map(|i| (i, painted(i)))
        .collect();
    let band = (GROUND_Y - TOP_Y) as f64 / 6.0;
    let mut out = Vec::new();
    for (set, rings) in (1..).zip(sets) {
        let mut bands = [false; 6];
        for (order, [cx, cy]) in (1..).zip(*rings) {
            let tag = format!("set {set} ring {order} ({cx},{cy})");
            let (x, y) = (cx as f64, cy as f64);
            let (top, bottom) = (y - RING_HALF_HEIGHT, y + RING_HALF_HEIGHT);
            if !(0..=255).contains(&cx) {
                out.push(format!("{tag}: x outside 0..255"));
            }
            if top < (CEILING_Y + 4) as f64 || bottom > (GROUND_Y - 20) as f64 {
                out.push(format!("{tag}: outside the play column"));
            }
            for (island, art) in &islands {
                if !columns_meet((x - 12.0, x + 12.0), (art.left, art.right)) {
                    continue;
                }
                if bottom > art.top - 2.0 && top < art.bottom {
                    out.push(format!("{tag}: overlaps {} body", island.id));
                }
                let core =
                    (art.left + art.width * 0.2, art.right - art.width * 0.2);
                let thick_of_spires = art.spires + (art.top - art.spires) * 0.2;
                if columns_meet((x - 4.0, x + 4.0), core)
                    && bottom > thick_of_spires
                    && top < art.top
                {
                    out.push(format!("{tag}: sits in {} spires", island.id));
                }
            }
            if across(cx, GOLD_RING[0]).hypot((cy - GOLD_RING[1]) as f64 * 2.0)
                < 48.0
            {
                out.push(format!("{tag}: too close to the gold ring"));
            }
            bands[(((GROUND_Y - cy) as f64 / band).floor() as usize).min(5)] =
                true;
        }
        for (i, a) in rings.iter().enumerate() {
            for (j, b) in rings.iter().enumerate().skip(i + 1) {
                if across(a[0], b[0]).hypot((a[1] - b[1]).abs() as f64 * 2.0)
                    < 80.0
                {
                    out.push(format!(
                        "set {set}: rings {} and {} too close",
                        i + 1,
                        j + 1
                    ));
                }
            }
        }
        let covered = bands.iter().filter(|band| **band).count();
        if covered < 5 {
            out.push(format!(
                "set {set}: rings only cover {covered} of 6 altitude bands"
            ));
        }
    }
    out
}

#[test]
fn every_ring_of_every_round_hangs_where_the_rules_allow() {
    assert_eq!(problems(&RING_SETS), Vec::<String>::new());
}

#[test]
fn a_badly_hung_ring_is_found_out() {
    // The first round's rings, with one moved for each rule to catch.
    let moved = |ring: usize, to: [i64; 2]| {
        let mut set = RING_SETS[0];
        set[ring] = to;
        problems(&[set]).join("; ")
    };
    assert!(moved(0, [126, 330]).contains("outside the play column"));
    assert!(moved(0, [126, 240]).contains("overlaps T03 body"));
    assert!(moved(0, [125, 225]).contains("sits in T03 spires"));
    assert!(moved(5, [203, -1120]).contains("too close to the gold ring"));
    assert!(moved(1, [130, 200]).contains("rings 1 and 2 too close"));
    assert!(moved(0, [300, 204]).contains("x outside 0..255"));
}

#[test]
fn rings_bunched_at_the_bottom_do_not_cover_the_tower() {
    let low: RingSet =
        [[10, 300], [60, 250], [110, 300], [160, 250], [210, 300], [250, 200]];
    assert!(
        problems(&[low]).iter().any(|problem| problem.contains("only cover"))
    );
}

#[test]
fn the_ring_an_event_names_is_the_one_the_bird_flew_through() {
    let (mut state, mut pilot) = (State::new(5), Pilot::new(Skill::Keen, 5));
    let mut taken = [false; 6];
    for _ in 0..60_000 {
        let input = pilot.fly(&state);
        for event in step(&mut state, &input) {
            let Event::Ring { order, .. } = event else { continue };
            let [x, y] = state
                .rules()
                .ring(order)
                .expect("it is one of the six")
                .map(|at| at * 256);
            let bird = state.player.body;
            let across = short_way(bird.x + (BIRD.left + BIRD.right) * 128, x)
                .abs()
                / 256;
            let down =
                (bird.y + (BIRD.top + BIRD.bottom) * 128 - y).abs() / 256;
            assert!(
                across < 32 && down < 32,
                "ring {order} is {across} across and {down} down from the bird"
            );
            taken[order as usize - 1] = true;
        }
        if taken == [true; 6] {
            return;
        }
    }
    panic!("the pilot took only these rings: {taken:?}");
}
