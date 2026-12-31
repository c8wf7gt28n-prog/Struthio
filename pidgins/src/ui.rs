//! The screens around a flight, and the pieces they are all made of.
mod cards;
mod cinema;
mod dash;
mod rush;
mod title;
use super::*;
use crate::game::{level, Action, Game, Screen, FILMS};
use crate::saves::Setting;
use crate::sim::Showdown;
use crate::story::Wipe;
use art::blit;
use macroquad::prelude::*;
pub struct Ui<'a> {
    pub art: &'a Art,
    pub h: f32,
    /// How far the glass runs on above the field and below it: behind a
    /// phone's notch and its home bar. Backgrounds reach there; nothing to
    /// read or touch does.
    pub above: f32,
    pub below: f32,
    pub t: f32,
    pub buttons: Vec<(Rect, Action)>,
}
/// The five bosses, by stage.
const RIVALS: [&str; 5] = [
    "The Lot Watcher",
    "The Cart Corral King",
    "The Doorkeeper",
    "The Aisle Captain",
    "The Seed Veteran",
];
pub fn gold() -> Color {
    hex(0xffd34d)
}
pub fn panel(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    let r = r.min(w * 0.5).min(h * 0.5);
    draw_rectangle(x + r, y, w - r * 2., h, c);
    for sign in [0., 1.] {
        let edge = x + sign * (w - r);
        draw_rectangle(edge, y + r, r, h - 2. * r, c);
        for top in [0., 1.] {
            let center = vec2(x + r + (w - r * 2.) * sign, y + r + (h - r * 2.) * top);
            let mut last = center + vec2(r * (sign * 2. - 1.), 0.);
            for i in 1..=8 {
                let theta = (i as f32) * std::f32::consts::FRAC_PI_2 / 8.;
                let p = center
                    + r * vec2(
                        theta.cos() * (sign * 2. - 1.),
                        theta.sin() * (top * 2. - 1.),
                    );
                draw_triangle(center, last, p, c);
                last = p
            }
        }
    }
}
// Vertex colors give smooth lighting at any screen scale without stacking
// transparent rectangles or re-drawing the entire control for each shade.
fn bevel(bounds: Rect, r: f32, light: Color, dark: Color) {
    let r = r.min(0.5 * bounds.w).min(0.5 * bounds.h);
    let mut surface = Mesh {
        vertices: Vec::with_capacity(38),
        indices: Vec::with_capacity(108),
        texture: None,
    };
    for i in 0..=18 {
        let theta = std::f32::consts::PI * i as f32 / 18.;
        let inset = r * (1. - theta.sin());
        let y = if i < 10 {
            bounds.y + r * (1. - theta.cos())
        } else {
            bounds.bottom() - r * (1. + theta.cos())
        };
        let a = (y - bounds.y) / bounds.h;
        let blend = |u: f32, v: f32| u + (v - u) * a;
        let color = Color::new(
            blend(light.r, dark.r),
            blend(light.g, dark.g),
            blend(light.b, dark.b),
            blend(light.a, dark.a),
        );
        for x in [bounds.x + inset, bounds.right() - inset] {
            surface.vertices.push(Vertex::new(x, y, 0., 0., 0., color))
        }
        if i > 0 {
            let j = (2 * i) as u16;
            surface
                .indices
                .extend_from_slice(&[j - 2, j - 1, j, j, j - 1, j + 1]);
        }
    }
    draw_mesh(&surface)
}
fn glint(x: f32, y: f32, r: f32, a: f32) {
    if a < 0.03 {
        return;
    }
    disc(x, y, r * 0.6, gold().with_alpha(a * 0.24));
    let p = vec2(x, y);
    for v in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
        let d = vec2(v.y, -v.x) * r * 0.19;
        draw_triangle(p + d, p - d, p + v * r, WHITE.with_alpha(a));
    }
}
impl Ui<'_> {
    /// The field and what runs on past it, top and bottom.
    pub fn glass(&self) -> Rect {
        Rect::new(0., -self.above, 390., self.above + self.h + self.below)
    }
    /// One colour over the whole glass.
    pub fn wash(&self, color: Color) {
        let glass = self.glass();
        draw_rectangle(glass.x, glass.y, glass.w, glass.h, color)
    }
    pub fn hit(&mut self, r: Rect, a: Action) {
        self.buttons.push((r, a))
    }
    #[allow(clippy::too_many_arguments)]
    pub fn button(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        label: &str,
        a: Action,
        primary: bool,
    ) {
        let (rim, edge, fill, face, ink) = if primary {
            (0xffec98, 0xae4a09, 0xffa218, 0xffd344, 0x092454)
        } else {
            (0x6fcaff, 0x051e4b, 0x0b50a8, 0x1276d2, 0xffffff)
        };
        let r = h * 0.43;
        let layer = |z: f32, dy: f32, col: u32| {
            panel(
                x - w / 2. + z,
                y - h / 2. + z + dy,
                w - 2. * z,
                h - 2. * z,
                r - z,
                hex(col),
            )
        };
        layer(-2., 4., 0x031737);
        layer(0., 3., edge);
        layer(0., 0., rim);
        layer(1.7, 0., fill);
        layer(3., -2., face);
        let (hi, lo) = if primary {
            (0xffef96, 0xffae11)
        } else {
            (0x228eea, 0x0848ae)
        };
        bevel(
            Rect::new(x - w / 2. + 3., y - h / 2. + 1., w - 6., h - 6.),
            r - 3.,
            hex(hi),
            hex(lo),
        );
        bevel(
            Rect::new(x - w / 2. + 5., y - h / 2. + 2., w - 10., h * 0.43),
            r * 0.39,
            WHITE.with_alpha(0.29),
            WHITE.with_alpha(0.035),
        );
        if primary {
            self.art.type_at(
                &self.art.font,
                label,
                x,
                y,
                (h * 0.44).min(27.),
                hex(0xffe988),
                w - 18.,
            );
        }
        panel(
            x - w * 0.31,
            y - h * 0.5 + 2.,
            w * 0.62,
            1.5,
            1.,
            WHITE.with_alpha(0.58),
        );
        self.art.type_at(
            &self.art.font,
            label,
            x,
            y - 1.5,
            (h * 0.44).min(27.),
            hex(ink),
            w - 18.,
        );
        self.hit(Rect::new(x - w / 2., y - h / 2., w, h), a)
    }
}
fn navy() -> Color {
    hex(0x062557)
}
fn blue() -> Color {
    hex(0x99ddff)
}
fn star(x: f32, y: f32, r: f32, c: Color) {
    for i in 0..6 {
        let theta = i as f32 * std::f32::consts::PI / 3.;
        let d = vec2(theta.sin(), theta.cos());
        let p = vec2(x, y);
        draw_line(
            p.x + d.x * r * 0.32,
            p.y + d.y * r * 0.32,
            p.x + d.x * r,
            p.y + d.y * r,
            r * 0.24,
            c,
        );
        disc(x + d.x * r, y + d.y * r, r * 0.12, c)
    }
}
fn wing(art: &Art, x: f32, y: f32, r: f32, dir: f32) {
    let s = r * 1.52;
    let dst = Rect::new(x - s * 0.5, y - s * 0.5, s, s);
    let mut shadow = dst;
    shadow.y += r * 0.07;
    blit(
        &art.wing,
        None,
        shadow,
        dir < 0.,
        hex(0x051d46).with_alpha(0.64),
    );
    blit(&art.wing, None, dst, dir < 0., WHITE);
}
fn emblem(art: &Art, i: usize, x: f32, y: f32, size: f32) {
    blit(
        &art.medals,
        Some(Rect::new(
            (i % 3 * 240) as f32 + 1.,
            (i / 3 * 240) as f32 + 1.,
            238.,
            238.,
        )),
        Rect::new(x - size / 2., y - size / 2., size, size),
        false,
        WHITE,
    )
}
fn speaker(u: &mut Ui<'_>, g: &Game, x: f32, y: f32) {
    let on = g.book.settings.sound;
    disc(x, y + 2., 20., hex(0x031331));
    disc(x, y, 20., gold());
    disc(x, y, 18.5, navy());
    draw_rectangle(x - 11., y - 4., 8., 8., WHITE);
    for sign in [-1., 1.] {
        draw_triangle(
            vec2(x - 9., y),
            vec2(x, y + 10. * sign),
            vec2(x, y - 1. * sign),
            WHITE,
        )
    }
    if on {
        for r in [6., 10.] {
            for i in -4..4 {
                let a = i as f32 * 0.21;
                let b = a + 0.21;
                draw_line(
                    x + r * a.cos(),
                    y + r * a.sin(),
                    x + r * b.cos(),
                    y + r * b.sin(),
                    1.9,
                    WHITE,
                )
            }
        }
    } else {
        for f in [-1., 1.] {
            draw_line(x + 4., y + 4. * f, x + 11., y - 4. * f, 2., gold())
        }
    }
    u.hit(
        Rect::new(x - 23., y - 23., 46., 46.),
        Action::Toggle(Setting::Sound),
    )
}
fn backdrop(u: &Ui<'_>, stage: usize) {
    let bg = u.art.bg(stage);
    let glass = u.glass();
    // The field keeps its place on the plate; the glass shows more of it.
    let scale = 768. / 390.;
    let rows = (glass.h * scale).min(2112.);
    let top = (2112. - u.h * scale) * 0.4 - u.above * scale;
    blit(
        &bg.0,
        Some(Rect::new(0., top.clamp(0., 2112. - rows), 768., rows)),
        glass,
        false,
        WHITE,
    );
    u.wash(hex(0x031a45).with_alpha(0.66));
}
fn header(u: &mut Ui<'_>, label: &str) {
    u.button(50., 36., 76., 40., "Back", Action::Back, false);
    u.art
        .type_at(&u.art.font, label, 225., 36., 32., WHITE, 242.);
}
fn clock(ticks: i64) -> String {
    if ticks == 0 {
        return String::from("–");
    }
    format!(
        "{}:{:02}.{:02}",
        ticks / 3600,
        ticks / 60 % 60,
        ticks % 60 * 100 / 60
    )
}
fn pause(u: &mut Ui<'_>, x: f32, y: f32, r: f32) {
    disc(x, y + 3., r + 2., hex(0x011530));
    disc(x, y, r + 1., gold());
    disc(x, y, r, hex(0x2187d3));
    disc(x, y + 2., r - 3., hex(0x095099));
    for sign in [-1., 1.] {
        panel(x + sign * 5. - 2.3, y - 8., 4.6, 16., 1.7, WHITE)
    }
    u.hit(
        Rect::new(x - r - 4., y - r - 4., 2. * r + 8., 2. * r + 8.),
        Action::Pause,
    )
}
fn card(_u: &Ui<'_>, y: f32, h: f32) {
    panel(16., y - h * 0.5 + 6., 358., h, 30., hex(0x02153a));
    panel(16., y - h * 0.5, 358., h, 30., gold());
    panel(18., y - h * 0.5 + 2., 354., h - 4., 28., hex(0x1667ab));
    panel(19., y - h * 0.5 + 6., 352., h - 10., 26., navy());
}
pub fn draw(g: &Game, u: &mut Ui<'_>) {
    let art = u.art;
    let y = u.h / 2.;
    match g.screen {
        Screen::Title => title::draw(g, u),
        Screen::Play if !g.cinema() => dash::draw(g, u),
        Screen::Play | Screen::Film(_) => cinema::film(g, u),
        Screen::Pause => {
            if g.cinema() {
                backdrop(u, g.stage())
            }
            cards::pause_menu(g, u)
        }
        Screen::Confirm => {
            backdrop(u, 0);
            card(u, y, 391.);
            art.text("Start over?", 195., y - 138., 33., gold());
            art.body(
                "This replaces your saved flight.",
                195.,
                y - 76.,
                18.,
                WHITE,
            );
            art.body(
                "Your medals and best times stay.",
                195.,
                y - 48.,
                16.,
                blue(),
            );
            u.button(
                195.,
                y + 37.,
                280.,
                54.,
                "Start new game",
                Action::Replace,
                true,
            );
            u.button(
                195.,
                y + 119.,
                246.,
                46.,
                "Keep my save",
                Action::Back,
                false,
            )
        }
        Screen::Page(page, pick) => {
            backdrop(u, g.stage());
            header(u, if page == 4 { "Manual" } else { "Flight Book" });
            book::draw(g, u, page, pick)
        }
        Screen::Rush => {
            backdrop(u, 0);
            rush::draw(g, u)
        }
        Screen::Theater => {
            backdrop(u, 0);
            cinema::theater(u)
        }
        Screen::Result(win) => {
            backdrop(u, g.stage());
            cards::result(g, u, win)
        }
        Screen::Won | Screen::Out => {
            let win = g.screen == Screen::Won;
            if win {
                backdrop(u, 5)
            } else {
                u.wash(navy().with_alpha(0.6))
            }
            card(u, y, 540.);
            art.text(
                if win {
                    "The whole flock!"
                } else {
                    "Out of lives"
                },
                195.,
                y - 216.,
                32.,
                gold(),
            );
            if win {
                blit(
                    &art.rush,
                    Some(Rect::new(0., 396., 1056., 396.)),
                    Rect::new(30., y - 166., 330., 124.),
                    false,
                    WHITE,
                )
            } else {
                art.portrait(0, 10, 195., y - 108., 153.)
            }
            art.text(
                &format!("{} points", g.state.sim.score),
                195.,
                y + 1.,
                28.,
                WHITE,
            );
            art.body(
                if win {
                    "You brought everyone to the seed pallet."
                } else {
                    "Continue this level with 3 more lives."
                },
                195.,
                y + 49.,
                16.,
                blue(),
            );
            u.button(
                195.,
                y + 131.,
                288.,
                56.,
                if win {
                    "Flight Book"
                } else {
                    "Let's fly again"
                },
                if win {
                    Action::Page(1, 5)
                } else {
                    Action::Retry
                },
                true,
            );
            u.button(195., y + 206., 249., 45., "Home", Action::Home, false)
        }
    }
    if g.book.failed {
        panel(54., 0., 282., 22., 9., hex(0x942645));
        art.body(
            "Storage unavailable • Playing unsaved",
            195.,
            11.,
            13.,
            WHITE,
        )
    }
}
