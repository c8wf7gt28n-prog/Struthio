//! One wing, or both at once: what a press beats, and what is held. Where no
//! wing may be held at all, it is an `Option<Wings>`. And what can hold them.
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
}

/// Whatever can hold wings down.
#[derive(PartialEq, Eq, Debug)]
pub enum Holder {
    Finger(u32),
    /// A key, by its code.
    Key(String),
    /// A stick or a d-pad that is pushed to this side.
    Stick(Side),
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
}
