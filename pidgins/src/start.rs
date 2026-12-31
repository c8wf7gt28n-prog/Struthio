//! The checkpoint schema also defines the state of a fresh game.
use super::*;
pub(super) fn new_state(a: &V, mode: &V, seed: u32) -> V {
    let k = &a["sim_constants"];
    let seed = if seed == 0 { 0x6d2b79f5 } else { seed };
    json!({
        "sim":{"tick":0,"mode":mode,"shell":"ATTRACT","nextActorId":1,"eventSerial":0,"score":0,"lives":k["startLives"]},
        "rng":{"gameplayState":seed},
        "player":empty_player(32,310),
        "actors":[],
        "world":{"contentId":"NONE","lavaY":n(&k["lavaY"])*256,"platforms":[]},
        "objectives":{"routeId":"NONE","ringMask":0,"waveId":"NONE","spawnCursor":0,"authorizedActorIds":[],"hostileClear":false},
        "circuit":{"levelCursor":1,"waveCursor":1,"levelReady":false,"waveReady":false,"syncSerial":0},
        "boss":{"milestone":0,"phase":"NONE","ringsMask":0,"refillConsumed":false,"cleared":[],"hits":0,"hurt":0},
        "story":{"version":2,"seenMask":0,"signalKnown":false,"oldCircuitKnown":false,"fractureKnown":false,"warningKnown":false,"circuitReleased":false,"complete":false},
        "cinema":{"pending":0,"filmId":"","shotIndex":0,"shotTick":0,"skipTicks":0,"releaseLatched":false,"layoutVersion":2},
        "oneTime":{"extraLifeBands":0,"courseAwards":[],"bossRewards":[]}
    })
}
