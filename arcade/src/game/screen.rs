//! The screens of the game, and what picking a choice on one of them does.
use super::setting::Setting;
use crate::host::Extra;

/// Where the player is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    /// Whom the game is made for. It comes before the title, once a visit.
    MadeFor,
    Title,
    /// A choice of the title is on its way: something that an earlier visit
    /// left has yet to be flown again.
    Waiting,
    /// Nobody came to the title for a while, and the cabinet plays to itself.
    Demo,
    Records,
    /// Those who made Joust, whom this game has to thank. It lies behind the
    /// records.
    Thanks,
    Settings,
    /// What comes with the game, to keep.
    Extras,
    /// At the desk: a new run waits for the key that begins it.
    Ready,
    Flying,
    Paused,
    /// The run has ended and its last moments are being shown again.
    LastFlight,
    /// The run has ended.
    Over,
    /// The run has ended, and here is its photograph.
    Photo,
}

/// What picking a choice does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// A new run on a tower nobody has seen.
    Start,
    /// A new run on today's tower.
    Daily,
    /// The saved run, from where it was left.
    Continue,
    Resume,
    /// Give the run up and see how it ended.
    EndRun,
    /// Watch the end of the run again, and perhaps take the wings back.
    LastFlight,
    /// See the whole of the run in one photograph.
    Photo,
    KeepPhoto,
    ToTitle,
    /// Look at another screen, and come back from it.
    Visit(Screen),
    /// Back to the screen the player came from.
    Back,
    HandOver(Extra),
    /// Out of the game, where whatever runs it lets the player go.
    Leave,
    Turn(Setting),
}
