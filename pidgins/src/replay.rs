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
}
