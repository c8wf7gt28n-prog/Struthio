//! What is kept, and the key it is kept under. All of it lives in the old
//! game's namespace, and what the old game kept is kept in exactly its form:
//! its saves are read here, and it reads ours.
use super::slots::Slot;

/// Every key the game stores under begins with this.
const NAMESPACE: &str = "struthio.arcade.v1.";

/// Where the game is being played. Each seat has a run in progress of its own,
/// so that one left in mid-climb on the web is safe from the desk.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Seat {
    /// The game as most people meet it: on a phone, or in a browser tab.
    #[default]
    Web,
    /// Desk mode: at a keyboard, asked for with `desk` in the page address.
    Desk,
}

impl Seat {
    pub const BOTH: [Seat; 2] = [Seat::Web, Seat::Desk];

    /// The seat a `desk` flag asks for: the desk when the flag is bare or
    /// says 1, true, on or yes, as the old game read it.
    pub fn from_flag(value: &str) -> Seat {
        let yes = ["", "1", "true", "on", "yes"]
            .iter()
            .any(|word| value.eq_ignore_ascii_case(word));
        if yes { Seat::Desk } else { Seat::Web }
    }
}

/// One text that the host keeps for the game.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Keepsake {
    /// The run in progress, in two slots written in turn.
    Run(Slot),
    /// `A` or `B`: the slot that holds the last finished save.
    Pointer,
    /// New: how that run got there, from its first tick.
    RunFlight,
    /// The old game's best run.
    OldRecords,
    /// New: the ten best runs.
    Table,
    /// New: the settings.
    Settings,
    /// New: the best flight, sealed with its checksum.
    BestFlight,
}

impl Keepsake {
    /// Each seat's own: the run in progress.
    pub const OF_THE_RUN: [Keepsake; 4] = [
        Keepsake::Run(Slot::A),
        Keepsake::Run(Slot::B),
        Keepsake::Pointer,
        Keepsake::RunFlight,
    ];

    /// The same at every seat.
    const SHARED: [Keepsake; 4] = [
        Keepsake::OldRecords,
        Keepsake::Table,
        Keepsake::Settings,
        Keepsake::BestFlight,
    ];

    pub fn key(self, seat: Seat) -> String {
        let name = match self {
            Keepsake::Run(Slot::A) => "run.A",
            Keepsake::Run(Slot::B) => "run.B",
            Keepsake::Pointer => "run.active",
            Keepsake::RunFlight => "run.flight",
            Keepsake::OldRecords => "records",
            Keepsake::Table => "table",
            Keepsake::Settings => "settings",
            Keepsake::BestFlight => "flight",
        };
        let apart = seat == Seat::Desk && Keepsake::OF_THE_RUN.contains(&self);
        let desk = if apart { "desk." } else { "" };
        format!("{NAMESPACE}{desk}{name}")
    }

    /// Whether the game keeps something under this key, at either seat.
    pub fn is_under(key: &str) -> bool {
        let mut all = Keepsake::OF_THE_RUN.iter().chain(&Keepsake::SHARED);
        all.any(|it| Seat::BOTH.iter().any(|seat| it.key(*seat) == key))
    }
}
