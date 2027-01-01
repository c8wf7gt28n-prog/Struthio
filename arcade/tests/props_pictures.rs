//! The pictures of the small things. The rings are the old game's own: what its
//! painters painted is kept in `golden/props/sheet.webp`, and each ring painted
//! here must match its part of that sheet. The eggs and the shimmer were
//! painted anew, and are held to what they must show.
use struthio::art::decode;
use struthio::art::props::{EggFrame, Props, SHIMMER_FLICKERS};

use struthio::art::rings::{
    BAND_STEPS, RingKind, RingPicture, Rings, Spark, SparkSize, Strength,
};

use struthio::gfx::Surface;
use struthio::gfx::surface::unpack;

/// The sines and cosines of two languages may differ in their last digit,
/// which can tip a channel over a rounding: by one of 255, never more.
const TOLERANCE: u8 = 1;

/// The rows of the sheet the ring pictures are on: the bands of each kind,
/// then the halos, the shockwaves and the sparks of both.
const BANDS_ROW: usize = 0;
const HALOS_ROW: usize = 144;
const SPARKS_ROW: usize = 336;

fn oracle() -> Surface {
    decode(include_bytes!("golden/props/sheet.webp"))
}

/// Asserts that `picture` is what the sheet holds with its top-left corner at
/// `corner`.
fn assert_matches(
    picture: &Surface,
    sheet: &Surface,
    corner: (usize, usize),
    what: &str,
) {
    for y in 0..picture.height() {
        for x in 0..picture.width() {
            let (ours, theirs) = (
                unpack(picture.at(x, y)),
                unpack(sheet.at(corner.0 + x, corner.1 + y)),
            );
            let apart = ours
                .iter()
                .zip(theirs)
                .map(|(a, b)| a.abs_diff(b))
                .max()
                .unwrap_or(0);
            assert!(
                apart <= TOLERANCE,
                "{what} at ({x}, {y}): painted {ours:?}, the old game painted {theirs:?}"
            );
        }
    }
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
    for shimmer in (0..SHIMMER_FLICKERS).map(|flicker| props.shimmer(flicker)) {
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
fn the_shimmers_come_round_again() {
    let props = Props::load();
    assert!(std::ptr::eq(
        props.shimmer(1),
        props.shimmer(1 + SHIMMER_FLICKERS)
    ));
}

#[test]
fn painting_the_props_twice_gives_the_same_pictures() {
    let (first, second) = (Props::load(), Props::load());
    assert!(
        EggFrame::ALL
            .into_iter()
            .all(|frame| first.egg(frame) == second.egg(frame))
    );
    assert!(
        (0..SHIMMER_FLICKERS)
            .all(|flicker| first.shimmer(flicker) == second.shimmer(flicker))
    );
    assert_eq!(first.glint(), second.glint());
}

#[test]
fn every_band_is_the_band_the_old_game_painted() {
    let (rings, sheet) = (Rings::load(), oracle());
    for (row, kind) in RingKind::ALL.into_iter().enumerate() {
        let pictures = (0..BAND_STEPS)
            .map(|step| RingPicture::Band { step })
            .chain([RingPicture::Locked]);
        for (column, picture) in pictures.enumerate() {
            let band = rings.picture(kind, picture);
            assert_eq!((band.width(), band.height()), (72, 72));
            assert_matches(
                band,
                &sheet,
                (column * 72, BANDS_ROW + row * 72),
                &format!("{kind:?} {picture:?}"),
            );
        }
    }
}

#[test]
fn every_halo_is_the_halo_the_old_game_painted() {
    let (rings, sheet) = (Rings::load(), oracle());
    for (set, kind) in RingKind::ALL.into_iter().enumerate() {
        for (column, strength) in Strength::ALL.into_iter().enumerate() {
            let halo = rings.picture(kind, RingPicture::Halo(strength));
            assert_eq!((halo.width(), halo.height()), (96, 96));
            assert_matches(
                halo,
                &sheet,
                ((set * 4 + column) * 96, HALOS_ROW),
                &format!("the {kind:?} halo {strength:?}"),
            );
        }
    }
}

#[test]
fn every_arriving_spark_is_the_spark_the_old_game_painted() {
    let (rings, sheet) = (Rings::load(), oracle());
    for (set, kind) in RingKind::ALL.into_iter().enumerate() {
        for (column, size) in SparkSize::ALL.into_iter().enumerate() {
            let spark =
                rings.picture(kind, RingPicture::Spark(Spark::Arriving, size));
            assert_eq!((spark.width(), spark.height()), (15, 15));
            assert_matches(
                spark,
                &sheet,
                ((set * 3 + column) * 16, SPARKS_ROW),
                &format!("the {kind:?} spark {size:?}"),
            );
        }
    }
}

#[test]
fn a_spark_is_painted_at_each_size_it_is_shown() {
    let rings = Rings::load();
    let across = |spark, size| {
        rings.picture(RingKind::Gold, RingPicture::Spark(spark, size)).width()
    };
    assert_eq!(
        SparkSize::ALL.map(|size| across(Spark::Orbiting, size)),
        [12, 17, 21]
    );
    assert_eq!(
        SparkSize::ALL.map(|size| across(Spark::Bursting, size)),
        [12, 18, 24]
    );
}

#[test]
fn the_band_comes_round_again() {
    let rings = Rings::load();
    let band = |step| rings.picture(RingKind::Cyan, RingPicture::Band { step });
    assert!(std::ptr::eq(band(3), band(3 + BAND_STEPS)));
    assert_ne!(band(3), band(4));
}

#[test]
fn painting_the_rings_twice_gives_the_same_pictures() {
    let (first, second) = (Rings::load(), Rings::load());
    for kind in RingKind::ALL {
        for picture in RingPicture::all() {
            assert_eq!(
                first.picture(kind, picture),
                second.picture(kind, picture),
                "{kind:?} {picture:?}"
            );
        }
    }
}

#[test]
fn all_the_pictures_together_are_under_three_megabytes() {
    const BUDGET_BYTES: usize = 3_000_000;
    let (props, rings) = (Props::load(), Rings::load());
    let eggs = EggFrame::ALL.into_iter().map(|frame| props.egg(frame));
    let shimmers = (0..SHIMMER_FLICKERS).map(|flicker| props.shimmer(flicker));
    let of_rings = RingKind::ALL.into_iter().flat_map(|kind| {
        RingPicture::all().map(move |picture| (kind, picture))
    });
    let of_rings = of_rings.map(|(kind, picture)| rings.picture(kind, picture));
    let pixels: usize = eggs
        .chain(shimmers)
        .chain([props.glint()])
        .chain(of_rings)
        .map(|picture| picture.pixels().len())
        .sum();
    assert!(
        pixels * 4 < BUDGET_BYTES,
        "the pictures take {} bytes",
        pixels * 4
    );
}
