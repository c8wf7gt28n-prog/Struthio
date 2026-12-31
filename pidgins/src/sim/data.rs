//! The authored game as the rules read it: the numbers of flight, every room
//! and showdown, and the cut of each film. The three data files carry more
//! than this, for the screens that draw them.
use super::state::{Class, Habit, Motion};
use serde::{Deserialize, Deserializer};

/// The levels at which a boss waits, in order.
pub const MILESTONES: [i64; 5] = [5, 11, 17, 23, 29];
/// The fifteen levels of the climb. The data keeps the rooms of a longer
/// climb too, and a flight saved in one of them finishes it and moves on.
pub const ROUTE: [i64; 15] = [1, 2, 5, 6, 7, 11, 12, 13, 17, 18, 19, 23, 24, 25, 29];

pub struct Campaign {
    pub flight: Flight,
    pub timers: Timers,
    pub levels: Vec<Level>,
    pub bosses: Vec<BossPlan>,
    /// The mask of a trial with all three Sparks flown.
    pub trial_complete: i64,
    /// Wings held for this long skip a film.
    pub skip_hold: i64,
    /// Every film by its name, cut in the order it plays.
    films: Vec<(String, Vec<Shot>)>,
}
impl Campaign {
    /// The game as shipped.
    pub fn authored() -> Self {
        let world: WorldFile = read(include_str!("../../assets/world.json"));
        let story: StoryFile = read(include_str!("../../assets/story.json"));
        Self {
            flight: world.sim_constants,
            timers: world.lifecycle.timers,
            levels: world.campaign_levels,
            bosses: world.bosses.bosses,
            trial_complete: world.bosses.common.ring_mask_complete,
            skip_hold: story.cinema.skip_hold_ticks,
            films: films(read(include_str!("../../assets/shots.json"))),
        }
    }
    /// A level by its number, from one.
    pub fn level(&self, number: i64) -> &Level {
        &self.levels[number as usize - 1]
    }
    /// The boss who waits at a milestone.
    pub fn boss(&self, milestone: i64) -> &BossPlan {
        let boss = self.bosses.iter().find(|boss| boss.milestone == milestone);
        boss.expect("a boss at every milestone")
    }
    /// The shots of a film, in the order they play.
    pub fn film(&self, id: &str) -> &[Shot] {
        let film = self.films.iter().find(|(name, _)| name == id);
        film.map_or(&[], |(_, cut)| cut)
    }
}
fn films(mut shots: Vec<Shot>) -> Vec<(String, Vec<Shot>)> {
    shots.sort_by_key(|shot| shot.shot_index);
    let mut films: Vec<(String, Vec<Shot>)> = Vec::new();
    for shot in shots {
        match films.iter_mut().find(|(name, _)| *name == shot.film_id) {
            Some((_, cut)) => cut.push(shot),
            None => films.push((shot.film_id.clone(), vec![shot])),
        }
    }
    films
}
fn read<'a, T: Deserialize<'a>>(text: &'a str) -> T {
    serde_json::from_str(text).expect("the authored game")
}

#[derive(Deserialize)]
struct WorldFile {
    sim_constants: Flight,
    lifecycle: LifecycleFile,
    bosses: BossesFile,
    campaign_levels: Vec<Level>,
}
#[derive(Deserialize)]
struct LifecycleFile {
    timers: Timers,
}
#[derive(Deserialize)]
struct BossesFile {
    bosses: Vec<BossPlan>,
    common: BossCommon,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BossCommon {
    ring_mask_complete: i64,
}
#[derive(Deserialize)]
struct StoryFile {
    cinema: CinemaFile,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CinemaFile {
    skip_hold_ticks: i64,
}

/// The numbers of flight. Speeds are in 1/256 pixel a tick.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Flight {
    pub air_accel: i64,
    pub air_drag: i64,
    pub ground_accel: i64,
    pub ground_friction: i64,
    pub skid_decel: i64,
    pub max_air_speed: i64,
    pub max_ground_speed: i64,
    pub max_fall: i64,
    #[serde(rename = "gravitySubpxPerTick2")]
    pub gravity: i64,
    #[serde(rename = "flapImpulseSubpxPerTick")]
    pub flap_impulse: i64,
    pub flap_vy_clamp: i64,
    pub head_bump_vy: i64,
    pub play_top: i64,
    pub wall_bounce_numerator: i64,
    pub wall_bounce_denominator: i64,
    pub wing_max: i64,
    pub wing_recharge_arm_ticks: i64,
    pub wing_recharge_interval_ticks: i64,
    pub lance_bounce_vx: i64,
    pub lance_bounce_vy: i64,
    #[serde(rename = "lanceTieBandSubpx")]
    pub lance_tie_band: i64,
    #[serde(rename = "playerGraceSubpx")]
    pub player_grace: i64,
    pub lava_y: i64,
    pub start_lives: i64,
    pub continue_lives: i64,
    pub max_lives: i64,
    pub extra_life_every: i64,
    pub ring_score_base: i64,
    pub course_bonus_base: i64,
    pub wave_intro_ticks: i64,
    pub opening_stagger_ticks: i64,
    pub stall_hunt_ticks: i64,
}

/// How long a rival stays in each of its lives.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Timers {
    pub dismount_minimum: i64,
    pub egg: i64,
    pub hatching: i64,
    pub remounting: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Level {
    pub act: i64,
    pub audio_state: String,
    pub hazard: Hazard,
    pub rings: Vec<Ring>,
    /// Only the rooms of the climb have one.
    #[serde(default)]
    pub guide: Guide,
    #[serde(flatten)]
    pub part: Part,
}

/// A level is a room to climb or a boss to meet.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Part {
    Normal(RoomPlan),
    Boss(LairPlan),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomPlan {
    pub platforms: Vec<PerchPlan>,
    pub player_spawn: [i64; 2],
    pub enemy_spawns: Vec<[i64; 2]>,
    pub roster: Vec<Squad>,
    pub max_mounted: i64,
    pub opening_population: i64,
    pub spawn_cadence_ticks: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LairPlan {
    pub platforms_ring_trial: Vec<PerchPlan>,
    pub duel: Duel,
    pub transition: Entrance,
}

/// What the screens say about a level.
#[derive(Clone, Default, Deserialize)]
pub struct Guide {
    pub area: String,
    pub tip: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hazard {
    pub lava_y: Option<i64>,
    /// Still perches count their ticks round this.
    #[serde(default)]
    pub period: i64,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerchPlan {
    pub id: String,
    /// Left, top, width and height, in pixels.
    pub rect: [i64; 4],
    pub motion: Sway,
    #[serde(default)]
    pub phase_offset: i64,
}

/// A perch sways, or stands still, which the data spells with a word.
#[derive(Clone, Deserialize)]
#[serde(untagged)]
pub enum Sway {
    Sways {
        profile: Motion,
        amplitude: i64,
        period: i64,
        dwell: i64,
    },
    Still(Still),
}
/// The data's word for a perch that stands still.
#[derive(Clone, Copy, Deserialize)]
pub enum Still {
    #[serde(rename = "STATIC")]
    Static,
}

/// A Spark, which the data and the saves call a ring.
#[derive(Clone, Deserialize)]
pub struct Ring {
    pub id: String,
    pub center: [i64; 2],
    pub radius: i64,
    /// Its turn in a room, from one. The Sparks of a trial are flown in any
    /// order, which the data spells with a word, and have none.
    #[serde(deserialize_with = "turn")]
    pub order: i64,
}
fn turn<'de, D: Deserializer<'de>>(data: D) -> Result<i64, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Turn {
        Nth(i64),
        Free(Free),
    }
    #[derive(Deserialize)]
    enum Free {
        #[serde(rename = "ANY")]
        Any,
    }
    Ok(match Turn::deserialize(data)? {
        Turn::Nth(turn) => turn,
        Turn::Free(Free::Any) => 0,
    })
}

#[derive(Deserialize)]
pub struct Squad {
    pub class: Class,
    pub count: i64,
    pub ghost: Habit,
    pub tier: i64,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Duel {
    pub boss_class: Class,
    pub boss_spawn: [i64; 2],
    pub ghost: Habit,
    pub player_spawn: [i64; 2],
    pub tier: i64,
    pub wing_refill: i64,
}

/// When each part of a boss's entrance happens, in ticks from its start.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entrance {
    pub remove_platforms_at: i64,
    pub restore_ground_at: i64,
    pub place_actors_at: i64,
    pub unlock_at: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BossPlan {
    pub milestone: i64,
    /// The boss speaks its line between these ticks of its entrance.
    pub line_window_ticks: [i64; 2],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shot {
    pub film_id: String,
    pub shot_index: i64,
    pub shot_id: String,
    pub duration_ticks: i64,
    /// The sound it opens with. The rules take no notice of it.
    #[serde(rename = "presentation", deserialize_with = "opening_sound")]
    pub sting: Option<Sting>,
}

/// A few notes that mark the opening of a film shot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sting {
    Hero,
    Spark,
    Messenger,
    Cut,
}
fn opening_sound<'de, D: Deserializer<'de>>(presentation: D) -> Result<Option<Sting>, D::Error> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Presentation {
        audio_cue: String,
    }
    Ok(
        match Presentation::deserialize(presentation)?.audio_cue.as_str() {
            "HERO" => Some(Sting::Hero),
            "SPARK" => Some(Sting::Spark),
            "MESSENGER" => Some(Sting::Messenger),
            "CUT" => Some(Sting::Cut),
            _ => None,
        },
    )
}
