//! The game from the outside, as a player meets it: fingers, keys and time go
//! in, and out come the words of each screen and what the host is asked to
//! remember.
use std::collections::BTreeMap;

use struthio::flight::Recorder;
use struthio::game::Struthio;
use struthio::gfx::{Rect, Surface};
use struthio::host::{Extra, Game, Phase, Request, Signal, Tool};
use struthio::pilot::{Pilot, Skill};
use struthio::save::Memory;
use struthio::sim::State;
use struthio::sim::state::{Actor, Body, Class, Kind, Life, Manner, Shell};

const FRAME_MS: f64 = 1000.0 / 60.0;
/// The title gives up waiting within so many seconds, and no demonstration is
/// longer than this.
const IDLE_SECONDS: usize = 21;
const LONGEST_DEMO_SECONDS: usize = 81;
/// On a tall phone: a place on the left wing, and the button that pauses.
const LEFT_WING: (f32, f32) = (190.0, 1450.0);
const PAUSE: (f32, f32) = (720.0, 52.0);
/// There too: what the title offers beside a run that was left, and the last
/// choice of a paused one.
const NEW_RUN: (f32, f32) = (118.0, 1531.0);
const DAILY: (f32, f32) = (295.0, 1531.0);
const END_RUN: (f32, f32) = (384.0, 859.0);
/// The keys that lead from the title to the settings.
const TO_THE_SETTINGS: [&str; 3] = ["ArrowDown", "ArrowRight", "Enter"];
/// The first of the settings, on its card.
const SOUND: (f32, f32) = (384.0, 360.0);
/// What never stands still behind the end of a run, nor on its card: the moon
/// in the HUD and the one in the sky, which turn, and the choice that glows.
const NEVER_STILL: [Rect; 3] = [
    Rect::new(354, 4, 62, 64),
    Rect::new(480, 176, 256, 256),
    Rect::new(34, 690, 700, 98),
];

/// One visit to the game on a tall phone, and all the host has been asked so
/// far.
struct Visit {
    game: Struthio,
    now_ms: f64,
    /// Frames that had a new picture.
    drawn: usize,
    said: Vec<String>,
    stored: Vec<String>,
    /// What the host holds by now of what it was asked to remember.
    remembered: BTreeMap<String, String>,
    /// Sounds played.
    heard: usize,
    /// Pictures made ready to be kept, by name and size, and how often the
    /// player has kept one.
    pictures: Vec<(String, [usize; 2])>,
    kept: usize,
    /// The extras the player asked for.
    handed: Vec<Extra>,
}

impl Visit {
    /// Switches on with what an earlier visit left, and waits for the first
    /// screen: the title, or the desk's.
    fn with(remembered: Vec<Signal>) -> Visit {
        let mut visit = Visit::waking(remembered);
        visit.wait(30);
        assert_eq!(visit.screens(), ["STRUTHIO"]);
        visit
    }

    /// Switches on. The game has yet to wake.
    fn waking(remembered: Vec<Signal>) -> Visit {
        let mut game = Struthio::new();
        for (name, value) in
            [("touch", "1"), ("seed", "11"), ("date", "2026-12-25")]
        {
            game.signal(flag(name, value));
        }
        remembered.into_iter().for_each(|signal| game.signal(signal));
        game.signal(Signal::Entropy(5));
        game.signal(Signal::Room { width: 390.0, height: 844.0 });
        Visit {
            game,
            now_ms: 0.0,
            drawn: 0,
            said: Vec::new(),
            stored: Vec::new(),
            remembered: BTreeMap::new(),
            heard: 0,
            pictures: Vec::new(),
            kept: 0,
            handed: Vec::new(),
        }
    }

    fn wait(&mut self, frames: usize) {
        (0..frames).for_each(|_| self.next_frame(FRAME_MS));
    }

    /// Lets time pass on a slow host, which draws twelve frames a second.
    fn wait_seconds(&mut self, seconds: usize) {
        (0..12 * seconds).for_each(|_| self.next_frame(5.0 * FRAME_MS));
    }

    fn next_frame(&mut self, after_ms: f64) {
        self.now_ms += after_ms;
        self.drawn += usize::from(self.game.frame(self.now_ms).is_some());
        self.note();
    }

    /// The picture that is up, all of it.
    fn picture(&mut self) -> Surface {
        self.game.signal(Signal::Focus(true));
        self.now_ms += FRAME_MS;
        let frame = self.game.frame(self.now_ms).expect("it was asked for");
        frame.picture.clone()
    }

    /// Takes down what the game asks of its host.
    fn note(&mut self) {
        for request in self.game.requests() {
            match request {
                Request::Announce(words) => self.said.push(words),
                Request::Store { key, value } => {
                    self.stored.push(key.clone());
                    self.remembered.insert(key, value);
                }
                Request::Play { .. } => self.heard += 1,
                Request::Picture { name, picture } => self
                    .pictures
                    .push((name, [picture.width(), picture.height()])),
                Request::KeepPicture => self.kept += 1,
                Request::HandOver(extra) => self.handed.push(extra),
                _ => {}
            }
        }
    }

    fn tap(&mut self, place: (f32, f32)) {
        for phase in [Phase::Down, Phase::Up] {
            self.touch(1, phase, place);
            self.wait(2);
        }
    }

    /// One of several fingers comes down, or lifts.
    fn touch(&mut self, id: u32, phase: Phase, (x, y): (f32, f32)) {
        let tool = Tool::Finger;
        self.game.signal(Signal::Pointer { id, phase, tool, x, y });
    }

    fn press(&mut self, code: &str) {
        for down in [true, false] {
            self.game.signal(Signal::Key {
                code: code.into(),
                down,
                repeat: false,
            });
            self.wait(1);
        }
    }

    fn press_each(&mut self, codes: &[&str]) {
        codes.iter().for_each(|code| self.press(code));
    }

    /// Takes up the run that an earlier visit left: it waits on a card until it
    /// is resumed.
    fn take_up_the_run(&mut self) {
        self.press("Enter");
        self.wait(2);
        assert_eq!(self.screens(), ["PAUSED"]);
        self.press("Enter");
    }

    /// The screens announced since this was last asked, by the first of their
    /// words. A choice that is lit is said as well, but without a full stop.
    fn screens(&mut self) -> Vec<String> {
        let card = |words: String| Some(words.split_once(". ")?.0.to_string());
        self.said.drain(..).filter_map(card).collect()
    }

    fn stored_under(&self, part: &str) -> bool {
        self.stored.iter().any(|key| key.ends_with(part))
    }
}

fn flag(name: &str, value: &str) -> Signal {
    Signal::Flag { name: name.into(), value: value.into() }
}

/// What a host remembers of a run with one life left, about to be lost to a
/// rival a little higher.
fn a_run_about_to_end() -> Vec<Signal> {
    let mut state = State::new(9);
    state.lives = 1;
    state.score = 1250;
    state.climb.go = true;
    state.player.invulnerable = 0;
    let above = Body { y: state.player.body.y - 6 * 256, ..state.player.body };
    state.actors = vec![Actor {
        id: 1,
        kind: Kind::Rival,
        class: Class::Hunter,
        manner: Manner::Chaser,
        tier: 1,
        life: Life::Mounted,
        body: above,
        facing: -1,
        plan: struthio::sim::rivals::Plan::default(),
        timer: 0,
        awarded: false,
    }];
    state.next_actor_id = 2;
    what_a_host_keeps_of(&state, None)
}

/// What a host remembers of a saved run, whose `flight` may be on record.
fn what_a_host_keeps_of(state: &State, flight: Option<&str>) -> Vec<Signal> {
    let mut memory = Memory::default();
    memory.save_run(state, flight);
    let kept =
        memory.requests().into_iter().filter_map(|request| match request {
            Request::Store { key, value } => {
                Some(Signal::Stored { key, value })
            }
            _ => None,
        });
    kept.collect()
}

fn a_run_flown_for(ticks: usize) -> Vec<Signal> {
    a_run_up(9, ticks)
}

/// The seed of the tower that is everybody's on 25 December 2026.
const THE_TOWER_OF_CHRISTMAS: u32 = 1_294_219_629;

/// What a host remembers of a run that an expert flew for so many `ticks` up
/// the tower of a `seed`, all of it on record.
fn a_run_up(seed: u32, ticks: usize) -> Vec<Signal> {
    let (mut state, mut recorder, mut pilot) = (
        State::new(seed),
        Recorder::new(seed),
        Pilot::new(Skill::Expert, seed),
    );
    for _ in 0..ticks {
        let input = pilot.fly(&state);
        recorder.step(&mut state, &input);
    }
    assert_eq!(state.shell, Shell::Play, "it is not over");
    what_a_host_keeps_of(
        &state,
        recorder.flight().map(|flight| flight.to_text()).as_deref(),
    )
}

#[test]
fn a_thumb_on_the_resting_wings_resumes_the_run() {
    let mut visit = Visit::with(Vec::new());
    visit.press("Enter");
    visit.wait(30);
    visit.tap(LEFT_WING);
    visit.tap(PAUSE);
    assert_eq!(visit.screens(), ["PAUSED"]);
    visit.wait(10);
    visit.tap(LEFT_WING);
    assert_eq!(
        visit.screens(),
        [] as [&str; 0],
        "no card is up: the bird is in the air"
    );
    visit.tap(PAUSE);
    assert_eq!(visit.screens(), ["PAUSED"], "and could be paused again");
}

/// Whoever cannot wait taps on the box while the game still wakes.
#[test]
fn nothing_is_chosen_before_there_is_anything_to_choose_from() {
    let mut visit = Visit::waking(a_run_flown_for(600));
    visit.tap(NEW_RUN);
    visit.wait(30);
    assert_eq!(visit.screens(), ["STRUTHIO"]);
    assert_eq!(visit.stored, [""; 0], "no run took the place of the one left");
}

#[test]
fn a_finger_chooses_on_no_other_screen_than_it_came_down_on() {
    let mut visit = Visit::with(Vec::new());
    visit.press("Enter");
    visit.wait(30);
    visit.tap(PAUSE);
    visit.touch(2, Phase::Down, LEFT_WING);
    visit.tap(END_RUN);
    visit.wait(60);
    visit.stored.clear();
    visit.touch(2, Phase::Up, LEFT_WING);
    visit.wait(2);
    assert_eq!(visit.screens(), ["PAUSED", "GAME OVER"]);
    assert_eq!(visit.stored, [""; 0], "no other run has begun");
}

/// The two may come between two ticks, in either order: a phone's own way back
/// is told as Escape, and may lead out of the game.
#[test]
fn a_player_who_pauses_or_resumes_and_is_gone_finds_the_run_paused() {
    let mut visit = Visit::with(Vec::new());
    visit.press("Enter");
    visit.wait(30);
    for paused_already in [false, true] {
        let escape =
            Signal::Key { code: "Escape".into(), down: true, repeat: false };
        visit.game.signal(escape);
        visit.game.signal(Signal::Focus(false));
        visit.wait(30);
        visit.tap(PAUSE);
        let said: &[&str] = if paused_already { &[] } else { &["PAUSED"] };
        assert_eq!(visit.screens(), said, "it does not fly");
    }
}

#[test]
fn a_hidden_page_saves_the_run_without_being_given_another_frame() {
    let mut visit = Visit::with(Vec::new());
    visit.press("Enter");
    visit.wait(30);
    visit.stored.clear();
    visit.game.signal(Signal::Focus(false));
    visit.note();
    assert!(visit.stored_under(".run.active"), "stored: {:?}", visit.stored);
    assert_eq!(visit.screens(), ["PAUSED"]);
}

#[test]
fn a_run_that_was_left_is_a_whole_run_when_it_is_taken_up() {
    let mut visit = Visit::with(a_run_flown_for(3000));
    visit.take_up_the_run();
    visit.wait(10);
    visit.press("Escape");
    visit.press_each(&["ArrowUp", "Enter"]);
    assert_eq!(visit.screens(), ["PAUSED", "GAME OVER"]);
    let kept = |key: &str| visit.stored.iter().any(|stored| stored == key);
    assert!(
        kept("struthio.arcade.v1.flight"),
        "it can be the best flight: stored {:?}",
        visit.stored
    );
    visit.wait(30);
    visit.press_each(&["ArrowDown", "Enter"]);
    assert_eq!(
        visit.screens(),
        ["FLIGHT PHOTO"],
        "and there is a photograph to be had of it"
    );
}

#[test]
fn behind_the_end_of_a_run_is_that_run_however_long_it_was_watched_again() {
    let mut visit = Visit::with(vec![flag("calm", "1")]);
    visit.press("Enter");
    for _ in 0..12 {
        visit.press("ArrowLeft");
        visit.wait(20);
    }
    visit.press_each(&["Escape", "ArrowUp", "Enter"]);
    visit.wait(30);
    let mut after = |watched| {
        visit.press_each(&["ArrowDown", "Enter"]);
        visit.wait(watched);
        visit.press("Escape");
        visit.wait(110);
        visit.picture()
    };
    let (at_once, later) = (after(0), after(150));
    for (y, (row, again)) in at_once.rows().zip(later.rows()).enumerate() {
        let moved = (0..row.len()).find(|&x| {
            let still = |place: &Rect| !place.contains(x as i32, y as i32);
            row[x] != again[x] && NEVER_STILL.iter().all(still)
        });
        assert_eq!(moved, None, "something else is there in row {y}");
    }
    assert!(visit.screens().iter().all(|screen| screen != "FLIGHT PHOTO"));
}

/// It counts as much as if it had been taken up and ended: its score, and its
/// flight.
#[test]
fn a_run_that_was_left_goes_on_record_when_another_takes_its_place() {
    let on_record = |leaves_it: &dyn Fn(&mut Visit)| {
        let mut visit = Visit::with(a_run_flown_for(3000));
        leaves_it(&mut visit);
        visit.wait(30);
        ["table", "records", "flight"].map(|name| {
            visit.remembered.remove(&format!("struthio.arcade.v1.{name}"))
        })
    };
    let ended = on_record(&|visit| {
        visit.press("Enter");
        visit.tap(END_RUN);
    });
    assert!(ended.iter().all(Option::is_some), "{ended:?}");
    for another in [NEW_RUN, DAILY] {
        assert_eq!(on_record(&|visit| visit.tap(another)), ended);
    }
}

/// An old save has no flight beside it, and neither has one whose flight was
/// refused.
#[test]
fn last_flight_is_offered_only_if_there_is_one() {
    let mut remembered = a_run_flown_for(600);
    remembered.retain(|signal| {
        !matches!(signal, Signal::Stored { key, .. } if key.ends_with("flight"))
    });
    let mut visit = Visit::with(remembered);
    visit.press_each(&["Enter", "ArrowUp", "Enter"]);
    let over = visit.said.last().expect("the end of the run").clone();
    assert_eq!(visit.screens(), ["PAUSED", "GAME OVER"]);
    assert!(!over.contains("LAST FLIGHT"), "nothing was flown here: {over}");
}

#[test]
fn a_long_run_is_waited_for_and_nothing_pressed_meanwhile_counts() {
    let mut visit = Visit::with(a_run_flown_for(24_000));
    visit.press_each(&["Enter", "Enter"]);
    assert_eq!(visit.screens(), [] as [&str; 0], "it is on its way");
    visit.wait(60);
    assert_eq!(visit.screens(), ["PAUSED"], "and waits in its turn");
}

#[test]
fn a_run_that_cannot_be_saved_warns_on_the_pause_card() {
    let mut visit = Visit::with(Vec::new());
    visit.press_each(&["Enter", "Escape"]);
    assert!(
        visit.said.iter().all(|words| !words.contains("NOT SAVED")),
        "{:?}",
        visit.said
    );
    visit
        .game
        .signal(Signal::NotStored { key: "struthio.arcade.v1.run.A".into() });
    visit.wait(1);
    assert!(
        visit.said.last().is_some_and(|words| words.contains("NOT SAVED")),
        "{:?}",
        visit.said
    );
}

#[test]
fn a_second_chance_that_is_paused_says_that_it_is_not_saved() {
    let mut visit = Visit::with(Vec::new());
    visit.press("Enter");
    visit.wait(120);
    visit.press_each(&["Escape", "ArrowUp", "Enter"]);
    visit.wait(30);
    visit.press_each(&["ArrowDown", "Enter"]);
    visit.wait(40);
    assert_eq!(visit.screens(), ["PAUSED", "GAME OVER"]);
    visit.stored.clear();
    visit.press_each(&["ArrowUp", "Escape"]);
    assert!(visit.stored.is_empty(), "stored: {:?}", visit.stored);
    assert!(
        visit.said.iter().all(|words| words.contains("NOT SAVED")),
        "{:?}",
        visit.said
    );
    assert_eq!(visit.screens(), ["PAUSED"]);
}

#[test]
fn somebody_who_cannot_see_hears_what_there_is_to_choose_and_what_is_lit() {
    let mut visit = Visit::with(Vec::new());
    visit.press_each(&TO_THE_SETTINGS);
    visit.press_each(&["ArrowRight", "ArrowDown", "Escape"]);
    assert_eq!(
        visit.said,
        [
            "RECORDS",
            "SETTINGS",
            "SETTINGS. ← → CHANGE A SETTING. SOUND, 8, SELECTED. MUSIC, 8. \
             SCREEN SHAKE, ON. FLASHES, ON. SCANLINES, OFF. GHOST OF YOUR \
             BEST, ON. VIBRATION, ON. PLUMAGE, CREAM. BACK",
            "SOUND, 9",
            "MUSIC, 8",
            "STRUTHIO. ← → FLAP · ↑ RISE · ↓ DART. START. DAILY. RECORDS. \
             SETTINGS, SELECTED",
        ]
    );
}

#[test]
fn a_finger_can_turn_the_sound_off() {
    let mut visit = Visit::with(Vec::new());
    visit.press_each(&TO_THE_SETTINGS);
    assert_eq!(visit.screens(), ["SETTINGS"]);
    (0..4).for_each(|_| visit.tap(SOUND));
    assert_eq!(visit.said, ["SOUND, 9", "SOUND, 10", "SOUND, OFF", "SOUND, 1"]);
}

#[test]
fn a_card_left_alone_is_drawn_twenty_times_a_second_on_every_screen() {
    let mut visit = Visit::with(Vec::new());
    visit.press_each(&["Enter", "Escape"]);
    visit.wait(30);
    for hertz in [60, 90, 120, 144, 240] {
        visit.drawn = 0;
        for _ in 0..10 * hertz {
            visit.next_frame(1000.0 / f64::from(hertz));
        }
        assert!(visit.drawn.abs_diff(200) <= 1, "{hertz} Hz: {}", visit.drawn);
    }
}

#[test]
fn on_its_side_a_phone_shows_the_settings_without_wings_behind_them() {
    let mut visit = Visit::with(Vec::new());
    visit.game.signal(Signal::Room { width: 844.0, height: 390.0 });
    visit.press_each(&TO_THE_SETTINGS);
    let before = visit.picture();
    visit.tap(LEFT_WING);
    assert_eq!(visit.screens(), ["SETTINGS"]);
    let after = visit.picture();
    // The rows between the card's last choice and the note at its foot.
    for row in 1_110..1_200 {
        assert!(before.row(row) == after.row(row), "a wing is in row {row}");
    }
}

#[test]
fn turning_the_phone_pauses_the_run() {
    let mut visit = Visit::with(Vec::new());
    visit.press("Enter");
    visit.wait(30);
    visit.game.signal(Signal::Room { width: 844.0, height: 390.0 });
    visit.wait(2);
    assert_eq!(visit.screens(), ["PAUSED"]);
}

#[test]
fn the_last_fall_is_on_record_at_once_and_its_card_waits_for_the_feathers_to_settle()
 {
    let mut visit = Visit::with(a_run_about_to_end());
    visit.take_up_the_run();
    visit.wait(4);
    assert!(visit.stored_under(".table"), "stored: {:?}", visit.stored);
    assert_eq!(visit.screens(), [] as [&str; 0]);
    // The thumbs are still flapping for their life, right through the coming of
    // the card.
    for _ in 0..16 {
        visit.tap(LEFT_WING);
    }
    visit.tap(PAUSE);
    assert_eq!(
        visit.screens(),
        ["GAME OVER"],
        "none of it has begun another run: there is nothing to pause"
    );
    visit.wait(30);
    visit.tap(LEFT_WING);
    visit.tap(PAUSE);
    assert_eq!(
        visit.screens(),
        ["PAUSED"],
        "a flap once it has been read is a new run"
    );
}

/// `app/android/play.sh` presses the same keys on a real phone.
#[test]
fn the_extras_are_behind_the_settings_and_lead_back_out_again() {
    let mut visit = Visit::with(Extra::ALL.map(Signal::HasExtra).to_vec());
    visit.press_each(&[
        "ArrowDown",
        "ArrowRight",
        "Enter",
        "ArrowUp",
        "ArrowUp",
        "Enter",
    ]);
    assert_eq!(visit.handed, [Extra::Licences]);
    visit.press_each(&["ArrowUp", "Enter"]);
    assert_eq!(visit.screens(), ["SETTINGS", "EXTRAS"]);
    visit.press_each(&["Enter", "ArrowDown", "Enter"]);
    assert_eq!(visit.handed[1..], [Extra::Book, Extra::Stencil]);
    visit.press_each(&["Escape", "Escape"]);
    assert_eq!(visit.screens(), ["SETTINGS", "STRUTHIO"]);
}

/// Flies for as long as makes a run worth a photograph, ends it, and takes the
/// photograph.
fn photograph_a_run(visit: &mut Visit) {
    visit.press("Enter");
    visit.wait_seconds(6);
    visit.press("Escape");
    visit.press_each(&["ArrowUp", "Enter"]);
    assert_eq!(visit.screens(), ["PAUSED", "GAME OVER"]);
    visit.wait(30);
    visit.press_each(&["ArrowDown", "Enter"]);
    assert_eq!(visit.screens(), ["FLIGHT PHOTO"]);
}

#[test]
fn a_photograph_develops_by_itself_and_can_be_kept() {
    let mut visit = Visit::with(vec![Signal::KeepsPictures(true)]);
    photograph_a_run(&mut visit);
    visit.wait(140);
    assert_eq!(visit.pictures, [], "the light is still climbing");
    visit.wait(60);
    let [(name, size)] = &visit.pictures[..] else {
        panic!("one print to keep: {:?}", visit.pictures)
    };
    assert!(
        name.starts_with("struthio-2026-12-25-") && name.ends_with(".png"),
        "{name}"
    );
    assert_eq!(*size, [1080, 1919]);
    visit.press("Enter");
    assert_eq!(visit.kept, 1);
    visit.press("Escape");
    assert_eq!(visit.screens(), ["GAME OVER"]);
    visit.wait(30);
    visit.press("Enter");
    assert_eq!(
        visit.screens(),
        ["FLIGHT PHOTO"],
        "the choice that led there is the one that is lit"
    );
}

#[test]
fn a_player_who_will_not_wait_sees_the_photograph_at_once() {
    let mut visit = Visit::with(vec![Signal::KeepsPictures(true)]);
    photograph_a_run(&mut visit);
    visit.wait(10);
    visit.press("Enter");
    visit.wait(20);
    assert_eq!(
        (visit.pictures.len(), visit.kept),
        (1, 0),
        "that press developed it and did nothing else"
    );
}

#[test]
fn a_press_too_many_keeps_no_photograph_of_a_player_who_wants_less_motion() {
    let calm = vec![Signal::KeepsPictures(true), flag("calm", "")];
    let mut visit = Visit::with(calm);
    photograph_a_run(&mut visit);
    visit.press("Enter");
    visit.wait(20);
    assert_eq!(
        (visit.pictures.len(), visit.kept),
        (1, 0),
        "it is developed at once as it is, and not yet to be seen"
    );
}

#[test]
fn where_no_picture_can_be_kept_none_is_made_for_it() {
    let mut visit = Visit::with(Vec::new());
    photograph_a_run(&mut visit);
    visit.wait(200);
    visit.press("Enter");
    assert_eq!((visit.pictures.len(), visit.kept), (0, 0));
    assert_eq!(visit.screens(), ["GAME OVER"], "the one choice is to go back");
}

#[test]
fn a_daily_run_belongs_to_the_day_of_its_tower_though_it_ends_after_midnight() {
    let mut remembered = a_run_up(THE_TOWER_OF_CHRISTMAS, 3000);
    remembered.push(Signal::KeepsPictures(true));
    let mut visit = Visit::with(remembered);
    visit.take_up_the_run();
    visit.wait(10);
    visit.game.signal(flag("date", "2026-12-26"));
    for keys in [
        // The run is ended, and its photograph is looked at and kept.
        &["Escape", "ArrowUp", "Enter"][..],
        &["ArrowDown", "Enter"],
        &["Enter"],
        // Two screens back is the title, and from there it is on to RECORDS.
        &["Escape"],
        &["Escape"],
        &["ArrowDown", "Enter"],
    ] {
        keys.iter().for_each(|key| visit.press(key));
        visit.wait(30);
    }
    let [(photograph, _)] = &visit.pictures[..] else {
        panic!("one print to keep, after {:?}", visit.said)
    };
    assert!(photograph.starts_with("struthio-2026-12-25-"), "{photograph}");
    let records = visit.said.last().expect("the records are read out");
    assert!(records.contains("DAILY 25 DEC"), "{:?}", visit.said);
}

#[test]
fn a_title_left_alone_plays_to_itself_in_silence_until_somebody_comes() {
    let mut visit = Visit::with(Vec::new());
    visit.wait_seconds(IDLE_SECONDS);
    visit.stored.clear();
    visit.heard = 0;
    visit.wait_seconds(10);
    assert!(
        visit.stored.is_empty() && visit.heard == 0,
        "stored {:?}, heard {}",
        visit.stored,
        visit.heard
    );
    visit.tap(LEFT_WING);
    assert_eq!(
        visit.screens(),
        ["STRUTHIO"],
        "the tap calls the title back, and starts nothing"
    );
    visit.press("Enter");
    visit.wait(30);
    visit.tap(PAUSE);
    assert_eq!(visit.screens(), ["PAUSED"]);
}

#[test]
fn a_demonstration_ends_by_itself_and_comes_again() {
    let mut visit = Visit::with(Vec::new());
    visit.wait_seconds(IDLE_SECONDS + LONGEST_DEMO_SECONDS);
    assert_eq!(visit.screens().first().map(String::as_str), Some("STRUTHIO"));
    visit.screens();
    visit.wait_seconds(IDLE_SECONDS);
    visit.tap(LEFT_WING);
    assert_eq!(visit.screens(), ["STRUTHIO"]);
}

#[test]
fn a_player_who_wants_less_motion_is_shown_no_demonstration() {
    let mut visit = Visit::with(vec![flag("calm", "1")]);
    visit.wait_seconds(IDLE_SECONDS + 1);
    visit.press("Enter");
    visit.wait(30);
    visit.tap(PAUSE);
    assert_eq!(
        visit.screens(),
        ["PAUSED"],
        "the first press started a run: the title was still up"
    );
}

#[test]
fn at_the_desk_a_new_run_waits_for_the_key_that_is_its_first_flap() {
    let mut visit = Visit::with(vec![flag("desk", "")]);
    visit.wait_seconds(IDLE_SECONDS);
    assert_eq!(
        visit.screens(),
        [] as [&str; 0],
        "no title and no demonstration: a run that waits"
    );
    visit.heard = 0;
    visit.press_each(&["Escape", "KeyS", "ArrowUp"]);
    visit.tap(LEFT_WING);
    visit.tap(PAUSE);
    assert_eq!(visit.screens(), [] as [&str; 0]);
    visit.press("ArrowLeft");
    assert!(
        visit.heard >= 2,
        "the run starts, and the bird flaps: {} sounds",
        visit.heard
    );
    visit.wait(30);
    visit.press("Escape");
    assert_eq!(visit.screens(), ["PAUSED"]);
    visit.press("Space");
    visit.wait(10);
    visit.press("Escape");
    assert_eq!(visit.screens(), ["PAUSED"], "a wing key resumed it");
}

#[test]
fn the_desk_keeps_its_run_apart_and_ends_it_with_another_that_waits() {
    let mut visit = Visit::with(
        a_run_about_to_end().into_iter().chain([flag("desk", "1")]).collect(),
    );
    visit.press_each(&["Enter", "Escape"]);
    assert!(
        visit.stored.iter().all(|key| key.contains(".desk.")),
        "stored: {:?}",
        visit.stored
    );
    visit.press_each(&["ArrowDown", "ArrowDown", "Enter"]);
    visit.wait(30);
    visit.press("Enter");
    assert_eq!(visit.screens(), ["PAUSED", "GAME OVER", "STRUTHIO"]);
}

#[test]
fn every_way_back_leads_to_the_choice_that_led_away() {
    let to_the_extras = ["ArrowUp", "ArrowUp", "ArrowUp", "Enter"];
    let mut visit = Visit::with(Extra::ALL.map(Signal::HasExtra).to_vec());
    for (way, screen) in
        [(&TO_THE_SETTINGS[..], "SETTINGS"), (&to_the_extras, "EXTRAS")]
    {
        visit.press_each(way);
        assert_eq!(visit.screens(), [screen]);
        visit.press("Escape");
        visit.screens();
        visit.press("Enter");
        assert_eq!(visit.screens(), [screen], "it is still lit");
    }
}

/// What the game had stored that was released before the rules were mended: a
/// score, a best flight, and a run that waits.
fn what_the_released_game_left() -> Vec<Signal> {
    let stored = include_str!("golden/saves/released.stored").lines();
    let kept = stored.map(|line| {
        let (key, value) = line.split_once('\t').expect("key<TAB>value");
        Signal::Stored { key: key.into(), value: value.into() }
    });
    kept.collect()
}

#[test]
fn what_was_flown_by_other_rules_is_let_go_without_a_word() {
    let mut visit = Visit::with(what_the_released_game_left());
    visit.press("ArrowDown");
    visit.press("Enter");
    let records = visit.said.last().expect("a card");
    assert!(records.contains("6,750"), "the score is kept: {records}");
    visit.press("Escape");
    visit.press("ArrowUp");
    visit.press("Enter");
    visit.wait(600);
    visit.press("Escape");
    let paused = visit.said.last().expect("a card");
    assert!(paused.contains("SCORE 0 "), "it is a new run: {paused}");
    assert_eq!(visit.screens(), ["RECORDS", "STRUTHIO", "PAUSED"]);
}
