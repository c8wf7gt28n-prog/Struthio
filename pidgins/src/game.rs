//! Native navigation and simulation clock. Only an active campaign may write
//! a checkpoint. Rival Rush and film replays have their own transient state.
use super::*;
use crate::{
    arena::Arena,
    audio::Audio,
    controls::{Event, Raw, Wings},
    saves::Book,
};
use macroquad::{miniquad as mq, prelude::*};
pub const ROUTE: [i64; 15] = [1, 2, 5, 6, 7, 11, 12, 13, 17, 18, 19, 23, 24, 25, 29];
pub const FILMS: [&str; 6] = ["PROLOGUE", "SKY_1", "SKY_2", "SKY_3", "SKY_4", "SKY_5"];
pub fn level(s: &V) -> usize {
    let k = n(&s["circuit"]["levelCursor"]).min(n(&s["circuit"]["waveCursor"]));
    ROUTE.partition_point(|&x| x <= k).max(1)
}
pub fn engine() -> Engine {
    let mut data: V = serde_json::from_str(include_str!("../assets/world.json")).unwrap();
    let mut story: V = serde_json::from_str(include_str!("../assets/story.json")).unwrap();
    data["cinema"] = story["cinema"].take();
    // Playback and the simulation share a single directed shot list.
    data["cinema"]["shots"] = serde_json::from_str(include_str!("../assets/shots.json")).unwrap();
    Engine::new(data)
}
pub fn start(e: &Engine, rival: Option<usize>) -> V {
    let mut s = e.new_state("CAMPAIGN", 1);
    s["sim"]["shell"] = json!("PLAY");
    e.activate(&mut s);
    if let Some(i) = rival {
        let bosses = arr(&e.authority["bosses"]["bosses"]);
        let m = n(&bosses[i]["milestone"]);
        s["sim"]["lives"] = e.authority["sim_constants"]["continueLives"].clone();
        s["circuit"]["levelCursor"] = json!(m);
        s["circuit"]["waveCursor"] = json!(m);
        s["boss"]["phase"] = json!("RINGS");
        s["boss"]["milestone"] = json!(m);
        s["boss"]["cleared"] =
            V::Array(bosses[..i].iter().map(|b| b["milestone"].clone()).collect());
        e.activate(&mut s);
    }
    s
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Confirm,
    Play,
    Pause,
    Page(usize, usize),
    Rush,
    Theater,
    Film(bool),
    Out,
    Won,
    Result(bool),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    Share,
    Back,
    Home,
    New,
    Replace,
    Continue,
    Pause,
    Resume,
    Retry,
    Page(usize, usize),
    Toggle(&'static str),
    Rush,
    Challenge(usize),
    Next,
    Theater,
    Film(usize),
    Skip,
}
#[derive(Clone, Copy, Debug)]
pub struct Round {
    pub all: bool,
    pub index: usize,
    pub total: i64,
}
pub struct Game {
    e: Engine,
    pub s: V,
    pub prev: V,
    pub c: V,
    pub screen: Screen,
    pub book: Book,
    pub wings: Wings,
    pub round: Option<Round>,
    pub chain: i64,
    last: i64,
    pub notice: (&'static str, i64),
    pub paused: bool,
    pub live: bool,
    playlist: bool,
    pub entered: i64,
    // Flight Book animations run independently of the simulation.
    pub bird_started: Option<f32>,
    pub bird_selected: f32,
    ui_clock: f32,
}
impl Game {
    fn new(book: Book) -> Self {
        let e = engine();
        let s = start(&e, None);
        let c = arena_content(&e.authority, &s);
        Self {
            e,
            c,
            prev: s.clone(),
            s,
            screen: Screen::Title,
            book,
            wings: Wings::default(),
            round: None,
            chain: 0,
            last: -1000,
            notice: ("", 0),
            paused: false,
            live: false,
            playlist: false,
            entered: 0,
            bird_started: None,
            bird_selected: 0.,
            ui_clock: 0.,
        }
    }
    pub fn tick(&self) -> i64 {
        n(&self.s["sim"]["tick"])
    }
    pub fn cinema(&self) -> bool {
        self.s["sim"]["shell"] == "CINEMA_SKY"
    }
    pub fn saved(&self) -> bool {
        !self.book.data["campaign"].is_null()
    }
    pub fn stage(&self) -> usize {
        arr(&self.s["boss"]["cleared"]).len().min(5)
    }
    fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.wings = Wings::default();
    }
    fn checkpoint(&mut self) {
        if self.live {
            self.book.data["campaign"] = if self.s["sim"]["shell"] == "WINNER" {
                V::Null
            } else {
                self.s.clone()
            };
        }
        self.book.commit();
    }
    fn load(&mut self, s: V, round: Option<Round>) {
        self.live = round.is_none();
        self.round = round;
        self.c = arena_content(&self.e.authority, &s);
        self.prev = s.clone();
        self.s = s;
        self.chain = 0;
        self.last = -1000;
        self.notice = ("", 0);
        self.entered = self.tick();
        self.paused = false;
        self.go(if self.s["sim"]["shell"] == "GAMEOVER" {
            Screen::Out
        } else {
            Screen::Play
        });
        if self.live {
            self.checkpoint()
        }
    }
    fn watch(&mut self, index: usize, opening: bool) {
        self.live = false;
        self.round = None;
        self.playlist = index == 6;
        self.s = self.e.new_state("CAMPAIGN", 1);
        self.s["sim"]["shell"] = json!("CINEMA_SKY");
        self.s["cinema"]["filmId"] = json!(FILMS[index % 6]);
        self.go(Screen::Film(opening));
    }
    fn home(&mut self) {
        if self.live || self.round.is_some() {
            self.checkpoint()
        }
        self.live = false;
        self.round = None;
        self.paused = false;
        self.go(Screen::Title)
    }
    fn pause(&mut self) {
        if self.screen == Screen::Play {
            self.paused = true;
            self.go(Screen::Pause);
            self.checkpoint()
        }
    }
    fn act(&mut self, a: Action) {
        use Action::*;
        match a {
            #[cfg(any(target_os = "android", target_os = "ios"))]
            Share => platform::share(n(&self.book.data["score"])),
            Home => self.home(),
            Back => match self.screen {
                Screen::Title => {}
                Screen::Play => self.pause(),
                Screen::Pause => self.act(Resume),
                Screen::Page(_, _) if self.paused => self.go(Screen::Pause),
                Screen::Result(_) | Screen::Film(false) => {
                    self.act(if self.round.is_some() { Rush } else { Theater })
                }
                _ => self.home(),
            },
            New if self.saved() => self.go(Screen::Confirm),
            New | Replace => self.watch(0, true),
            Continue if self.saved() => self.load(self.book.data["campaign"].clone(), None),
            Continue => self.act(New),
            Pause => self.pause(),
            Resume => {
                self.paused = false;
                self.go(Screen::Play)
            }
            Retry => {
                if let Some(r) = self.round {
                    self.act(Challenge(if r.all { 5 } else { r.index }))
                } else {
                    self.s["sim"]["lives"] =
                        self.e.authority["sim_constants"]["continueLives"].clone();
                    self.s["sim"]["shell"] = json!("PLAY");
                    self.go(Screen::Play);
                    self.checkpoint();
                }
            }
            Toggle(key) => {
                self.book.data[key] = json!(!flag(&self.book.data[key]));
                self.book.commit()
            }
            Page(2, pick) => {
                let role = pick % 10;
                let known = n(&self.book.data["birds"]) & (1 << role) != 0;
                let mut dest = pick;
                if pick >= 10 && known {
                    if !flag(&self.book.data["motion"])
                        && self.bird_started.is_some()
                        && self.screen == Screen::Page(2, pick)
                    {
                        self.bird_started = None;
                        dest = role;
                    } else {
                        self.bird_started = Some(self.ui_clock);
                    }
                } else {
                    self.bird_selected = self.ui_clock;
                    self.bird_started = None;
                }
                self.go(Screen::Page(2, dest));
            }
            Page(i, j) => self.go(Screen::Page(i, j)),
            Rush => {
                self.round = None;
                self.paused = false;
                self.live = false;
                self.go(Screen::Rush)
            }
            Theater => self.go(Screen::Theater),
            Challenge(i) => {
                let index = i % 5;
                self.load(
                    start(&self.e, Some(index)),
                    Some(Round {
                        index,
                        all: i == 5,
                        total: 0,
                    }),
                );
            }
            Next => {
                if let Some(mut r) = self.round {
                    if r.all && r.index < 4 {
                        r.index += 1;
                        self.load(start(&self.e, Some(r.index)), Some(r));
                    }
                }
            }
            Film(i) => self.watch(i, false),
            Skip => match self.screen {
                Screen::Film(true) => self.load(start(&self.e, None), None),
                Screen::Film(false) => self.go(Screen::Theater),
                _ => {}
            },
        }
    }
    fn track(&mut self, events: &[V]) {
        let tick = self.tick();
        for ev in events {
            let kind = string(&ev["type"]);
            match kind {
                "SPAWN" => match string(&ev["cls"]) {
                    "BOUNDER" => self.book.meet(1),
                    "HUNTER" => self.book.meet(2),
                    "SHADOW" => self.book.meet(3),
                    _ => {}
                },
                "RING" => self.book.data["spark"] = json!(true),
                "EGG" if flag(&ev["airborne"]) => self.book.data["egg"] = json!(true),
                "BOSS_CLEAR" => self.book.meet(3 + self.stage()),
                "EXTRA_LIFE" => self.notice = ("Extra life!", tick + 80),
                "BOSS_TRIAL_TIMEOUT" => self.notice = ("Time's up! Try again", tick + 80),
                "PLAYER_DEATH" => {
                    self.chain = 0;
                    self.notice = ("Back in flight", tick + 84)
                }
                "WINNER" => self.book.data["won"] = json!(true),
                _ => {}
            }
            if matches!(kind, "RING" | "EGG" | "JOUST_WIN") {
                self.chain = if tick - self.last < 120 {
                    self.chain + 1
                } else {
                    1
                };
                self.last = tick;
                if self.chain > n(&self.book.data["chain"]) {
                    self.book.data["chain"] = json!(self.chain)
                }
            }
        }
        if self.live {
            let best = n(&self.book.data["level"]).max(level(&self.s) as i64);
            self.book.data["level"] = json!(best);
            let score = n(&self.s["sim"]["score"]);
            if score > n(&self.book.data["score"]) {
                self.book.data["score"] = json!(score)
            }
        }
    }
    fn step(&mut self, input: &PilotInput) -> Vec<V> {
        let film = self.cinema();
        self.prev.clone_from(&self.s);
        let mut events = self.e.tick(&mut self.s, input);
        // The directed soundtrack cues live under presentation in 4.0.
        // Emit them at the first displayed tick, outside the checkpointed
        // simulation so the original event serial remains deterministic.
        if self.cinema()
            && self.s["cinema"]["shotTick"] == 1
            && !events.iter().any(|e| e["type"] == "CINEMA_CUE")
        {
            let c = &self.s["cinema"];
            if let Some(shot) = arr(&self.e.authority["cinema"]["shots"])
                .iter()
                .find(|s| s["filmId"] == c["filmId"] && s["shotIndex"] == c["shotIndex"])
            {
                let cue = string(&shot["presentation"]["audioCue"]);
                if !cue.is_empty() && cue != "NONE" {
                    events.push(json!({"type":"CINEMA_CUE","cue":cue}))
                }
            }
        }
        if let Screen::Film(_) = self.screen {
            if !self.cinema() {
                let next = FILMS
                    .iter()
                    .position(|&x| self.s["cinema"]["filmId"] == x)
                    .unwrap()
                    + 1;
                if self.playlist && next < 6 && !input.held {
                    self.watch(next, false);
                    self.playlist = true;
                } else {
                    self.act(Action::Skip)
                }
            }
            return events;
        }
        if self.cinema() != film
            || events
                .iter()
                .any(|e| matches!(string(&e["type"]), "PLAYER_DEATH" | "BOSS_TRIAL_TIMEOUT"))
        {
            self.wings = Wings::default()
        }
        if self.prev["world"]["contentId"] != self.s["world"]["contentId"]
            || self.prev["boss"]["phase"] != self.s["boss"]["phase"]
        {
            self.c = arena_content(&self.e.authority, &self.s);
            self.entered = self.tick();
            self.notice = ("", 0);
        }
        self.track(&events);
        let out = self.s["sim"]["shell"] == "GAMEOVER";
        if let Some(mut r) = self.round {
            let won = events.iter().any(|e| e["type"] == "BOSS_CLEAR");
            if won || out {
                r.total += self.tick();
                self.round = Some(r);
                if won {
                    self.book.record(r.index, self.tick());
                    if r.all && r.index == 4 {
                        self.book.record(5, r.total);
                    }
                }
                self.go(Screen::Result(won));
                self.checkpoint();
            }
        } else {
            if out {
                self.go(Screen::Out)
            }
            if self.s["sim"]["shell"] == "WINNER" {
                self.go(Screen::Won)
            }
            if self.tick() % 600 == 0 || events.iter().any(|e| e["type"] == "CHECKPOINT_REQUEST") {
                self.checkpoint()
            }
        }
        events
    }
}

/// Virtual portrait field, centered inside the safe area. Miniquad sends
/// physical touch coordinates. OpenGL counts viewport pixels from the bottom.
#[derive(Clone, Copy)]
struct Display {
    x: f32,
    y: f32,
    k: f32,
    h: f32,
    window: f32,
}
impl Display {
    fn rect(w: f32, h: f32, t: f32, b: f32) -> Self {
        let safe = (h - t - b).max(1.);
        let k = (w.max(1.) / 390.).min(safe / 700.);
        let height = (safe / k).min(910.);
        Self {
            x: ((w - 390. * k) * 0.5).round(),
            y: (t + (safe - height * k) * 0.5).round(),
            k,
            h: height,
            window: h,
        }
    }
    fn apply(&self) {
        let mut c = Camera2D::from_display_rect(Rect::new(0., 0., 390., self.h));
        // The on-screen camera also applies a Y inversion, unlike a render target.
        c.zoom.y = c.zoom.y.abs();
        c.viewport = Some((
            self.x as i32,
            (self.window - self.y - self.h * self.k).round() as i32,
            (390. * self.k).round() as i32,
            (self.h * self.k).round() as i32,
        ));
        set_camera(&c)
    }
    fn point(&self, p: Vec2) -> Vec2 {
        (p - vec2(self.x, self.y)) / self.k
    }
}
type Buttons = Vec<(Rect, Action)>;
fn hit(buttons: &Buttons, p: Vec2) -> Option<Action> {
    buttons
        .iter()
        .rev()
        .find(|(r, _)| r.contains(p))
        .map(|(_, a)| *a)
}
impl Game {
    fn event(&mut self, e: Event, display: Display, buttons: &Buttons) -> Option<Action> {
        use KeyCode::*;
        let fly = matches!(self.screen, Screen::Play | Screen::Film(_));
        match e {
            Event::Down(id, p) => {
                let p = display.point(p);
                if let Some(a) = hit(buttons, p) {
                    return Some(a);
                }
                if fly && p.x >= 0. && p.x <= 390. && p.y >= 0. && p.y <= display.h {
                    if self.cinema() {
                        self.wings.down(id, 0, p, get_time())
                    } else if p.y > display.h - 157. {
                        self.wings.down(
                            id,
                            if p.x < 157. {
                                -1
                            } else if p.x > 233. {
                                1
                            } else {
                                0
                            },
                            p,
                            get_time(),
                        )
                    }
                }
            }
            Event::Move(id, p) => self.wings.drag(id, display.point(p)),
            Event::Up(id, cancel) => self.wings.up(id, cancel),
            Event::Key(Escape | Backspace, true) => return Some(Action::Back),
            Event::Key(P, true) if matches!(self.screen, Screen::Play | Screen::Pause) => {
                return Some(Action::Back)
            }
            Event::Key(Enter, true) => {
                return match self.screen {
                    Screen::Title => Some(Action::Continue),
                    Screen::Pause => Some(Action::Resume),
                    Screen::Out => Some(Action::Retry),
                    Screen::Film(_) => Some(Action::Skip),
                    _ => None,
                }
            }
            Event::Key(k, down) if fly => {
                let side = match k {
                    A | Left => -1,
                    D | Right => 1,
                    Up | W | Space => 0,
                    _ => return None,
                };
                let id = u64::MAX - 1 - k as u64;
                if down {
                    self.wings.down(
                        id,
                        if self.cinema() { 0 } else { side },
                        Vec2::ZERO,
                        get_time(),
                    )
                } else {
                    self.wings.up(id, false)
                }
            }
            Event::Away => {
                self.wings = Wings::default();
                self.pause()
            }
            _ => {}
        }
        None
    }
}
fn paint(
    g: &Game,
    art: &Art,
    arena: &mut Arena,
    display: Display,
    t: f32,
    dt: f32,
    alpha: f32,
) -> Buttons {
    clear_background(hex(0x041b40));
    display.apply();
    let still = !flag(&g.book.data["motion"]);
    if matches!(g.screen, Screen::Play | Screen::Pause | Screen::Out) && !g.cinema() {
        arena.draw(
            art,
            &g.s,
            &g.c,
            &g.prev,
            alpha,
            52.,
            display.h - 192.,
            dt,
            still,
        )
    }
    let mut u = ui::Ui {
        art,
        h: display.h,
        t: if still { 0. } else { t },
        buttons: Vec::new(),
    };
    ui::draw(g, &mut u);
    set_default_camera();
    u.buttons
}
pub async fn run() {
    macroquad::input::simulate_mouse_with_touch(false);
    let art = Art::load().await;
    let mut arena = Arena::new();
    #[cfg(target_os = "linux")]
    if std::env::args().nth(1).as_deref() == Some("--record") {
        record(&art, &mut arena).await;
        return;
    }
    #[cfg(target_os = "linux")]
    if std::env::args().nth(1).as_deref() == Some("--capture") {
        capture(&art, &mut arena).await;
        return;
    }
    let mut g = Game::new(Book::load(platform::save_dir()));
    let mut sound = Audio::new();
    let sub = macroquad::input::utils::register_input_subscriber();
    let mut buttons = Vec::new();
    let mut last = get_time();
    let mut lag = 0.;
    let mut time = 0.;
    let mut last_screen = g.screen;
    loop {
        let (w, h) = mq::window::screen_size();
        let (top, bot) = platform::insets();
        let display = Display::rect(w, h, top, bot);
        let now = get_time();
        let dt = (now - last).clamp(0., 0.1) as f32;
        last = now;
        time += dt;
        g.ui_clock = time;
        let mut raw = Raw::default();
        macroquad::input::utils::repeat_all_miniquad_input(&mut raw, sub);
        #[cfg(target_os = "ios")]
        crate::ios::drain(&mut raw.0);
        if platform::paused() {
            g.wings = Wings::default();
            g.pause()
        } else {
            for event in raw.0 {
                if let Some(a) = g.event(event, display, &buttons) {
                    g.act(a);
                    if let Action::Page(2, pick @ 10..=19) = a {
                        if n(&g.book.data["birds"]) & (1 << (pick % 10)) != 0 {
                            sound.greet(pick % 10);
                        } else {
                            sound.click();
                        }
                    } else {
                        sound.click();
                    }
                    #[cfg(any(target_os = "android", target_os = "ios"))]
                    if flag(&g.book.data["buzz"]) {
                        platform::haptic(false);
                    }
                    if g.screen != last_screen {
                        buttons.clear()
                    }
                }
            }
        }
        if last_screen != g.screen {
            lag = 0.;
        }
        sound.set_enabled(flag(&g.book.data["sound"]));
        sound.hold(g.paused);
        if matches!(g.screen, Screen::Play | Screen::Film(_)) {
            lag += dt * 60.;
            while lag >= 1. {
                lag -= 1.;
                let input = g.wings.frame(&g.s, g.cinema());
                let events = g.step(&input);
                arena.events(&g.s, &g.c, &events);
                sound.events(&events, n(&g.s["player"]["x"]) as f32 / 256. + 14.);
                #[cfg(any(target_os = "android", target_os = "ios"))]
                if flag(&g.book.data["buzz"]) {
                    let impact = events.iter().any(|e| {
                        matches!(
                            string(&e["type"]),
                            "BOSS_HIT" | "JOUST_WIN" | "PLAYER_DEATH"
                        )
                    });
                    if impact
                        || events.iter().any(|e| {
                            e["type"] == "FLAP" || (e["type"] == "LAND" && n(&e["impact"]) > 450)
                        })
                    {
                        platform::haptic(impact);
                    }
                }
                if g.screen != last_screen {
                    break;
                }
            }
        }
        if g.screen == Screen::Play && last_screen != Screen::Play && last_screen != Screen::Pause {
            arena.reset()
        }
        last_screen = g.screen;
        sound.update(dt, g.stage());
        buttons = paint(
            &g,
            &art,
            &mut arena,
            display,
            time,
            dt,
            if g.paused { 1. } else { lag.min(1.) },
        );
        next_frame().await;
    }
}
#[cfg(target_os = "linux")]
async fn capture(art: &Art, arena: &mut Arena) {
    let dir = std::path::PathBuf::from(std::env::args().nth(2).expect("--capture DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut g = Game::new(Book::load(dir.join("test-save")));
    let (w, h) = mq::window::screen_size();
    let d = Display::rect(w, h, 0., 0.);
    macro_rules! snap {
        ($tag:expr) => {{
            let controls = paint(&g, art, arena, d, 1.75, 1. / 60., 1.);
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
    g.act(Action::Replace);
    for _ in 0..44 {
        g.step(&PilotInput::default());
    }
    snap!("prologue");
    g.act(Action::Skip);
    let mut seen = std::collections::HashSet::new();
    for &byte in include_bytes!("../tests/campaign.bin") {
        let events = g.step(&crate::replay::input(byte));
        arena.events(&g.s, &g.c, &events);
        if g.tick() == 20 {
            snap!("flight");
            g.act(Action::Pause);
            snap!("pause");
            g.act(Action::Resume);
        }
        if g.tick() % 30 == 0 {
            let tag = format!(
                "{}-{}-{}",
                level(&g.s),
                string(&g.s["boss"]["phase"]),
                string(&g.s["sim"]["shell"])
            );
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
    assert_eq!(
        n(&g.book.data["birds"]) & 1023,
        1023,
        "campaign meets all ten birds"
    );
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
    for &b in include_bytes!("../tests/rush1.bin") {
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

/// Reproducible developer recording, never loaded on a phone. Raw RGBA
/// rows start at the bottom of the OpenGL framebuffer. Audio is stereo f32le.
#[cfg(target_os = "linux")]
async fn record(art: &Art, arena: &mut Arena) {
    use std::{
        fs::File,
        io::{BufWriter, Write},
    };
    let dir = std::path::PathBuf::from(std::env::args().nth(2).expect("--record DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut video = BufWriter::new(File::create_new(dir.join("flight.rgba")).unwrap());
    let mut audio = BufWriter::new(File::create_new(dir.join("flight.pcm")).unwrap());
    let mut g = Game::new(Book::load(dir.join("record-save")));
    let (mut sound, mut mix) = crate::audio::offline();
    let (w, h) = mq::window::screen_size();
    assert_eq!((w, h), (720., 1440.));
    let d = Display::rect(w, h, 0., 0.);
    let mut samples = [0.0; 1470];
    let mut frame = 0;
    let mut left = 0;
    let mut right = 0;
    // The optional short reel starts in flight, then shows every greeting.
    let flock_only = std::env::args().nth(3).as_deref() == Some("--flock");
    macro_rules! output {
        () => {{
            paint(&g, art, arena, d, frame as f32 / 60., 1. / 60., 1.);
            let shot = get_screen_data();
            video.write_all(&shot.bytes).unwrap();
            mix(&mut samples);
            for s in samples {
                audio.write_all(&s.to_le_bytes()).unwrap();
            }
            next_frame().await;
            frame += 1;
        }};
    }
    for _ in 0..if flock_only { 0 } else { 90 } {
        output!()
    }
    for i in 0..if flock_only { 1 } else { 2 } {
        let tape = if i == 0 {
            g.act(Action::Replace);
            sound.click();
            for _ in 0..if flock_only { 0 } else { 192 } {
                let cues = g.step(&PilotInput::default());
                sound.events(&cues, 128.);
                output!()
            }
            g.act(Action::Skip);
            &include_bytes!("../tests/campaign.bin")[..if flock_only { 372 } else { 440 }]
        } else {
            g.act(Action::Home);
            g.act(Action::Rush);
            sound.click();
            for _ in 0..92 {
                output!()
            }
            g.act(Action::Challenge(4));
            &include_bytes!("../tests/rush5.bin")[..]
        };
        arena.reset();
        sound.click();
        for &b in tape {
            let input = crate::replay::input(b);
            let events = g.step(&input);
            arena.events(&g.s, &g.c, &events);
            sound.update(1. / 60., g.stage());
            sound.events(&events, n(&g.s["player"]["x"]) as f32 / 256. + 14.);
            // Display the input edges recorded by the original pilot.
            if b & 4 != 0 {
                if b & 9 != 0 {
                    left = 5;
                }
                if b & 10 != 0 {
                    right = 5;
                }
            }
            g.wings = Wings::default();
            if left > 0 {
                g.wings.down(1, -1, Vec2::ZERO, 0.);
                left -= 1
            }
            if right > 0 {
                g.wings.down(2, 1, Vec2::ZERO, 0.);
                right -= 1
            }
            output!()
        }
    }
    if !flock_only {
        assert_eq!(g.screen, Screen::Result(true));
        for _ in 0..120 {
            output!()
        }
    }
    g.act(Action::Home);
    // A preview-only gallery profile. Never written to a player's save.
    g.book.data["birds"] = json!(1023);
    for role in [0, 9, 1, 2, 3, 4, 5, 6, 7, 8] {
        g.ui_clock = frame as f32 / 60.;
        g.act(Action::Page(2, role));
        for _ in 0..18 {
            output!()
        }
        g.ui_clock = frame as f32 / 60.;
        g.act(Action::Page(2, role + 10));
        sound.greet(role);
        for _ in 0..102 {
            output!()
        }
    }
    for _ in 0..48 {
        output!()
    }
    assert_eq!(frame, if flock_only { 1620 } else { 2880 });
    println!("Captured {frame} native frames with synchronized sound")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn temp(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("pidgins-{}-{name}", std::process::id()))
    }
    #[test]
    fn greetings_replay_and_respect_unlocks_and_reduced_motion() {
        let mut g = Game::new(Book::load(temp("greets")));
        g.ui_clock = 1.;
        g.act(Action::Page(2, 1));
        g.act(Action::Page(2, 11));
        assert_eq!(g.bird_started, None);
        g.act(Action::Page(2, 9));
        assert_eq!(g.bird_selected, 1.);
        for t in [1.2, 1.7, 4.1] {
            g.ui_clock = t;
            g.act(Action::Page(2, 19));
            assert_eq!(g.bird_started, Some(t));
        }
        g.book.data["motion"] = json!(false);
        g.act(Action::Page(2, 19));
        assert_eq!(g.bird_started, None);
        assert_eq!(g.screen, Screen::Page(2, 9));
        g.act(Action::Page(2, 19));
        assert_eq!(g.bird_started, Some(4.1));
        g.act(Action::Page(2, 0));
        assert_eq!(g.bird_started, None);
    }
    #[test]
    fn held_wing_and_queued_flap_clear_on_timeout_and_death() {
        for timeout in [true, false] {
            let mut g = Game::new(Book::load(temp("reset")));
            g.act(Action::Challenge(0));
            g.wings.down(110, -1, Vec2::ZERO, 1.);
            let mut seen = false;
            for i in 0..1800 {
                let input = if !timeout && g.s["boss"]["phase"] != "DUEL" {
                    crate::replay::input(include_bytes!("../tests/rush1.bin")[i])
                } else {
                    PilotInput::default()
                };
                let events = g.step(&input);
                let desired = if timeout {
                    "BOSS_TRIAL_TIMEOUT"
                } else {
                    "PLAYER_DEATH"
                };
                if events.iter().any(|e| e["type"] == desired) {
                    seen = true;
                    assert!(!g.wings.held(-1));
                    assert_eq!(g.wings.frame(&g.s, true).flap, None);
                    break;
                }
            }
            assert!(seen, "expected timeout={timeout}");
        }
    }
    #[test]
    fn opening_and_complete_playlist() {
        let dir = temp("films");
        let mut g = Game::new(Book::load(dir.clone()));
        let shots: V = serde_json::from_str(include_str!("../assets/shots.json")).unwrap();
        g.act(Action::Theater);
        g.act(Action::Film(6));
        let mut seen = std::collections::HashSet::new();
        let mut cues = 0;
        for _ in 0..12000 {
            if g.screen == Screen::Theater {
                break;
            }
            let c = &g.s["cinema"];
            let cut = arr(&shots)
                .iter()
                .find(|s| s["filmId"] == c["filmId"] && s["shotIndex"] == c["shotIndex"])
                .unwrap();
            seen.insert(string(&cut["shotId"]));
            cues += g
                .step(&PilotInput::default())
                .iter()
                .filter(|e| e["type"] == "CINEMA_CUE")
                .count();
        }
        assert!(cues >= 16);
        assert_eq!(seen.len(), 64);
        assert_eq!(g.screen, Screen::Theater);
        assert!(!g.saved());
        g.act(Action::Back);
        g.act(Action::New);
        for _ in 0..2000 {
            if g.screen == Screen::Play {
                break;
            }
            g.step(&PilotInput::default());
        }
        assert_eq!(g.screen, Screen::Play);
        assert_eq!(g.tick(), 0);
        assert!(g.saved());
        std::fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn save_isolated_from_replays_rush_and_cancel() {
        let dir = temp("resume");
        let mut g = Game::new(Book::load(dir.clone()));
        g.act(Action::New);
        g.act(Action::Skip);
        for &b in &include_bytes!("../tests/campaign.bin")[..431] {
            g.step(&crate::replay::input(b));
        }
        let checkpoint = g.s.clone();
        g.act(Action::Pause);
        g.act(Action::Page(3, 0));
        g.act(Action::Toggle("sound"));
        g.act(Action::Back);
        assert_eq!(g.screen, Screen::Pause);
        g.act(Action::Home);
        g.act(Action::New);
        assert_eq!(g.screen, Screen::Confirm);
        g.act(Action::Back);
        g.act(Action::Rush);
        g.act(Action::Challenge(5));
        for (i, frames) in [
            &include_bytes!("../tests/rush1.bin")[..],
            &include_bytes!("../tests/rush2.bin")[..],
            &include_bytes!("../tests/rush3.bin")[..],
            &include_bytes!("../tests/rush4.bin")[..],
            &include_bytes!("../tests/rush5.bin")[..],
        ]
        .into_iter()
        .enumerate()
        {
            if i > 0 {
                g.act(Action::Next)
            }
            assert_eq!(g.screen, Screen::Play);
            for &b in frames {
                g.step(&crate::replay::input(b));
            }
            assert_eq!(g.screen, Screen::Result(true));
            assert_eq!(g.book.data["records"][i], frames.len());
        }
        g.act(Action::Home);
        g.act(Action::Film(4));
        g.step(&PilotInput::default());
        g.act(Action::Skip);
        g.act(Action::Home);
        let mut fresh = Game::new(Book::load(dir.clone()));
        fresh.act(Action::Continue);
        assert_eq!(fresh.s, checkpoint);
        assert_eq!(fresh.book.data["records"][5], 3880);
        assert_eq!(fresh.book.data["sound"], false);
        fresh.s["sim"]["shell"] = json!("GAMEOVER");
        fresh.s["sim"]["lives"] = json!(0);
        fresh.act(Action::Retry);
        let mut restored = checkpoint;
        restored["sim"]["lives"] = json!(3);
        assert_eq!(fresh.s, restored);
        std::fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn phone_coordinates_fit_notches_and_tablets() {
        for (w, h, top, bottom) in [
            (1179., 2556., 177., 102.),
            (720., 1280., 24., 40.),
            (1440., 3200., 112., 89.),
            (1536., 2048., 0., 0.),
        ] {
            let d = Display::rect(w, h, top, bottom);
            assert!(d.x >= 0. && d.y >= top && d.y + d.h * d.k <= h - bottom + 0.51);
            for p in [vec2(91., d.h - 70.), vec2(299., d.h - 70.), vec2(195., 35.)] {
                assert!(d.point(vec2(d.x, d.y) + p * d.k).distance(p) < 0.001);
            }
        }
    }
}
