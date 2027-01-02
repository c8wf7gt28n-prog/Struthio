//! The game from the outside, as a player meets it: fingers, keys and time go
//! in, and out come the words of each screen and what the host is asked to
//! remember.
use struthio::flight::Recorder;
use struthio::game::Struthio;
use struthio::host::{Extra, Game, Phase, Request, Signal, Tool};
use struthio::pilot::{Pilot, Skill};
use struthio::save::Memory;
use struthio::sim::State;
use struthio::sim::state::{Actor, Body, Class, Ghost, Kind, Life};

const FRAME_MS: f64 = 1000.0 / 60.0;
/// The title gives up waiting within so many seconds, and no demonstration is
/// longer than this.
const IDLE_SECONDS: usize = 21;
const LONGEST_DEMO_SECONDS: usize = 81;
/// On a tall phone: a place on the left wing, and the button that pauses.
const LEFT_WING: (f32, f32) = (190.0, 1450.0);
const PAUSE: (f32, f32) = (720.0, 52.0);

/// One visit to the game on a tall phone, and all the host has been asked so
/// far.
struct Visit {
    game: Struthio,
    now_ms: f64,
    said: Vec<String>,
    stored: Vec<String>,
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
        let mut game = Struthio::new();
        for (name, value) in
            [("touch", "1"), ("seed", "11"), ("date", "2026-12-25")]
        {
            game.signal(flag(name, value));
        }
        remembered.into_iter().for_each(|signal| game.signal(signal));
        game.signal(Signal::Entropy(5));
        game.signal(Signal::Room { width: 390.0, height: 844.0 });
        let mut visit = Visit {
            game,
            now_ms: 0.0,
            said: Vec::new(),
            stored: Vec::new(),
            heard: 0,
            pictures: Vec::new(),
            kept: 0,
            handed: Vec::new(),
        };
        visit.wait(30);
        let first = visit.screens();
        // The desk goes straight to work.
        if first != ["STRUTHIO"] {
            assert_eq!(first, ["GEORGE A"], "his name comes before the title");
            visit.press("Enter");
            assert_eq!(visit.screens(), ["STRUTHIO"]);
        }
        visit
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
        self.game.frame(self.now_ms);
        self.note();
    }

    /// Takes down what the game asks of its host.
    fn note(&mut self) {
        for request in self.game.requests() {
            match request {
                Request::Announce(words) => self.said.push(words),
                Request::Store { key, .. } => self.stored.push(key),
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

    fn tap(&mut self, (x, y): (f32, f32)) {
        for phase in [Phase::Down, Phase::Up] {
            self.game.signal(Signal::Pointer {
                id: 1,
                phase,
                tool: Tool::Finger,
                x,
                y,
            });
            self.wait(2);
        }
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

    /// Takes up the run that an earlier visit left: it waits on a card until it
    /// is resumed.
    fn take_up_the_run(&mut self) {
        self.press("Enter");
        self.wait(2);
        assert_eq!(self.screens(), ["PAUSED"]);
        self.press("Enter");
    }

    /// The screens announced since this was last asked, by the first of their
    /// words.
    fn screens(&mut self) -> Vec<String> {
        self.said
            .drain(..)
            .map(|words| {
                words.split('.').next().unwrap_or_default().to_string()
            })
            .collect()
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
        ghost: Ghost::Blinky,
        tier: 1,
        life: Life::Mounted,
        body: above,
        facing: -1,
        plan: struthio::sim::rivals::Plan::default(),
        timer: 0,
        rng_draws: 0,
        awarded: Some(false),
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
    what_a_host_keeps_of(
        &state,
        recorder.flight().map(|flight| flight.to_text()).as_deref(),
    )
}

#[test]
fn his_name_gives_way_to_the_title_by_itself() {
    let mut game = Struthio::new();
    game.signal(flag("touch", "1"));
    game.signal(Signal::Room { width: 390.0, height: 844.0 });
    let mut visit = Visit {
        game,
        now_ms: 0.0,
        said: vec![],
        stored: vec![],
        heard: 0,
        pictures: vec![],
        kept: 0,
        handed: vec![],
    };
    visit.wait(4 * 60);
    assert_eq!(visit.screens(), ["GEORGE A"]);
    visit.wait(60);
    assert_eq!(visit.screens(), ["STRUTHIO"], "it goes on by itself");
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
    ["ArrowUp", "Enter"].iter().for_each(|key| visit.press(key));
    assert_eq!(visit.screens(), ["PAUSED", "GAME OVER"]);
    let kept = |key: &str| visit.stored.iter().any(|stored| stored == key);
    assert!(
        kept("struthio.arcade.v1.flight"),
        "it can be the best flight: stored {:?}",
        visit.stored
    );
    visit.wait(30);
    ["ArrowDown", "Enter"].iter().for_each(|key| visit.press(key));
    assert_eq!(
        visit.screens(),
        ["FLIGHT PHOTO"],
        "and there is a photograph to be had of it"
    );
}

#[test]
fn a_long_run_is_waited_for_and_nothing_pressed_meanwhile_counts() {
    let mut visit = Visit::with(a_run_flown_for(36_000));
    visit.press("Enter");
    visit.press("Enter");
    assert_eq!(visit.screens(), [] as [&str; 0], "it is on its way");
    visit.wait(60);
    assert_eq!(visit.screens(), ["PAUSED"], "and waits in its turn");
}

#[test]
fn a_run_that_cannot_be_saved_warns_on_the_pause_card() {
    let mut visit = Visit::with(Vec::new());
    visit.press("Enter");
    visit.press("Escape");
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
    assert_eq!(
        visit.screens(),
        ["GAME OVER"],
        "and none of it has pressed anything on the card"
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
    let mut visit = Visit::with(vec![Signal::HasExtras]);
    ["ArrowDown", "ArrowRight", "Enter", "ArrowUp", "ArrowUp", "Enter"]
        .iter()
        .for_each(|key| visit.press(key));
    assert_eq!(visit.screens(), ["SETTINGS", "EXTRAS"]);
    ["Enter", "ArrowDown", "Enter"].iter().for_each(|key| visit.press(key));
    assert_eq!(visit.handed, [Extra::Book, Extra::Stencil]);
    ["Escape", "Escape"].iter().for_each(|key| visit.press(key));
    assert_eq!(visit.screens(), ["SETTINGS", "STRUTHIO"]);
}

#[test]
fn the_team_of_1982_is_thanked_behind_the_records() {
    let mut visit = Visit::with(Vec::new());
    ["ArrowDown", "Enter", "Enter"].iter().for_each(|key| visit.press(key));
    assert_eq!(visit.screens(), ["RECORDS", "WITH THANKS"]);
    ["Escape", "Escape"].iter().for_each(|key| visit.press(key));
    assert_eq!(visit.screens(), ["RECORDS", "STRUTHIO"]);
}

/// Flies for as long as makes a run worth a photograph, ends it, and takes the
/// photograph.
fn photograph_a_run(visit: &mut Visit) {
    visit.press("Enter");
    visit.wait_seconds(6);
    visit.press("Escape");
    ["ArrowUp", "Enter"].iter().for_each(|key| visit.press(key));
    assert_eq!(visit.screens(), ["PAUSED", "GAME OVER"]);
    visit.wait(30);
    ["ArrowDown", "Enter"].iter().for_each(|key| visit.press(key));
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
    for key in ["Escape", "KeyS", "ArrowUp"] {
        visit.press(key);
    }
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
    visit.press("Enter");
    visit.press("Escape");
    assert!(
        visit.stored.iter().all(|key| key.contains(".desk.")),
        "stored: {:?}",
        visit.stored
    );
    visit.press("ArrowDown");
    visit.press("ArrowDown");
    visit.press("Enter");
    visit.wait(30);
    visit.press("Enter");
    assert_eq!(visit.screens(), ["PAUSED", "GAME OVER", "STRUTHIO"]);
}

#[test]
fn a_screen_that_was_left_is_come_back_to_where_it_was_left() {
    let mut visit = Visit::with(Vec::new());
    visit.press("ArrowDown");
    visit.press("ArrowRight");
    visit.press("Enter");
    visit.press("Escape");
    visit.press("Enter");
    let screens = visit.screens();
    assert_eq!(
        screens.iter().filter(|screen| *screen == "SETTINGS").count(),
        2,
        "{screens:?}"
    );
}
