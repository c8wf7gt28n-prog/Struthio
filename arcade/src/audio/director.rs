//! The director: what is heard, and when. It listens to each tick of the
//! rules and to the moments the arcade tells it about, and leaves `Play` and
//! `Music` requests for the host. A host cannot stop a sound it has started,
//! so the old mixer's caps on how much may ring at once are held at the door.
use super::call::{Call, call, calls_for, chime};
use super::cue::Cue;
use super::music::{MusicLoop, Occasion, taper};
use super::note::interval;
use super::sound::{Instrument, Sound};
use super::tempo::Tempo;
use crate::host::Request;
use crate::save::Volume;
use crate::sim::event::Event;
use crate::sim::rng;
use crate::sim::state::State;
use std::cmp::Reverse;

/// Something outside the rules that the arcade tells the director about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Moment {
    /// The choice in a menu moved.
    MenuMove,
    Accept,
    Back,
    Pause,
    Resume,
    /// A run begins, or a second chance at one: the music starts.
    RunStart,
    /// The run has ended. The rules say so too, but only the arcade knows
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

impl Moment {
    /// What is heard of it, if anything.
    fn sound(self) -> Option<Sound> {
        match self {
            Moment::MenuMove => Some(Sound::MenuMove),
            Moment::Accept => Some(Sound::Accept),
            Moment::Back => Some(Sound::Back),
            Moment::Pause => Some(Sound::Pause),
            Moment::Resume => Some(Sound::Resume),
            Moment::RunStart => Some(Sound::RunStart),
            Moment::GameOver => Some(Sound::GameOver),
            Moment::Record => Some(Sound::Record),
            Moment::Replay => Some(Sound::Replay),
            Moment::Shutter => Some(Sound::Shutter),
            Moment::Title => None,
        }
    }

    /// How long the music takes to change for it, if it does.
    fn glide_ms(self) -> Option<u16> {
        match self {
            Moment::Pause => Some(180),
            Moment::Resume => Some(300),
            Moment::RunStart | Moment::Replay => Some(400),
            Moment::Title => Some(500),
            Moment::GameOver => Some(700),
            _ => None,
        }
    }
}

/// `Play`'s gain for a sound at the loudest volume. At the usual volume it is
/// about what the old game's effects bus, master gain and limiter came to.
const SOUND_FULL_GAIN: f32 = 0.24;
/// How long the music takes to follow its volume.
const VOLUME_GLIDE_MS: u16 = 100;
/// The old mixer let this many notes ring at once.
const MOST_RINGING: usize = 32;
/// And this many of them could be notes that hold on.
const MOST_SUSTAINED: usize = 10;
/// What the jitter's dice begin with. Any number would do, were it always the
/// same.
const JITTER_SEED: u32 = 0x5712_0717;

/// Decides what is heard. The module's example shows it at work.
pub struct Director {
    now_ms: f64,
    /// How loud the sounds are; the music has a volume of its own.
    volume: Volume,
    music: MusicLoop,
    tempo: Tempo,
    /// What it knows of each sound, by id.
    known: [Known; Sound::ALL.len()],
    ringing: Vec<Ringing>,
    waiting: Vec<Waiting>,
    /// The jitter's own dice, so that the same flight always sounds the same.
    dice: u32,
    requests: Vec<Request>,
}

/// What the director knows of one sound.
#[derive(Clone, Copy)]
struct Known {
    /// How long it rings at its own pitch.
    length_ms: f64,
    sustained: bool,
    last_begun_ms: Option<f64>,
}

/// A sound that the host is taken to be still playing.
struct Ringing {
    until_ms: f64,
    sustained: bool,
}

/// A call held for the music's next step.
struct Waiting {
    call: Call,
    step_ms: f64,
    /// The step the music was in when the call was made.
    step: i64,
    /// When to stop waiting, whatever the music does.
    give_up_ms: f64,
}

impl Director {
    /// A director at the title screen, both volumes as the game was mixed.
    pub fn new(instrument: &Instrument) -> Director {
        let known = |sound: Sound| Known {
            length_ms: instrument.length_ms(sound),
            sustained: sound.sustains(),
            last_begun_ms: None,
        };
        Director {
            now_ms: 0.0,
            volume: Volume::USUAL,
            music: MusicLoop::new(),
            tempo: Tempo::default(),
            known: Sound::ALL.map(known),
            ringing: Vec::new(),
            waiting: Vec::new(),
            dice: JITTER_SEED,
            requests: Vec::new(),
        }
    }

    /// Sets how loud the sounds are. At `Volume::SILENT` nothing is played.
    pub fn set_sound_volume(&mut self, volume: Volume) {
        self.volume = volume;
    }

    /// Sets how loud the music is. At `Volume::SILENT` it stops.
    pub fn set_music_volume(&mut self, volume: Volume) {
        self.music.volume = volume;
        self.retune(VOLUME_GLIDE_MS);
    }

    /// Tells the time, on the host's steady millisecond clock. Call it
    /// once a frame, before its ticks: dips in the music end and sounds held
    /// for the beat are let go by this clock, on every screen.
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
            self.tempo.heard_at(loop_ms, self.now_ms);
        }
        self.settle();
    }

    /// The music's beat, for the lights that keep time with it: 1 as it lands,
    /// dying away before the next, and 0 while no music plays.
    pub fn beat(&self) -> f32 {
        self.tempo.beat(self.now_ms)
    }

    /// Hears one tick of the rules: its events, and the state they left.
    pub fn hear(&mut self, events: &[Event], state: &State) {
        let mut calls: Vec<Call> =
            events.iter().flat_map(|event| calls_for(event, state)).collect();
        calls.sort_by_key(|call| Reverse(Cue::of(call.sound).priority));
        for call in calls {
            self.ask(call);
        }
        self.requests.extend(self.music.follow(events, state, self.now_ms));
    }

    /// Hears of something outside the rules.
    pub fn moment(&mut self, moment: Moment) {
        match moment {
            Moment::Title => self.enter(Occasion::Title),
            Moment::RunStart => self.enter(Occasion::Run),
            Moment::Replay => self.enter(Occasion::Replay),
            Moment::GameOver => self.enter(Occasion::Over),
            Moment::Pause => self.music.paused = true,
            // A run that an earlier visit left is heard here for the first
            // time.
            Moment::Resume if self.music.occasion != Occasion::Run => {
                self.enter(Occasion::Run)
            }
            Moment::Resume => self.music.paused = false,
            _ => {}
        }
        if let Some(sound) = moment.sound() {
            self.ask(call(sound));
        }
        if let Some(glide_ms) = moment.glide_ms() {
            self.retune(glide_ms);
        }
    }

    /// A ring of a run comes into its photograph, so far across it and so high
    /// in the tower, 0 to 1. It chimes.
    pub fn chime(&mut self, ring: [f32; 2]) {
        self.ask(chime(ring));
    }

    /// What the host should play and how the music should sound, oldest
    /// first. Each request is handed over once.
    pub fn requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }

    /// Starts an occasion afresh: nothing of the last one is still waiting.
    fn enter(&mut self, occasion: Occasion) {
        self.music.enter(occasion);
        self.waiting.clear();
    }

    /// Lets go of what time has finished with: sounds that have rung out, calls
    /// whose step has come, a dip in the music that is over.
    fn settle(&mut self) {
        self.ringing.retain(|ringing| ringing.until_ms > self.now_ms);
        for waiting in std::mem::take(&mut self.waiting) {
            let step = self.tempo.step(waiting.step_ms, self.now_ms);
            if step != Some(waiting.step) || self.now_ms >= waiting.give_up_ms {
                self.play(waiting.call);
            } else {
                self.waiting.push(waiting);
            }
        }
        self.requests.extend(self.music.settle(self.now_ms));
    }

    fn retune(&mut self, glide_ms: u16) {
        self.requests.extend(self.music.retuned(glide_ms));
    }

    /// Plays a call now, or holds it for the music if it is of that kind and
    /// there is any.
    fn ask(&mut self, call: Call) {
        if let Some(step_ms) = Cue::of(call.sound).step_ms
            && let Some(step) = self.tempo.step(step_ms, self.now_ms)
        {
            let give_up_ms = self.now_ms + step_ms;
            self.waiting.push(Waiting { call, step_ms, step, give_up_ms });
        } else {
            self.play(call);
        }
    }

    /// Plays a call, unless the sounds are off, or it was played just now, or
    /// too much is ringing already.
    fn play(&mut self, call: Call) {
        let cue = Cue::of(call.sound);
        let id = usize::from(call.sound.id());
        let Known { length_ms, sustained, last_begun_ms } = self.known[id];
        let rested = last_begun_ms
            .is_none_or(|begun_ms| self.now_ms - begun_ms >= cue.rest_ms);
        let has_room = cue.protected || self.has_room(sustained);
        if self.volume == Volume::SILENT || !rested || !has_room {
            return;
        }
        let semitones = call.semitones + self.jitter(cue.jitter_semitones);
        let pitch = interval(f64::from(semitones)) as f32;
        let until_ms = self.now_ms + length_ms / f64::from(pitch);
        self.ringing.push(Ringing { until_ms, sustained });
        self.known[id].last_begun_ms = Some(self.now_ms);
        self.requests.push(Request::Play {
            sound: call.sound.id(),
            gain: SOUND_FULL_GAIN * taper(self.volume) * cue.level,
            pan: call.pan,
            pitch,
        });
    }

    /// Whether another sound may ring; fewer may that hold on.
    fn has_room(&self, sustained: bool) -> bool {
        let held = self.ringing.iter().filter(|ringing| ringing.sustained);
        self.ringing.len() < MOST_RINGING
            && (!sustained || held.count() < MOST_SUSTAINED)
    }

    /// A whole number of semitones up or down, as the old game drew them.
    fn jitter(&mut self, most_semitones: u8) -> i32 {
        if most_semitones == 0 {
            return 0;
        }
        let roll = rng::next(&mut self.dice) as f32 / u32::MAX as f32;
        ((roll * 2.0 - 1.0) * f32::from(most_semitones)).round() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::super::tempo::BEAT_MS;
    use super::*;
    use crate::host::Music;
    use crate::sim::event::Death;
    use crate::sim::state::{Actor, Body, Class, Flap, Kind, Life, Manner};

    /// One frame of a sixty-a-second clock.
    const FRAME_MS: f64 = 1000.0 / 60.0;
    /// The first beat lands this far into the music.
    const FIRST_BEAT_MS: f64 = 148.0;
    /// Music that was not heard of for this long has stopped.
    const MUSIC_LOST_MS: f64 = 250.0;
    /// How far to either side a sound can be.
    const STAGE_WIDTH: f32 = 0.7;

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
        director.hear(&[Event::Flap(Flap::Straight); 50], &state());
        assert_eq!(played(&director.requests()), [Sound::Flap]);
    }

    #[test]
    fn a_flap_is_not_begun_again_until_it_has_rested() {
        let mut director = directing_a_run();
        let mut flaps = 0;
        for frame in 0..60 {
            director.clock(5000.0 + f64::from(frame) * FRAME_MS);
            director.hear(&[Event::Flap(Flap::Straight)], &state());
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
        director.hear(
            &[Event::PlayerDeath { cause: Death::Lava, x: 0, y: 0 }],
            &state(),
        );
        assert_eq!(played(&director.requests()), [Sound::Death]);
    }

    #[test]
    fn the_most_important_cue_of_a_tick_is_played_first() {
        let mut director = directing_a_run();
        let events = [
            Event::Flap(Flap::Straight),
            Event::EggTaken { actor: 3, chain: 1 },
            Event::PlayerDeath { cause: Death::Joust, x: 0, y: 0 },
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
    fn rings_that_come_into_the_photograph_together_are_a_chord() {
        let mut director = directing_a_run();
        director.music_at(FIRST_BEAT_MS + 30.0);
        for ring in [[0.1, 0.2], [0.5, 0.5], [0.9, 0.7]] {
            director.chime(ring);
        }
        director.clock(5000.0 + 90.0);
        director.music_at(FIRST_BEAT_MS + 120.0);
        let chord = pitches(&director.requests());
        assert!(
            chord.len() == 3 && chord.is_sorted_by(|low, high| low < high),
            "{chord:?}"
        );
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
        director.hear(
            &[Event::PlayerDeath { cause: Death::Lava, x: 0, y: 0 }],
            &state(),
        );
        director.moment(Moment::GameOver);
        assert_eq!(played(&director.requests()), [Sound::Death]);
        director.clock(5000.0 + 12.0 * FRAME_MS);
        director.music_at(FIRST_BEAT_MS + 500.0);
        assert_eq!(played(&director.requests()), [Sound::GameOver]);
    }

    #[test]
    fn a_run_ended_from_the_pause_card_sounds_like_any_that_is_over() {
        let [fallen, given_up] = [false, true].map(|paused| {
            let mut director = directing_a_run();
            if paused {
                director.moment(Moment::Pause);
            }
            director.moment(Moment::GameOver);
            last_mix(&mut director)
        });
        assert_eq!(given_up, fallen);
    }

    #[test]
    fn a_record_is_told_with_the_end_of_its_run() {
        let mut director = directing_a_run();
        director.music_at(FIRST_BEAT_MS + 300.0);
        director.moment(Moment::GameOver);
        director.moment(Moment::Record);
        director.clock(5000.0 + 12.0 * FRAME_MS);
        director.music_at(FIRST_BEAT_MS + 500.0);
        let endings = [Sound::GameOver, Sound::Record];
        assert_eq!(played(&director.requests()), endings);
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
        director.hear(
            &[Event::PlayerDeath { cause: Death::Joust, x: 0, y: 0 }],
            &fallen,
        );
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
        director.hear(
            &[Event::PlayerDeath { cause: Death::Joust, x: 0, y: 0 }],
            &fallen,
        );
        director.moment(Moment::Pause);
        director.moment(Moment::Resume);
        assert_eq!(last_mix(&mut director).brightness, 0.45);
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
        assert_eq!(back.glide_ms, 110);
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
        director.set_sound_volume(Volume::SILENT);
        director.hear(
            &[
                Event::Flap(Flap::Straight),
                Event::PlayerDeath { cause: Death::Lava, x: 0, y: 0 },
            ],
            &state(),
        );
        director.moment(Moment::Pause);
        director.moment(Moment::Record);
        assert_eq!(played(&director.requests()), []);
    }

    #[test]
    fn a_music_volume_of_nothing_is_a_silent_mix() {
        let mut director = directing_a_run();
        director.set_music_volume(Volume::SILENT);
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
        director.set_sound_volume(Volume::new(200));
        director.set_music_volume(Volume::new(200));
        assert_eq!(
            [director.volume, director.music.volume],
            [Volume::new(Volume::LOUDEST); 2]
        );
        let loudest = last_mix(&mut director).gain;
        assert!(loudest <= 1.0);
        director.set_music_volume(Volume::new(5));
        assert!(last_mix(&mut director).gain < loudest);

        let mut gains = Vec::new();
        for (step, volume) in [3, 10].into_iter().enumerate() {
            director.set_sound_volume(Volume::new(volume));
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
            director.hear(
                &[Event::Flap(Flap::Straight)],
                &state_with_player_at(x_px),
            );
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
            manner: Manner::Mirror,
            tier: 1,
            life: Life::Hatching,
            body: Body { x: 230 * 256, y: 0, vx: 0, vy: 0 },
            facing: 1,
            plan: crate::sim::rivals::Plan::default(),
            timer: 0,
            awarded: false,
        });
        director.hear(&[Event::Hatch { actor: 9, x: 230 * 256, y: 0 }], &state);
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
            &[Event::JoustWin { rival: 2, class: Class::Bounder, x: 0, y: 0 }],
            &state(),
        );
        let requests = director.requests();
        assert_eq!(played(&requests), [Sound::Win, Sound::Thud]);
        assert_eq!(pitches(&requests), [1.0, 1.0]);

        director.clock(6000.0);
        director.hear(
            &[Event::JoustWin { rival: 3, class: Class::Shadow, x: 0, y: 0 }],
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
                let mut events = vec![Event::Flap(Flap::Straight)];
                if frame % 50 == 7 {
                    events.extend([
                        Event::JoustClash { a: 0, b: 2 },
                        Event::Hatch { actor: 2, x: 0, y: 0 },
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
