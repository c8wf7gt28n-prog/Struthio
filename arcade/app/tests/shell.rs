//! A player with an app, and no phone around it: the game starts, is played
//! with two thumbs, is put away and comes back.
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use struthio::gfx::Surface;
use struthio::host::{FRAME_WIDTH, Phase, Signal, Tool};
use struthio_app::shell::{Phone, Shell};
use struthio_app::sound::Mixer;

/// Writes down what the game asked of it.
#[derive(Clone, Default)]
struct Notebook(Rc<RefCell<Vec<String>>>);

impl Phone for Notebook {
    fn buzz(&self, ms: u16) {
        self.0.borrow_mut().push(format!("buzz {ms}"));
    }

    fn announce(&self, words: &str) {
        self.0.borrow_mut().push(format!("say {words}"));
    }

    fn offer(&self, name: &str, picture: &Surface) {
        self.0.borrow_mut().push(format!("offer {name} {}", picture.width()));
    }

    fn leave(&self) {
        self.0.borrow_mut().push("leave".to_string());
    }
}

/// An app that runs at sixty frames a second, faster than time.
struct App {
    shell: Shell<Notebook>,
    mixer: Mixer,
    notes: Notebook,
    frames: u32,
    /// The height of the last picture, and the fewest rows that were ever new
    /// in one.
    height: usize,
    fewest_rows: usize,
    loudest: f32,
}

impl App {
    fn open(folder: &Path) -> App {
        let notes = Notebook::default();
        let (mut shell, mixer) = Shell::open(folder, false, notes.clone());
        shell.tell(Signal::Viewport { width: 390.0, height: 844.0 });
        App {
            shell,
            mixer,
            notes,
            frames: 0,
            height: 0,
            fewest_rows: usize::MAX,
            loudest: 0.0,
        }
    }

    fn run(&mut self, frames: u32) {
        for _ in 0..frames {
            self.frames += 1;
            let (height, fewest_rows) =
                (&mut self.height, &mut self.fewest_rows);
            self.shell.turn(f64::from(self.frames) * 1000.0 / 60.0, |frame| {
                assert_eq!(frame.picture.width(), FRAME_WIDTH);
                *height = frame.picture.height();
                *fewest_rows = frame.fresh_rows.min(*fewest_rows);
            });
            let mut samples = [0.0; 1600];
            self.mixer.fill(&mut samples);
            self.loudest =
                samples.iter().fold(self.loudest, |loudest, sample| {
                    loudest.max(sample.abs())
                });
        }
    }

    fn finger(&mut self, id: u32, phase: Phase, x: f32, y: f32) {
        self.shell.tell(Signal::Pointer {
            id,
            phase,
            tool: Tool::Finger,
            x,
            y,
        });
    }

    fn tap(&mut self, (x, y): (f32, f32)) {
        self.finger(1, Phase::Down, x, y);
        self.run(4);
        self.finger(1, Phase::Up, x, y);
        self.run(4);
    }

    fn press(&mut self, code: &str) {
        for down in [true, false] {
            self.shell.tell(Signal::Key {
                code: code.to_string(),
                down,
                repeat: false,
            });
            self.run(4);
        }
    }

    fn asked_to_leave(&self) -> bool {
        self.notes.0.borrow().contains(&"leave".to_string())
    }

    fn said(&self, words: &str) -> bool {
        self.notes
            .0
            .borrow()
            .iter()
            .any(|note| note.starts_with("say ") && note.contains(words))
    }
}

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir()
        .join(format!("struthio-shell-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    folder
}

/// So many frames bring the game past the name it opens on, to its title.
const OPENING: u32 = 320;

/// The first choice on a card, a wing and the pause sign, in pixels of the
/// frame.
const FIRST_CHOICE: (f32, f32) = (384.0, 1440.0);
const LEFT_WING: (f32, f32) = (189.0, 1449.0);
const PAUSE: (f32, f32) = (719.0, 51.0);

#[test]
fn a_run_is_played_put_away_and_taken_up_again() {
    let folder = folder("run");
    let mut app = App::open(&folder);
    app.run(OPENING);
    assert!(app.said("STRUTHIO"), "the title is up");
    assert_eq!(app.height, 1662, "the picture is as tall as the phone");
    app.tap(FIRST_CHOICE);
    app.run(60);
    assert!(app.loudest > 0.05, "it can be heard");
    for _ in 0..12 {
        app.tap(LEFT_WING);
    }
    app.shell.look_away();
    assert!(app.said("PAUSED"));
    drop(app);

    let mut app = App::open(&folder);
    app.run(OPENING);
    app.tap(FIRST_CHOICE);
    app.run(30);
    assert!(app.said("PAUSED"), "the run waits where it was left");
    assert_eq!(
        app.fewest_rows, 1264,
        "and beneath the card nothing is drawn again"
    );
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_way_back_leads_out_of_the_game_only_from_its_title() {
    let folder = folder("back");
    let mut app = App::open(&folder);
    app.run(OPENING);
    app.tap(FIRST_CHOICE);
    app.run(30);
    app.press("Escape");
    assert!(app.said("PAUSED"));
    app.press("Escape");
    app.run(30);
    assert!(!app.asked_to_leave(), "from the pause it leads to the run again");
    drop(app);

    let mut app = App::open(&folder);
    app.run(OPENING);
    app.press("Escape");
    assert!(app.asked_to_leave());
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_phone_with_no_room_plays_all_the_same() {
    let file = folder("no-room");
    fs::write(&file, "").unwrap();
    let mut app = App::open(&file.join("inside"));
    app.run(OPENING);
    app.tap(FIRST_CHOICE);
    app.run(30);
    app.tap(PAUSE);
    assert!(
        app.said("SAVES ARE OFF") && app.said("NOT SAVED"),
        "and the player is told"
    );
    fs::remove_file(file).unwrap();
}
