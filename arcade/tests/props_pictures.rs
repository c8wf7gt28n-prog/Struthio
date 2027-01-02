//! The pictures of the small things: the eggs, the shimmer and the rings, held
//! to what they must show. What of the rings is still painted as the old game
//! painted it is held to the old game's own pictures where it is painted, in
//! `art::rings`.
use struthio::art::props::{EggFrame, Props};
use struthio::art::rings::{BAND_STEPS, Ring, RingKind, Rings};
use struthio::gfx::Surface;

const KINDS: [RingKind; 2] = [RingKind::Cyan, RingKind::Gold];

/// Every picture a ring has.
fn pictures(ring: &Ring) -> impl Iterator<Item = &Surface> {
    ring.bands
        .iter()
        .chain([&ring.locked])
        .chain(&ring.halos)
        .chain(&ring.shocks)
        .chain(&ring.orbiting)
        .chain(&ring.arriving)
        .chain(&ring.bursting)
}

#[test]
fn every_egg_and_every_shimmer_is_the_size_it_is_shown() {
    let props = Props::load();
    assert!(
        EggFrame::ALL.into_iter().map(|frame| props.egg(frame)).all(|egg| (
            egg.width(),
            egg.height()
        )
            == (36, 36))
    );
    for shimmer in &props.shimmers {
        assert_eq!((shimmer.width(), shimmer.height()), (96, 96));
    }
}

#[test]
fn no_two_eggs_are_the_same_picture() {
    let props = Props::load();
    for (place, frame) in EggFrame::ALL.into_iter().enumerate() {
        for other in EggFrame::ALL.into_iter().skip(place + 1) {
            assert_ne!(
                props.egg(frame),
                props.egg(other),
                "{frame:?} and {other:?}"
            );
        }
    }
}

/// The old game had no picture of a cracked egg tilted, so its eggs lost
/// their cracks while they rocked.
#[test]
fn an_egg_about_to_hatch_keeps_its_cracks_while_it_rocks() {
    let props = Props::load();
    for (rocking, tilted) in [
        (EggFrame::RockLeft, EggFrame::TiltLeft),
        (EggFrame::RockRight, EggFrame::TiltRight),
    ] {
        let (rocking, tilted) = (props.egg(rocking), props.egg(tilted));
        let cracked = rocking
            .pixels()
            .iter()
            .zip(tilted.pixels())
            .filter(|(a, b)| a != b)
            .count();
        assert!(
            (30..250).contains(&cracked),
            "the cracks change {cracked} of its pixels"
        );
    }
}

#[test]
fn painting_the_props_twice_gives_the_same_pictures() {
    let (first, second) = (Props::load(), Props::load());
    assert!(
        EggFrame::ALL
            .into_iter()
            .all(|frame| first.egg(frame) == second.egg(frame))
    );
    assert!(first.shimmers == second.shimmers);
    assert_eq!(first.glint, second.glint);
}

#[test]
fn a_spark_is_painted_at_each_size_it_is_shown() {
    let rings = Rings::load();
    let gold = rings.of(RingKind::Gold);
    let across = |sparks: &[Surface; 3]| sparks.each_ref().map(Surface::width);
    assert_eq!(across(&gold.orbiting), [12, 17, 21]);
    assert_eq!(across(&gold.bursting), [24, 18, 12]);
}

#[test]
fn the_band_comes_round_again() {
    let rings = Rings::load();
    let cyan = rings.of(RingKind::Cyan);
    let band = |step: usize| {
        let drawn = cyan.live((0, 0), 3 * step as i64, -1);
        drawn.iter().map(|placed| placed.picture).find(|p| p.width() == 72)
    };
    assert!(std::ptr::eq(
        band(3).expect("a band"),
        band(3 + BAND_STEPS).expect("a band")
    ));
    assert_ne!(band(3), band(4));
}

#[test]
fn painting_the_rings_twice_gives_the_same_pictures() {
    let (first, second) = (Rings::load(), Rings::load());
    for kind in KINDS {
        let pairs = pictures(first.of(kind)).zip(pictures(second.of(kind)));
        for (place, (once, again)) in pairs.enumerate() {
            assert_eq!(once, again, "picture {place} of the {kind:?} ring");
        }
    }
}

#[test]
fn all_the_pictures_together_are_under_three_megabytes() {
    const BUDGET_BYTES: usize = 3_000_000;
    let (props, rings) = (Props::load(), Rings::load());
    let eggs = EggFrame::ALL.into_iter().map(|frame| props.egg(frame));
    let of_rings = KINDS.iter().flat_map(|kind| pictures(rings.of(*kind)));
    let pixels: usize = eggs
        .chain(&props.shimmers)
        .chain([&props.glint])
        .chain(of_rings)
        .map(|picture| picture.pixels().len())
        .sum();
    assert!(
        pixels * 4 < BUDGET_BYTES,
        "the pictures take {} bytes",
        pixels * 4
    );
}
