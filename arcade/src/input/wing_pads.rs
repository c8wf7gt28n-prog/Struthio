//! The wing pads under the thumbs: which wings a touch means, and when a
//! touch has flicked downwards into a DART. All of it is geometry in frame
//! pixels.
use super::beats::Dart;
use super::wings::Wings;
use crate::sim::state::Side;

/// Where thumbs land, each place as x, y, width and height in frame pixels.
/// Until the frame is laid out they have no size, and nothing lands on them.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct WingPads {
    pub left: [f32; 4],
    pub right: [f32; 4],
    /// The spot that beats both wings at once. It lies over the other two, and
    /// comes before them.
    pub both: [f32; 4],
}

impl WingPads {
    /// The wings that a touch at this place means.
    pub fn wings_at(&self, at: [f32; 2]) -> Option<Wings> {
        if holds(self.both, at) {
            Some(Wings::Both)
        } else if holds(self.left, at) {
            Some(Wings::One(Side::Left))
        } else if holds(self.right, at) {
            Some(Wings::One(Side::Right))
        } else {
            None
        }
    }
}

/// A place that is not a number is nowhere.
fn holds([left, top, width, height]: [f32; 4], [x, y]: [f32; 2]) -> bool {
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

/// A touch on the wings, watched for a downward flick.
pub struct Flick {
    landed: [f32; 2],
    /// The dart it is if it goes straight down.
    straight_down: Dart,
}

/// A dart is a flick at least so many frame pixels down...
const DART_TRAVEL: f32 = 22.0;
/// ...and within 60 degrees of straight down: this is tan 60°, the most it may
/// travel sideways for each pixel down.
const DART_CONE: f32 = 1.732_050_8;
/// A flick more than 20 degrees off straight down chooses the dart's side:
/// this is tan 20°.
const DART_SIDE_CONE: f32 = 0.363_970_23;

impl Flick {
    /// The start of a touch on these wings that may turn into a flick.
    pub fn from(wings: Wings, landed: [f32; 2]) -> Flick {
        let straight_down = match wings {
            Wings::One(side) => Dart::Towards(side),
            Wings::Both => Dart::Ahead,
        };
        Flick { landed, straight_down }
    }

    /// The dart this touch asks for, once it has gone far enough down and not
    /// too far across. A steep flick darts to its own wing's side, or ahead
    /// from the spot for both; a slanted one darts the way it slants.
    pub fn dart(&self, at: [f32; 2]) -> Option<Dart> {
        let across = at[0] - self.landed[0];
        let down = at[1] - self.landed[1];
        let flicked = down >= DART_TRAVEL && across.abs() <= down * DART_CONE;
        if !flicked {
            return None;
        }
        Some(if across.abs() <= down * DART_SIDE_CONE {
            self.straight_down
        } else if across < 0.0 {
            Dart::Towards(Side::Left)
        } else {
            Dart::Towards(Side::Right)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As on a phone held upright: the wings meet in the middle of the frame
    /// and go on past its edges.
    const PADS: WingPads = WingPads {
        left: [-4096.0, 1156.0, 4480.0, 4602.0],
        right: [384.0, 1156.0, 4480.0, 4602.0],
        both: [290.0, 1355.0, 188.0, 4403.0],
    };
    const LEFT: Wings = Wings::One(Side::Left);
    const RIGHT: Wings = Wings::One(Side::Right);

    #[test]
    fn a_touch_on_a_pad_means_its_wing() {
        assert_eq!(PADS.wings_at([-200.0, 1300.0]), Some(LEFT));
        assert_eq!(PADS.wings_at([383.5, 1300.0]), Some(LEFT));
        assert_eq!(PADS.wings_at([384.0, 1300.0]), Some(RIGHT));
        assert_eq!(PADS.wings_at([900.0, 1700.0]), Some(RIGHT));
    }

    #[test]
    fn a_touch_above_the_pads_means_nothing() {
        for x in [100.0, 384.0, 600.0] {
            assert_eq!(PADS.wings_at([x, 1155.5]), None);
            assert!(PADS.wings_at([x, 1156.0]).is_some());
        }
    }

    #[test]
    fn the_spot_for_both_wings_comes_before_the_pads_beneath_it() {
        let at = |x| PADS.wings_at([x, 1400.0]);
        assert_eq!([at(290.0), at(477.5)], [Some(Wings::Both); 2]);
        assert_eq!([at(289.5), at(478.0)], [Some(LEFT), Some(RIGHT)]);
        assert_eq!(PADS.wings_at([300.0, 1354.5]), Some(LEFT));
    }

    #[test]
    fn before_the_frame_is_laid_out_there_are_no_wings_to_touch() {
        for place in [[0.0, 0.0], [100.0, 1300.0], [-1.0, -1.0]] {
            assert_eq!(WingPads::default().wings_at(place), None);
        }
    }

    #[test]
    fn a_flick_must_go_22_pixels_down() {
        let flick = Flick::from(LEFT, [100.0, 1300.0]);
        assert_eq!(flick.dart([100.0, 1321.5]), None);
        assert_eq!(
            flick.dart([100.0, 1322.0]),
            Some(Dart::Towards(Side::Left))
        );
        assert_eq!(flick.dart([100.0, 1200.0]), None, "upwards is no dart");
    }

    #[test]
    fn a_steep_flick_darts_to_its_own_side_and_a_slanted_one_the_way_it_slants()
    {
        let (to_left, to_right) =
            (Dart::Towards(Side::Left), Dart::Towards(Side::Right));
        let flicked = |wings, across: f32| {
            let flick = Flick::from(wings, [300.0, 1300.0]);
            flick.dart([300.0 + across, 1400.0]).expect("it is a dart")
        };
        for (wings, straight_down) in
            [(LEFT, to_left), (RIGHT, to_right), (Wings::Both, Dart::Ahead)]
        {
            for across in [-36.0, 0.0, 36.0] {
                assert_eq!(flicked(wings, across), straight_down, "{across}");
            }
            assert_eq!(flicked(wings, -37.0), to_left, "20.3 degrees off");
            assert_eq!(flicked(wings, 37.0), to_right, "20.3 degrees off");
        }
    }

    #[test]
    fn a_flick_more_than_60_degrees_off_straight_down_is_no_dart() {
        let flick = Flick::from(LEFT, [100.0, 1300.0]);
        assert_eq!(
            flick.dart([100.0 + 173.0, 1400.0]),
            Some(Dart::Towards(Side::Right))
        );
        assert_eq!(flick.dart([100.0 + 174.0, 1400.0]), None);
        assert_eq!(flick.dart([100.0 - 174.0, 1400.0]), None);
    }

    #[test]
    fn a_place_that_is_not_a_number_is_nowhere() {
        assert_eq!(PADS.wings_at([f32::NAN, 1300.0]), None);
        assert_eq!(PADS.wings_at([100.0, f32::NAN]), None);
        let flick = Flick::from(LEFT, [100.0, 1300.0]);
        assert_eq!(flick.dart([f32::NAN, 1400.0]), None);
        assert_eq!(
            flick.dart([100.0, f32::INFINITY]),
            Some(Dart::Towards(Side::Left))
        );
    }
}
