//! What outlives the tab: records, settings and the run in progress.
//!
//! A host keeps text under keys and knows nothing of what it means. `Memory`
//! is the game's side of that: the session gives it every `Signal` at
//! start-up, asks it questions, tells it what has changed, and hands the
//! `Request`s it leaves to the host.
//!
//! ```
//! use struthio::host::{Request, Signal};
//! use struthio::save::{Memory, Run, Settings, Volume};
//! use struthio::sim::State;
//!
//! let mut memory = Memory::default();
//! // At start-up: everything the host remembered, one signal at a time.
//! memory.hear(&Signal::Stored { key: "struthio.arcade.v1.run.active".into(), value: "A".into() });
//! assert!(memory.run_to_continue().is_none(), "a pointer alone is no run");
//!
//! // At NEW RUN, at each `Event::Checkpoint`, and when the game is hidden, with the flight so far if it is on record:
//! let state = State::new(7);
//! memory.save_run(&state, None);
//! assert_eq!(memory.run_to_continue(), Some(&state));
//!
//! // At game over:
//! let standing = memory.record(Run::of(&state, "2026-12-25", false));
//! assert_eq!(standing.place, None, "a run that scored nothing is no record");
//!
//! // From the settings screen:
//! memory.set_settings(Settings { music: Volume::new(4), ..memory.settings() });
//!
//! // Every frame: what the host should now keep.
//! let requests = memory.requests();
//! assert!(matches!(&requests[0], Request::Store { key, .. } if key == "struthio.arcade.v1.run.A"));
//! ```
//!
//! # What is kept, and where
//!
//! Everything lives under the old game's namespace, `struthio.arcade.v1`, and
//! what the old game kept is kept in exactly its form, so its saves are read
//! and it reads ours:
//!
//! | key ends            | holds                                                     |
//! |---------------------|-----------------------------------------------------------|
//! | `.run.A`, `.run.B`  | the run in progress, in two slots written in turn (`run`) |
//! | `.run.active`       | `A` or `B`: the slot holding the last finished save       |
//! | `.run.flight`       | new: how that run got there, from its first tick          |
//! | `.records`          | the old game's best run                                   |
//! | `.table`            | new: the ten best runs (`Records`)                        |
//! | `.settings`         | new: `Settings`                                           |
//! | `.flight`           | new: the best flight, sealed with its checksum            |
//!
//! At the desk (`Seat::Desk`) the run lives under `struthio.arcade.v1.desk.`
//! instead, so one left mid-climb on the web is never touched; everything else
//! is shared.
//!
//! # What can go wrong, and what happens then
//!
//! Stored text that is missing, cut short, changed or from another version
//! costs only what it held: a bad slot falls back to the other slot, a bad
//! setting to its default, a bad table row is dropped, a bad flight is
//! forgotten. Nothing that comes back can panic the game. A host that says it
//! is `Forgetful` is asked for nothing; the game then remembers for the length
//! of the visit. `Memory::run_at_risk` tells of a run that will not outlive the
//! tab.
mod best_flight;
pub mod json;
mod records;
pub mod run;
mod settings;
mod slots;

pub use best_flight::FLIGHT_LIMIT_BYTES;

pub use records::{
    DATE_LIMIT_CHARACTERS, Records, Run, Standing, TABLE_LENGTH,
};

pub use settings::{Plumage, Settings, Volume};
pub use slots::{Saved, Slot};

use crate::host::{Request, Signal};
use crate::sim::State;
use crate::sim::state::Shell;
use std::collections::BTreeMap;

/// Every key the game stores under begins with this and a full stop.
const NAMESPACE: &str = "struthio.arcade.v1";

const RECORDS_KEY: &str = "struthio.arcade.v1.records";
const TABLE_KEY: &str = "struthio.arcade.v1.table";
const SETTINGS_KEY: &str = "struthio.arcade.v1.settings";
const FLIGHT_KEY: &str = "struthio.arcade.v1.flight";

const SHARED_KEYS: [&str; 4] =
    [RECORDS_KEY, TABLE_KEY, SETTINGS_KEY, FLIGHT_KEY];

/// Where the game is being played. Each seat has a run in progress of its own.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Seat {
    /// The game as most people meet it: on a phone, or in a browser tab.
    #[default]
    Web,
    /// Desk mode: at a keyboard, asked for with `desk` in the page address.
    Desk,
}

impl Seat {
    const BOTH: [Seat; 2] = [Seat::Web, Seat::Desk];

    /// The seat a `desk` flag asks for: the desk when the flag is bare or
    /// says 1, true, on or yes, as the old game read it.
    pub fn from_flag(value: &str) -> Seat {
        let yes = ["", "1", "true", "on", "yes"]
            .iter()
            .any(|word| value.eq_ignore_ascii_case(word));
        if yes { Seat::Desk } else { Seat::Web }
    }

    fn key(self, part: Part) -> String {
        let seat = match self {
            Seat::Web => "",
            Seat::Desk => "desk.",
        };
        format!("{NAMESPACE}.{seat}{}", part.name())
    }
}

/// The things each seat keeps for itself.
#[derive(Clone, Copy)]
enum Part {
    Slot(Slot),
    Pointer,
    Flight,
}

impl Part {
    const ALL: [Part; 4] =
        [Part::Slot(Slot::A), Part::Slot(Slot::B), Part::Pointer, Part::Flight];

    /// What a saved run cannot do without.
    const VITAL: [Part; 3] =
        [Part::Slot(Slot::A), Part::Slot(Slot::B), Part::Pointer];

    fn name(self) -> &'static str {
        match self {
            Part::Slot(Slot::A) => "run.A",
            Part::Slot(Slot::B) => "run.B",
            Part::Pointer => "run.active",
            Part::Flight => "run.flight",
        }
    }
}

/// Everything the game remembers between visits.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Memory {
    seat: Seat,
    /// What the host holds, as far as the game knows: its own keys only.
    kept: BTreeMap<String, String>,
    forgetful: bool,
    /// The last save of the run is not with the host.
    unsaved: bool,
    saved: Saved,
    records: Records,
    settings: Settings,
    requests: Vec<Request>,
}

impl Memory {
    /// Takes in a signal from the host. `Stored`, `NotStored` and `Forgetful`
    /// matter here; any other signal is ignored, so the session may pass every
    /// one along.
    pub fn hear(&mut self, signal: &Signal) {
        match signal {
            Signal::Stored { key, value } if is_ours(key) => {
                if key != FLIGHT_KEY || best_flight::open(value).is_some() {
                    self.kept.insert(key.clone(), value.clone());
                    self.recall();
                }
            }
            Signal::Forgetful => self.forgetful = true,
            Signal::NotStored { key } => {
                self.unsaved |=
                    Part::VITAL.iter().any(|part| self.seat.key(*part) == *key);
            }
            _ => {}
        }
    }

    /// Moves to a seat. All `Flag` and `Stored` signals arrive before the
    /// first frame in no promised order, so this may come before or after
    /// what was stored.
    pub fn sit(&mut self, seat: Seat) {
        self.seat = seat;
        self.recall();
    }

    pub fn seat(&self) -> Seat {
        self.seat
    }

    /// What this seat's two slots hold: the last good save, and why any slot
    /// was refused.
    pub fn saved(&self) -> &Saved {
        &self.saved
    }

    /// The run CONTINUE would pick up: the last good save, unless that run is
    /// over. A run saved on the pause screen comes back paused.
    pub fn run_to_continue(&self) -> Option<&State> {
        let (state, _) = self.saved.run.as_ref()?;
        (state.shell != Shell::GameOver).then_some(state)
    }

    /// The flight that was saved with the run, as it was given to `save_run`. A
    /// save that was cut off may have left it older or newer than the run.
    pub fn flight_so_far(&self) -> Option<&str> {
        self.kept.get(&self.seat.key(Part::Flight)).map(String::as_str)
    }

    /// Saves the run, and its `flight` from the first tick if that is on
    /// record. The old game saved at NEW RUN, at every `Event::Checkpoint` and
    /// when the page was hidden; a finished run is saved too, and is then no
    /// longer one to continue.
    pub fn save_run(&mut self, state: &State, flight: Option<&str>) {
        let text = run::write(state);
        // As the old game did, read the save back before trusting it: a state
        // the reader would refuse must not take the place of a good save.
        let good = run::read(&text).as_ref() == Ok(state);
        self.unsaved = self.forgetful || !good;
        if !good {
            return;
        }
        match flight.filter(|flight| flight.len() <= FLIGHT_LIMIT_BYTES) {
            Some(flight) => {
                self.store(self.seat.key(Part::Flight), flight.to_string())
            }
            None => self.forget(&self.seat.key(Part::Flight)),
        }
        let slot = self.saved.next_slot();
        self.store(self.seat.key(Part::Slot(slot)), text);
        self.store(self.seat.key(Part::Pointer), slot.name().to_string());
        self.recall();
    }

    /// Forgets this seat's run in progress.
    pub fn clear_run(&mut self) {
        for part in Part::ALL {
            self.forget(&self.seat.key(part));
        }
        self.saved = Saved::default();
    }

    pub fn records(&self) -> &Records {
        &self.records
    }

    /// Enters a finished run in the records and says where it came in.
    pub fn record(&mut self, run: Run) -> Standing {
        let standing = self.records.enter(run);
        if standing.place.is_some() {
            self.store(TABLE_KEY.to_string(), self.records.table_text());
        }
        if standing.best {
            self.store(
                RECORDS_KEY.to_string(),
                self.records.old_records_text(),
            );
        }
        standing
    }

    pub fn settings(&self) -> Settings {
        self.settings
    }

    pub fn set_settings(&mut self, settings: Settings) {
        if settings != self.settings {
            self.settings = settings;
            self.store(SETTINGS_KEY.to_string(), settings.written());
        }
    }

    /// The best flight on record, exactly as it was given to
    /// `keep_best_flight`.
    pub fn best_flight(&self) -> Option<&str> {
        best_flight::unsealed(self.kept.get(FLIGHT_KEY)?)
    }

    /// Keeps a flight as the best on record, in place of the one before.
    /// Returns false, and keeps the one before, if it is longer than
    /// `FLIGHT_LIMIT_BYTES`.
    pub fn keep_best_flight(&mut self, flight: &str) -> bool {
        let sealed = best_flight::seal(flight);
        let kept = sealed.is_some();
        if let Some(sealed) = sealed {
            self.store(FLIGHT_KEY.to_string(), sealed);
        }
        kept
    }

    /// The host cannot store anything. The game remembers all the same until
    /// the tab closes; the old title screen said SAVES ARE OFF.
    pub fn is_forgetful(&self) -> bool {
        self.forgetful
    }

    /// The run as it was last saved will not outlive the tab: the player should
    /// know.
    pub fn run_at_risk(&self) -> bool {
        self.unsaved
    }

    /// What the host should store and forget, oldest first. Each request is
    /// handed over once.
    pub fn requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }

    /// Reads again everything that is read from stored text.
    fn recall(&mut self) {
        let part = |part: Part| {
            self.kept.get(&self.seat.key(part)).map(String::as_str)
        };
        self.saved = Saved::read(
            part(Part::Slot(Slot::A)),
            part(Part::Slot(Slot::B)),
            part(Part::Pointer),
        );
        let shared = |key: &str| self.kept.get(key).map(String::as_str);
        self.records = Records::read(shared(RECORDS_KEY), shared(TABLE_KEY));
        self.settings = Settings::read(shared(SETTINGS_KEY));
    }

    fn store(&mut self, key: String, value: String) {
        if !self.forgetful {
            self.requests.push(Request::Store {
                key: key.clone(),
                value: value.clone(),
            });
        }
        self.kept.insert(key, value);
    }

    fn forget(&mut self, key: &str) {
        if self.kept.remove(key).is_some() && !self.forgetful {
            self.requests.push(Request::Forget { key: key.to_string() });
        }
    }
}

/// Whether a stored key is one the game keeps something under.
fn is_ours(key: &str) -> bool {
    let seated = || {
        Seat::BOTH
            .iter()
            .any(|seat| Part::ALL.iter().any(|part| seat.key(*part) == key))
    };
    SHARED_KEYS.contains(&key) || seated()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::state::Flap;
    use crate::sim::{Input, digest, step};

    /// The flight the old game's save tests fly.
    fn input(tick: i64) -> Input {
        let flap = (tick % 9 == 0).then_some(Flap::Straight);
        Input {
            left: tick % 90 < 30,
            right: tick % 90 > 60,
            flap,
            ..Input::default()
        }
    }

    fn fly(state: &mut State, ticks: std::ops::Range<i64>) {
        for tick in ticks {
            step(state, &input(tick));
        }
    }

    /// A host's storage: it does what the requests say and nothing else.
    #[derive(Clone, PartialEq, Debug, Default)]
    struct Storage(BTreeMap<String, String>);

    impl Storage {
        fn carry_out(&mut self, memory: &mut Memory) {
            for request in memory.requests() {
                match request {
                    Request::Store { key, value } => self.0.insert(key, value),
                    Request::Forget { key } => self.0.remove(&key),
                    other => panic!("memory asked the host for {other:?}"),
                };
            }
        }

        /// The next visit: a new memory told everything that was stored.
        fn visit(&self, seat: Seat) -> Memory {
            let mut memory = Memory::default();
            memory.sit(seat);
            for (key, value) in &self.0 {
                memory.hear(&Signal::Stored {
                    key: key.clone(),
                    value: value.clone(),
                });
            }
            memory
        }

        fn key(&self, key: &str) -> Option<&str> {
            self.0.get(key).map(String::as_str)
        }
    }

    const A: &str = "struthio.arcade.v1.run.A";
    const B: &str = "struthio.arcade.v1.run.B";
    const POINTER: &str = "struthio.arcade.v1.run.active";

    /// Two saves of one run, 600 ticks apart, as the old game's save test makes
    /// them.
    fn two_saves() -> (Storage, State, State) {
        let (mut storage, mut memory) = (Storage::default(), Memory::default());
        let mut state = State::new(5);
        fly(&mut state, 0..3000);
        memory.save_run(&state, None);
        storage.carry_out(&mut memory);
        let first = state.clone();
        fly(&mut state, 3000..3600);
        memory.save_run(&state, None);
        storage.carry_out(&mut memory);
        (storage, first, state)
    }

    // ---- what the old game promised of its saves
    // -----------------------------------------

    #[test]
    fn saves_alternate_between_the_slots_and_the_latest_is_restored() {
        let (mut storage, mut memory) = (Storage::default(), Memory::default());
        assert_eq!(
            memory.saved(),
            &Saved::default(),
            "empty storage holds nothing"
        );
        let mut state = State::new(5);
        fly(&mut state, 0..3000);
        memory.save_run(&state, None);
        storage.carry_out(&mut memory);
        assert_eq!(
            storage.key(POINTER),
            Some("A"),
            "the first save goes to slot A"
        );
        fly(&mut state, 3000..3600);
        memory.save_run(&state, None);
        storage.carry_out(&mut memory);
        assert_eq!(
            storage.key(POINTER),
            Some("B"),
            "the second save goes to slot B"
        );
        assert_eq!(
            storage.visit(Seat::Web).saved().run,
            Some((state, Slot::B))
        );
    }

    #[test]
    fn a_restored_run_continues_exactly_as_the_run_that_was_saved() {
        let (storage, _, mut flown_on) = two_saves();
        let mut restored = storage
            .visit(Seat::Web)
            .run_to_continue()
            .expect("a run to continue")
            .clone();
        fly(&mut flown_on, 3600..6000);
        fly(&mut restored, 3600..6000);
        assert_eq!(
            digest::state_json(&restored),
            digest::state_json(&flown_on)
        );
    }

    #[test]
    fn a_changed_save_fails_its_checksum_and_the_other_slot_is_read() {
        let (mut storage, first, second) = two_saves();
        let cheat = storage.key(B).unwrap().replace(
            &format!("\"score\":{}", second.score),
            &format!("\"score\":{}", second.score + 1000),
        );
        assert_ne!(Some(cheat.as_str()), storage.key(B));
        storage.0.insert(B.into(), cheat);
        let saved = storage.visit(Seat::Web).saved().clone();
        assert_eq!(saved.run, Some((first, Slot::A)));
        assert_eq!(saved.refused, [None, Some(run::Rejected::Checksum)]);
    }

    #[test]
    fn junk_in_both_slots_is_refused_and_not_restored() {
        let (mut storage, ..) = two_saves();
        let good = storage.key(B).unwrap().to_string();
        storage.0.insert(
            A.into(),
            r#"{"format":"struthio-arcade-save","version":1,"payload":{}}"#
                .into(),
        );
        storage.0.insert(B.into(), "not json".into());
        let memory = storage.visit(Seat::Web);
        assert_eq!(memory.saved().run, None);
        assert_eq!(
            memory.saved().refused,
            [Some(run::Rejected::Schema), Some(run::Rejected::Parse)]
        );
        assert_eq!(memory.run_to_continue(), None);
        storage.0.insert(
            A.into(),
            good.replace("struthio-arcade-save", "struthio-save"),
        );
        assert_eq!(
            storage.visit(Seat::Web).saved().refused[0],
            Some(run::Rejected::UnknownFormat)
        );
    }

    #[test]
    fn clearing_the_run_empties_the_slots() {
        let (mut storage, ..) = two_saves();
        let mut memory = storage.visit(Seat::Web);
        memory.clear_run();
        assert_eq!(memory.saved(), &Saved::default());
        storage.carry_out(&mut memory);
        assert_eq!(storage, Storage::default());
        assert_eq!(storage.visit(Seat::Web).saved(), &Saved::default());
    }

    // ---- torn writes
    // -------------------------------------------------------------------

    #[test]
    fn a_save_cut_off_at_any_request_leaves_a_good_save_behind() {
        let (storage, _, second) = two_saves();
        let mut memory = storage.visit(Seat::Web);
        let mut third = second.clone();
        fly(&mut third, 3600..4200);
        memory.save_run(&third, None);
        let requests = memory.requests();
        assert_eq!(requests.len(), 2, "a save is the slot, then the pointer");
        let Request::Store { key, value } = &requests[0] else {
            panic!("the slot is stored first")
        };
        assert_eq!(key, A, "the slot the pointer does not name");

        let mut slot_only = storage.clone();
        slot_only.0.insert(key.clone(), value.clone());
        assert_eq!(
            slot_only.visit(Seat::Web).saved().run,
            Some((second.clone(), Slot::B)),
            "the pointer never moved"
        );

        for cut in (0..value.len()).step_by(97) {
            let mut torn = storage.clone();
            torn.0.insert(key.clone(), value[..cut].to_string());
            let saved = torn.visit(Seat::Web).saved().clone();
            assert_eq!(
                saved.run,
                Some((second.clone(), Slot::B)),
                "slot A cut to {cut} bytes"
            );
            assert_eq!(
                saved.next_slot(),
                Slot::A,
                "the next save goes over the torn one"
            );
        }

        let mut whole = storage;
        whole.0.insert(key.clone(), value.clone());
        whole.0.insert(POINTER.into(), "A".into());
        assert_eq!(whole.visit(Seat::Web).saved().run, Some((third, Slot::A)));
    }

    #[test]
    fn with_the_pointer_lost_the_next_save_spares_the_only_good_slot() {
        let (mut storage, first, _) = two_saves();
        storage.0.remove(POINTER);
        storage.0.insert(B.into(), "torn".into());
        let mut memory = storage.visit(Seat::Web);
        assert_eq!(memory.saved().run, Some((first.clone(), Slot::A)));
        let mut next = first;
        fly(&mut next, 3000..3300);
        memory.save_run(&next, None);
        let requests = memory.requests();
        assert!(
            matches!(&requests[0], Request::Store { key, .. } if key == B),
            "slot A still holds the last good save"
        );
        assert!(
            matches!(&requests[1], Request::Store { key, value } if key == POINTER && value == "B")
        );
        assert_eq!(
            memory.saved(),
            &Saved { run: Some((next, Slot::B)), refused: [None, None] },
            "the torn slot is mended"
        );
    }

    // ---- a run that is over, a host that forgets
    // ---------------------------------------

    #[test]
    fn a_finished_run_is_saved_but_is_not_one_to_continue() {
        let mut memory = Memory::default();
        let over = State { shell: Shell::GameOver, ..State::new(3) };
        memory.save_run(&over, None);
        assert_eq!(memory.saved().run, Some((over, Slot::A)));
        assert_eq!(memory.run_to_continue(), None);
        let paused = State { shell: Shell::Pause, ..State::new(3) };
        memory.save_run(&paused, None);
        assert_eq!(memory.run_to_continue(), Some(&paused));
    }

    #[test]
    fn a_forgetful_host_is_asked_for_nothing_and_the_visit_still_remembers() {
        let mut memory = Memory::default();
        memory.hear(&Signal::Forgetful);
        assert!(memory.is_forgetful());
        assert!(!memory.run_at_risk(), "nothing has gone unsaved yet");
        let state = State::new(9);
        memory.save_run(&state, None);
        memory
            .set_settings(Settings { scanlines: true, ..Settings::default() });
        assert!(memory.keep_best_flight("a flight"));
        memory.record(Run {
            score: 700,
            round: 1,
            rivals: 2,
            deaths: 1,
            date: "today".into(),
            daily: false,
        });
        assert_eq!(memory.requests(), []);
        assert_eq!(memory.run_to_continue(), Some(&state));
        assert!(memory.settings().scanlines);
        assert_eq!(memory.best_flight(), Some("a flight"));
        assert_eq!(memory.records().best().map(|run| run.score), Some(700));
        assert!(memory.run_at_risk(), "the save will not outlive the tab");
    }

    #[test]
    fn a_save_the_host_had_no_room_for_puts_the_run_at_risk_until_the_next_one()
    {
        let mut memory = Memory::default();
        let not_stored = |part: &str| Signal::NotStored {
            key: format!("{NAMESPACE}.{part}"),
        };
        memory.save_run(&State::new(9), Some("a flight"));
        for spared in ["run.flight", "settings", "desk.run.A", "run.C"] {
            memory.hear(&not_stored(spared));
            assert!(
                !memory.run_at_risk(),
                "a run is no worse off without {spared}"
            );
        }
        for part in ["run.A", "run.B", "run.active"] {
            memory.hear(&not_stored(part));
            assert!(memory.run_at_risk(), "{part}");
            memory.save_run(&State::new(9), None);
            assert!(!memory.run_at_risk());
        }
    }

    #[test]
    fn a_run_is_saved_with_its_flight_and_the_flight_before_the_run() {
        let (mut storage, mut memory) = (Storage::default(), Memory::default());
        memory.save_run(&State::new(9), Some("the way here"));
        let requests = memory.requests();
        let keys = requests.iter().map(|request| match request {
            Request::Store { key, .. } => key.strip_prefix(NAMESPACE).unwrap(),
            other => panic!("saving a run asked the host for {other:?}"),
        });
        // Cut off after any of them, the flight reaches as far as the run or
        // further.
        assert_eq!(
            keys.collect::<Vec<_>>(),
            [".run.flight", ".run.A", ".run.active"]
        );

        memory.save_run(&State::new(9), Some("the way here"));
        storage.carry_out(&mut memory);
        assert_eq!(
            storage.visit(Seat::Web).flight_so_far(),
            Some("the way here")
        );
        assert_eq!(storage.visit(Seat::Desk).flight_so_far(), None);
        memory.save_run(&State::new(9), None);
        storage.carry_out(&mut memory);
        assert_eq!(
            storage.visit(Seat::Web).flight_so_far(),
            None,
            "it was not the way to this one"
        );

        memory.save_run(
            &State::new(9),
            Some(&"x".repeat(FLIGHT_LIMIT_BYTES + 1)),
        );
        assert_eq!(memory.flight_so_far(), None);
        assert!(!memory.run_at_risk());
    }

    #[test]
    fn a_state_the_reader_would_refuse_is_not_saved_over_a_good_one() {
        let mut memory = Memory::default();
        let good = State::new(9);
        memory.save_run(&good, None);
        memory.requests();
        let mut impossible = good.clone();
        impossible.lives = 99;
        memory.save_run(&impossible, None);
        assert_eq!(memory.requests(), []);
        assert_eq!(memory.run_to_continue(), Some(&good));
        assert!(memory.run_at_risk());
    }

    // ---- records, settings, the best flight
    // --------------------------------------------

    #[test]
    fn records_settings_and_the_best_flight_come_back_on_the_next_visit() {
        let (mut storage, mut memory) = (Storage::default(), Memory::default());
        let run = Run {
            score: 4250,
            round: 2,
            rivals: 9,
            deaths: 3,
            date: "2026-12-25".into(),
            daily: true,
        };
        assert_eq!(
            memory.record(run.clone()),
            Standing { place: Some(0), best: true }
        );
        let settings = Settings {
            sound: Volume::new(7),
            vibration: false,
            ..Settings::default()
        };
        memory.set_settings(settings);
        let flight = "seed 7\n".to_string() + &"AAEC//8=\n".repeat(5000);
        assert!(memory.keep_best_flight(&flight));
        storage.carry_out(&mut memory);
        let keys: Vec<&str> = storage.0.keys().map(String::as_str).collect();
        let expected = ["flight", "records", "settings", "table"]
            .map(|name| format!("{NAMESPACE}.{name}"));
        assert_eq!(keys, expected);

        for seat in Seat::BOTH {
            let again = storage.visit(seat);
            assert_eq!(again.records().table(), std::slice::from_ref(&run));
            assert_eq!(again.settings(), settings);
            assert_eq!(again.best_flight(), Some(flight.as_str()));
        }
    }

    #[test]
    fn settings_are_stored_only_when_they_change() {
        let mut memory = Memory::default();
        memory.set_settings(Settings::default());
        assert_eq!(memory.requests(), []);
        memory.set_settings(Settings { shake: false, ..Settings::default() });
        assert_eq!(memory.requests().len(), 1);
    }

    #[test]
    fn a_run_outside_the_table_changes_nothing_and_one_below_the_best_leaves_the_old_record_alone()
     {
        let mut memory = Memory::default();
        let scoring = |score| Run {
            score,
            round: 1,
            rivals: 0,
            deaths: 0,
            date: String::new(),
            daily: false,
        };
        memory.record(scoring(9000));
        assert_eq!(
            memory.requests().len(),
            2,
            "the table, and the old game's best"
        );
        memory.record(scoring(8000));
        let requests = memory.requests();
        assert!(
            matches!(requests.as_slice(), [Request::Store { key, .. }] if key == TABLE_KEY)
        );
        memory.record(scoring(0));
        assert_eq!(memory.requests(), []);
    }

    #[test]
    fn a_best_flight_that_comes_back_damaged_is_dropped_and_one_too_long_is_not_kept()
     {
        let mut memory = Memory::default();
        assert!(memory.keep_best_flight("the first flight"));
        let Some(Request::Store { key, value }) = memory.requests().pop()
        else {
            panic!("the flight is stored")
        };
        let mut next_visit = Memory::default();
        next_visit.hear(&Signal::Stored {
            key: key.clone(),
            value: value.replace("first", "worst"),
        });
        assert_eq!(next_visit.best_flight(), None);
        next_visit.hear(&Signal::Stored { key, value });
        assert_eq!(next_visit.best_flight(), Some("the first flight"));

        assert!(!memory.keep_best_flight(&"x".repeat(FLIGHT_LIMIT_BYTES + 1)));
        assert_eq!(memory.best_flight(), Some("the first flight"));
        assert_eq!(memory.requests(), []);
    }

    #[test]
    fn keys_that_are_not_the_games_are_ignored() {
        let mut memory = Memory::default();
        for key in [
            "struthio.arcade.v1.run.C",
            "struthio.arcade.v2.run.A",
            "struthio.arcade.reloadedFor",
            "run.A",
            "",
        ] {
            memory.hear(&Signal::Stored {
                key: key.into(),
                value: run::write(&State::new(1)),
            });
        }
        assert_eq!(memory, Memory::default());
    }

    // ---- the desk
    // ----------------------------------------------------------------------

    #[test]
    fn the_desk_flag_is_read_as_the_old_game_read_it() {
        for yes in ["", "1", "true", "ON", "Yes"] {
            assert_eq!(Seat::from_flag(yes), Seat::Desk, "desk={yes}");
        }
        for no in ["0", "off", "no", "2", "x", " "] {
            assert_eq!(Seat::from_flag(no), Seat::Web, "desk={no}");
        }
    }

    #[test]
    fn the_desk_has_a_run_of_its_own_and_shares_the_records() {
        let (mut storage, _, web_run) = two_saves();
        let mut web = storage.visit(Seat::Web);
        web.record(Run {
            score: 4250,
            round: 2,
            rivals: 9,
            deaths: 3,
            date: "2026-12-25".into(),
            daily: false,
        });
        storage.carry_out(&mut web);
        let web_before = storage.clone();

        let mut desk = storage.visit(Seat::Desk);
        assert_eq!(
            desk.saved(),
            &Saved::default(),
            "the desk sees no saved run: it starts fresh"
        );
        assert_eq!(
            desk.records(),
            web.records(),
            "the desk reads the web's records"
        );

        let mut state = State::new(7);
        for tick in 0..3 {
            step(&mut state, &input(tick));
            desk.save_run(&state, None);
            storage.carry_out(&mut desk);
            assert_eq!(
                storage.visit(Seat::Desk).run_to_continue(),
                Some(&state)
            );
        }
        assert_eq!(
            storage.visit(Seat::Web).run_to_continue(),
            Some(&web_run),
            "the web run is where it was left"
        );
        let desk_keys: Vec<&String> = storage
            .0
            .keys()
            .filter(|key| !web_before.0.contains_key(*key))
            .collect();
        assert_eq!(desk_keys.len(), 3);
        assert!(
            desk_keys
                .iter()
                .all(|key| key.starts_with("struthio.arcade.v1.desk.")),
            "{desk_keys:?}"
        );

        let mut desk = storage.visit(Seat::Desk);
        desk.clear_run();
        storage.carry_out(&mut desk);
        assert_eq!(
            storage, web_before,
            "clearing the desk run leaves the web's save and the records untouched"
        );

        desk.record(Run {
            score: 9999,
            round: 4,
            rivals: 20,
            deaths: 1,
            date: "2026-12-26".into(),
            daily: false,
        });
        storage.carry_out(&mut desk);
        assert_eq!(
            storage.visit(Seat::Web).records().best().map(|run| run.score),
            Some(9999),
            "a desk record is shared"
        );
    }

    #[test]
    fn sitting_down_after_the_stored_signals_reads_the_same_as_before_them() {
        let (mut storage, ..) = two_saves();
        let mut desk = storage.visit(Seat::Desk);
        desk.save_run(&State::new(7), None);
        storage.carry_out(&mut desk);
        for seat in Seat::BOTH {
            let mut late = storage.visit(Seat::Web);
            late.sit(seat);
            let mut later = storage.visit(Seat::Desk);
            later.sit(seat);
            assert_eq!(late, storage.visit(seat));
            assert_eq!(later, storage.visit(seat));
        }
    }
}
