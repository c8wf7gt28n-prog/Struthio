//! How forgiving the controls are of two thumbs that do not keep time.

/// Nobody's thumbs land in the same tick, or lift in the same one. This is how
/// much of that is overlooked when both wings are meant.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Grace {
    /// Two wings that are down together are one chord if the second was pressed
    /// at most this many milliseconds after the first.
    pub chord_ms: f64,
    /// If the first wing's flap has flown when the second comes, that flap is
    /// straightened in the air at once. Without it, the second wing waits until
    /// the bird can flap again.
    pub late_wing: bool,
    /// When a chord is let go, the wing that is lifted last steers only after
    /// this many ticks: until then the bird goes on straight up.
    pub lift_ticks: u32,
}

impl Grace {
    /// As this game has it.
    pub const GIVEN: Grace =
        Grace { chord_ms: 160.0, late_wing: true, lift_ticks: 6 };

    /// As the first STRUTHIO ARCADE had it, whose recordings are flown with it.
    pub const NONE: Grace =
        Grace { chord_ms: 100.0, late_wing: false, lift_ticks: 0 };
}
