//! Proof that a flight read from storage is what it says it is: it is flown
//! again from its seed and must come to the score and the round it claims.
//! Until then it is not trusted, and no ghost is made of it.
use super::{Flight, Summary};
use crate::sim::{Input, State, step};

/// A flight read from text, being flown again to prove it. Flying a long
/// flight takes a moment, so it is flown a slice at a time:
///
/// ```
/// # use struthio::flight::{self, Recorder, Verdict};
/// # let text = Recorder::new(1).flight().expect("recorded from its first tick").to_text();
/// let mut proof = Some(flight::read(&text).expect("the text is undamaged"));
/// let mut best = None;
/// // Each frame, while there is a proof to finish:
/// match proof.take().map(|proof| proof.fly(2_000)) {
///     Some(Verdict::Pending(more)) => proof = Some(more),
///     Some(Verdict::Trusted(flight)) => best = Some(flight),
///     Some(Verdict::Refused) | None => {}
/// }
/// assert!(best.is_some());
/// ```
#[derive(Clone, Debug)]
pub struct Verification {
    claim: Flight,
    /// On the heap, so that a verdict is small to hand back.
    state: Box<State>,
    flown: usize,
}

/// How a flight's proof stands after a slice of it.
#[derive(Clone, Debug)]
pub enum Verdict {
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
        self.claim.summary()
    }

    /// How many ticks are still to fly.
    pub fn ticks_left(&self) -> usize {
        self.claim.inputs.len() - self.flown
    }

    /// Flies up to `ticks` more ticks of the flight.
    pub fn fly(mut self, ticks: usize) -> Verdict {
        let slice = self.flown
            ..self.claim.inputs.len().min(self.flown.saturating_add(ticks));
        for byte in &self.claim.inputs[slice.clone()] {
            step(&mut self.state, &Input::from_byte(*byte));
        }
        self.flown = slice.end;
        if self.ticks_left() > 0 {
            Verdict::Pending(self)
        } else if self.claim.lands_at(&self.state) {
            Verdict::Trusted(self.claim)
        } else {
            Verdict::Refused
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::tests::flown;

    fn verdict_in_slices(
        mut proof: Verification,
        slice: usize,
    ) -> (Verdict, usize) {
        let mut slices = 0;
        loop {
            slices += 1;
            match proof.fly(slice) {
                Verdict::Pending(more) => proof = more,
                verdict => return (verdict, slices),
            }
        }
    }

    #[test]
    fn a_recorded_flight_is_trusted_whatever_the_slice() {
        let flight = flown(31, 5000).1.flight().expect("whole");
        for (slice, slices) in [(1, 5000), (999, 6), (5000, 1), (usize::MAX, 1)]
        {
            let proof = Verification::of(flight.clone());
            assert_eq!(proof.ticks_left(), 5000);
            let (verdict, taken) = verdict_in_slices(proof, slice);
            assert!(
                matches!(verdict, Verdict::Trusted(trusted) if trusted == flight)
            );
            assert_eq!(taken, slices);
        }
    }

    #[test]
    fn a_flight_of_no_ticks_is_trusted_at_once() {
        let flight = flown(31, 0).1.flight().expect("whole");
        assert!(matches!(Verification::of(flight).fly(0), Verdict::Trusted(_)));
    }

    #[test]
    fn a_flight_that_claims_more_than_it_flew_is_refused() {
        let honest = flown(31, 5000).1.flight().expect("whole");
        let richer = Flight { score: honest.score + 250, ..honest.clone() };
        let further = Flight { round: honest.round + 1, ..honest.clone() };
        let elsewhere = Flight { seed: 32, ..honest };
        for claim in [richer, further, elsewhere] {
            assert!(matches!(
                verdict_in_slices(Verification::of(claim), 1200).0,
                Verdict::Refused
            ));
        }
    }
}
