//! Two slots and a pointer. Each save goes to the slot the pointer does not
//! name, and only then is the pointer moved: a tab closed half way through a
//! write costs that write and never the save before it.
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
    /// Reads the slots as the old game did: the slot the pointer names if it
    /// is good; with no good pointer, the later of two good saves (A when
    /// they are level), or the only good one.
    pub fn read(
        a: Option<&str>,
        b: Option<&str>,
        pointer: Option<&str>,
    ) -> Saved {
        let [a, b] = [a, b].map(|text| text.map(run::read));
        let refused = [&a, &b].map(|slot| {
            slot.as_ref().and_then(|read| read.as_ref().err().copied())
        });
        let pointed = match pointer {
            Some("A") => Some(Slot::A),
            Some("B") => Some(Slot::B),
            _ => None,
        };
        let [a, b] = [a, b].map(|slot| slot.and_then(Result::ok));
        let slot = match (&a, &b, pointed) {
            (Some(_), _, Some(Slot::A)) | (Some(_), None, _) => Some(Slot::A),
            (_, Some(_), Some(Slot::B)) | (None, Some(_), _) => Some(Slot::B),
            (Some(a), Some(b), _) => {
                Some(if a.tick >= b.tick { Slot::A } else { Slot::B })
            }
            (None, None, _) => None,
        };
        let run = slot.and_then(|slot| {
            Some((if slot == Slot::A { a } else { b }?, slot))
        });
        Saved { run, refused }
    }

    /// The slot the next save belongs in: never the one holding the last good
    /// save.
    pub fn next_slot(&self) -> Slot {
        self.run.as_ref().map_or(Slot::A, |(_, slot)| slot.other())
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
