//! The app's loop. It sleeps until Android has something to say: that a finger
//! is down, that the player has gone, or that it is time for the next picture.
use super::beat::{self, Beat};
use super::device::Device;
use super::keys;
use super::pads::Pads;
use super::window::Window;
use crate::pace::{self, Pace};
use crate::shell::Shell;
use crate::speaker::Speaker;

use android_activity::input::{
    InputEvent, KeyAction, KeyEvent, MotionAction, MotionEvent, Pointer,
    ToolType,
};

use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
use std::path::PathBuf;
use std::time::Instant;
use struthio::host::{Phase, Signal, Tool};

/// On a phone that is spared, a picture never follows another sooner than this,
/// in nanoseconds: some screens beat faster than they were asked to.
const SPARING: i64 = 10_000_000;

pub struct Stage {
    app: AndroidApp,
    device: Device,
    shell: Shell<Device>,
    speaker: Speaker,
    pads: Pads,
    beat: Beat,
    /// When the last picture was due.
    drawn: i64,
    pace: Pace,
    pictures: u32,
    /// None while the game cannot be seen.
    window: Option<Window>,
    open: bool,
}

impl Stage {
    pub fn new(app: AndroidApp) -> Stage {
        let device = Device::new(app.clone());
        let saves = app
            .internal_data_path()
            .unwrap_or_else(|| PathBuf::from("/nowhere"));
        let (shell, mixer) =
            Shell::open(&saves, device.is_calm(), device.clone());
        Stage {
            app,
            device,
            shell,
            speaker: Speaker::new(mixer),
            pads: Pads::default(),
            beat: Beat::new(),
            drawn: 0,
            pace: Pace::default(),
            pictures: pace::FULL,
            window: None,
            open: true,
        }
    }

    /// Returns when the player has closed the app.
    pub fn play(mut self) {
        let app = self.app.clone();
        while self.open {
            app.poll_events(None, |event| {
                if let PollEvent::Main(event) = event {
                    self.hear(event);
                }
            });
            self.read_the_fingers();
            if let Some(now) = self.beat.struck() {
                self.draw(now);
            }
            if self.window.is_some() {
                self.beat.go_on();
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
            MainEvent::RedrawNeeded { .. } => self.draw(beat::now()),
            MainEvent::TerminateWindow { .. } => self.window = None,
            // The player has been away, and may have put on music of their own
            // meanwhile.
            MainEvent::Resume { .. } => {
                self.shell.give_way(self.device.hears_music())
            }
            MainEvent::GainedFocus => {
                self.device.fill_the_screen();
                self.shell.look_back();
                self.speaker.turn_on();
            }
            MainEvent::LostFocus | MainEvent::Pause => {
                self.shell.look_away();
                self.speaker.turn_off();
            }
            MainEvent::Destroy => self.open = false,
            _ => {}
        }
    }

    fn look_at_the_window(&mut self) {
        self.window = self.app.native_window().zip(self.device.window()).map(
            |(native, (width, height, room))| {
                self.shell.tell(room.signal());
                Window::new(native, width, height, room)
            },
        );
        if let Some(window) = &self.window {
            window.ask_for(self.pictures);
        }
    }

    /// Draws what is to be seen at `now`, by the clock of the beat.
    fn draw(&mut self, now: i64) {
        let Some(window) = &mut self.window else { return };
        if self.pictures == pace::EASY && now - self.drawn < SPARING {
            return;
        }
        self.drawn = now;
        let began = Instant::now();
        self.speaker.tend();
        self.shell.turn(now as f64 / 1e6, |frame| {
            if let Err(error) = window.show(frame.picture) {
                eprintln!("a picture was not shown: {error}");
            }
        });
        if let Some(slower) = self.pace.after(began.elapsed()) {
            self.pictures = slower;
            window.ask_for(slower);
        }
    }

    fn read_the_fingers(&mut self) {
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
                self.shell.tell(self.pads.steer(event));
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
            Phase::Down | Phase::Up => self.tell_the_finger(
                &event.pointer_at_index(event.pointer_index()),
                phase,
            ),
            Phase::Move | Phase::Cancel => event
                .pointers()
                .for_each(|pointer| self.tell_the_finger(&pointer, phase)),
        }
        InputStatus::Handled
    }

    fn tell_the_finger(&mut self, pointer: &Pointer<'_>, phase: Phase) {
        let Some(window) = &self.window else { return };
        let (x, y) =
            window.place().on_picture(pointer.x().into(), pointer.y().into());
        let tool = match pointer.tool_type() {
            ToolType::Mouse => Tool::Mouse,
            ToolType::Stylus | ToolType::Eraser => Tool::Pen,
            _ => Tool::Finger,
        };
        self.shell.tell(Signal::Pointer {
            id: pointer.pointer_id() as u32,
            phase,
            tool,
            x,
            y,
        });
    }

    /// The keys that the game does not know are for Android.
    fn tell_the_key(&mut self, event: &KeyEvent<'_>) -> InputStatus {
        let key = || {
            let code = keys::name_of(event.key_code())?.to_string();
            Some(Signal::Key {
                code,
                down: event.action() == KeyAction::Down,
                repeat: event.repeat_count() > 0,
            })
        };
        let Some(signal) = self.pads.press(event).or_else(key) else {
            return InputStatus::Unhandled;
        };
        self.shell.tell(signal);
        InputStatus::Handled
    }
}
