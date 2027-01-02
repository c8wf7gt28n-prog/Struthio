//! The app's loop. It sleeps until Android has something to say: that a finger
//! is down, that the player has gone, or that it is time for the next picture.
use super::gamepads::Gamepads;
use super::handset::Handset;
use super::keys;
use super::metronome::{self, Metronome};
use super::window::Window;
use crate::pace;
use crate::play::Play;
use android_activity::input::{
    InputEvent, KeyEvent, MotionAction, MotionEvent, Pointer, ToolType,
};
use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
use std::path::PathBuf;
use struthio::host::{Phase, Signal, Tool};

/// On a phone that is spared, a picture never follows another sooner than this:
/// some screens beat faster than they were asked to.
const SPARING_NANOS: i64 = 10_000_000;

pub struct Stage {
    app: AndroidApp,
    handset: Handset,
    play: Play<Handset>,
    gamepads: Gamepads,
    metronome: Metronome,
    /// When the last picture was due, by the clock of the metronome.
    drawn_nanos: i64,
    /// So many pictures a second are asked for.
    pictures: u32,
    /// None while the game cannot be seen.
    window: Option<Window>,
    open: bool,
}

impl Stage {
    pub fn new(app: AndroidApp) -> Stage {
        let handset = Handset::new(app.clone());
        // Where there is no folder none can be made, and the player is told.
        let saves = app
            .internal_data_path()
            .unwrap_or_else(|| PathBuf::from("/nowhere"));
        let play = Play::open(&saves, handset.is_calm(), handset.clone());
        Stage {
            app,
            handset,
            play,
            gamepads: Gamepads::default(),
            metronome: Metronome::new(),
            drawn_nanos: 0,
            pictures: pace::FULL,
            window: None,
            open: true,
        }
    }

    /// Returns when the player has closed the app.
    pub fn run(mut self) {
        let app = self.app.clone();
        while self.open {
            app.poll_events(None, |event| {
                if let PollEvent::Main(event) = event {
                    self.hear(event);
                }
            });
            self.hear_the_player();
            if let Some(nanos) = self.metronome.struck() {
                self.draw(nanos);
            }
            if self.window.is_some() {
                self.metronome.go_on();
            }
        }
    }

    fn hear(&mut self, event: MainEvent) {
        match event {
            MainEvent::InitWindow { .. }
            | MainEvent::WindowResized { .. }
            | MainEvent::ContentRectChanged { .. }
            | MainEvent::ConfigChanged { .. } => self.look_at_the_window(),
            // Android shows the window as soon as there is something in it, and
            // waits for that.
            MainEvent::RedrawNeeded { .. } => self.draw(metronome::now()),
            MainEvent::TerminateWindow { .. } => self.window = None,
            MainEvent::GainedFocus => {
                self.handset.fill_the_screen();
                // The player looked elsewhere, and may have put on music of
                // their own meanwhile.
                self.play.give_way(self.handset.hears_music());
                self.play.look_back();
            }
            // `Pause` is no sign of it: an app that is opened once more while it
            // is open is paused for a moment, and nobody has looked away.
            MainEvent::LostFocus | MainEvent::Stop => self.play.look_away(),
            MainEvent::Destroy => self.open = false,
            _ => {}
        }
    }

    fn look_at_the_window(&mut self) {
        // A window that has grown has new edges, and a thumb that comes in from
        // those would still leave the game.
        self.handset.fill_the_screen();
        let native = self.app.native_window();
        let measures = self.handset.window();
        self.window = native
            .zip(measures)
            .map(|(native, measures)| Window::new(native, measures));
        if let Some(window) = &self.window {
            self.play.tell(window.room().signal());
            window.ask_for(self.pictures);
        }
    }

    /// Draws what is to be seen at this time, by the clock of the metronome.
    fn draw(&mut self, now_nanos: i64) {
        let Some(window) = &mut self.window else { return };
        let since = now_nanos - self.drawn_nanos;
        if self.pictures == pace::EASY && since < SPARING_NANOS {
            return;
        }
        self.drawn_nanos = now_nanos;
        let now_ms = now_nanos as f64 / 1e6;
        let slower = self.play.turn(now_ms, |frame| {
            if let Err(error) = window.show(frame.picture) {
                eprintln!("a picture was not shown: {error}");
            }
        });
        if let Some(slower) = slower {
            self.pictures = slower;
            window.ask_for(slower);
        }
    }

    fn hear_the_player(&mut self) {
        let app = self.app.clone();
        let Ok(mut events) = app.input_events_iter() else { return };
        while events.next(|event| match event {
            InputEvent::MotionEvent(event)
                if event.source().is_pointer_class() =>
            {
                self.tell_the_fingers(event)
            }
            InputEvent::MotionEvent(event)
                if event.source().is_joystick_class() =>
            {
                self.play.tell(self.gamepads.steer(event));
                InputStatus::Handled
            }
            InputEvent::KeyEvent(event) => self.tell_the_key(event),
            _ => InputStatus::Unhandled,
        }) {}
    }

    fn tell_the_fingers(&mut self, event: &MotionEvent<'_>) -> InputStatus {
        let phase = match event.action() {
            MotionAction::Down | MotionAction::PointerDown => Phase::Down,
            MotionAction::Up | MotionAction::PointerUp => Phase::Up,
            MotionAction::Move => Phase::Move,
            MotionAction::Cancel => Phase::Cancel,
            _ => return InputStatus::Unhandled,
        };
        match phase {
            // One finger has come or gone; the event tells of every one.
            Phase::Down | Phase::Up => {
                let finger = event.pointer_at_index(event.pointer_index());
                self.tell_the_finger(&finger, phase);
            }
            Phase::Move | Phase::Cancel => event
                .pointers()
                .for_each(|finger| self.tell_the_finger(&finger, phase)),
        }
        InputStatus::Handled
    }

    fn tell_the_finger(&mut self, finger: &Pointer<'_>, phase: Phase) {
        let Some(window) = &self.window else { return };
        let (x, y) =
            window.hanging().on_picture(finger.x().into(), finger.y().into());
        let tool = match finger.tool_type() {
            ToolType::Mouse => Tool::Mouse,
            ToolType::Stylus | ToolType::Eraser => Tool::Pen,
            _ => Tool::Finger,
        };
        let id = finger.pointer_id() as u32;
        self.play.tell(Signal::Pointer { id, phase, tool, x, y });
    }

    /// The keys that the game does not know are for Android.
    fn tell_the_key(&mut self, event: &KeyEvent<'_>) -> InputStatus {
        let signal = self.gamepads.press(event).or_else(|| keys::press(event));
        let Some(signal) = signal else { return InputStatus::Unhandled };
        self.play.tell(signal);
        InputStatus::Handled
    }
}
