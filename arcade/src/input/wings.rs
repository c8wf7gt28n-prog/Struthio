//! One wing, or both at once: what a press beats, and what is held. Where no
//! wing may be held at all, it is an `Option<Wings>`.
use crate::sim::state::{Flap, Side};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wings {
    One(Side),
    Both,
}

impl Wings {
    /// The flap they make when they beat together.
    pub fn flap(self) -> Flap {
        match self {
            Wings::One(Side::Left) => Flap::Left,
            Wings::One(Side::Right) => Flap::Right,
            Wings::Both => Flap::Straight,
        }
    }

    pub fn has(self, side: Side) -> bool {
        self == Wings::Both || self == Wings::One(side)
    }

    /// These wings, and those if there are any.
    pub fn and(self, others: Option<Wings>) -> Wings {
        match others {
            Some(others) if others != self => Wings::Both,
            _ => self,
        }
    }

    /// What is still held of these wings when those are let go.
    pub fn without(self, gone: Wings) -> Option<Wings> {
        match (self, gone) {
            (Wings::Both, Wings::One(side)) => Some(Wings::One(side.other())),
            (Wings::One(side), Wings::One(other)) if side != other => {
                Some(self)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: Wings = Wings::One(Side::Left);
    const RIGHT: Wings = Wings::One(Side::Right);

    #[test]
    fn two_wings_that_are_not_the_same_are_both() {
        assert_eq!(LEFT.and(None), LEFT);
        assert_eq!(LEFT.and(Some(LEFT)), LEFT);
        assert_eq!(LEFT.and(Some(RIGHT)), Wings::Both);
        assert_eq!(Wings::Both.and(Some(RIGHT)), Wings::Both);
    }

    #[test]
    fn a_wing_let_go_leaves_the_other() {
        assert_eq!(Wings::Both.without(LEFT), Some(RIGHT));
        assert_eq!(RIGHT.without(LEFT), Some(RIGHT));
        assert_eq!(RIGHT.without(RIGHT), None);
        assert_eq!(RIGHT.without(Wings::Both), None);
    }
}
