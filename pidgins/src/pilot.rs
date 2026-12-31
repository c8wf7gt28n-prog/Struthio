//! A single simulation tick of input. The live controls and the replay
//! reader share this representation. A chord correction cannot spend a wing.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Wing {
    Left,
    Right,
}
impl Wing {
    pub const fn sign(self) -> i64 {
        match self {
            Self::Left => -1,
            Self::Right => 1,
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Self::Left => "LEFT",
            Self::Right => "RIGHT",
        }
    }
}
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Flap {
    Bank(Wing),
    Climb,
    Straighten,
}
impl Flap {
    pub const fn side(self) -> i64 {
        match self {
            Self::Bank(wing) => wing.sign(),
            Self::Climb | Self::Straighten => 0,
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Self::Bank(wing) => wing.label(),
            Self::Climb | Self::Straighten => "STRAIGHT",
        }
    }
}

#[derive(Copy, Clone, Default, Debug, PartialEq, Eq)]
pub struct PilotInput {
    pub steer: Option<Wing>,
    pub flap: Option<Flap>,
    pub dart: Option<Wing>,
    pub held: bool,
}
impl PilotInput {
    pub const fn steering(left: bool, right: bool) -> Option<Wing> {
        match (left, right) {
            (true, false) => Some(Wing::Left),
            (false, true) => Some(Wing::Right),
            _ => None,
        }
    }
}
