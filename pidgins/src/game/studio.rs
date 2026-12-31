//! The developer's camera, on a Linux desk and never on a phone: every screen
//! photographed, and a flight recorded with its sound.
use super::*;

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
    pub fn asked() -> Self {
        match std::env::args().nth(3).as_deref() {
            Some("iphone") => Self {
                width: 1206,
                height: 2622,
                top: 186.,
                bottom: 102.,
            },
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
        if g.tick() % 30 == 0 {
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

/// Reproducible developer recording, never loaded on a phone. Raw RGBA
/// rows start at the bottom of the OpenGL framebuffer. Audio is stereo f32le.
pub(super) async fn record(art: &Art, arena: &mut Arena) {
    use std::{
        fs::File,
        io::{BufWriter, Write},
    };
    let dir = std::path::PathBuf::from(std::env::args().nth(2).expect("--record DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut video = BufWriter::new(File::create_new(dir.join("flight.rgba")).unwrap());
    let mut audio = BufWriter::new(File::create_new(dir.join("flight.pcm")).unwrap());
    let mut g = Game::open(dir.join("record-save"));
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
            paint(&g, art, arena, d, frame as f32 / 60., 1.);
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
                let events = g.step(&PilotInput::default());
                g.sound(&events, &mut sound);
                output!()
            }
            g.act(Action::Skip);
            &include_bytes!("../../tests/campaign.bin")[..if flock_only { 372 } else { 440 }]
        } else {
            g.act(Action::Home);
            g.act(Action::Rush);
            sound.click();
            for _ in 0..92 {
                output!()
            }
            g.act(Action::Challenge(4));
            &include_bytes!("../../tests/rush5.bin")[..]
        };
        arena.reset();
        sound.click();
        for &b in tape {
            let input = crate::replay::input(b);
            let events = g.step(&input);
            arena.events(&g.state, &g.place, &events);
            sound.update(1. / 60., g.stage());
            g.sound(&events, &mut sound);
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
    (0..10).for_each(|role| g.book.feats.meet(role));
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
