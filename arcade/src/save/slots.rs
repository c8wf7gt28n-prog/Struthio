//! Two slots and a pointer. Each save goes to the slot that does not hold the
//! last good one, and only then is the pointer moved there: a tab closed half
//! way through a write costs that write and never the save before it.
use super::run::{self, Rejected};
use crate::sim::State;

/// One of the two places a run is saved in turn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    A,
    B,
}

impl Slot {
    /// What the pointer holds when it names this slot.
    pub fn name(self) -> &'static str {
        match self {
            Slot::A => "A",
            Slot::B => "B",
        }
    }

    pub fn other(self) -> Slot {
        match self {
            Slot::A => Slot::B,
            Slot::B => Slot::A,
        }
    }
}

/// What the two slots turned out to hold.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Saved {
    /// The last good save, and the slot it was read from.
    pub run: Option<(State, Slot)>,
    /// Why a slot that held something was not read: A, then B. An empty slot
    /// was not refused.
    pub refused: [Option<Rejected>; 2],
}

impl Saved {
    /// Reads the slots as the old game did. Of two good saves it is the one the
    /// pointer names; with no good pointer, the later one (A when they are
    /// level).
    pub fn read(
        a: Option<&str>,
        b: Option<&str>,
        pointer: Option<&str>,
    ) -> Saved {
        let (a, a_refused) = read_slot(a);
        let (b, b_refused) = read_slot(b);
        let run = match (a, b) {
            (Some(a), Some(b)) => {
                let it_is_a = match pointer {
                    Some("A") => true,
                    Some("B") => false,
                    _ => a.tick >= b.tick,
                };
                Some(if it_is_a { (a, Slot::A) } else { (b, Slot::B) })
            }
            (Some(a), None) => Some((a, Slot::A)),
            (None, Some(b)) => Some((b, Slot::B)),
            (None, None) => None,
        };
        Saved { run, refused: [a_refused, b_refused] }
    }

    /// The slot the next save belongs in: never the one holding the last good
    /// save.
    pub fn next_slot(&self) -> Slot {
        self.run.as_ref().map_or(Slot::A, |(_, slot)| slot.other())
    }
}

/// The run a slot holds, or else why it was refused; an empty one has neither.
fn read_slot(text: Option<&str>) -> (Option<State>, Option<Rejected>) {
    match text.map(run::read) {
        Some(Ok(state)) => (Some(state), None),
        Some(Err(why)) => (None, Some(why)),
        None => (None, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at_tick(tick: i64) -> (State, String) {
        let state = State { tick, ..State::new(3) };
        let text = run::write(&state);
        (state, text)
    }

    #[test]
    fn empty_slots_hold_no_run_and_refuse_nothing() {
        assert_eq!(Saved::read(None, None, None), Saved::default());
        assert_eq!(Saved::read(None, None, Some("A")).next_slot(), Slot::A);
    }

    #[test]
    fn the_pointer_chooses_between_two_good_saves() {
        let ((early, early_text), (late, late_text)) =
            (at_tick(10), at_tick(20));
        let both = |pointer| {
            Saved::read(Some(&early_text), Some(&late_text), pointer).run
        };
        assert_eq!(both(Some("A")), Some((early.clone(), Slot::A)));
        assert_eq!(both(Some("B")), Some((late.clone(), Slot::B)));
        assert_eq!(
            both(None),
            Some((late.clone(), Slot::B)),
            "no pointer: the later save"
        );
        assert_eq!(
            both(Some("C")),
            Some((late, Slot::B)),
            "a pointer to nowhere: the later save"
        );
        let level = Saved::read(Some(&early_text), Some(&early_text), None).run;
        assert_eq!(level, Some((early, Slot::A)), "level: A");
    }

    #[test]
    fn a_bad_slot_is_passed_over_whatever_the_pointer_says() {
        let (state, text) = at_tick(10);
        let saved = Saved::read(Some("torn {"), Some(&text), Some("A"));
        assert_eq!(saved.run, Some((state.clone(), Slot::B)));
        assert_eq!(saved.refused, [Some(Rejected::Parse), None]);
        assert_eq!(
            saved.next_slot(),
            Slot::A,
            "the next save must not land on the only good one"
        );
        let saved = Saved::read(Some(&text), Some(""), None);
        assert_eq!(saved.run, Some((state, Slot::A)));
        assert_eq!(saved.next_slot(), Slot::B);
    }

    #[test]
    fn two_bad_slots_hold_no_run_and_say_why() {
        let saved = Saved::read(
            Some("not json"),
            Some(r#"{"format":"struthio-save","version":1}"#),
            Some("B"),
        );
        assert_eq!(saved.run, None);
        assert_eq!(
            saved.refused,
            [Some(Rejected::Parse), Some(Rejected::UnknownFormat)]
        );
    }
}
