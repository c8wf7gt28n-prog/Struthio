//! Proof that a flight read from storage is what it says it is: it is flown
//! again from its seed and must come to the score and the round it claims.
//! Until then it is not trusted, and no ghost is made of it.
use super::{Flight, Summary};
use crate::sim::{Input, State, step};

/// A flight read from text, being flown again to prove it. Flying a long
/// flight takes a moment, so it is flown a slice at a time:
///
/// ```
/// # use struthio::flight::{self, Proof, Recorder};
/// # let text = Recorder::new(1).flight().expect("whole").to_text();
/// let mut unproven = flight::read(&text).ok();
/// let mut best = None;
/// // Each frame, while there is a flight to prove:
/// if let Some(claim) = unproven.take() {
///     match claim.fly(2_000) {
///         Proof::Pending(rest) => unproven = Some(rest),
///         Proof::Trusted(flight) => best = Some(flight),
///         Proof::Refused => {}
///     }
/// }
/// assert!(best.is_some());
/// ```
#[derive(Clone, Debug)]
pub struct Verification {
    claim: Flight,
    /// On the heap, so that a proof is small to hand back.
    state: Box<State>,
    flown: usize,
}

/// How the proof of a flight stands after a slice of it.
#[derive(Clone, Debug)]
pub enum Proof {
    /// There are ticks still to fly.
    Pending(Verification),
    /// It flew to the score and the round it claimed.
    Trusted(Flight),
    /// It flew somewhere else: it is not a flight of this game's rules.
    Refused,
}

impl Verification {
    pub(super) fn of(claim: Flight) -> Verification {
        let state = Box::new(State::new(claim.seed));
        Verification { claim, state, flown: 0 }
    }

    /// The seed the flight says it began from.
    pub fn seed(&self) -> u32 {
        self.claim.seed
    }

    /// The inputs the flight holds, first to last.
    pub fn inputs(&self) -> impl ExactSizeIterator<Item = Input> + '_ {
        self.claim.inputs()
    }

    /// What the flight says it came to. Not yet proven.
    pub fn summary(&self) -> Summary {
        self.claim.summary
    }

    /// How many ticks are still to fly.
    pub fn ticks_left(&self) -> usize {
        self.claim.inputs.len() - self.flown
    }

    /// Flies up to `ticks` more ticks of the flight.
    pub fn fly(mut self, ticks: usize) -> Proof {
        for byte in self.claim.inputs[self.flown..].iter().take(ticks) {
            step(&mut self.state, &Input::from_byte(*byte));
            self.flown += 1;
        }
        let claimed = self.claim.summary;
        if self.ticks_left() > 0 {
            Proof::Pending(self)
        } else if Summary::of(&self.state, claimed.ranked) == claimed {
            Proof::Trusted(self.claim)
        } else {
            Proof::Refused
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::tests::flown;

    fn proof_in_slices(
        mut claim: Verification,
        slice: usize,
    ) -> (Proof, usize) {
        let mut slices = 0;
        loop {
            slices += 1;
            match claim.fly(slice) {
                Proof::Pending(rest) => claim = rest,
                proof => return (proof, slices),
            }
        }
    }

    #[test]
    fn a_recorded_flight_is_trusted_whatever_the_slice() {
        let flight = flown(31, 5000).1.flight().expect("whole");
        for (slice, slices) in [(1, 5000), (999, 6), (5000, 1), (usize::MAX, 1)]
        {
            let claim = Verification::of(flight.clone());
            assert_eq!(claim.ticks_left(), 5000);
            let (proof, taken) = proof_in_slices(claim, slice);
            assert!(
                matches!(proof, Proof::Trusted(trusted) if trusted == flight)
            );
            assert_eq!(taken, slices);
        }
    }

    #[test]
    fn a_flight_of_no_ticks_is_trusted_at_once() {
        let flight = flown(31, 0).1.flight().expect("whole");
        assert!(matches!(Verification::of(flight).fly(0), Proof::Trusted(_)));
    }

    #[test]
    fn a_flight_that_claims_more_than_it_flew_is_refused() {
        let honest = flown(31, 5000).1.flight().expect("whole");
        let mut richer = honest.clone();
        richer.summary.score += 250;
        let mut further = honest.clone();
        further.summary.round += 1;
        let elsewhere = Flight { seed: 32, ..honest };
        for claim in [richer, further, elsewhere] {
            assert!(matches!(
                proof_in_slices(Verification::of(claim), 1200).0,
                Proof::Refused
            ));
        }
    }
}
