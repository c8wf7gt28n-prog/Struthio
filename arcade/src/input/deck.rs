//! The wing pads under the thumbs: which wings a touch means, and when a
//! touch has flicked downwards into a DART. All of it is geometry in frame
//! pixels.
use super::beats::Dart;
use crate::sim::state::Side;

/// The left pad where it lies when the frame is the playfield alone: the old
/// game's wing region, three frame pixels to each of its own.
pub const LEFT_WING_PAD: [f32; 4] = [24.0, 912.0, 336.0, 216.0];
/// The right pad, likewise.
pub const RIGHT_WING_PAD: [f32; 4] = [408.0, 912.0, 336.0, 216.0];

/// A touch this close to a pad, in frame pixels, still means its wing: 18
/// points on a phone 384 points wide, where a point is two frame pixels.
const SLOP_PIXELS: f64 = 36.0;
/// Unless told how far, a flick must travel down this much of the pad's
/// smaller side to be a dart.
const DART_TRAVEL: f64 = 0.10;
/// A dart is a flick within 60 degrees of straight down: this is tan 60°,
/// the most it may travel sideways for each pixel down.
const DART_CONE: f64 = 1.7320508075688767;
/// A flick more than 20 degrees off straight down chooses the dart's side:
/// this is tan 20°.
const DART_SIDE_CONE: f64 = 0.36397023426620234;

/// Where thumbs land, each place as x, y, width and height in frame pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct WingPads {
    pub left: [f32; 4],
    pub right: [f32; 4],
    /// The spot that beats both wings at once. It comes before the wings where
    /// it lies over them; with no size, there is none.
    pub both: [f32; 4],
    /// How far down a touch must flick to dart, in frame pixels. If nothing is
    /// said it is a tenth of the pad's smaller side, as it was in the old game.
    pub dart_travel: Option<f32>,
}

impl WingPads {
    /// Pads nobody can reach: for a menu, where a touch chooses instead.
    pub const OUT_OF_REACH: WingPads =
        WingPads::of([-1.0e6, 0.0, 0.0, 0.0], [-1.0e6, 0.0, 0.0, 0.0]);

    /// Two pads, and no spot for both.
    pub const fn of(left: [f32; 4], right: [f32; 4]) -> WingPads {
        WingPads { left, right, both: [0.0; 4], dart_travel: None }
    }
}

impl Default for WingPads {
    fn default() -> WingPads {
        WingPads::of(LEFT_WING_PAD, RIGHT_WING_PAD)
    }
}

/// What a thumb is on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spot {
    Wing(Side),
    Both,
}

/// A rectangle by its edges, in the precision the old game measured with.
#[derive(Clone, Copy)]
struct Edges {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Edges {
    fn of([x, y, width, height]: [f32; 4]) -> Edges {
        let (left, top) = (f64::from(x), f64::from(y));
        Edges {
            left,
            top,
            right: left + f64::from(width),
            bottom: top + f64::from(height),
        }
    }

    fn around(a: Edges, b: Edges) -> Edges {
        Edges {
            left: a.left.min(b.left),
            top: a.top.min(b.top),
            right: a.right.max(b.right),
            bottom: a.bottom.max(b.bottom),
        }
    }

    fn holds(&self, x: f64, y: f64) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }

    fn touches(&self, x: f64, y: f64) -> bool {
        x >= self.left && x <= self.right && y >= self.top && y <= self.bottom
    }

    fn distance_to(&self, x: f64, y: f64) -> f64 {
        let across = (self.left - x).max(0.0).max(x - self.right);
        let down = (self.top - y).max(0.0).max(y - self.bottom);
        across.hypot(down)
    }
}

impl WingPads {
    /// What a touch at this place is on. The spot for both wings is only
    /// itself. On a pad it is that pad's wing. Between the pads (anywhere in
    /// the box around the two) the middle of the gap decides. Outside, a touch
    /// close enough belongs to the nearer pad.
    pub fn spot_at(&self, [x, y]: [f32; 2]) -> Option<Spot> {
        if Edges::of(self.both).holds(f64::from(x), f64::from(y)) {
            return Some(Spot::Both);
        }
        self.wing_at([x, y]).map(Spot::Wing)
    }

    fn wing_at(&self, [x, y]: [f32; 2]) -> Option<Side> {
        let (x, y) = (f64::from(x), f64::from(y));
        let (left, right) = (Edges::of(self.left), Edges::of(self.right));
        if x.is_nan() || y.is_nan() {
            return None;
        }
        if left.holds(x, y) {
            return Some(Side::Left);
        }
        if right.holds(x, y) {
            return Some(Side::Right);
        }
        if Edges::around(left, right).touches(x, y) {
            let split = (left.right + right.left) / 2.0;
            return Some(if x < split { Side::Left } else { Side::Right });
        }
        let (to_left, to_right) =
            (left.distance_to(x, y), right.distance_to(x, y));
        if to_left <= SLOP_PIXELS && to_left <= to_right {
            Some(Side::Left)
        } else if to_right <= SLOP_PIXELS {
            Some(Side::Right)
        } else {
            None
        }
    }

    /// How far down a touch on a spot must flick to dart.
    fn dart_travel(&self, spot: Spot) -> f64 {
        let [_, _, width, height] = match spot {
            Spot::Wing(Side::Left) => self.left,
            Spot::Wing(Side::Right) => self.right,
            Spot::Both => self.both,
        };
        self.dart_travel.map_or(
            f64::from(width.min(height)).max(1.0) * DART_TRAVEL,
            f64::from,
        )
    }

    /// The start of a touch on `spot` that may turn into a flick.
    pub fn flick_from(&self, spot: Spot, landed: [f32; 2]) -> Flick {
        let steep = match spot {
            Spot::Wing(side) => Dart::Towards(side),
            Spot::Both => Dart::Ahead,
        };
        Flick { steep, landed, travel: self.dart_travel(spot) }
    }
}

/// A touch on the wings, watched for a downward flick.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Flick {
    /// The dart it is if it goes straight down.
    steep: Dart,
    landed: [f32; 2],
    travel: f64,
}

impl Flick {
    /// The dart this touch asks for, once it has gone far enough down and not
    /// too far across. A steep flick darts to its own wing's side, or ahead
    /// from the spot for both; a slanted one darts the way it slants.
    pub fn dart(&self, [x, y]: [f32; 2]) -> Option<Dart> {
        let across = f64::from(x) - f64::from(self.landed[0]);
        let down = f64::from(y) - f64::from(self.landed[1]);
        if down.is_nan()
            || across.is_nan()
            || down < self.travel
            || across.abs() > down * DART_CONE
        {
            return None;
        }
        Some(if across.abs() <= down * DART_SIDE_CONE {
            self.steep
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

    const PADS: WingPads = WingPads::of(LEFT_WING_PAD, RIGHT_WING_PAD);
    const LEFT: Spot = Spot::Wing(Side::Left);
    const RIGHT: Spot = Spot::Wing(Side::Right);

    #[test]
    fn a_touch_on_a_pad_means_its_wing() {
        assert_eq!(PADS.wing_at([24.0, 912.0]), Some(Side::Left));
        assert_eq!(PADS.wing_at([359.5, 1127.5]), Some(Side::Left));
        assert_eq!(PADS.wing_at([408.0, 1000.0]), Some(Side::Right));
        assert_eq!(PADS.wing_at([743.0, 1000.0]), Some(Side::Right));
    }

    #[test]
    fn the_middle_of_the_gap_between_the_pads_decides() {
        assert_eq!(PADS.wing_at([383.5, 1000.0]), Some(Side::Left));
        assert_eq!(PADS.wing_at([384.0, 1000.0]), Some(Side::Right));
    }

    #[test]
    fn a_touch_just_off_a_pad_still_means_it_and_one_further_off_means_nothing()
    {
        assert_eq!(PADS.wing_at([100.0, 912.0 - 36.0]), Some(Side::Left));
        assert_eq!(PADS.wing_at([100.0, 912.0 - 36.5]), None);
        assert_eq!(PADS.wing_at([744.0 + 36.0, 1000.0]), Some(Side::Right));
        assert_eq!(PADS.wing_at([744.0 + 37.0, 1000.0]), None);
        assert_eq!(PADS.wing_at([384.0, 500.0]), None);
    }

    #[test]
    fn off_the_corner_the_slop_is_measured_to_the_corner() {
        assert_eq!(PADS.wing_at([24.0 - 25.0, 912.0 - 25.0]), Some(Side::Left));
        assert_eq!(PADS.wing_at([24.0 - 26.0, 912.0 - 26.0]), None);
    }

    #[test]
    fn pads_may_be_moved_anywhere() {
        let tall = WingPads::of(
            [0.0, 1300.0, 384.0, 300.0],
            [384.0, 1300.0, 384.0, 300.0],
        );
        assert_eq!(tall.wing_at([10.0, 1310.0]), Some(Side::Left));
        assert_eq!(tall.wing_at([700.0, 1599.0]), Some(Side::Right));
        assert_eq!(tall.wing_at([100.0, 1000.0]), None);
    }

    #[test]
    fn a_flick_must_go_a_tenth_of_the_pad_down() {
        let flick = PADS.flick_from(LEFT, [100.0, 1000.0]);
        assert_eq!(flick.dart([100.0, 1021.5]), None);
        assert_eq!(
            flick.dart([100.0, 1021.7]),
            Some(Dart::Towards(Side::Left))
        );
        assert_eq!(flick.dart([100.0, 900.0]), None, "upwards is no dart");
    }

    #[test]
    fn a_steep_flick_darts_to_its_own_side_and_a_slanted_one_the_way_it_slants()
    {
        let on_left = PADS.flick_from(LEFT, [100.0, 1000.0]);
        let on_right = PADS.flick_from(RIGHT, [600.0, 1000.0]);
        assert_eq!(
            on_left.dart([100.0 + 30.0, 1100.0]),
            Some(Dart::Towards(Side::Left)),
            "17 degrees off"
        );
        assert_eq!(
            on_left.dart([100.0 + 40.0, 1100.0]),
            Some(Dart::Towards(Side::Right)),
            "22 degrees off"
        );
        assert_eq!(
            on_right.dart([600.0 - 40.0, 1100.0]),
            Some(Dart::Towards(Side::Left))
        );
        assert_eq!(
            on_right.dart([600.0 - 30.0, 1100.0]),
            Some(Dart::Towards(Side::Right))
        );
    }

    #[test]
    fn a_flick_more_than_60_degrees_off_straight_down_is_no_dart() {
        let flick = PADS.flick_from(LEFT, [100.0, 1000.0]);
        assert_eq!(
            flick.dart([100.0 + 173.0, 1100.0]),
            Some(Dart::Towards(Side::Right))
        );
        assert_eq!(flick.dart([100.0 + 174.0, 1100.0]), None);
        assert_eq!(flick.dart([100.0 - 174.0, 1100.0]), None);
    }

    #[test]
    fn a_place_that_is_not_a_number_is_nowhere() {
        assert_eq!(PADS.wing_at([f32::NAN, 1000.0]), None);
        assert_eq!(PADS.wing_at([100.0, f32::NAN]), None);
        let flick = PADS.flick_from(LEFT, [100.0, 1000.0]);
        assert_eq!(flick.dart([f32::NAN, 1100.0]), None);
        assert_eq!(
            flick.dart([100.0, f32::INFINITY]),
            Some(Dart::Towards(Side::Left))
        );
    }

    #[test]
    fn the_spot_for_both_wings_comes_before_the_pads_beneath_it() {
        let pads = WingPads { both: [324.0, 960.0, 120.0, 120.0], ..PADS };
        assert_eq!(pads.spot_at([384.0, 1000.0]), Some(Spot::Both));
        assert_eq!(
            pads.spot_at([330.0, 1000.0]),
            Some(Spot::Both),
            "even over a pad's edge"
        );
        assert_eq!(pads.spot_at([100.0, 1000.0]), Some(LEFT));
        assert_eq!(
            PADS.spot_at([384.0, 1000.0]),
            Some(RIGHT),
            "without the spot, the nearer wing"
        );
    }

    #[test]
    fn a_flick_from_the_spot_for_both_darts_ahead_or_the_way_it_slants() {
        let pads = WingPads {
            both: [324.0, 960.0, 120.0, 120.0],
            dart_travel: Some(22.0),
            ..PADS
        };
        let flick = pads.flick_from(Spot::Both, [384.0, 1000.0]);
        assert_eq!(flick.dart([384.0, 1021.0]), None);
        assert_eq!(flick.dart([384.0, 1022.0]), Some(Dart::Ahead));
        assert_eq!(
            flick.dart([344.0, 1060.0]),
            Some(Dart::Towards(Side::Left))
        );
    }

    #[test]
    fn pads_out_of_reach_are_never_touched() {
        for place in [[0.0, 0.0], [384.0, 1000.0], [-4000.0, 1300.0]] {
            assert_eq!(WingPads::OUT_OF_REACH.spot_at(place), None);
        }
    }
}
