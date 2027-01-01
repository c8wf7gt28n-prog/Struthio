//! The developer's camera, on a Linux desk and never on a phone: every screen
//! photographed, a flight or a film looked over a tick at a time, a flight
//! recorded with its sound, and the trailer filmed.
use super::*;
use crate::sim::Showdown;
use std::{
    fs::File,
    io::{BufWriter, Write},
};

/// The glass the camera photographs, in pixels: `--capture DIR [GLASS [EVERY]]`.
/// GLASS is a width, 468 where the comparisons are kept and twice as tall, or
/// `iphone` for an iPhone 17 Pro's, with its notch and its home bar.
pub struct Glass {
    pub width: i32,
    pub height: i32,
    top: f32,
    bottom: f32,
}
impl Glass {
    /// An iPhone 17 Pro's, with its notch and its home bar.
    pub const IPHONE: Self = Self {
        width: 1206,
        height: 2622,
        top: 186.,
        bottom: 102.,
    };
    pub fn asked() -> Self {
        match std::env::args().nth(3).as_deref() {
            Some("iphone") => Self::IPHONE,
            width => {
                let width = width.and_then(|w| w.parse().ok()).unwrap_or(468);
                Self {
                    width,
                    height: width * 2,
                    top: 0.,
                    bottom: 0.,
                }
            }
        }
    }
}

/// Photographs every screen along a recorded climb and five duels, for
/// comparing one build with another.
pub(super) async fn capture(art: &Art, arena: &mut Arena) {
    let dir = std::path::PathBuf::from(std::env::args().nth(2).expect("--capture DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut g = Game::open(dir.join("test-save"));
    let (w, h) = mq::window::screen_size();
    let glass = Glass::asked();
    let d = Display::rect(w, h, glass.top, glass.bottom);
    macro_rules! snap {
        ($tag:expr) => {{
            let controls = paint(&g, art, arena, d, 1.75, 1.);
            let path = dir.join(format!("{}.png", $tag));
            get_screen_data().export_png(path.to_str().unwrap());
            next_frame().await;
            controls
        }};
    }
    let buttons = snap!("title");
    assert!(buttons.iter().any(|(_, a)| *a == Action::New));
    for (i, name) in ["map", "awards", "flock", "options", "manual"]
        .iter()
        .enumerate()
    {
        g.act(Action::Page(i, 0));
        snap!(name);
    }
    g.act(Action::Rush);
    snap!("rush");
    g.act(Action::Theater);
    snap!("cinema");
    g.act(Action::Film(2));
    for _ in 0..135 {
        g.step(&PilotInput::default());
    }
    snap!("movie");
    // On to a line that is spoken with a face of its own, a little way in.
    for _ in 135..634 {
        g.step(&PilotInput::default());
    }
    snap!("spoken");
    g.act(Action::Replace);
    for _ in 0..44 {
        g.step(&PilotInput::default());
    }
    snap!("prologue");
    g.act(Action::Skip);
    // `--capture DIR GLASS EVERY` also photographs the climb every so many
    // ticks, to look a whole flight over.
    let every: Option<i64> = std::env::args().nth(4).and_then(|n| n.parse().ok());
    let mut seen = std::collections::HashSet::new();
    for &byte in include_bytes!("../../tests/campaign.bin") {
        let events = g.step(&crate::replay::input(byte));
        arena.events(&g.state, &g.place, &events);
        if every.is_some_and(|ticks| g.tick() % ticks == 0) {
            snap!(format!("at-{:05}", g.tick()));
        }
        if g.tick() == 20 {
            snap!("flight");
            g.act(Action::Pause);
            snap!("pause");
            g.act(Action::Resume);
        }
        // A boss's name card takes a moment to come in, and so does a film's
        // first picture: theirs wait.
        let arriving = g.state.boss.phase == Showdown::Transition && g.state.world.clock() < 6;
        let film = &g.state.cinema;
        let opening = g.cinema() && film.shot_index == 0 && film.shot_tick < 14;
        if g.tick() % 30 == 0 && !arriving && !opening {
            // Named as a save names them, so that captures of any version compare.
            let named = |part: serde_json::Value| part.as_str().unwrap_or_default().to_owned();
            let phase = named(serde_json::json!(g.state.boss.phase));
            let shell = named(serde_json::json!(g.state.sim.shell));
            let tag = format!("{}-{phase}-{shell}", level(&g.state));
            if seen.insert(tag.clone()) {
                snap!(tag);
            }
        }
        if g.tick() == 400 || g.tick() == 12800 {
            snap!(g.tick());
        }
    }
    assert_eq!(g.screen, Screen::Won);
    snap!("winner");
    assert_eq!(g.book.feats.flock(), 10, "campaign meets all ten birds");
    for role in 0..10 {
        g.ui_clock = 1.105;
        g.act(Action::Page(2, role));
        g.act(Action::Page(2, role + 10));
        let buttons = snap!(format!("hello-{role}"));
        assert!(buttons
            .iter()
            .any(|(_, a)| *a == Action::Page(2, role + 10)));
    }
    g.act(Action::Home);
    g.act(Action::Challenge(0));
    for &b in include_bytes!("../../tests/rush1.bin") {
        g.step(&crate::replay::input(b));
    }
    assert_eq!(g.screen, Screen::Result(true));
    snap!("result");
    g.act(Action::Home);
    g.act(Action::Replace);
    g.act(Action::Skip);
    g.act(Action::Home);
    snap!("continue");
    println!("Native campaign and Rush captures passed");
}

/// A flight flown from a script and photographed at every tick, with a note
/// of where the feet of the pilot and of every rival are on the glass, to
/// look a bird's motion over up close: `--motion DIR GLASS SCRIPT [AFTER]`.
/// The script is a file with a letter for each tick: `u` beats both wings,
/// `a` and `d` the left one and the right, `l` and `r` hold one down, `A`
/// and `D` dart, `*` does as the recorded climb did at that tick, and any
/// other letter rests. With AFTER the flight first follows the recorded
/// climb for that many ticks, noted but not photographed.
pub(super) async fn motion(art: &Art, arena: &mut Arena) {
    const USAGE: &str = "--motion DIR GLASS SCRIPT [AFTER]";
    const CLIMB: &[u8] = include_bytes!("../../tests/campaign.bin");
    let dir = std::path::PathBuf::from(std::env::args().nth(2).expect(USAGE));
    let script = std::fs::read_to_string(std::env::args().nth(4).expect(USAGE)).unwrap();
    let after: usize = std::env::args()
        .nth(5)
        .map_or(0, |n| n.parse().expect(USAGE));
    std::fs::create_dir_all(&dir).unwrap();
    let mut g = Game::open(dir.join("motion-save"));
    let (w, h) = mq::window::screen_size();
    let d = Display::rect(w, h, 0., 0.);
    g.act(Action::Replace);
    g.act(Action::Skip);
    arena.reset();
    let mut track = String::from("tick,x,y,vx,vy,grounded,facing\n");
    let mut flock = String::from("tick,id,life,x,y,vx,vy,facing\n");
    let mut poses = String::from(
        "tick,air,turn,chest_x,chest_y,stroke,lag,spread,bank,tuck,down,fold,open,wave,far,tail,\
         stride,step,head,crane_x,crane_y,wide,tall\n",
    );
    // Where every bird's feet are on the glass, and how fast it moves.
    let mut note = |tick: usize, s: &State, arena: &Arena| {
        let place = |body: &crate::sim::Body| {
            let feet = arena.on_glass(body.x as f32 / 256. + 15., body.y as f32 / 256. + 25.);
            let feet = vec2(d.x, d.y) + feet * d.k;
            format!("{:.1},{:.1},{},{}", feet.x, feet.y, body.vx, body.vy)
        };
        let pilot = &s.player;
        let grounded = pilot.grounded_platform_id.is_some() as u8;
        let facing = pilot.facing;
        track += &format!("{tick},{},{grounded},{facing}\n", place(&pilot.body));
        for rival in &s.actors {
            let (id, life, facing) = (rival.id, rival.lifecycle, rival.facing);
            flock += &format!("{tick},{id},{life:?},{},{facing}\n", place(&rival.body));
        }
        // How the pilot holds itself, a measure of its figure to a column.
        if let Some(pose) = arena.carriage() {
            let f = pose.figure;
            let measures = [
                f.air,
                f.turn,
                f.chest.x,
                f.chest.y,
                f.stroke,
                f.lag,
                f.spread,
                f.bank,
                f.tuck,
                f.down,
                f.fold,
                f.open,
                f.wave,
                f.far,
                f.tail,
                f.stride,
                f.step,
                f.head,
                f.crane.x,
                f.crane.y,
                pose.stretch.x,
                pose.stretch.y,
            ];
            let row: Vec<String> = measures.iter().map(|m| format!("{m:.3}")).collect();
            poses += &format!("{tick},{}\n", row.join(","));
        }
    };
    for (flown, &byte) in CLIMB[..after].iter().enumerate() {
        let events = g.step(&crate::replay::input(byte));
        arena.events(&g.state, &g.place, &events);
        note(flown + 1, &g.state, arena);
    }
    let letters: Vec<char> = script.chars().filter(|c| !c.is_whitespace()).collect();
    for (flown, &letter) in (after..).zip(&letters) {
        let (left, right) = (Some(Wing::Left), Some(Wing::Right));
        let (steer, flap, dart) = match letter {
            'u' => (None, Some(Flap::Climb), None),
            'a' => (left, Some(Flap::Bank(Wing::Left)), None),
            'd' => (right, Some(Flap::Bank(Wing::Right)), None),
            'l' => (left, None, None),
            'r' => (right, None, None),
            'A' => (None, None, left),
            'D' => (None, None, right),
            _ => (None, None, None),
        };
        let input = match CLIMB.get(flown) {
            Some(&byte) if letter == '*' => crate::replay::input(byte),
            _ => PilotInput {
                steer,
                flap,
                dart,
                held: steer.is_some(),
            },
        };
        let events = g.step(&input);
        arena.events(&g.state, &g.place, &events);
        paint(&g, art, arena, d, g.tick() as f32 / 60., 1.);
        let path = dir.join(format!("m-{:04}.png", flown + 1));
        get_screen_data().export_png(path.to_str().unwrap());
        next_frame().await;
        note(flown + 1, &g.state, arena);
    }
    std::fs::write(dir.join("track.csv"), track).unwrap();
    std::fs::write(dir.join("flock.csv"), flock).unwrap();
    std::fs::write(dir.join("poses.csv"), poses).unwrap();
    println!("Filmed {} ticks of a scripted flight", letters.len());
}

/// Photographs a film of the Cinema as it plays by itself, a picture a tick,
/// to look its cuts, its camera and its lines over up close:
/// `--screening DIR GLASS FILM [FIRST LAST]`. FILM is the film's place on the
/// Cinema's shelf, from nought, and FIRST and LAST the ticks to photograph.
/// Beside the pictures it notes which shot each tick was in, and how far.
pub(super) async fn screening(art: &Art, arena: &mut Arena) {
    const USAGE: &str = "--screening DIR GLASS FILM [FIRST LAST]";
    let asked = |at: usize| {
        std::env::args()
            .nth(at)
            .and_then(|n| n.parse::<usize>().ok())
    };
    let dir = std::path::PathBuf::from(std::env::args().nth(2).expect(USAGE));
    let film = asked(4).expect(USAGE);
    let (first, last) = (asked(5).unwrap_or(1), asked(6).unwrap_or(usize::MAX));
    std::fs::create_dir_all(&dir).unwrap();
    let mut g = Game::open(dir.join("screening-save"));
    let (w, h) = mq::window::screen_size();
    let glass = Glass::asked();
    let d = Display::rect(w, h, glass.top, glass.bottom);
    g.act(Action::Theater);
    g.act(Action::Film(film));
    let mut shots = String::from("tick,shot,shot_tick\n");
    let mut seen = 0;
    for tick in 1..=last {
        g.step(&PilotInput::default());
        if !matches!(g.screen, Screen::Film(_)) {
            break;
        }
        let showing = &g.state.cinema;
        shots += &format!("{tick},{},{}\n", showing.shot_index, showing.shot_tick);
        if tick >= first {
            paint(&g, art, arena, d, tick as f32 / 60., 1.);
            let path = dir.join(format!("s-{tick:05}.png"));
            get_screen_data().export_png(path.to_str().unwrap());
            next_frame().await;
            seen += 1;
        }
    }
    std::fs::write(dir.join("shots.csv"), shots).unwrap();
    println!("Photographed {seen} ticks of film {film}");
}

/// A recording under way. Each frame that is painted is kept, with its
/// sixtieth of a second of sound. Raw RGBA rows start at the bottom of the
/// OpenGL framebuffer. Audio is stereo f32le.
struct Reel<'a, Mix> {
    art: &'a Art,
    arena: &'a mut Arena,
    display: Display,
    video: BufWriter<File>,
    audio: BufWriter<File>,
    mix: Mix,
    frames: usize,
}
impl<Mix: FnMut(&mut [f32])> Reel<'_, Mix> {
    /// The time on the recording, in seconds.
    fn clock(&self) -> f32 {
        self.frames as f32 / 60.
    }
    async fn keep(&mut self, g: &Game) {
        paint(g, self.art, self.arena, self.display, self.clock(), 1.);
        self.video.write_all(&get_screen_data().bytes).unwrap();
        let mut samples = [0.0; 1470];
        (self.mix)(&mut samples);
        for s in samples {
            self.audio.write_all(&s.to_le_bytes()).unwrap();
        }
        next_frame().await;
        self.frames += 1;
    }
    async fn hold(&mut self, g: &Game, frames: usize) {
        for _ in 0..frames {
            self.keep(g).await
        }
    }
    /// A bird of the Flight Book steps up and says hello.
    async fn greeting(&mut self, g: &mut Game, sound: &Audio, role: usize, hello: usize) {
        g.ui_clock = self.clock();
        g.act(Action::Page(2, role));
        self.hold(g, 18).await;
        g.ui_clock = self.clock();
        g.act(Action::Page(2, role + 10));
        sound.greet(role);
        self.hold(g, hello).await;
    }
}

/// The recorded pilot's thumbs, shown on the wings for a few frames at each
/// beat.
#[derive(Default)]
struct Thumbs {
    left: u8,
    right: u8,
}
impl Thumbs {
    fn show(&mut self, byte: u8, wings: &mut Wings) {
        if byte & 4 != 0 {
            if byte & 9 != 0 {
                self.left = 5
            }
            if byte & 10 != 0 {
                self.right = 5
            }
        }
        *wings = Wings::default();
        if self.left > 0 {
            wings.down(1, -1, Vec2::ZERO, 0.);
            self.left -= 1
        }
        if self.right > 0 {
            wings.down(2, 1, Vec2::ZERO, 0.);
            self.right -= 1
        }
    }
}

/// Reproducible developer recording, never loaded on a phone.
pub(super) async fn record(art: &Art, arena: &mut Arena) {
    let dir = std::path::PathBuf::from(std::env::args().nth(2).expect("--record DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut g = Game::open(dir.join("record-save"));
    let (mut sound, mix) = crate::audio::offline();
    let (w, h) = mq::window::screen_size();
    assert_eq!((w, h), (720., 1440.));
    let mut reel = Reel {
        art,
        arena,
        display: Display::rect(w, h, 0., 0.),
        video: BufWriter::new(File::create_new(dir.join("flight.rgba")).unwrap()),
        audio: BufWriter::new(File::create_new(dir.join("flight.pcm")).unwrap()),
        mix,
        frames: 0,
    };
    let mut thumbs = Thumbs::default();
    // The optional short reel starts in flight, then shows every greeting.
    let flock_only = std::env::args().nth(3).as_deref() == Some("--flock");
    reel.hold(&g, if flock_only { 0 } else { 90 }).await;
    for i in 0..if flock_only { 1 } else { 2 } {
        let tape = if i == 0 {
            g.act(Action::Replace);
            sound.click();
            for _ in 0..if flock_only { 0 } else { 192 } {
                let events = g.step(&PilotInput::default());
                g.sound(&events, &mut sound);
                reel.keep(&g).await
            }
            g.act(Action::Skip);
            &include_bytes!("../../tests/campaign.bin")[..if flock_only { 372 } else { 440 }]
        } else {
            g.act(Action::Home);
            g.act(Action::Rush);
            sound.click();
            reel.hold(&g, 92).await;
            g.act(Action::Challenge(4));
            &include_bytes!("../../tests/rush5.bin")[..]
        };
        reel.arena.reset();
        sound.click();
        for &b in tape {
            let input = crate::replay::input(b);
            let events = g.step(&input);
            reel.arena.events(&g.state, &g.place, &events);
            sound.update(1. / 60., g.stage());
            g.sound(&events, &mut sound);
            thumbs.show(b, &mut g.wings);
            reel.keep(&g).await
        }
    }
    if !flock_only {
        assert_eq!(g.screen, Screen::Result(true));
        reel.hold(&g, 120).await;
    }
    g.act(Action::Home);
    // A preview-only gallery profile. Never written to a player's save.
    (0..10).for_each(|role| g.book.feats.meet(role));
    for role in [0, 9, 1, 2, 3, 4, 5, 6, 7, 8] {
        reel.greeting(&mut g, &sound, role, 102).await
    }
    reel.hold(&g, 48).await;
    let frames = reel.frames;
    assert_eq!(frames, if flock_only { 1620 } else { 2880 });
    println!("Captured {frames} native frames with synchronized sound")
}

/// The stretches of the recorded climb that the trailer keeps, each as its
/// first tick and how many follow.
const CUTS: [(usize, usize); 7] = [
    // Above the store: three Sparks, then a bonk.
    (12, 250),
    // The first rival is named, and struck.
    (2044, 250),
    // The lot, the entrance, the aisles and the back of the store.
    (4310, 265),
    (9409, 255),
    (13283, 180),
    (17069, 195),
    // The last rival, struck twice.
    (20793, 190),
];

/// The trailer, on an iPhone's glass: the title, the first film, the best of
/// the recorded climb, three of the flock and the title again. The music
/// plays through the cuts. `trailer.rgba` may be a pipe that an encoder
/// reads: the frames come to far more than a disk should be asked to hold.
pub(super) async fn trailer(art: &Art, arena: &mut Arena) {
    let dir = std::path::PathBuf::from(std::env::args().nth(2).expect("--trailer DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut g = Game::open(dir.join("trailer-save"));
    let (mut sound, mix) = crate::audio::offline();
    let glass = Glass::IPHONE;
    let (w, h) = mq::window::screen_size();
    assert_eq!((w, h), (glass.width as f32, glass.height as f32));
    let mut reel = Reel {
        art,
        arena,
        display: Display::rect(w, h, glass.top, glass.bottom),
        video: BufWriter::new(File::create(dir.join("trailer.rgba")).unwrap()),
        audio: BufWriter::new(File::create(dir.join("trailer.pcm")).unwrap()),
        mix,
        frames: 0,
    };
    reel.hold(&g, 150).await;
    g.act(Action::Replace);
    sound.click();
    for _ in 0..170 {
        let events = g.step(&PilotInput::default());
        g.sound(&events, &mut sound);
        reel.keep(&g).await
    }
    g.act(Action::Skip);
    reel.arena.reset();
    let mut thumbs = Thumbs::default();
    let last = CUTS
        .iter()
        .map(|&(from, ticks)| from + ticks)
        .max()
        .unwrap_or(0);
    for (tick, &b) in include_bytes!("../../tests/campaign.bin")[..last]
        .iter()
        .enumerate()
    {
        let events = g.step(&crate::replay::input(b));
        reel.arena.events(&g.state, &g.place, &events);
        sound.update(1. / 60., g.stage());
        thumbs.show(b, &mut g.wings);
        // Only what is seen is heard.
        if CUTS
            .iter()
            .any(|&(from, ticks)| (from..from + ticks).contains(&tick))
        {
            g.sound(&events, &mut sound);
            reel.keep(&g).await
        }
    }
    g.act(Action::Home);
    // A preview-only gallery profile. Never written to a player's save.
    (0..10).for_each(|role| g.book.feats.meet(role));
    for role in [0, 9, 8] {
        reel.greeting(&mut g, &sound, role, 78).await
    }
    g.act(Action::Home);
    reel.hold(&g, 170).await;
    println!(
        "Kept {} frames of the trailer with their sound",
        reel.frames
    )
}
