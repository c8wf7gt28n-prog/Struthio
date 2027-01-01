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
    use crate::sim::{
        proof::{Flight, CAMPAIGN, RUSH},
        Event, Rules, Shell, Showdown, State,
    };

    /// What each recorded duel came to in 6.0.
    const DUELS: [u32; 5] = [0x82c7f009, 0xaa98136e, 0x177e4cc3, 0xedac9c0a, 0xd5b1d526];

    /// Fly a recording through, and hold the whole of it to what it came to
    /// in 6.0: every tick, the flight as a save holds it and its events.
    fn replay(tape: &[u8], start: State, reference: u32) -> Flight {
        let mut flight = Flight::of(start);
        for &frame in tape {
            flight.tick(&input(frame));
        }
        assert_eq!(flight.state().sim.tick, tape.len() as i64);
        assert_eq!(flight.checksum(), reference, "state or event drift");
        flight
    }
    fn count(events: &[Event], kind: fn(&Event) -> bool) -> usize {
        events.iter().filter(|event| kind(event)).count()
    }
    #[test]
    fn campaign_all_15_rooms_and_ending() {
        assert_eq!(CAMPAIGN.len(), 22360);
        let flight = replay(CAMPAIGN, Rules::authored().begin(), 0x9d6715f2);
        let state = flight.state();
        assert_eq!(state.sim.shell, Shell::Winner);
        assert_eq!(state.sim.score, 189500);
        assert_eq!(state.sim.lives, 11);
        assert_eq!(state.story.seen_mask, 31);
        assert!(state.story.complete);
        assert_eq!(state.boss.cleared, [5, 11, 17, 23, 29]);
        for (kind, total) in [
            ("RING", 75),
            ("EGG", 40),
            ("SPARK_CLEAR", 10),
            ("BOSS_HIT", 15),
            ("BOSS_CLEAR", 5),
            ("CINEMA_COMPLETE", 5),
            ("WINNER", 1),
        ] {
            assert_eq!(flight.count(kind), total, "event {kind}");
        }
    }
    #[test]
    fn rival_rush_all_five_wins() {
        let rules = Rules::authored();
        let mut ticks = 0;
        for (boss, (tape, checksum)) in RUSH.into_iter().zip(DUELS).enumerate() {
            let flight = replay(tape, rules.challenge(boss), checksum);
            let state = flight.state();
            ticks += tape.len();
            assert_eq!(state.sim.shell, Shell::CinemaSky);
            assert_eq!(state.sim.lives, 3);
            assert_eq!(state.sim.score, 7500);
            assert_eq!(state.boss.phase, Showdown::Clear);
            assert_eq!(state.boss.hits, 3);
            assert_eq!(state.one_time.boss_rewards, [5 + boss as i64 * 6]);
            assert_eq!(flight.count("RING"), 3);
            assert_eq!(flight.count("BOSS_HIT"), 3);
            assert_eq!(flight.count("BOSS_CLEAR"), 1);
            assert_eq!(flight.count("BOSS_TRIAL_TIMEOUT"), 0);
        }
        assert_eq!(ticks, 3880);
    }
    #[test]
    fn missed_trial_does_not_consume_life_or_grant_duplicate_points() {
        let mut rules = Rules::authored();
        let mut state = rules.challenge(0);
        let tape = RUSH[0];
        let mut collected = false;
        let hands = tape.iter().copied().chain(std::iter::repeat(0));
        for (tick, frame) in hands.take(19 * 60).enumerate() {
            let frame = if collected { 0 } else { frame };
            let events = rules.tick(&mut state, &input(frame));
            collected |= count(&events, |event| matches!(event, Event::TrialRing { .. })) != 0;
            let timed_out = count(&events, |event| {
                matches!(event, Event::BossTrialTimeout { .. })
            });
            assert_eq!(timed_out == 1, tick == 19 * 60 - 1);
        }
        assert_eq!(state.sim.score, 500);
        assert_eq!(state.boss.rings_mask, 0);
        assert_eq!(state.sim.lives, 3);
        for &frame in tape {
            rules.tick(&mut state, &input(frame));
        }
        assert_eq!(state.boss.phase, Showdown::Clear);
        assert_eq!(state.sim.score, 7500);
    }
    #[test]
    fn three_lost_lives_end_rival_rush() {
        let mut rules = Rules::authored();
        let mut state = rules.challenge(0);
        let mut deaths = 0;
        let tape = RUSH[0].iter().copied().chain(std::iter::repeat(0));
        for taped in tape.take(6000) {
            // The pilot flies the trial as recorded and then sits the duel out.
            let frame = if state.boss.phase == Showdown::Duel {
                0
            } else {
                taped
            };
            let events = rules.tick(&mut state, &input(frame));
            deaths += count(&events, |event| matches!(event, Event::PlayerDeath { .. }));
            if events.contains(&Event::Gameover) {
                break;
            }
        }
        assert_eq!(deaths, 3);
        assert_eq!(state.sim.shell, Shell::Gameover);
        assert_eq!(state.sim.lives, 0);
        assert_eq!(state.sim.score, 1500);
    }
}
