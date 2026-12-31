//! Translate UIKit's temporary object addresses into distinct finger lifetimes.
//! This contains no FFI. Run with rustc --test on any desktop platform.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub(crate) enum Phase {
    Began,
    Moved,
    Ended,
    Cancelled,
}
#[derive(Default)]
pub(crate) struct Contacts {
    // There are at most a handful of simultaneous contacts.
    live: Vec<(usize, u64)>,
    next: u64,
}
impl Contacts {
    pub(crate) fn reset(&mut self) {
        self.live.clear();
    }

    pub(crate) fn changed(&mut self, address: usize, phase: Phase) -> Option<u64> {
        let index = self.live.iter().position(|&(key, _)| key == address);
        match phase {
            Phase::Began if index.is_some() => None,
            Phase::Began => {
                self.next = self.next.wrapping_add(1);
                self.live.push((address, self.next));
                Some(self.next)
            }
            Phase::Moved => Some(self.live[index?].1),
            Phase::Ended | Phase::Cancelled => Some(self.live.swap_remove(index?).1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Contacts, Phase::*};

    #[test]
    fn fingers_remain_independent_and_reused_addresses_get_fresh_ids() {
        let mut ids = Contacts::default();
        let left = ids.changed(10, Began).unwrap();
        let right = ids.changed(20, Began).unwrap();
        assert_ne!(left, right);
        assert_eq!(ids.changed(20, Began), None);
        assert_eq!(ids.changed(10, Ended), Some(left));
        assert_eq!(ids.changed(20, Moved), Some(right));
        assert_ne!(ids.changed(10, Began).unwrap(), left);
        assert_eq!(ids.changed(20, Cancelled), Some(right));
        assert_eq!(ids.changed(20, Ended), None);
    }

    #[test]
    fn interruptions_discard_stale_events() {
        let mut ids = Contacts::default();
        let first = ids.changed(1, Began).unwrap();
        ids.reset();
        assert_eq!(ids.changed(1, Moved), None);
        assert_eq!(ids.changed(1, Ended), None);
        assert_ne!(ids.changed(1, Began).unwrap(), first);
    }
}
