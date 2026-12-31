//! Input-only recordings from the supplied PIDGINS 4.0 campaign and duel pilots.
//! One byte per simulation tick: left, right, edge, chord, held. The pilots
//! use no darts or chord corrections. Zero also represents an idle film frame.
use super::*;
pub fn input(frame: u8) -> PilotInput {
    let left = frame & 1 != 0;
    PilotInput {
        steer: PilotInput::steering(left, frame & 2 != 0),
        flap: if frame & 4 == 0 {
            None
        } else if frame & 8 != 0 {
            Some(Flap::Climb)
        } else {
            Some(Flap::Bank(if left { Wing::Left } else { Wing::Right }))
        },
        held: frame & 16 != 0,
        dart: None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{engine, start};

    const CAMPAIGN: &[u8] = include_bytes!("../tests/campaign.bin");
    const RUSH: [(&[u8], u32); 5] = [
        (include_bytes!("../tests/rush1.bin"), 0x4af6c5f0),
        (include_bytes!("../tests/rush2.bin"), 0x280bf496),
        (include_bytes!("../tests/rush3.bin"), 0x4702dca6),
        (include_bytes!("../tests/rush4.bin"), 0xae228949),
        (include_bytes!("../tests/rush5.bin"), 0xff940921),
    ];
    const WANDERERS: [u32; 52] = [
        0x9a33b73f, 0x370cab85, 0xfe48713c, 0x491f0bd8, 0x6de42c83, 0x2eaed955, 0x1edb40c0,
        0xf1a87005, 0x00b5cd23, 0xc21d46c6, 0x46007fc9, 0xdabba3c9, 0xdfa262b0, 0x0b4c31d4,
        0x9ecb0ed6, 0x233e1d4e, 0x072c6a5e, 0xc9fdaf34, 0xc477e60b, 0x275f1970, 0x7cfc5c4f,
        0x60022499, 0x38211b68, 0xbc795ca7, 0xf92e2c90, 0xd188995e, 0xd6ac0ebe, 0xd4048830,
        0x0d265853, 0x08f5ecf6, 0xadf41770, 0x873d1b4d, 0x47c87a13, 0x138e466b, 0x3d601556,
        0x3cc02ae1, 0x32b1ab0e, 0x74ca26f8, 0x48717ac0, 0xfe3c2a44, 0x4a876a57, 0x90ca4549,
        0xf2cc8fe4, 0x4149071d, 0xff4123b0, 0xcfa7b119, 0xb33d3b26, 0xf4ff9ffc, 0x6cedce45,
        0x5e452943, 0xfa2e21cf, 0x69474bc9,
    ];
    fn replay(tape: &[u8], round: Option<usize>, reference: u32) -> (V, Vec<V>) {
        let mut eng = engine();
        let mut state = start(&eng, round);
        let mut trace = crc32fast::Hasher::new();
        let mut all = Vec::new();
        let mut buf = Vec::with_capacity(16384);
        for &frame in tape {
            let events = eng.tick(&mut state, &input(frame));
            // Compare the entire run to the original engine, including quiet
            // frames, via consecutive compact JSON tuples with sorted keys.
            buf.clear();
            serde_json::to_writer(&mut buf, &(&state, &events)).unwrap();
            trace.update(&buf);
            all.extend(events);
        }
        assert_eq!(state["sim"]["tick"], tape.len());
        assert_eq!(
            trace.finalize(),
            reference,
            "state or event drift in {round:?}"
        );
        (state, all)
    }
    fn count(events: &[V], kind: &str) -> usize {
        events.iter().filter(|v| v["type"] == kind).count()
    }
    #[test]
    fn campaign_all_15_rooms_and_ending() {
        assert_eq!(CAMPAIGN.len(), 22360);
        let (state, events) = replay(CAMPAIGN, None, 0x52d4db60);
        assert_eq!(state["sim"]["shell"], "WINNER");
        assert_eq!(state["sim"]["score"], 189500);
        assert_eq!(state["sim"]["lives"], 11);
        assert_eq!(state["story"]["seenMask"], 31);
        assert_eq!(state["story"]["complete"], true);
        assert_eq!(state["boss"]["cleared"], json!([5, 11, 17, 23, 29]));
        for (kind, total) in [
            ("RING", 75),
            ("EGG", 40),
            ("SPARK_CLEAR", 10),
            ("BOSS_HIT", 15),
            ("BOSS_CLEAR", 5),
            ("CINEMA_COMPLETE", 5),
            ("WINNER", 1),
        ] {
            assert_eq!(count(&events, kind), total, "event {kind}");
        }
    }
    #[test]
    fn rival_rush_all_five_wins() {
        let mut ticks = 0;
        for (i, (tape, checksum)) in RUSH.iter().enumerate() {
            let (state, events) = replay(tape, Some(i), *checksum);
            ticks += tape.len();
            assert_eq!(state["sim"]["shell"], "CINEMA_SKY");
            assert_eq!(state["sim"]["lives"], 3);
            assert_eq!(state["sim"]["score"], 7500);
            assert_eq!(state["boss"]["phase"], "CLEAR");
            assert_eq!(state["boss"]["hits"], 3);
            assert_eq!(state["oneTime"]["bossRewards"], json!([5 + i * 6]));
            assert_eq!(count(&events, "RING"), 3);
            assert_eq!(count(&events, "BOSS_HIT"), 3);
            assert_eq!(count(&events, "BOSS_CLEAR"), 1);
            assert_eq!(count(&events, "BOSS_TRIAL_TIMEOUT"), 0);
        }
        assert_eq!(ticks, 3880);
    }
    #[test]
    fn missed_trial_does_not_consume_life_or_grant_duplicate_points() {
        let mut eng = engine();
        let mut state = start(&eng, Some(0));
        let tape = RUSH[0].0;
        let mut collected = false;
        for (tick, frame) in tape
            .iter()
            .copied()
            .chain(std::iter::repeat(0))
            .take(19 * 60)
            .enumerate()
        {
            let frame = if collected { 0 } else { frame };
            let events = eng.tick(&mut state, &input(frame));
            collected |= count(&events, "RING") != 0;
            assert_eq!(
                count(&events, "BOSS_TRIAL_TIMEOUT") == 1,
                tick == 19 * 60 - 1
            );
        }
        assert_eq!(state["sim"]["score"], 500);
        assert_eq!(state["boss"]["ringsMask"], 0);
        assert_eq!(state["sim"]["lives"], 3);
        for &frame in tape {
            eng.tick(&mut state, &input(frame));
        }
        assert_eq!(state["boss"]["phase"], "CLEAR");
        assert_eq!(state["sim"]["score"], 7500);
    }
    #[test]
    fn three_lost_lives_end_rival_rush() {
        let mut eng = engine();
        let mut state = start(&eng, Some(0));
        let mut deaths = 0;
        let tape = RUSH[0].0.iter().copied().chain(std::iter::repeat(0));
        for taped in tape.take(6000) {
            let frame = if state["boss"]["phase"] == "DUEL" {
                0
            } else {
                taped
            };
            let events = eng.tick(&mut state, &input(frame));
            deaths += count(&events, "PLAYER_DEATH");
            if count(&events, "GAMEOVER") == 1 {
                break;
            }
        }
        assert_eq!(deaths, 3);
        assert_eq!(state["sim"]["shell"], "GAMEOVER");
        assert_eq!(state["sim"]["lives"], 0);
        assert_eq!(state["sim"]["score"], 1500);
    }
    /// A pilot with no plan. It keeps a mood for a moment and, within it,
    /// steers, flaps, darts and holds at random: every kind of input, the
    /// darts and chord corrections that the recorded pilots never give too.
    struct Wanderer {
        dice: u32,
        mood: u32,
        until: u32,
    }
    impl Wanderer {
        fn new(seed: u32) -> Self {
            Self {
                dice: (seed + 1).wrapping_mul(0x9e37_79b9) | 1,
                mood: 0,
                until: 0,
            }
        }
        fn roll(&mut self) -> u32 {
            self.dice ^= self.dice << 13;
            self.dice ^= self.dice >> 17;
            self.dice ^= self.dice << 5;
            self.dice >> 8
        }
        fn wing(&mut self) -> Wing {
            if self.roll() & 1 == 0 {
                Wing::Left
            } else {
                Wing::Right
            }
        }
        fn input(&mut self) -> PilotInput {
            if self.until == 0 {
                self.mood = self.roll();
                self.until = 6 + self.roll() % 40;
            }
            self.until -= 1;
            let steer = match self.mood % 3 {
                0 => None,
                1 => Some(Wing::Left),
                _ => Some(Wing::Right),
            };
            // A mood beats its wings never, now and then, often or always.
            let eager = [0, 12, 6, 2][(self.mood >> 2) as usize % 4];
            let flap =
                (eager != 0 && self.roll().is_multiple_of(eager)).then(|| match self.roll() % 10 {
                    0 => Flap::Straighten,
                    1..=4 => Flap::Climb,
                    _ => Flap::Bank(steer.unwrap_or_else(|| self.wing())),
                });
            PilotInput {
                steer,
                flap,
                dart: self.roll().is_multiple_of(90).then(|| self.wing()),
                held: self.mood >> 4 & 3 == 0,
            }
        }
    }
    /// The checksum of a flight that leaves a recorded one and wanders.
    fn wander(from: &V, seed: u32, ticks: usize) -> u32 {
        let mut eng = engine();
        let mut state = from.clone();
        let mut pilot = Wanderer::new(seed);
        let mut trace = crc32fast::Hasher::new();
        let mut buf = Vec::with_capacity(16384);
        for _ in 0..ticks {
            let events = eng.tick(&mut state, &pilot.input());
            buf.clear();
            serde_json::to_writer(&mut buf, &(&state, &events)).unwrap();
            trace.update(&buf);
        }
        trace.finalize()
    }
    /// The recordings only show what good pilots do. These flights leave
    /// them at 52 moments and wander for ten seconds of the climb or fifty
    /// of a duel: into head bumps, darts, chord corrections, missed trials,
    /// lost lives, games lost and games won. Every checksum was taken from
    /// the rules as they stood in 6.0.
    #[test]
    fn wandering_pilots_fly_as_they_did() {
        let climb = (CAMPAIGN, None, 559, 600);
        let duels = RUSH
            .iter()
            .enumerate()
            .map(|(i, (tape, _))| (*tape, Some(i), tape.len() / 2, 3000));
        let mut flights = Vec::new();
        for (tape, round, every, ticks) in std::iter::once(climb).chain(duels) {
            let mut eng = engine();
            let mut state = start(&eng, round);
            for (tick, &frame) in tape.iter().enumerate() {
                if tick % every == 0 {
                    flights.push(wander(&state, flights.len() as u32, ticks));
                }
                eng.tick(&mut state, &input(frame));
            }
        }
        assert!(flights == WANDERERS, "the rules drifted:\n{flights:#010x?}");
    }
}
