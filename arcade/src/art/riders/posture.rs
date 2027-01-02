//! Postures: how a jouster holds itself, joint by joint.
//!
//! Turns are in degrees from how the box shows it, anticlockwise as it is seen
//! facing right: a positive tilt lifts the beak, a positive lance its point.
//! Lengths are in pixels of the painting, in which a standing bird is some 400
//! tall.
use crate::gfx::Point;

/// How a jouster holds itself. Of its wings and of its legs the near one is the
/// first.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Posture {
    /// How far the body is from where a standing bird carries it: ahead, and
    /// up.
    pub body: Point,
    /// The body's own turn; whatever is joined to it turns with it, except the
    /// legs.
    pub tilt: f32,
    pub neck: f32,
    /// The head on the neck.
    pub head: f32,
    pub tail: f32,
    /// How far it has turned its back to whoever watches: at 0 it is seen from
    /// its side, and at 1 it has a wing to either side of it.
    pub turned: f32,
    pub wings: [Wing; 2],
    pub legs: [Leg; 2],
    /// The rider in the saddle, and the lance in the rider's hands.
    pub lean: f32,
    pub lance: f32,
    pub cape: f32,
    pub ribbons: f32,
    /// How far the cloth swings from side to side, and how far along a swing it
    /// is, in turns.
    pub wind: f32,
    pub flutter: f32,
}

/// A wing, held at two of its points: the end of its longest feather, and one
/// beyond its hind edge, close to the body. Both are seen from the shoulder.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Wing {
    pub span: Reach,
    pub chord: Reach,
}

/// So far, that way: in degrees, anticlockwise from straight ahead.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Reach {
    pub far: f32,
    pub way: f32,
}

/// A leg, by where its foot is. How it bends to reach there is worked out.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Leg {
    /// How far the foot is from flat on the ground below the hip of a standing
    /// bird: ahead, and up.
    pub foot: Point,
    /// Where the toes point: 0 is flat on the ground, -90 straight down.
    pub toes: f32,
}

impl Wing {
    pub const fn new([far, way]: [f32; 2], [short, across]: [f32; 2]) -> Wing {
        Wing {
            span: Reach { far, way },
            chord: Reach { far: short, way: across },
        }
    }

    /// This wing swung round the shoulder.
    pub fn swung(self, by: f32) -> Wing {
        let swung = |reach: Reach| Reach { way: reach.way + by, ..reach };
        Wing { span: swung(self.span), chord: swung(self.chord) }
    }

    /// The same wing on the other side of a bird that is seen from behind.
    pub fn mirrored(self) -> Wing {
        let mirrored = |reach: Reach| Reach { way: 180.0 - reach.way, ..reach };
        Wing { span: mirrored(self.span), chord: mirrored(self.chord) }
    }

    /// Part of the way to a wing on the other side, as the bird turns round:
    /// its two points cross over in straight lines, and halfway there the wing
    /// is seen from its edge.
    pub fn turned_over(self, other: Wing, share: f32) -> Wing {
        let across = |from: Reach, to: Reach| {
            Reach::ending_at(from.end().towards(to.end(), share))
        };
        Wing {
            span: across(self.span, other.span),
            chord: across(self.chord, other.chord),
        }
    }
}

impl Reach {
    /// Where it ends, seen from where it begins, on a surface whose rows run
    /// down.
    pub fn end(self) -> Point {
        let (up, ahead) = self.way.to_radians().sin_cos();
        [self.far * ahead, -self.far * up]
    }

    fn ending_at([ahead, down]: Point) -> Reach {
        Reach { far: ahead.hypot(down), way: (-down).atan2(ahead).to_degrees() }
    }
}

impl Leg {
    pub const fn new(ahead: f32, up: f32, toes: f32) -> Leg {
        Leg { foot: [ahead, up], toes }
    }
}

/// What can be partway between two of its kind.
pub trait Partway: Copy {
    /// So much of the way to another: 0 is this one, and 1 the other.
    fn towards(self, other: Self, share: f32) -> Self;
}

impl Partway for f32 {
    fn towards(self, other: f32, share: f32) -> f32 {
        self + (other - self) * share
    }
}

/// A point, and a pair of wings or of legs.
impl<T: Partway> Partway for [T; 2] {
    fn towards(self, other: [T; 2], share: f32) -> [T; 2] {
        [0, 1].map(|nth| self[nth].towards(other[nth], share))
    }
}

impl Partway for Reach {
    fn towards(self, other: Reach, share: f32) -> Reach {
        Reach {
            far: self.far.towards(other.far, share),
            way: self.way.towards(other.way, share),
        }
    }
}

impl Partway for Wing {
    fn towards(self, other: Wing, share: f32) -> Wing {
        Wing {
            span: self.span.towards(other.span, share),
            chord: self.chord.towards(other.chord, share),
        }
    }
}

impl Partway for Leg {
    fn towards(self, other: Leg, share: f32) -> Leg {
        Leg {
            foot: self.foot.towards(other.foot, share),
            toes: self.toes.towards(other.toes, share),
        }
    }
}

impl Partway for Posture {
    fn towards(self, other: Posture, share: f32) -> Posture {
        Posture {
            body: self.body.towards(other.body, share),
            tilt: self.tilt.towards(other.tilt, share),
            neck: self.neck.towards(other.neck, share),
            head: self.head.towards(other.head, share),
            tail: self.tail.towards(other.tail, share),
            turned: self.turned.towards(other.turned, share),
            wings: self.wings.towards(other.wings, share),
            legs: self.legs.towards(other.legs, share),
            lean: self.lean.towards(other.lean, share),
            lance: self.lance.towards(other.lance, share),
            cape: self.cape.towards(other.cape, share),
            ribbons: self.ribbons.towards(other.ribbons, share),
            wind: self.wind.towards(other.wind, share),
            flutter: self.flutter.towards(other.flutter, share),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WING: Wing = Wing::new([280.0, 90.0], [120.0, 200.0]);

    #[test]
    fn a_reach_goes_the_way_it_says_on_a_surface_whose_rows_run_down() {
        let end = |way: f32| {
            Reach { far: 10.0, way }.end().map(|part| part.round() as i32)
        };
        assert_eq!(
            [end(0.0), end(90.0), end(180.0), end(270.0)],
            [[10, 0], [0, -10], [-10, 0], [0, 10]]
        );
    }

    #[test]
    fn a_swung_wing_is_as_large_as_it_was() {
        let swung = WING.swung(-30.0);
        assert_eq!((swung.span.far, swung.chord.far), (280.0, 120.0));
        assert_eq!((swung.span.way, swung.chord.way), (60.0, 170.0));
    }

    #[test]
    fn a_wing_turned_over_is_on_the_other_side_and_seen_from_its_edge_on_the_way()
     {
        let raised = Wing::new([280.0, 150.0], [120.0, 240.0]);
        assert_eq!(raised.mirrored(), Wing::new([280.0, 30.0], [120.0, -60.0]));
        let ends = |wing: Wing| {
            [wing.span.end(), wing.chord.end()]
                .map(|end| end.map(|part| part.round() as i32))
        };
        let turned =
            |share: f32| ends(raised.turned_over(raised.mirrored(), share));
        assert_eq!(
            (turned(0.0), turned(1.0)),
            (ends(raised), ends(raised.mirrored()))
        );
        assert_eq!(
            turned(0.5),
            [[0, -140], [0, 104]],
            "one line, as high and as low as the wing is"
        );
    }

    #[test]
    fn on_the_way_from_one_posture_to_another_everything_moves_at_once() {
        let leg = Leg::new(10.0, 0.0, 0.0);
        let still = Posture {
            body: [0.0; 2],
            tilt: 0.0,
            neck: 0.0,
            head: 0.0,
            tail: 0.0,
            turned: 0.0,
            wings: [WING; 2],
            legs: [leg; 2],
            lean: 0.0,
            lance: 0.0,
            cape: 0.0,
            ribbons: 0.0,
            wind: 0.0,
            flutter: 0.0,
        };
        let moved = Posture {
            body: [8.0, 4.0],
            tilt: 2.0,
            neck: 4.0,
            head: 20.0,
            tail: 6.0,
            turned: 1.0,
            wings: [WING.swung(20.0), WING.swung(40.0)],
            legs: [Leg::new(30.0, 20.0, -10.0), Leg::new(-10.0, 0.0, 10.0)],
            lean: 8.0,
            lance: 10.0,
            cape: 12.0,
            ribbons: 14.0,
            wind: 16.0,
            flutter: 18.0,
        };
        assert_eq!(
            (still.towards(moved, 0.0), still.towards(moved, 1.0)),
            (still, moved)
        );
        let half = still.towards(moved, 0.5);
        assert_eq!(half.towards(moved, 1.0), moved);
        let turns = [
            half.tilt,
            half.neck,
            half.tail,
            half.lean,
            half.lance,
            half.cape,
            half.ribbons,
            half.wind,
        ];
        assert_eq!(turns, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        assert_eq!((half.body, half.flutter), ([4.0, 2.0], 9.0));
        assert_eq!((half.head, half.turned), (10.0, 0.5));
        assert_eq!(half.wings, [WING.swung(10.0), WING.swung(20.0)]);
        assert_eq!(
            half.legs,
            [Leg::new(20.0, 10.0, -5.0), Leg::new(0.0, 0.0, 5.0)]
        );
    }
}
