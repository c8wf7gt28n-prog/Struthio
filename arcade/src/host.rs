//! The boundary between the game and whatever runs it. A host tells the game
//! what happened with `Signal`s, asks for a frame, shows it, and carries out
//! the `Request`s the game leaves for it. The game never calls out, so it runs
//! the same in a browser, in a test and in a tool that writes pictures to disk.
use crate::gfx::Surface;

/// A game a host can run.
pub trait Game {
    /// Something happened outside.
    fn signal(&mut self, signal: Signal);

    /// Advances the game to `now_ms`, on any steady millisecond clock, and
    /// returns the picture if it differs from the last one returned.
    fn frame(&mut self, now_ms: f64) -> Option<Frame<'_>>;

    /// What the host should do now, oldest first. Each request is handed over
    /// once.
    fn requests(&mut self) -> Vec<Request>;
}

/// A picture for the host to show. It is `FRAME_WIDTH` wide, and as tall as
/// suits the last `Room`.
#[derive(Clone, Copy, Debug)]
pub struct Frame<'a> {
    pub picture: &'a Surface,
    /// How many rows, from the top, may differ from the last frame's: the rest
    /// need not be shown again. All of them, if the frame is taller or shorter
    /// than the last.
    pub fresh_rows: usize,
}

/// Every frame is this many pixels wide: three to each of the 256 across the
/// world.
pub const FRAME_WIDTH: usize = 768;
/// The tallest frame has the shape of a phone held upright, 9 by 19.5.
pub const TALLEST_FRAME: usize = 1664;

/// What a host tells the game.
#[derive(Clone, PartialEq, Debug)]
pub enum Signal {
    /// A switch from whoever launched the game, such as `desk` or `seed=7` in
    /// a page address. All of them arrive before the first frame, and `date`
    /// again whenever the player is back: it may be another by then.
    Flag { name: String, value: String },
    /// Something remembered from an earlier visit. All of them arrive before
    /// the first frame.
    Stored { key: String, value: String },
    /// Nothing can be remembered here (private browsing, or storage is full).
    Forgetful,
    /// What a `Store` asked to be remembered under `key` could not be.
    NotStored { key: String },
    /// Fresh randomness, at least once before the first frame.
    Entropy(u32),
    /// The room the frame will be shown in, in any unit: only its shape
    /// matters.
    Room { width: f32, height: f32 },
    /// A finger, pen or mouse. The position is in frame pixels and may lie
    /// outside the frame, where the host shows bars around it.
    Pointer { id: u32, phase: Phase, tool: Tool, x: f32, y: f32 },
    /// A key, by its `KeyboardEvent.code` name: "ArrowLeft", "KeyA", "Space".
    Key { code: String, down: bool, repeat: bool },
    /// One controller as it reads now, sent every frame while it is connected,
    /// or whenever it changes. Bit `n` of `buttons` is button `n`; `standard`
    /// says the layout is the W3C standard gamepad.
    Pad { index: u8, standard: bool, buttons: u32, axes: Vec<f32> },
    /// A controller was unplugged.
    PadGone { index: u8 },
    /// The player looks at the game again (`true`), or elsewhere (`false`).
    Focus(bool),
    /// Where the music loop is, in milliseconds from its start, sent every
    /// frame while it plays.
    MusicAt(f64),
    /// Whether the host can keep a picture for the player. It may find out
    /// late, or change its mind.
    KeepsPictures(bool),
    /// The host has this, and can hand it over.
    HasExtra(Extra),
}

/// The life of one touch.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Down,
    Move,
    Up,
    /// The system took the touch away; whatever it was doing did not happen.
    Cancel,
}

/// What is pointing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Finger,
    Pen,
    Mouse,
}

/// What the game asks of a host.
#[derive(Clone, PartialEq, Debug)]
pub enum Request {
    /// Keep this sound: mono samples at `rate` a second. `Play` will name it.
    Learn { sound: u16, rate: u32, samples: Vec<f32> },
    /// Play a learnt sound now. `gain` is 0 to 1, `pan` is -1 (left) to 1
    /// (right) and `pitch` multiplies the playback speed.
    Play { sound: u16, gain: f32, pan: f32, pitch: f32 },
    /// How the music loop should sound from now on.
    Music(Music),
    /// Remember this for next time, replacing what `key` held.
    Store { key: String, value: String },
    /// Forget what `key` held.
    Forget { key: String },
    /// Shake the device, where it can be shaken.
    Buzz { ms: u16 },
    /// Words for someone who cannot see the frame.
    Announce(String),
    /// Have this picture ready in a file of this name: the player may want to
    /// keep it. Only a host that said it keeps pictures is asked to.
    Picture { name: String, picture: Surface },
    /// The player wants to keep the last picture.
    KeepPicture,
    /// The player wants this to keep. Only a host that said it has it is asked.
    HandOver(Extra),
    /// The player went back from where there is nothing further back: out of
    /// the game.
    Leave,
}

/// The music loop's mix. The host glides from the old mix to the new one.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Music {
    pub playing: bool,
    /// Loudness, 0 to 1.
    pub gain: f32,
    /// 1 is the loop as recorded; towards 0 it is muffled, as if heard through
    /// a wall.
    pub brightness: f32,
    /// How long the glide takes.
    pub glide_ms: u16,
}

/// What comes with the game: the host has the files, and the game offers them.
/// The book and the stencil only come with it where it is sold.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Extra {
    /// The book of its source.
    Book,
    /// The kit to make a stencil for the thumbs, for any phone.
    Stencil,
    /// Who wrote the pieces of the game that are not its own, and on what
    /// terms.
    Licences,
}

impl Extra {
    pub const ALL: [Extra; 3] = [Extra::Book, Extra::Stencil, Extra::Licences];
}
