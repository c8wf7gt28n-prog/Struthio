//! The director: what is heard, and when. It listens to each tick of the
//! rules and to the moments the session tells it about, and leaves `Play` and
//! `Music` requests for the host. A host cannot stop a sound it has started,
//! so the old mixer's caps on how much may ring at once are held at the door.
use super::sound::{Instrument, Sound};
use crate::host::{Music, Request};
use crate::sim::event::Event;
use crate::sim::physics::WRAP;
use crate::sim::state::{Class, State};

/// The top of both volume settings; the bottom is 0.
pub const LOUDEST_VOLUME: u8 = 10;
/// Where both volumes start: the old game's own mix.
pub const USUAL_VOLUME: u8 = 8;

/// `Play`'s gain for a sound at the loudest volume. At the usual volume it is
/// what the old game's effects bus, master gain and limiter came to.
const SOUND_FULL_GAIN: f32 = 0.24;
/// `Music`'s gain at the loudest volume. At the usual volume it is the old
/// game's 0.56.
const MUSIC_FULL_GAIN: f32 = 0.875;

/// The music loop is at 120 beats a minute.
const BEAT_MS: f64 = 500.0;
/// The loop's first beat lands this far into the file, measured from its
/// hi-hats.
const FIRST_BEAT_MS: f64 = 148.0;
/// The loop is 160 seconds long; its last beat runs over the join into the
/// first.
const LOOP_BEATS: i64 = 320;
/// How quickly the flash of a beat dies away: the old game's own figure.
const BEAT_DECAY: f64 = 9.2;
/// A cue is let go when its beat is nearer than half a frame, not only after
/// it.
const BEAT_LEAD_MS: f64 = 8.0;
/// With no word of the music for this long, it is taken to have stopped.
const MUSIC_LOST_MS: f64 = 250.0;

/// The old mixer let this many notes ring at once.
const MOST_RINGING: usize = 32;
/// And this many of them could be notes that hold on.
const MOST_SUSTAINED: usize = 10;
/// The old game never began two flaps closer together than this.
const FLAP_REST_MS: f64 = 85.0;
/// No sound is begun twice in the same frame: the two would only be one,
/// louder.
const SAME_SOUND_REST_MS: f64 = 10.0;

/// The world is this many pixels round.
const WORLD_WIDTH_PX: i64 = 256;
/// A rider's middle is this far right of where its body is counted from.
const RIDER_MIDDLE_PX: i64 = 14;
/// How far to either side a sound at the edge of the screen is placed: less
/// than all the way, so that nothing is ever in one ear alone.
const STAGE_WIDTH: f32 = 0.7;

/// How far each egg of a chain is raised, in semitones: up a pentatonic scale.
const EGG_CHAIN_SEMITONES: [f32; 6] = [0.0, 2.0, 4.0, 7.0, 9.0, 12.0];
/// How far each ring of a round is raised: up a major scale, which the gold
/// ring's octave completes.
const RING_SEMITONES: [f32; 6] = [0.0, 2.0, 4.0, 5.0, 7.0, 9.0];

/// How far a chime is raised or lowered, by how high in the tower its ring
/// hung: two octaves of the pentatonic scale of the music's own key.
const CHIME_SEMITONES: [f32; 11] =
    [-12.0, -9.0, -7.0, -5.0, -2.0, 0.0, 3.0, 5.0, 7.0, 10.0, 12.0];

/// How long the music takes to change, in milliseconds, for each reason.
const PAUSE_GLIDE_MS: u16 = 180;
const RESUME_GLIDE_MS: u16 = 300;
const FALL_GLIDE_MS: u16 = 120;
const RISE_GLIDE_MS: u16 = 900;
const RUN_START_GLIDE_MS: u16 = 400;
const GAME_OVER_GLIDE_MS: u16 = 700;
const TITLE_GLIDE_MS: u16 = 500;
const VOLUME_GLIDE_MS: u16 = 100;

/// Something outside the rules that the session tells the director about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Moment {
    /// The choice in a menu moved.
    MenuMove,
    Accept,
    Back,
    Pause,
    Resume,
    /// A run begins, new or picked up again: the music starts.
    RunStart,
    /// The run has ended. The rules say so too, but only the session knows
    /// whether a run or a replay of one is on the screen, so it tells.
    GameOver,
    /// The run just ended is the best yet.
    Record,
    /// The last run is about to be shown again.
    Replay,
    /// The shutter opens on the photograph of a run, or closes.
    Shutter,
    /// Back at the title: the music stops.
    Title,
}

/// Whether a cue is played the moment it is asked for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Timing {
    AtOnce,
    /// Held for the music's next step, of which there are so many to a beat.
    InStep {
        steps_a_beat: i64,
    },
}

/// Whether the caps on ringing sounds can turn a cue away.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Standing {
    Ordinary,
    /// Always played.
    Protected,
}

/// One kind of thing to be heard, and how it stands beside the others.
#[derive(Clone, Copy, Debug)]
struct Cue {
    sound: Sound,
    /// The more important cues of a tick are played first.
    priority: u8,
    timing: Timing,
    standing: Standing,
    /// Loudness beside the other cues, 0 to 1.
    level: f32,
    /// Each playing is moved by up to this many semitones, so no two are quite
    /// alike.
    jitter_semitones: u8,
    /// The sound is not begun again within this long.
    rest_ms: f64,
}

impl Cue {
    const fn new(sound: Sound, priority: u8) -> Cue {
        let (timing, standing) = (Timing::AtOnce, Standing::Ordinary);
        Cue {
            sound,
            priority,
            timing,
            standing,
            level: 1.0,
            jitter_semitones: 0,
            rest_ms: SAME_SOUND_REST_MS,
        }
    }

    const fn on_the_beat(self) -> Cue {
        Cue { timing: Timing::InStep { steps_a_beat: 1 }, ..self }
    }

    const fn on_the_quarter_beat(self) -> Cue {
        Cue { timing: Timing::InStep { steps_a_beat: 4 }, ..self }
    }

    const fn protected(self) -> Cue {
        Cue { standing: Standing::Protected, ..self }
    }

    const fn at_level(self, level: f32) -> Cue {
        Cue { level, ..self }
    }

    const fn jittered(self, jitter_semitones: u8) -> Cue {
        Cue { jitter_semitones, ..self }
    }

    const fn resting(self, rest_ms: f64) -> Cue {
        Cue { rest_ms, ..self }
    }
}

// The old game's cues, with its priorities.
const FLAP: Cue = Cue::new(Sound::Flap, 2).jittered(2).resting(FLAP_REST_MS);
const EGG: Cue = Cue::new(Sound::Egg, 3);
const RING: Cue = Cue::new(Sound::Ring, 4);
const GOLD_RING: Cue = Cue::new(Sound::GoldRing, 4);
const HATCH: Cue = Cue::new(Sound::Hatch, 5).jittered(1);
const STING: Cue = Cue::new(Sound::Sting, 8).on_the_beat().protected();
const CLASH: Cue = Cue::new(Sound::Clash, 9).jittered(1);
const WIN: Cue = Cue::new(Sound::Win, 10).protected();
const DEATH: Cue = Cue::new(Sound::Death, 10).protected();

const ROUND_CLEAR: Cue =
    Cue::new(Sound::RoundClear, 10).on_the_beat().protected();
// New in this game.
const THUD: Cue = Cue::new(Sound::Thud, 10).protected().at_level(0.6);
const MENU_MOVE: Cue = Cue::new(Sound::MenuMove, 6).at_level(0.6);
const ACCEPT: Cue = Cue::new(Sound::Accept, 6).at_level(0.7);
const BACK: Cue = Cue::new(Sound::Back, 6).at_level(0.7);
const PAUSE: Cue = Cue::new(Sound::Pause, 6).at_level(0.7);
const RESUME: Cue = Cue::new(Sound::Resume, 6).at_level(0.7);
const RUN_START: Cue = Cue::new(Sound::RunStart, 8).at_level(0.8);

/// On the beat, which also lets the fall of the last death be heard first.
const GAME_OVER: Cue =
    Cue::new(Sound::GameOver, 8).on_the_beat().protected().at_level(0.9);
const RECORD: Cue = Cue::new(Sound::Record, 8).protected().at_level(0.9);
const REPLAY: Cue = Cue::new(Sound::Replay, 6).at_level(0.7);
const SHUTTER: Cue = Cue::new(Sound::Shutter, 8).protected().at_level(0.8);

const CHIME: Cue =
    Cue::new(Sound::Chime, 4).on_the_quarter_beat().at_level(0.7);

/// A cue, placed and tuned for one playing.
#[derive(Clone, Copy, Debug)]
struct Call {
    cue: Cue,
    pan: f32,
    semitones: f32,
}

impl Call {
    /// A cue from the middle of the stage at its own pitch.
    const fn plain(cue: Cue) -> Call {
        Call { cue, pan: 0.0, semitones: 0.0 }
    }
}

/// A dip in the music under a big moment, as the old game made them.
#[derive(Clone, Copy, Debug)]
struct Duck {
    /// How much of the music is left at the bottom of the old game's dip
    /// curve, 0 to 1; it only ever dipped half that far.
    depth: f32,
    attack_ms: u16,
    hold_ms: u16,
    release_ms: u16,
}

const RING_DUCK: Duck =
    Duck { depth: 0.82, attack_ms: 6, hold_ms: 12, release_ms: 110 };

const CLASH_DUCK: Duck =
    Duck { depth: 0.68, attack_ms: 4, hold_ms: 18, release_ms: 140 };

const WIN_DUCK: Duck =
    Duck { depth: 0.42, attack_ms: 4, hold_ms: 35, release_ms: 240 };

const DEATH_DUCK: Duck =
    Duck { depth: 0.3, attack_ms: 6, hold_ms: 60, release_ms: 380 };

const ROUND_CLEAR_DUCK: Duck =
    Duck { depth: 0.35, attack_ms: 4, hold_ms: 80, release_ms: 500 };

impl Duck {
    /// The music's gain while the dip lasts, beside 1 without it.
    fn floor(self) -> f32 {
        1.0 - (1.0 - self.depth) * 0.5
    }
}

/// A dip that is under way.
#[derive(Clone, Copy, Debug)]
struct Dip {
    floor: f32,
    until_ms: f64,
    release_ms: u16,
}

/// How the music sounds in one situation: its gain beside full, and how open it
/// is.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Tone {
    gain: f32,
    brightness: f32,
}

const SILENT: Tone = Tone { gain: 0.0, brightness: 1.0 };
const OPEN: Tone = Tone { gain: 1.0, brightness: 1.0 };
/// After a death, until the rider is back: the world heard from under water.
const FALLEN: Tone = Tone { gain: 0.8, brightness: 0.45 };
/// While paused: the music from the next room.
const PAUSED: Tone = Tone { gain: 0.55, brightness: 0.22 };
const OVER: Tone = Tone { gain: 0.6, brightness: 0.3 };
/// Under a replay: the music half remembered.
const REMEMBERED: Tone = Tone { gain: 0.6, brightness: 0.6 };

/// What the session is showing, as far as the music cares.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    Title,
    Run,
    Replay,
    Over,
}

/// A cue held for the music.
#[derive(Clone, Copy, Debug)]
struct Waiting {
    call: Call,
    steps_a_beat: i64,
    /// The step the music was in when the cue was asked for.
    step: i64,
    /// When to stop waiting, whatever the music does.
    give_up_ms: f64,
}

/// A sound the host is taken to be still playing.
#[derive(Clone, Copy, Debug)]
struct Ringing {
    until_ms: f64,
    sustained: bool,
}

/// Decides what is heard. See the module's example for a session's use of it.
pub struct Director {
    /// How long each sound rings at its own pitch, by id.
    lengths_ms: Vec<f64>,
    sound_volume: u8,
    music_volume: u8,
    now_ms: f64,
    stage: Stage,
    paused: bool,
    fallen: bool,
    dip: Option<Dip>,
    /// Where the music loop was last said to be, and when that was said.
    music_heard: Option<(f64, f64)>,
    waiting: Vec<Waiting>,
    ringing: Vec<Ringing>,
    /// When each sound was last begun, by id.
    last_begun_ms: Vec<Option<f64>>,
    /// The jitter's own dice, so that the same session always sounds the same.
    dice: u32,
    music_sent: Music,
    requests: Vec<Request>,
}

impl Director {
    /// A director at the title screen, both volumes at `USUAL_VOLUME`.
    pub fn new(instrument: &Instrument) -> Director {
        Director {
            lengths_ms: Sound::ALL
                .iter()
                .map(|&sound| instrument.length_ms(sound))
                .collect(),
            sound_volume: USUAL_VOLUME,
            music_volume: USUAL_VOLUME,
            now_ms: 0.0,
            stage: Stage::Title,
            paused: false,
            fallen: false,
            dip: None,
            music_heard: None,
            waiting: Vec::new(),
            ringing: Vec::new(),
            last_begun_ms: vec![None; Sound::ALL.len()],
            dice: 0x5712_0717,
            music_sent: Music {
                playing: false,
                gain: 0.0,
                brightness: 1.0,
                glide_ms: 0,
            },
            requests: Vec::new(),
        }
    }

    pub fn sound_volume(&self) -> u8 {
        self.sound_volume
    }

    pub fn music_volume(&self) -> u8 {
        self.music_volume
    }

    /// Sets how loud the sounds are, 0 to `LOUDEST_VOLUME`. At 0 nothing is
    /// played.
    pub fn set_sound_volume(&mut self, volume: u8) {
        self.sound_volume = volume.min(LOUDEST_VOLUME);
    }

    /// Sets how loud the music is, 0 to `LOUDEST_VOLUME`. At 0 it stops.
    pub fn set_music_volume(&mut self, volume: u8) {
        self.music_volume = volume.min(LOUDEST_VOLUME);
        self.retune(VOLUME_GLIDE_MS);
    }

    /// Tells the time, on the session's steady millisecond clock. Call it
    /// once a frame, before anything else: dips in the music end and cues
    /// held for the beat are let go by this clock, on every screen.
    pub fn clock(&mut self, now_ms: f64) {
        if now_ms.is_finite() && now_ms > self.now_ms {
            self.now_ms = now_ms;
        }
        self.settle();
    }

    /// Where the music loop is, in milliseconds from its start: pass on every
    /// `Signal::MusicAt`.
    pub fn music_at(&mut self, loop_ms: f64) {
        if loop_ms.is_finite() {
            self.music_heard = Some((loop_ms, self.now_ms));
        }
        self.settle();
    }

    /// The music's beat, for the lights that keep time with it: 1 as it lands,
    /// dying away before the next, and 0 while no music plays.
    pub fn beat(&self) -> f32 {
        self.playing_at().map_or(0.0, |loop_ms| {
            let since_the_last =
                ((loop_ms - FIRST_BEAT_MS) / BEAT_MS).rem_euclid(1.0);
            (-since_the_last * BEAT_DECAY).exp() as f32
        })
    }

    /// Hears one tick of the rules: its events, and the state they left.
    pub fn hear(&mut self, events: &[Event], state: &State) {
        let mut calls = Vec::new();
        for event in events {
            call_out(event, state, &mut calls);
        }
        calls.sort_by_key(|call| std::cmp::Reverse(call.cue.priority));
        for call in calls {
            self.ask(call);
        }

        let mut glide_ms = None;
        for duck in events.iter().filter_map(duck_under) {
            self.dip_under(duck);
            glide_ms = Some(glide_ms.map_or(duck.attack_ms, |glide: u16| {
                glide.min(duck.attack_ms)
            }));
        }
        if events.iter().any(|event| matches!(event, Event::PlayerDeath(_))) {
            self.fallen = true;
            glide_ms.get_or_insert(FALL_GLIDE_MS);
        } else if self.fallen && state.player.active() {
            self.fallen = false;
            glide_ms.get_or_insert(RISE_GLIDE_MS);
        }
        if let Some(glide_ms) = glide_ms {
            self.retune(glide_ms);
        }
    }

    /// Hears of something outside the rules.
    pub fn moment(&mut self, moment: Moment) {
        let (cue, glide_ms) = match moment {
            Moment::MenuMove => (Some(MENU_MOVE), None),
            Moment::Accept => (Some(ACCEPT), None),
            Moment::Back => (Some(BACK), None),
            Moment::Record => (Some(RECORD), None),
            Moment::Pause => {
                self.paused = true;
                (Some(PAUSE), Some(PAUSE_GLIDE_MS))
            }
            Moment::Resume => {
                // A run that an earlier visit left is heard here for the first
                // time.
                if self.stage != Stage::Run {
                    self.enter(Stage::Run);
                }
                self.paused = false;
                (Some(RESUME), Some(RESUME_GLIDE_MS))
            }
            Moment::RunStart => {
                self.enter(Stage::Run);
                (Some(RUN_START), Some(RUN_START_GLIDE_MS))
            }
            Moment::GameOver => {
                self.stage = Stage::Over;
                (Some(GAME_OVER), Some(GAME_OVER_GLIDE_MS))
            }
            Moment::Replay => {
                self.enter(Stage::Replay);
                (Some(REPLAY), Some(RUN_START_GLIDE_MS))
            }
            Moment::Shutter => (Some(SHUTTER), None),
            Moment::Title => {
                self.enter(Stage::Title);
                (None, Some(TITLE_GLIDE_MS))
            }
        };
        if let Some(cue) = cue {
            self.ask(Call::plain(cue));
        }
        if let Some(glide_ms) = glide_ms {
            self.retune(glide_ms);
        }
    }

    /// A ring of a run comes into its photograph, so far `across` it and so
    /// `high` in the tower, 0 to 1. It chimes, the higher the brighter.
    pub fn chime(&mut self, [across, high]: [f32; 2]) {
        let highest = CHIME_SEMITONES.len() - 1;
        let semitones = CHIME_SEMITONES
            [(high.clamp(0.0, 1.0) * highest as f32).round() as usize];
        let pan = (across.clamp(0.0, 1.0) * 2.0 - 1.0) * STAGE_WIDTH;
        self.ask(Call { cue: CHIME, pan, semitones });
    }

    /// What the host should play and how the music should sound, oldest
    /// first. Each request is handed over once.
    pub fn requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }

    /// Starts a stage afresh: nothing of the last one is still waiting.
    fn enter(&mut self, stage: Stage) {
        self.stage = stage;
        self.paused = false;
        self.fallen = false;
        self.dip = None;
        self.waiting.clear();
    }

    /// Lets go of what time has finished with: sounds that have rung out, cues
    /// whose beat has come, a dip that is over.
    fn settle(&mut self) {
        let now_ms = self.now_ms;
        self.ringing.retain(|ringing| ringing.until_ms > now_ms);

        let due = |waiting: &Waiting| {
            self.step(waiting.steps_a_beat) != Some(waiting.step)
                || now_ms >= waiting.give_up_ms
        };
        let (ready, waiting): (Vec<Waiting>, Vec<Waiting>) =
            self.waiting.iter().partition(|waiting| due(waiting));
        self.waiting = waiting;
        for waiting in ready {
            self.play(waiting.call);
        }

        if let Some(dip) = self.dip.filter(|dip| now_ms >= dip.until_ms) {
            self.dip = None;
            self.retune(dip.release_ms);
        }
    }

    /// Where the music loop is, in milliseconds from its start, if it is
    /// playing.
    fn playing_at(&self) -> Option<f64> {
        let (loop_ms, heard_ms) = self.music_heard?;
        (self.now_ms - heard_ms < MUSIC_LOST_MS).then_some(loop_ms)
    }

    /// Which step of its loop the music is in, if it is playing: a beat has
    /// `steps_a_beat`.
    fn step(&self, steps_a_beat: i64) -> Option<i64> {
        let beats_in =
            (self.playing_at()? + BEAT_LEAD_MS - FIRST_BEAT_MS) / BEAT_MS;
        Some(
            ((beats_in * steps_a_beat as f64).floor() as i64)
                .rem_euclid(LOOP_BEATS * steps_a_beat),
        )
    }

    /// Plays a call now, or holds it for the music if it is that kind and there
    /// is any.
    fn ask(&mut self, call: Call) {
        if let Timing::InStep { steps_a_beat } = call.cue.timing
            && let Some(step) = self.step(steps_a_beat)
        {
            let give_up_ms = self.now_ms + BEAT_MS / steps_a_beat as f64;
            return self.waiting.push(Waiting {
                call,
                steps_a_beat,
                step,
                give_up_ms,
            });
        }
        self.play(call);
    }

    fn play(&mut self, call: Call) {
        let cue = call.cue;
        let id = usize::from(cue.sound.id());
        let rested = self.last_begun_ms[id]
            .is_none_or(|begun_ms| self.now_ms - begun_ms >= cue.rest_ms);
        if self.sound_volume == 0 || !rested || !self.has_room_for(cue) {
            return;
        }
        let pitch = 2f32
            .powf((call.semitones + self.jitter(cue.jitter_semitones)) / 12.0);
        let until_ms = self.now_ms + self.lengths_ms[id] / f64::from(pitch);
        self.ringing
            .push(Ringing { until_ms, sustained: cue.sound.sustains() });
        self.last_begun_ms[id] = Some(self.now_ms);
        let gain = SOUND_FULL_GAIN * taper(self.sound_volume) * cue.level;
        self.requests.push(Request::Play {
            sound: cue.sound.id(),
            gain,
            pan: call.pan,
            pitch,
        });
    }

    fn has_room_for(&self, cue: Cue) -> bool {
        let sustained =
            self.ringing.iter().filter(|ringing| ringing.sustained).count();
        cue.standing == Standing::Protected
            || (self.ringing.len() < MOST_RINGING
                && !(cue.sound.sustains() && sustained >= MOST_SUSTAINED))
    }

    /// A whole number of semitones up or down, as the old game drew them.
    fn jitter(&mut self, most_semitones: u8) -> f32 {
        if most_semitones == 0 {
            return 0.0;
        }
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        let roll = self.dice as f32 / u32::MAX as f32;
        ((roll * 2.0 - 1.0) * f32::from(most_semitones)).round()
    }

    /// Begins a dip, unless a deeper one is under way.
    fn dip_under(&mut self, duck: Duck) {
        if self.dip.is_none_or(|dip| duck.floor() <= dip.floor) {
            let until_ms =
                self.now_ms + f64::from(duck.attack_ms + duck.hold_ms);
            self.dip = Some(Dip {
                floor: duck.floor(),
                until_ms,
                release_ms: duck.release_ms,
            });
        }
    }

    fn tone(&self) -> Tone {
        match self.stage {
            Stage::Title => SILENT,
            _ if self.paused => PAUSED,
            Stage::Over => OVER,
            Stage::Replay => REMEMBERED,
            Stage::Run if self.fallen => FALLEN,
            Stage::Run => OPEN,
        }
    }

    /// Asks the host for the mix this moment calls for, if it is not the one it
    /// has.
    fn retune(&mut self, glide_ms: u16) {
        let tone = self.tone();
        let dip = self.dip.map_or(1.0, |dip| dip.floor);
        let gain = MUSIC_FULL_GAIN * taper(self.music_volume) * tone.gain * dip;
        let wanted = Music {
            playing: gain > 0.0,
            gain,
            brightness: tone.brightness,
            glide_ms,
        };
        let sent = self.music_sent;
        if (wanted.playing, wanted.gain, wanted.brightness)
            != (sent.playing, sent.gain, sent.brightness)
        {
            self.music_sent = wanted;
            self.requests.push(Request::Music(wanted));
        }
    }
}

/// A volume setting as a gain: squared, so that each step sounds as big as the
/// last.
fn taper(volume: u8) -> f32 {
    (f32::from(volume) / f32::from(LOUDEST_VOLUME)).powi(2)
}

/// Where across the stage something at `x` subpixels is heard, -1 to 1.
fn pan_at(x: i64) -> f32 {
    let subpixels_a_pixel = WRAP / WORLD_WIDTH_PX;
    let middle_px = (x.rem_euclid(WRAP) / subpixels_a_pixel + RIDER_MIDDLE_PX)
        % WORLD_WIDTH_PX;
    (middle_px as f32 / (WORLD_WIDTH_PX / 2) as f32 - 1.0) * STAGE_WIDTH
}

/// Where a rider is heard: the player is 0. One that has left is in the middle.
fn rider_pan(state: &State, rider: i64) -> f32 {
    if rider == 0 {
        return pan_at(state.player.body.x);
    }
    state
        .actors
        .iter()
        .find(|actor| actor.id == rider)
        .map_or(0.0, |actor| pan_at(actor.body.x))
}

/// A step of a rising scale, holding its top note for anything past the end.
fn climb(scale: &[f32; 6], place: i64) -> f32 {
    scale[(place.max(1) as usize - 1).min(scale.len() - 1)]
}

/// The bigger the rival, the brighter the win.
fn class_semitones(class: Class) -> f32 {
    match class {
        Class::Bounder => 0.0,
        Class::Hunter => 2.0,
        Class::Shadow => 4.0,
    }
}

/// Adds what an event sounds like, if anything, to the tick's calls.
fn call_out(event: &Event, state: &State, calls: &mut Vec<Call>) {
    let player = pan_at(state.player.body.x);
    let here = |cue: Cue, semitones: f32| Call { cue, pan: player, semitones };
    match *event {
        Event::Flap(_) => calls.push(here(FLAP, 0.0)),
        Event::EggTaken { chain, .. } => {
            calls.push(here(EGG, climb(&EGG_CHAIN_SEMITONES, chain)))
        }
        Event::Ring { count, .. } => {
            calls.push(here(RING, climb(&RING_SEMITONES, count)))
        }
        Event::GoldRing => calls.push(here(GOLD_RING, 0.0)),
        Event::Hatch { actor } => calls.push(Call {
            cue: HATCH,
            pan: rider_pan(state, actor),
            semitones: 0.0,
        }),
        Event::JoustClash { a, b } => {
            let pan = if b == 0 { player } else { rider_pan(state, a) };
            calls.push(Call { cue: CLASH, pan, semitones: 0.0 });
        }
        Event::JoustWin { class, .. } => {
            calls.extend([here(WIN, class_semitones(class)), here(THUD, 0.0)])
        }
        Event::PlayerDeath(_) => calls.push(Call::plain(DEATH)),
        Event::GoldRingOpen { .. } | Event::RoundStart { .. } => {
            calls.push(Call::plain(STING))
        }
        Event::RoundClear { .. } => calls.push(Call::plain(ROUND_CLEAR)),
        _ => {}
    }
}

/// The dip in the music an event calls for, if any.
fn duck_under(event: &Event) -> Option<Duck> {
    match *event {
        Event::Ring { .. } | Event::GoldRing => Some(RING_DUCK),
        Event::JoustClash { a, b } if a == 0 || b == 0 => Some(CLASH_DUCK),
        Event::JoustWin { .. } => Some(WIN_DUCK),
        Event::PlayerDeath(_) => Some(DEATH_DUCK),
        Event::RoundClear { .. } => Some(ROUND_CLEAR_DUCK),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::event::Death;
    use crate::sim::state::{Actor, Body, Flap, Ghost, Kind, Life};

    /// One frame of a sixty-a-second clock.
    const FRAME_MS: f64 = 1000.0 / 60.0;

    fn director() -> Director {
        Director::new(&Instrument::build())
    }

    /// A director in the middle of a run, with nothing left to hand over.
    fn directing_a_run() -> Director {
        let mut director = director();
        director.moment(Moment::RunStart);
        director.clock(5000.0);
        director.requests();
        director
    }

    fn state() -> State {
        State::new(7)
    }

    fn state_with_player_at(x_px: i64) -> State {
        let mut state = state();
        state.player.body.x = x_px * 256;
        state
    }

    /// The sounds asked for, in order.
    fn played(requests: &[Request]) -> Vec<Sound> {
        let sound_of = |request: &Request| match request {
            Request::Play { sound, .. } => {
                Some(Sound::ALL[usize::from(*sound)])
            }
            _ => None,
        };
        requests.iter().filter_map(sound_of).collect()
    }

    fn pitches(requests: &[Request]) -> Vec<f32> {
        let pitch_of = |request: &Request| match request {
            Request::Play { pitch, .. } => Some(*pitch),
            _ => None,
        };
        requests.iter().filter_map(pitch_of).collect()
    }

    fn pans(requests: &[Request]) -> Vec<f32> {
        let pan_of = |request: &Request| match request {
            Request::Play { pan, .. } => Some(*pan),
            _ => None,
        };
        requests.iter().filter_map(pan_of).collect()
    }

    fn mixes(requests: &[Request]) -> Vec<Music> {
        let mix_of = |request: &Request| match request {
            Request::Music(music) => Some(*music),
            _ => None,
        };
        requests.iter().filter_map(mix_of).collect()
    }

    fn last_mix(director: &mut Director) -> Music {
        *mixes(&director.requests()).last().expect("the mix changed")
    }

    #[test]
    fn fifty_flaps_in_one_tick_are_one_flap() {
        let mut director = directing_a_run();
        director.hear(&[Event::Flap(Flap::Plain); 50], &state());
        assert_eq!(played(&director.requests()), [Sound::Flap]);
    }

    #[test]
    fn a_flap_is_not_begun_again_until_it_has_rested() {
        let mut director = directing_a_run();
        let mut flaps = 0;
        for frame in 0..60 {
            director.clock(5000.0 + f64::from(frame) * FRAME_MS);
            director.hear(&[Event::Flap(Flap::Plain)], &state());
            flaps += played(&director.requests()).len();
        }
        assert_eq!(flaps, 10, "one flap every sixth frame of a second");
    }

    #[test]
    fn no_more_than_ten_held_notes_ring_at_once() {
        let mut director = directing_a_run();
        let ring = Event::Ring { order: 1, count: 1 };
        let mut rings = 0;
        for step in 0..25 {
            director.clock(5000.0 + f64::from(step) * 20.0);
            director.hear(&[ring], &state());
            rings += played(&director.requests()).len();
        }
        assert_eq!(rings, MOST_SUSTAINED, "twenty-five rings in half a second");
    }

    #[test]
    fn the_big_moments_are_heard_even_when_the_stage_is_full() {
        let mut director = directing_a_run();
        for step in 0..25 {
            director.clock(5000.0 + f64::from(step) * 20.0);
            director.hear(&[Event::Ring { order: 1, count: 1 }], &state());
        }
        director.requests();
        director.hear(&[Event::PlayerDeath(Death::Lava)], &state());
        assert_eq!(played(&director.requests()), [Sound::Death]);
    }

    #[test]
    fn the_most_important_cue_of_a_tick_is_played_first() {
        let mut director = directing_a_run();
        let events = [
            Event::Flap(Flap::Plain),
            Event::EggTaken { actor: 3, chain: 1 },
            Event::PlayerDeath(Death::Joust),
        ];
        director.hear(&events, &state());
        assert_eq!(
            played(&director.requests()),
            [Sound::Death, Sound::Egg, Sound::Flap]
        );
    }

    #[test]
    fn a_fanfare_waits_for_the_beat_while_the_music_plays() {
        let mut director = directing_a_run();
        director.music_at(FIRST_BEAT_MS + 400.0);
        director.hear(
            &[Event::RoundClear { round: 1, blasted: 2, clean: true }],
            &state(),
        );
        assert_eq!(played(&director.requests()), []);

        director.clock(5000.0 + 3.0 * FRAME_MS);
        director.music_at(FIRST_BEAT_MS + 450.0);
        assert_eq!(
            played(&director.requests()),
            [],
            "the beat is still 50 ms away"
        );

        director.clock(5000.0 + 6.0 * FRAME_MS);
        director.music_at(FIRST_BEAT_MS + 500.0);
        assert_eq!(played(&director.requests()), [Sound::RoundClear]);
    }

    #[test]
    fn the_lights_flash_as_the_beat_is_heard() {
        let mut director = directing_a_run();
        assert_eq!(director.beat(), 0.0, "no music, no beat");
        let mut at = |loop_ms: f64| {
            director.music_at(loop_ms);
            director.beat()
        };
        for beat in [0.0, 1.0, 37.0, 319.0] {
            let landing = FIRST_BEAT_MS + beat * BEAT_MS;
            assert!(
                (at(landing) - 1.0).abs() < 1e-6 && at(landing + 100.0) < 0.2,
                "beat {beat} lands bright, and fades"
            );
            assert!(
                at(landing - FRAME_MS) < 0.001,
                "a frame before beat {beat} it is dark"
            );
        }
        director.clock(5000.0 + MUSIC_LOST_MS);
        assert_eq!(director.beat(), 0.0, "the music has stopped");
    }

    #[test]
    fn a_ring_chimes_on_the_next_quarter_beat_as_high_as_it_hung() {
        let mut director = directing_a_run();
        director.music_at(FIRST_BEAT_MS + 30.0);
        director.chime([0.1, 0.0]);
        assert_eq!(played(&director.requests()), []);
        director.clock(5000.0 + 90.0);
        director.music_at(FIRST_BEAT_MS + 120.0);
        let low = director.requests();
        assert_eq!(played(&low), [Sound::Chime]);
        director.chime([0.9, 1.0]);
        director.clock(5000.0 + 220.0);
        director.music_at(FIRST_BEAT_MS + 250.0);
        let high = director.requests();
        assert!(
            (pitches(&high)[0] / pitches(&low)[0] - 4.0).abs() < 1e-4,
            "the tower is two octaves tall"
        );
        assert!(pans(&low)[0] < 0.0 && pans(&high)[0] > 0.0);
    }

    #[test]
    fn without_music_a_ring_chimes_at_once() {
        let mut director = directing_a_run();
        director.chime([0.5, 0.5]);
        assert_eq!(played(&director.requests()), [Sound::Chime]);
    }

    #[test]
    fn a_fanfare_is_let_go_where_the_loop_comes_round() {
        let mut director = directing_a_run();
        director.music_at(159_900.0);
        director.hear(&[Event::GoldRingOpen { round: 1 }], &state());
        director.clock(5000.0 + 12.0 * FRAME_MS);
        director.music_at(100.0);
        assert_eq!(
            played(&director.requests()),
            [],
            "the loop has come round, the beat has not"
        );
        director.clock(5000.0 + 16.0 * FRAME_MS);
        director.music_at(160.0);
        assert_eq!(played(&director.requests()), [Sound::Sting]);
    }

    #[test]
    fn the_end_of_a_run_is_marked_on_the_beat_too() {
        let mut director = directing_a_run();
        director.music_at(FIRST_BEAT_MS + 300.0);
        director.hear(&[Event::PlayerDeath(Death::Lava)], &state());
        director.moment(Moment::GameOver);
        assert_eq!(played(&director.requests()), [Sound::Death]);
        director.clock(5000.0 + 12.0 * FRAME_MS);
        director.music_at(FIRST_BEAT_MS + 500.0);
        assert_eq!(played(&director.requests()), [Sound::GameOver]);
    }

    #[test]
    fn a_new_run_does_not_hear_the_end_of_the_last() {
        let mut director = directing_a_run();
        director.music_at(FIRST_BEAT_MS + 300.0);
        director.moment(Moment::GameOver);
        director.moment(Moment::RunStart);
        director.clock(6000.0);
        assert_eq!(played(&director.requests()), [Sound::RunStart]);
    }

    #[test]
    fn a_fanfare_plays_at_once_when_there_is_no_music() {
        let mut director = directing_a_run();
        director.hear(&[Event::RoundStart { round: 2 }], &state());
        assert_eq!(played(&director.requests()), [Sound::Sting]);
    }

    #[test]
    fn a_fanfare_does_not_wait_for_music_that_has_stopped() {
        let mut director = directing_a_run();
        director.music_at(FIRST_BEAT_MS + 10.0);
        director.hear(
            &[Event::RoundClear { round: 1, blasted: 0, clean: false }],
            &state(),
        );
        assert_eq!(played(&director.requests()), []);
        director.clock(5000.0 + MUSIC_LOST_MS);
        assert_eq!(played(&director.requests()), [Sound::RoundClear]);
    }

    #[test]
    fn a_fanfare_does_not_wait_longer_than_a_beat_for_music_that_stands_still()
    {
        let mut director = directing_a_run();
        director.music_at(FIRST_BEAT_MS + 10.0);
        director.hear(
            &[Event::RoundClear { round: 1, blasted: 0, clean: false }],
            &state(),
        );
        let mut waited_ms = 0.0;
        while played(&director.requests()).is_empty() {
            waited_ms += FRAME_MS;
            assert!(waited_ms < 2.0 * BEAT_MS, "still waiting");
            director.clock(5000.0 + waited_ms);
            director.music_at(FIRST_BEAT_MS + 10.0);
        }
        assert!(
            (BEAT_MS..BEAT_MS + 2.0 * FRAME_MS).contains(&waited_ms),
            "waited {waited_ms} ms"
        );
    }

    #[test]
    fn a_run_starts_the_music_open_and_the_title_stops_it() {
        let mut director = director();
        director.moment(Moment::RunStart);
        let open = last_mix(&mut director);
        assert!(open.playing && open.brightness == 1.0);
        assert!(
            (open.gain - 0.56).abs() < 0.001,
            "the old game's level at the usual volume, not {}",
            open.gain
        );

        director.moment(Moment::Title);
        let stopped = last_mix(&mut director);
        assert!(!stopped.playing && stopped.gain == 0.0);
    }

    #[test]
    fn pausing_muffles_the_music_and_resuming_opens_it() {
        let mut director = directing_a_run();
        director.moment(Moment::Pause);
        let requests = director.requests();
        assert_eq!(played(&requests), [Sound::Pause]);
        let muffled =
            *mixes(&requests).last().expect("pausing changes the mix");
        assert!(
            muffled.playing && muffled.brightness < 0.5 && muffled.gain < 0.56
        );

        director.moment(Moment::Resume);
        let requests = director.requests();
        assert_eq!(played(&requests), [Sound::Resume]);
        let open = *mixes(&requests).last().expect("resuming changes the mix");
        assert!(
            open.playing
                && open.brightness == 1.0
                && (open.gain - 0.56).abs() < 0.001
        );
    }

    #[test]
    fn a_death_muffles_the_music_until_the_rider_is_back() {
        let mut director = directing_a_run();
        let mut fallen = state();
        fallen.player.invulnerable = i64::MAX;
        director.hear(&[Event::PlayerDeath(Death::Joust)], &fallen);
        assert!(last_mix(&mut director).brightness < 1.0);

        director.clock(6000.0);
        director.hear(&[], &fallen);
        assert!(
            last_mix(&mut director).brightness < 1.0,
            "the dip ends, the muffling does not"
        );

        director.clock(7000.0);
        director.hear(&[], &state());
        let open = last_mix(&mut director);
        assert!(open.brightness == 1.0 && (open.gain - 0.56).abs() < 0.001);
    }

    #[test]
    fn a_pause_during_a_death_resumes_into_the_muffled_music() {
        let mut director = directing_a_run();
        let mut fallen = state();
        fallen.player.invulnerable = i64::MAX;
        director.hear(&[Event::PlayerDeath(Death::Joust)], &fallen);
        director.moment(Moment::Pause);
        director.moment(Moment::Resume);
        assert_eq!(last_mix(&mut director).brightness, FALLEN.brightness);
    }

    #[test]
    fn the_music_dips_under_a_ring_and_comes_back() {
        let mut director = directing_a_run();
        director.hear(&[Event::Ring { order: 3, count: 1 }], &state());
        let dipped = last_mix(&mut director);
        assert!(
            (dipped.gain - 0.56 * 0.91).abs() < 0.001,
            "the old game's dip, not {}",
            dipped.gain
        );
        assert_eq!(dipped.brightness, 1.0);

        director.clock(5000.0 + FRAME_MS);
        assert_eq!(mixes(&director.requests()), [], "the dip holds for 18 ms");
        director.clock(5000.0 + 2.0 * FRAME_MS);
        let back = last_mix(&mut director);
        assert!((back.gain - 0.56).abs() < 0.001);
        assert_eq!(back.glide_ms, RING_DUCK.release_ms);
    }

    #[test]
    fn rivals_clashing_among_themselves_do_not_dip_the_music() {
        let mut director = directing_a_run();
        director.hear(&[Event::JoustClash { a: 4, b: 5 }], &state());
        let requests = director.requests();
        assert_eq!(played(&requests), [Sound::Clash]);
        assert_eq!(mixes(&requests), []);
    }

    #[test]
    fn a_sound_volume_of_nothing_plays_nothing() {
        let mut director = directing_a_run();
        director.set_sound_volume(0);
        director.hear(
            &[Event::Flap(Flap::Plain), Event::PlayerDeath(Death::Lava)],
            &state(),
        );
        director.moment(Moment::Pause);
        director.moment(Moment::Record);
        assert_eq!(played(&director.requests()), []);
    }

    #[test]
    fn a_music_volume_of_nothing_is_a_silent_mix() {
        let mut director = directing_a_run();
        director.set_music_volume(0);
        let silent = last_mix(&mut director);
        assert!(!silent.playing && silent.gain == 0.0);

        director.hear(&[Event::Ring { order: 1, count: 1 }], &state());
        director.moment(Moment::Pause);
        director.moment(Moment::Resume);
        assert!(mixes(&director.requests()).iter().all(|mix| mix.gain == 0.0));
    }

    #[test]
    fn the_volumes_run_from_nothing_to_ten_and_louder_is_louder() {
        let mut director = directing_a_run();
        director.set_sound_volume(200);
        director.set_music_volume(200);
        assert_eq!(
            (director.sound_volume(), director.music_volume()),
            (LOUDEST_VOLUME, LOUDEST_VOLUME)
        );
        let loudest = last_mix(&mut director).gain;
        assert!(loudest <= 1.0);
        director.set_music_volume(5);
        assert!(last_mix(&mut director).gain < loudest);

        let mut gains = Vec::new();
        for (step, volume) in [3, 10].into_iter().enumerate() {
            director.set_sound_volume(volume);
            director.clock(6000.0 + step as f64 * 1000.0);
            director.moment(Moment::Accept);
            let requests = director.requests();
            let Some(Request::Play { gain, .. }) = requests.first() else {
                panic!("no sound at volume {volume}")
            };
            gains.push(*gain);
        }
        assert!(gains[0] > 0.0 && gains[0] < gains[1] && gains[1] <= 1.0);
    }

    #[test]
    fn a_sound_comes_from_where_it_happens() {
        let mut director = directing_a_run();
        let mut pan_of_a_flap_at = |x_px: i64, at_ms: f64| {
            director.clock(at_ms);
            director
                .hear(&[Event::Flap(Flap::Plain)], &state_with_player_at(x_px));
            pans(&director.requests())[0]
        };
        let (left, middle, right) = (
            pan_of_a_flap_at(10, 6000.0),
            pan_of_a_flap_at(114, 6200.0),
            pan_of_a_flap_at(220, 6400.0),
        );
        assert!((-STAGE_WIDTH..-0.4).contains(&left), "{left}");
        assert_eq!(middle, 0.0);
        assert!((0.4..=STAGE_WIDTH).contains(&right), "{right}");
    }

    #[test]
    fn a_hatching_egg_is_heard_from_where_it_lies() {
        let mut director = directing_a_run();
        let mut state = state_with_player_at(114);
        state.actors.push(Actor {
            id: 9,
            kind: Kind::Egg,
            class: Class::Hunter,
            ghost: Ghost::Inky,
            tier: 1,
            life: Life::Hatching,
            body: Body { x: 230 * 256, y: 0, vx: 0, vy: 0 },
            facing: 1,
            plan: crate::sim::rivals::Plan::default(),
            timer: 0,
            rng_draws: 0,
            awarded: Some(false),
        });
        director.hear(&[Event::Hatch { actor: 9 }], &state);
        assert!(pans(&director.requests())[0] > 0.4);
    }

    #[test]
    fn each_egg_of_a_chain_is_higher_than_the_last() {
        let mut director = directing_a_run();
        let mut chain_pitches = Vec::new();
        for chain in 1..=8 {
            director.clock(5000.0 + chain as f64 * 100.0);
            director.hear(&[Event::EggTaken { actor: chain, chain }], &state());
            chain_pitches.extend(pitches(&director.requests()));
        }
        assert_eq!(chain_pitches[0], 1.0);
        assert!(
            chain_pitches[..6].windows(2).all(|pair| pair[1] > pair[0]),
            "{chain_pitches:?}"
        );
        assert_eq!(
            chain_pitches[5..],
            [2.0, 2.0, 2.0],
            "the chain tops out an octave up"
        );
    }

    #[test]
    fn each_ring_of_a_round_is_higher_than_the_last_and_the_gold_ring_is_its_own()
     {
        let mut director = directing_a_run();
        let mut ring_pitches = Vec::new();
        for count in 1..=6 {
            director.clock(5000.0 + count as f64 * 1000.0);
            director.hear(&[Event::Ring { order: 7 - count, count }], &state());
            ring_pitches.extend(pitches(&director.requests()));
        }
        assert_eq!(ring_pitches[0], 1.0);
        assert!(
            ring_pitches.windows(2).all(|pair| pair[1] > pair[0]),
            "{ring_pitches:?}"
        );

        director.clock(12_000.0);
        director.hear(&[Event::GoldRing], &state());
        let requests = director.requests();
        assert_eq!(
            (played(&requests), pitches(&requests)),
            (vec![Sound::GoldRing], vec![1.0])
        );
    }

    #[test]
    fn a_won_joust_has_a_thud_under_it_and_a_bigger_rival_rings_higher() {
        let mut director = directing_a_run();
        director.hear(
            &[Event::JoustWin { rival: 2, class: Class::Bounder }],
            &state(),
        );
        let requests = director.requests();
        assert_eq!(played(&requests), [Sound::Win, Sound::Thud]);
        assert_eq!(pitches(&requests), [1.0, 1.0]);

        director.clock(6000.0);
        director.hear(
            &[Event::JoustWin { rival: 3, class: Class::Shadow }],
            &state(),
        );
        let pitches = pitches(&director.requests());
        assert!(pitches[0] > 1.0 && pitches[1] == 1.0, "{pitches:?}");
    }

    #[test]
    fn every_moment_with_a_sound_plays_it() {
        let moments = [
            (Moment::MenuMove, Sound::MenuMove),
            (Moment::Accept, Sound::Accept),
            (Moment::Back, Sound::Back),
            (Moment::Pause, Sound::Pause),
            (Moment::Resume, Sound::Resume),
            (Moment::RunStart, Sound::RunStart),
            (Moment::GameOver, Sound::GameOver),
            (Moment::Record, Sound::Record),
            (Moment::Replay, Sound::Replay),
        ];
        let mut director = director();
        for (moment, sound) in moments {
            director.moment(moment);
            assert_eq!(played(&director.requests()), [sound]);
        }
        director.moment(Moment::Title);
        assert_eq!(played(&director.requests()), []);
    }

    #[test]
    fn a_menu_can_be_moved_through_for_as_long_as_the_clock_runs() {
        let mut director = director();
        let mut moves = 0;
        for frame in 0..600 {
            director.clock(f64::from(frame) * 100.0);
            director.moment(Moment::MenuMove);
            moves += played(&director.requests()).len();
        }
        assert_eq!(moves, 600);
    }

    #[test]
    fn a_clock_that_stops_or_runs_backwards_or_is_not_a_number_is_borne() {
        let mut director = directing_a_run();
        for now_ms in [f64::NAN, f64::NEG_INFINITY, -5.0, 100.0, f64::INFINITY]
        {
            director.clock(now_ms);
            director.music_at(now_ms);
            director.hear(
                &[Event::RoundClear { round: 1, blasted: 0, clean: true }],
                &state(),
            );
        }
        director.clock(9000.0);
        assert!(played(&director.requests()).contains(&Sound::RoundClear));
    }

    #[test]
    fn the_same_session_always_sounds_the_same() {
        let session = || {
            let mut director = director();
            let mut requests = Vec::new();
            director.moment(Moment::RunStart);
            for frame in 0..240 {
                director.clock(f64::from(frame) * FRAME_MS);
                director.music_at(f64::from(frame) * FRAME_MS);
                let mut events = vec![Event::Flap(Flap::Plain)];
                if frame % 50 == 7 {
                    events.extend([
                        Event::JoustClash { a: 0, b: 2 },
                        Event::Hatch { actor: 2 },
                    ]);
                }
                if frame == 100 {
                    events.push(Event::RoundClear {
                        round: 1,
                        blasted: 1,
                        clean: true,
                    });
                }
                director.hear(&events, &state_with_player_at(i64::from(frame)));
                requests.extend(director.requests());
            }
            requests
        };
        let first = session();
        assert!(played(&first).len() > 40);
        assert!(
            pitches(&first).iter().any(|&pitch| pitch != 1.0),
            "the flaps are jittered"
        );
        assert_eq!(first, session());
    }
}
