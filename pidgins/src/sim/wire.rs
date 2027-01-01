//! The events as PIDGINS 6.0 wrote them down, in the words of 6.2. Nothing
//! in the game reads them this way any more. The checksums that prove these
//! rules were taken from 6.0 over events in this form, so the proofs still
//! write them so.
use super::event::{Ending, Event, Lunge, Reason};
use crate::pilot::Wing;
use serde_json::{json, Value as V};

/// An event as 6.0 wrote it, but for the words that 6.2 changed.
pub fn wire(event: &Event, serial: i64) -> V {
    use Event::*;
    let lunge = |kind: &str, l: &Lunge| json!({"type":kind,"actor":l.actor,"milestone":l.milestone,"x":l.x,"y":l.y,"direction":l.direction});
    let mut v = match event {
        ArenaActivate {
            content_id,
            audio_state,
        } => json!({"type":"ARENA_ACTIVATE","contentId":content_id,"audioState":audio_state}),
        Flap(lean) => json!({"type":"FLAP","kind":lean.map_or("STRAIGHT", Wing::label)}),
        FlapChord => json!({"type":"FLAP_CHORD"}),
        Dart(wing) => json!({"type":"DART","side":wing.label()}),
        HeadBump { x, y } => json!({"type":"HEAD_BUMP","x":x,"y":y}),
        Land {
            platform,
            x,
            y,
            impact,
        } => json!({"type":"LAND","platform":platform,"x":x,"y":y,"impact":impact}),
        WingRefill { wing } => json!({"type":"WING_REFILL","wing":wing}),
        Spawn {
            actor,
            class,
            habit,
        } => json!({"type":"SPAWN","actor":actor,"cls":class,"habit":habit}),
        Mount { actor } => json!({"type":"MOUNT","actor":actor}),
        Remount { actor } => json!({"type":"REMOUNT","actor":actor}),
        Hatch { actor } => json!({"type":"HATCH","actor":actor}),
        Clash { a, b, x, y } => json!({"type":"CLASH","a":a,"b":b,"x":x,"y":y}),
        Bonk { rival, class, x, y } => {
            json!({"type":"BONK","rival":rival,"cls":class,"x":x,"y":y})
        }
        Egg {
            actor,
            airborne,
            x,
            y,
        } => json!({"type":"EGG","actor":actor,"airborne":airborne,"x":x,"y":y}),
        PlayerDeath { x, y } => json!({"type":"PLAYER_DEATH","cause":"BONK","x":x,"y":y}),
        RespawnScheduled => json!({"type":"RESPAWN_SCHEDULED"}),
        ExtraLife { lives } => json!({"type":"EXTRA_LIFE","lives":lives}),
        Gameover => json!({"type":"GAMEOVER"}),
        Ring {
            ring_id,
            order,
            progression,
        } => json!({"type":"RING","ringId":ring_id,"order":order,"progression":progression}),
        TrialRing { ring_id, mask } => {
            json!({"type":"RING","ringId":ring_id,"boss":true,"mask":mask})
        }
        SparkClear { remaining } => json!({"type":"SPARK_CLEAR","remaining":remaining}),
        HostileClear { progression } => json!({"type":"HOSTILE_CLEAR","progression":progression}),
        LevelCommit => json!({"type":"LEVEL_COMMIT"}),
        LevelReadyCommit => json!({"type":"LEVEL_READY_COMMIT"}),
        WaveCommit => json!({"type":"WAVE_COMMIT"}),
        WaveReady => json!({"type":"WAVE_READY"}),
        WaveScoreOnly => json!({"type":"WAVE_SCORE_ONLY"}),
        CircuitSync => json!({"type":"CIRCUIT_SYNC"}),
        BossEnter => json!({"type":"BOSS_ENTER"}),
        BossRingsComplete { milestone } => {
            json!({"type":"BOSS_RINGS_COMPLETE","milestone":milestone})
        }
        BossTrialTimeout { milestone } => {
            json!({"type":"BOSS_TRIAL_TIMEOUT","milestone":milestone})
        }
        BossPlatformsRemoved { phase_tick } => {
            json!({"type":"BOSS_PLATFORMS_REMOVED","phaseTick":phase_tick})
        }
        BossGroundRestored { phase_tick } => {
            json!({"type":"BOSS_GROUND_RESTORED","phaseTick":phase_tick})
        }
        BossActorsPlaced { phase_tick, actor } => {
            json!({"type":"BOSS_ACTORS_PLACED","phaseTick":phase_tick,"actor":actor})
        }
        BossDuelUnlock { phase_tick } => json!({"type":"BOSS_DUEL_UNLOCK","phaseTick":phase_tick}),
        BossWindup(l) => lunge("BOSS_WINDUP", l),
        BossCommit(l) => lunge("BOSS_COMMIT", l),
        BossHit {
            rival,
            hits,
            remaining,
            x,
            y,
        } => json!({"type":"BOSS_HIT","rival":rival,"hits":hits,"remaining":remaining,"x":x,"y":y}),
        BossClear { milestone } => json!({"type":"BOSS_CLEAR","milestone":milestone}),
        CinemaStart { film_id, milestone } => {
            json!({"type":"CINEMA_START","filmId":film_id,"milestone":milestone})
        }
        CinemaShot {
            shot_index,
            shot_id,
        } => json!({"type":"CINEMA_SHOT","shotIndex":shot_index,"shotId":shot_id}),
        CinemaHold {
            shot_index,
            shot_id,
        } => json!({"type":"CINEMA_HOLD","shotIndex":shot_index,"shotId":shot_id}),
        CinemaAdvance { shot_index } => json!({"type":"CINEMA_ADVANCE","shotIndex":shot_index}),
        CinemaComplete { milestone, how } => {
            let how = match how {
                Ending::Watched => "WATCHED",
                Ending::Advanced => "ADVANCED",
                Ending::Skipped => "SKIPPED",
            };
            json!({"type":"CINEMA_COMPLETE","milestone":milestone,"how":how})
        }
        Winner => json!({"type":"WINNER"}),
        Checkpoint(reason) => {
            let name = match reason {
                Reason::CircuitTransaction => "CIRCUIT_TRANSACTION",
                Reason::ArenaActivate => "ARENA_ACTIVATE",
                Reason::BossEnter => "BOSS_ENTER",
                Reason::BossTrialRetry => "BOSS_TRIAL_RETRY",
                Reason::BossDuel => "BOSS_DUEL",
                Reason::BossClear => "BOSS_CLEAR",
                Reason::CinemaComplete => "CINEMA_COMPLETE",
                Reason::Death => "DEATH",
                Reason::Gameover => "GAMEOVER",
            };
            let mut v = json!({"type":"CHECKPOINT_REQUEST","reason":name});
            if *reason == Reason::BossClear {
                v["forced"] = json!(true);
            }
            v
        }
    };
    v["serial"] = json!(serial);
    v
}
