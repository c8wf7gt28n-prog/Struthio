//! Flight Book and Field Manual. The selected page and item live in the UI,
//! separate from the campaign and Rush clocks.
use super::*;
use crate::game::{Action, Game};
use crate::saves::{Book, Feats, Setting, Settings};
use crate::ui::*;
use macroquad::prelude::*;

mod birds;
mod greetings;
mod manual;
mod medals;
mod options;
mod route;

const AREA: [&str; 6] = [
    "Above the lot",
    "Parking lot",
    "The entrance",
    "Colorful aisles",
    "Back room",
    "Seed pallet",
];

const NAMES: [&str; 10] = [
    "Pidgin",
    "Bounder",
    "Hunter",
    "Shadow",
    "The Lot Watcher",
    "The Cart Corral King",
    "The Doorkeeper",
    "The Aisle Captain",
    "The Seed Veteran",
    "Messenger",
];

const BOSS_TIPS: [&str; 5] = [
    "Drop in after the dive.",
    "Slip out through the side.",
    "Keep one flap for the dash.",
    "Stay high until he slows.",
    "Strike just after a charge.",
];

#[derive(Clone, Copy)]
struct Style {
    bold: bool,
    time: Option<f32>,
}

impl Style {
    fn wave(self, phase: f32) -> f32 {
        self.time.map_or(0., |t| (t * 2.8 + phase).sin())
    }
    fn note(self, a: &Art, text: &str, pos: Vec2, size: f32, width: f32, ink: Color) {
        let (font, size) = if self.bold {
            (&a.font, size + 2.)
        } else {
            (&a.body, size)
        };
        a.type_at(font, text, pos.x, pos.y, size, ink, width);
    }
}

fn lock(x: f32, y: f32, r: f32) {
    disc(x, y, r, hex(0x08224a));
    draw_circle_lines(x, y - r * 0.25, r * 0.34, r * 0.15, WHITE);
    panel(
        x - r * 0.48,
        y - r * 0.16,
        r * 0.96,
        r * 0.70,
        r * 0.15,
        WHITE,
    );
    disc(x, y + r * 0.12, r * 0.12, navy());
}

fn check(x: f32, y: f32, r: f32) {
    disc(x, y, r + 1.7, navy());
    disc(x, y, r, hex(0x66ffce));
    draw_line(
        x - r * 0.54,
        y - r * 0.07,
        x - r * 0.14,
        y + r * 0.39,
        r * 0.25,
        navy(),
    );
    draw_line(
        x - r * 0.22,
        y + r * 0.39,
        x + r * 0.54,
        y - r * 0.39,
        r * 0.25,
        navy(),
    );
}

fn chevron(x: f32, y: f32, dx: f32, ink: Color) {
    for dy in [-dx, dx] {
        let a = vec2(x - 0.45 * dx, y + dy);
        let b = vec2(x + 0.45 * dx, y);
        draw_line(a.x, a.y, b.x, b.y, 3., ink);
        disc(a.x, a.y, 1.5, ink);
        disc(b.x, b.y, 1.5, ink);
    }
}

fn navy() -> Color {
    hex(0x062a58)
}

fn light() -> Color {
    hex(0xd1efff)
}

fn glint(x: f32, y: f32, r: f32, color: Color) {
    for i in 0..4 {
        let a = i as f32 * std::f32::consts::FRAC_PI_2;
        let d = vec2(a.cos(), a.sin()) * r;
        let n = vec2(-d.y, d.x) * 0.21;
        let p = vec2(x, y);
        draw_triangle(p + d, p + d * 0.21 - n, p + d * 0.21 + n, color);
    }
    draw_rectangle(x - r * 0.21, y - r * 0.21, r * 0.42, r * 0.42, color);
}

fn emblem(a: &Art, idx: usize, x: f32, y: f32, size: f32, tint: Color) {
    let cell = a.medals.width() / 3.;
    let source = Rect::new(
        (idx % 3) as f32 * cell + 0.5,
        (idx / 3) as f32 * cell + 0.5,
        cell - 1.,
        cell - 1.,
    );
    crate::art::blit(
        &a.medals,
        Some(source),
        Rect::new(x - size / 2., y - size / 2., size, size),
        false,
        tint,
    );
}

fn burst(x: f32, y: f32, r: f32, style: Style) {
    for i in 0..20 {
        let angle = i as f32 * std::f32::consts::TAU / 20. + style.time.unwrap_or(0.) * 0.095;
        let p = vec2(x, y);
        let ray = |a: f32| p + vec2(a.cos(), a.sin()) * r;
        draw_triangle(
            p,
            ray(angle + 0.13),
            ray(angle),
            Color::new(0.65, 0.86, 1., 0.12),
        );
    }
    for (dx, dy, s) in [
        (-0.83, -0.3, 7.),
        (0.78, 0.43, 5.),
        (0.85, -0.21, 10.),
        (-0.65, 0.54, 4.),
    ] {
        glint(
            x + dx * r,
            y + dy * r,
            s * (1. + style.wave(dx * 6.) * 0.3),
            hex(0xffdc64),
        );
    }
}

pub fn draw(g: &Game, u: &mut Ui<'_>, page: usize, pick: usize) {
    let settings = g.book.settings;
    let style = Style {
        bold: settings.bold,
        time: settings.motion.then_some(u.t),
    };
    let manual = page == 4;
    let tabs = if manual {
        ["Flying", "Sparks", "Duels", "Extras"]
    } else {
        ["Map", "Medals", "Birds", "Settings"]
    };
    panel(7., 78., 376., u.h - 90., 26., hex(0x479bd8));
    panel(
        9.,
        80.,
        372.,
        u.h - 94.,
        24.,
        Color::new(0.015, 0.12, 0.285, 0.96),
    );
    for (i, label) in tabs.iter().enumerate() {
        let x = 63. + i as f32 * 88.;
        let selected = i == if manual { pick % 4 } else { page };
        let r = Rect::new(x - 43., 87., 86., 44.);
        if selected {
            panel(r.x, 91., 86., 38., 17., hex(0xb46612));
            panel(r.x, 88., 86., 38., 17., hex(0xffed97));
            panel(r.x + 1.5, 90., 83., 36., 16., gold());
        } else {
            panel(r.x + 1., 90., 84., 36., 16., hex(0x103e73));
        }
        u.art.type_at(
            &u.art.font,
            label,
            x,
            107.,
            if style.bold { 19. } else { 17. },
            if selected { navy() } else { light() },
            76.,
        );
        u.hit(
            r,
            if manual {
                Action::Page(4, i)
            } else {
                Action::Page(i, 0)
            },
        );
    }
    draw_line(26., 137., 364., 137., 1.5, hex(0x22649b));
    match page {
        0 => route::draw(u, &g.book, pick.min(5), style),
        1 => medals::draw(u, &g.book.feats, pick, style),
        2 => birds::draw(g, u, pick, style),
        3 => options::draw(u, settings, g.book.failed, style),
        _ => manual::draw(u, pick, style),
    }
}

fn browse(u: &mut Ui<'_>, page: usize, previous: usize, next: usize, y: f32) {
    for (x, sign, target) in [(50., -1., previous), (340., 1., next)] {
        disc(x, y + 2., 22., hex(0x031b40));
        disc(x, y, 22., hex(0x4da9e1));
        disc(x, y, 20.5, hex(0x105694));
        chevron(x, y, sign * 8., WHITE);
        u.hit(
            Rect::new(x - 26., y - 29., 52., 58.),
            Action::Page(page, target),
        );
    }
}
