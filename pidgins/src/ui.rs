use super::*;
use crate::game::{level, Action, Game, Screen, FILMS};
use art::blit;
use macroquad::prelude::*;
pub struct Ui<'a> {
    pub art: &'a Art,
    pub h: f32,
    pub t: f32,
    pub buttons: Vec<(Rect, Action)>,
}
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
    draw_circle(x, y, r * 0.6, gold().with_alpha(a * 0.24));
    let p = vec2(x, y);
    for v in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
        let d = vec2(v.y, -v.x) * r * 0.19;
        draw_triangle(p + d, p - d, p + v * r, WHITE.with_alpha(a));
    }
}
impl Ui<'_> {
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
        draw_circle(x + d.x * r, y + d.y * r, r * 0.12, c)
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
    let on = flag(&g.book.data["sound"]);
    draw_circle(x, y + 2., 20., hex(0x031331));
    draw_circle(x, y, 20., gold());
    draw_circle(x, y, 18.5, navy());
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
        Action::Toggle("sound"),
    )
}
fn title(g: &Game, u: &mut Ui<'_>) {
    let art = u.art;
    let h = u.h;
    let shelf = h - 249.;
    let height = (shelf + 46.).min(390. * 1536. / 1024.);
    let src_h = (height * 1024. / 390.).min(1536.);
    blit(
        &art.title,
        Some(Rect::new(0., 0., 1024., src_h)),
        Rect::new(0., 0., 390., height),
        false,
        WHITE,
    );
    let fade = shelf.min(height);
    bevel(
        Rect::new(0., fade - 96., 390., 96.),
        0.,
        hex(0x052249).with_alpha(0.),
        hex(0x052249),
    );
    if shelf > fade {
        draw_rectangle(0., fade, 390., shelf - fade + 2., hex(0x052249));
    }
    for (i, (x, y)) in [
        (89., 41.),
        (274., 88.),
        (349., 33.),
        (214., 21.),
        (143., 93.),
    ]
    .into_iter()
    .enumerate()
    {
        let light = (u.t * 2.6 + i as f32 * 1.43).cos().max(0.).powi(6);
        glint(x, y, 6. + light * 7., light * 0.96);
    }
    let offset = (u.t * 2.8).sin() * 2.;
    let hero = if (u.t * 0.31).fract() > 0.90 {
        194
    } else {
        195
    };
    let messenger = if (u.t * 0.45).fract() > 0.89 {
        195
    } else {
        194
    };
    art.bird(0, hero, 60., shelf - 41. + offset, 108., false, WHITE);
    art.bird(9, messenger, 330., shelf - 41. - offset, 108., true, WHITE);
    if g.saved() {
        let flight = &g.book.data["campaign"];
        let lvl = level(flight);
        panel(
            108.,
            shelf - 52.,
            174.,
            32.,
            16.,
            hex(0x061c46).with_alpha(0.93),
        );
        art.body(
            &format!("Level {}   •   {} pts", lvl, n(&flight["sim"]["score"])),
            195.,
            shelf - 36.,
            15.,
            gold(),
        );
    }
    for (dy, c) in [
        (-6., 0x041835),
        (-3., 0xe18a14),
        (-1., 0xffeb87),
        (1., 0x246eb7),
        (5., 0x082e63),
    ] {
        panel(-2., shelf + dy, 394., 288., 28., hex(c));
    }
    bevel(
        Rect::new(0., shelf + 30., 390., h - shelf - 30.),
        0.,
        hex(0x082e63),
        hex(0x021836),
    );
    for i in 0..4 {
        for j in [-1., 1.] {
            draw_circle(195. + j * (122. + i as f32 * 13.), shelf + 26., 2., gold())
        }
    }
    let saved = g.saved();
    if saved {
        u.button(195., shelf + 23., 211., 33., "New Game", Action::New, false);
    } else {
        art.text("6.0  •  Flight Edition", 195., shelf + 26., 21., WHITE)
    }
    let y = shelf + 79.;
    u.button(
        195.,
        y,
        326.,
        58.,
        if saved { "Continue" } else { "New Game" },
        if saved { Action::Continue } else { Action::New },
        true,
    );
    wing(art, 72., y - 2., 24., 1.);
    wing(art, 318., y - 2., 24., -1.);
    for (i, x) in [54., 329.].into_iter().enumerate() {
        let a = (u.t * 3. + i as f32 * 2.).sin().max(0.).powi(4);
        glint(x, y - 18., 8.5, a);
    }
    let y = shelf + 151.;
    for (i, (label, col, a)) in [
        ("Rush", 0xec5525, Action::Rush),
        ("Book", 0x0da66b, Action::Page(0, 0)),
        ("Manual", 0x039cc1, Action::Page(4, 0)),
        ("Cinema", 0x8350de, Action::Theater),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 59. + i as f32 * 91.;
        panel(x - 26., y - 21., 52., 53., 16., hex(0x021939));
        panel(x - 25., y - 25., 50., 50., 15., hex(0xffe29a));
        panel(x - 23.5, y - 23.5, 47., 47., 14., hex(col));
        bevel(
            Rect::new(x - 23., y - 23., 46., 46.),
            14.,
            WHITE.with_alpha(0.26),
            hex(0x001332).with_alpha(0.48),
        );
        bevel(
            Rect::new(x - 21.5, y - 22., 43., 21.),
            11.,
            WHITE.with_alpha(0.23),
            WHITE.with_alpha(0.04),
        );
        match i {
            0 => emblem(art, 5, x, y, 38.),
            1 => {
                for j in 0..3 {
                    let a = vec2(x - 15. + j as f32 * 10., y - 12. + (j % 2) as f32 * 5.);
                    let b = a + vec2(10., if j == 1 { -5. } else { 5. });
                    let d = vec2(0., 21.);
                    let c = if j == 1 { hex(0xb0ecb1) } else { WHITE };
                    draw_triangle(a, b, a + d, c);
                    draw_triangle(b, b + d, a + d, c);
                }
            }
            2 => {
                for j in [-1., 1.] {
                    panel(x - 14. + (j + 1.) * 7.5, y - 10., 13., 21., 3., WHITE);
                    for h in [-5., 0., 5.] {
                        draw_line(x + j * 4., y + h, x + j * 11., y + h, 1.2, hex(col));
                    }
                }
            }
            _ => {
                draw_rectangle_lines(x - 15., y - 11., 30., 22., 4., WHITE);
                draw_triangle(
                    vec2(x - 4., y - 6.),
                    vec2(x + 6., y),
                    vec2(x - 4., y + 6.),
                    WHITE,
                );
                for j in [-1., 1.] {
                    for l in [-6., 0., 6.] {
                        draw_rectangle(x + 10. * j - 1., y + l - 1., 2., 2., WHITE);
                    }
                }
            }
        }
        art.text(label, x, y + 41., 17., WHITE);
        u.hit(Rect::new(x - 40., y - 26., 80., 80.), a)
    }
    draw_line(86., h - 39., 304., h - 39., 1., hex(0x2566a4));
    art.body("R. A. PEDDYCOART", 195., h - 25., 11.5, WHITE);
    art.body("UNOFFICIAL EMPLOYEE CONCEPT", 195., h - 11., 9., blue());
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let y = h - 27.;
        draw_circle(35., y + 2., 20., hex(0x031331));
        draw_circle(35., y, 20., gold());
        draw_circle(35., y, 18.5, navy());
        for dy in [-8., 8.] {
            draw_line(28., y, 41., y + dy, 2.2, WHITE);
            draw_circle(41., y + dy, 3.5, WHITE)
        }
        draw_circle(28., y, 3.5, WHITE);
        u.hit(Rect::new(11., y - 22., 48., 44.), Action::Share);
    }
    speaker(u, g, 355., h - 27.);
}
fn backdrop(u: &Ui<'_>, stage: usize) {
    let bg = u.art.bg(stage);
    let height = u.h * 768. / 390.;
    blit(
        &bg.0,
        Some(Rect::new(0., (2112. - height) * 0.4, 768., height)),
        Rect::new(0., 0., 390., u.h),
        false,
        WHITE,
    );
    draw_rectangle(0., 0., 390., u.h, hex(0x031a45).with_alpha(0.66));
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
const RIVALS: [&str; 5] = [
    "The Lot Watcher",
    "The Cart Corral King",
    "The Doorkeeper",
    "The Aisle Captain",
    "The Seed Veteran",
];
fn rush(g: &Game, u: &mut Ui<'_>) {
    let art = u.art;
    header(u, "Rival Rush");
    let banner = (u.h - 590.).clamp(110., 181.);
    panel(10., 72., 370., banner + 5., 6., gold());
    blit(
        &art.rush,
        Some(Rect::new(0., 0., 1056., 396.)),
        Rect::new(12., 74., 366., banner),
        false,
        WHITE,
    );
    let top = banner + 81.;
    art.body(
        "Pick a duel. Each round starts with 3 lives.",
        195.,
        top + 14.,
        15.,
        WHITE,
    );
    let step = (u.h - top - 130.) / 5.;
    for (i, name) in RIVALS.iter().enumerate() {
        let y = top + 31. + step * (i as f32 + 0.5);
        let t = n(&g.book.data["records"][i]);
        panel(
            15.,
            y - step * 0.5 + 3.,
            360.,
            step - 5.,
            18.,
            hex(0x197bc0),
        );
        panel(
            16.,
            y - step * 0.5 + 4.,
            358.,
            step - 7.,
            17.,
            if i % 2 == 0 {
                hex(0x083777)
            } else {
                hex(0x0a4788)
            },
        );
        if t > 0 {
            emblem(art, i, 45., y, step - 10.)
        } else {
            draw_circle(45., y, 23., hex(0x1266ac));
            art.portrait(i + 4, 0, 45., y, 57.);
        }
        art.type_at(&art.font, name, 175., y, 19., WHITE, 196.);
        let label = clock(t);
        art.type_at(
            &art.body,
            if t == 0 { "Fly" } else { &label },
            321.,
            y,
            16.,
            gold(),
            79.,
        );
        u.hit(
            Rect::new(13., y - step * 0.5, 364., step),
            Action::Challenge(i),
        )
    }
    u.button(
        195.,
        u.h - 60.,
        338.,
        52.,
        "Fly all five",
        Action::Challenge(5),
        true,
    );
    emblem(art, 5, 64., u.h - 61., 41.);
    let best = n(&g.book.data["records"][5]);
    art.body(
        &if best > 0 {
            format!("Best time  {}", clock(best))
        } else {
            "Win the winged cup".into()
        },
        195.,
        u.h - 17.,
        14.,
        blue(),
    )
}
fn val(x: &V) -> f32 {
    x.as_f64().unwrap_or_default() as f32
}
fn source(shot: &V, tick: i64, quiet: bool) -> (usize, usize, Rect) {
    let p = &shot["presentation"];
    let poses = arr(&p["poses"]);
    let pose = poses
        .iter()
        .rev()
        .find(|v| n(&v["at"]) <= tick)
        .unwrap_or(&poses[0]);
    let r = &pose["rect"];
    let f = if quiet {
        0.
    } else {
        (tick as f32 / val(&shot["durationTicks"])).clamp(0., 1.)
    };
    let ease = f * f * (3. - 2. * f);
    let k = match string(&p["beat"]) {
        "PUNCH" | "DISRUPT" => 1. - (1. - f).powi(3),
        "RELEASE" => ease,
        _ => 0.35 * f + 0.65 * ease,
    };
    // Source crops are 256x146, the reconstructed pose is 768x438.
    let axis = |i: usize| 3. * ((1. - k) * val(&p["cropFrom"][i]) + k * val(&p["cropTo"][i]));
    let x = axis(0).clamp(0., 766.);
    let y = axis(1).clamp(0., 436.);
    (
        n(&r[0]) as usize,
        n(&r[1]) as usize,
        Rect::new(
            x + 0.5,
            y + 0.5,
            axis(2).min(768. - x) - 1.,
            axis(3).min(438. - y) - 1.,
        ),
    )
}
/// Reveal the incoming shot using the three directional cuts authored in
/// the episode. No previous tile or live GPU readback is required.
fn reveal(rect: Rect, p: &V, tick: i64, quiet: bool, accent: Color) {
    let length = n(&p["cutFrames"]);
    if quiet || tick >= length || length == 0 {
        return;
    }
    let q = (1. - (tick as f32 + 1.) / length as f32).powi(2);
    let ink = hex(0x041631);
    match string(&p["transition"]) {
        "PANEL_COLLIDE" => {
            let w = rect.w * 0.5 * q;
            for x in [rect.x, rect.right() - w] {
                draw_rectangle(x, rect.y, w, rect.h, ink);
            }
        }
        "BLUE_KNIFE" => {
            let edge = rect.right() - rect.w * q;
            let tip = vec2(edge, rect.bottom());
            let tip2 = vec2((edge + 38.).min(rect.right()), rect.y);
            let far = vec2(rect.right(), rect.bottom());
            draw_triangle(tip, tip2, far, ink);
            draw_triangle(far, tip2, vec2(rect.right(), rect.y), ink);
            draw_line(
                tip.x,
                tip.y,
                tip2.x,
                tip2.y,
                4.,
                hex(0x53d8ff).with_alpha(q.sqrt()),
            );
        }
        "RECEIPT" => {
            let y = rect.bottom() - rect.h * q;
            draw_rectangle(rect.x, y, rect.w, rect.h * q, ink);
            draw_line(rect.x, y, rect.right(), y, 2., accent.with_alpha(q.sqrt()));
        }
        _ => {}
    }
}
fn theater(u: &mut Ui<'_>) {
    header(u, "Cinema");
    let art = u.art;
    let step = (u.h - 189.) / 6.;
    for (i, name) in FILMS.iter().enumerate() {
        let y = 75. + step * (i as f32 + 0.5);
        let title = &art.story["CINEMA_TITLES"][*name];
        panel(
            14.,
            y - step * 0.5 + 3.,
            362.,
            step - 6.,
            14.,
            hex(0x245e98),
        );
        panel(
            15.,
            y - step * 0.5 + 4.,
            360.,
            step - 8.,
            13.,
            hex(0x072c5b),
        );
        blit(
            &art.panels.covers[i],
            None,
            Rect::new(25., y - 30., 105., 60.),
            false,
            WHITE,
        );
        art.type_at(
            &art.font,
            string(&title["title"]),
            248.,
            y - 9.,
            17.,
            WHITE,
            213.,
        );
        art.type_at(
            &art.body,
            if i == 0 {
                "Prologue"
            } else {
                string(&title["boss"])
            },
            248.,
            y + 14.,
            13.,
            gold(),
            203.,
        );
        u.hit(Rect::new(14., y - step / 2., 362., step), Action::Film(i))
    }
    u.button(
        195.,
        u.h - 66.,
        322.,
        49.,
        "Play the whole story",
        Action::Film(6),
        true,
    );
    art.body(
        "Replays keep your campaign save intact.",
        195.,
        u.h - 20.,
        14.,
        blue(),
    )
}
fn film(g: &Game, u: &mut Ui<'_>) {
    let art = u.art;
    let c = &g.s["cinema"];
    let name = string(&c["filmId"]);
    let index = n(&c["shotIndex"]);
    let tick = n(&c["shotTick"]);
    let cut = arr(&art.shots)
        .iter()
        .find(|s| s["filmId"] == name && s["shotIndex"] == index)
        .unwrap();
    let count = arr(&art.shots)
        .iter()
        .filter(|s| s["filmId"] == name)
        .count();
    let quiet = !flag(&g.book.data["motion"]);
    let (px, py, src) = source(cut, tick, quiet);
    let film_texture = art.panels.frame(px, py);
    let title = &art.story["CINEMA_TITLES"][name];
    let accent = hex(n(&title["accent"]) as u32);
    let cy = u.h * 0.44;
    let height = (368. * src.h / src.w).min(u.h * 0.46);
    let width = (height * src.w / src.h).min(368.);
    let top = cy - height / 2.;
    let end = cy + height / 2.;
    // Keep the caption and controls outside the illustration.
    let dst = Rect::new(195. - width / 2., top, width, height);
    let bw = src.h * 390. / u.h;
    let back = Rect::new(src.x + (src.w - bw) * 0.5, src.y, bw.min(src.w), src.h);
    blit(
        film_texture,
        Some(back),
        Rect::new(0., 0., 390., u.h),
        false,
        WHITE,
    );
    draw_rectangle(0., 0., 390., u.h, hex(0x02173c).with_alpha(0.87));
    bevel(
        Rect::new(0., end, 390., u.h - end),
        0.,
        hex(0x011532).with_alpha(0.),
        hex(0x011532).with_alpha(0.89),
    );
    panel(
        dst.x - 4.,
        top + 1.,
        width + 8.,
        height + 9.,
        5.,
        hex(0x010e2e),
    );
    panel(dst.x - 2., top - 2., width + 4., height + 4., 3., accent);
    blit(film_texture, Some(src), dst, false, WHITE);
    reveal(dst, &cut["presentation"], tick, quiet, accent);
    let head = (top * 0.59).max(78.);
    art.body(
        &format!(
            "{}   /   {}",
            if name == "PROLOGUE" {
                "PROLOGUE"
            } else {
                string(&title["numeral"])
            },
            string(&title["route"])
        ),
        195.,
        head - 17.,
        13.,
        accent,
    );
    art.text(string(&title["title"]), 195., head + 17., 33., WHITE);
    let cap = &cut["caption"];
    let who = string(&cap["who"]);
    let line = string(&cap["text"]);
    let y = (end + u.h - 102.) * 0.5;
    let premium = flag(&g.book.data["bold"]);
    if !who.is_empty() {
        draw_circle(195., y - 26., 28., accent);
        draw_circle(195., y - 26., 26., navy());
        art.portrait(
            if who == "PIDGIN" { 0 } else { 9 },
            if quiet || tick < 10 {
                0
            } else {
                n(&cut["presentation"]["expression"]) as usize
            },
            195.,
            y - 26.,
            60.,
        );
        art.body(who, 195., y + 17., 14., accent)
    }
    if !line.is_empty() {
        let y = if who.is_empty() { y } else { y + 46. };
        let k = if quiet {
            1.
        } else {
            (tick as f32 / val(&cut["presentation"]["revealFrames"]).max(1.)).clamp(0., 1.)
        };
        art.type_at(
            &art.font,
            line,
            195.,
            y + 5. * (1. - k),
            if premium { 30. } else { 25. },
            WHITE.with_alpha(0.27 + k * 0.73),
            364.,
        );
    }
    for i in 0..count {
        let w = 334. / count as f32;
        let x = 28. + i as f32 * w;
        panel(x, u.h - 88., w - 3., 4., 2., hex(0x4072a6));
        if i <= index as usize {
            let f = if i < index as usize {
                1.
            } else {
                (tick as f32 / val(&cut["durationTicks"])).clamp(0., 1.)
            };
            panel(x, u.h - 88., (w - 3.) * f, 4., 2., accent);
        }
    }
    art.body("Tap to advance", 195., u.h - 60., 16., WHITE);
    let label = match g.screen {
        Screen::Film(true) => "Hold to start flying",
        Screen::Film(false) => "Hold to leave Cinema",
        _ => "Hold to skip this scene",
    };
    art.body(label, 195., u.h - 34., 14., blue());
    let held = n(&c["skipTicks"]);
    if held > 0 {
        panel(
            125.,
            u.h - 15.,
            140. * (held as f32 / 27.).min(1.),
            5.,
            2.,
            accent,
        )
    }
    match g.screen {
        Screen::Film(new) => u.button(
            330.,
            30.,
            89.,
            37.,
            if new { "Skip" } else { "Close" },
            Action::Skip,
            false,
        ),
        _ => pause(u, 354., 32., 20.),
    }
}
fn pause(u: &mut Ui<'_>, x: f32, y: f32, r: f32) {
    draw_circle(x, y + 3., r + 2., hex(0x011530));
    draw_circle(x, y, r + 1., gold());
    draw_circle(x, y, r, hex(0x2187d3));
    draw_circle(x, y + 2., r - 3., hex(0x095099));
    for sign in [-1., 1.] {
        panel(x + sign * 5. - 2.3, y - 8., 4.6, 16., 1.7, WHITE)
    }
    u.hit(
        Rect::new(x - r - 4., y - r - 4., 2. * r + 8., 2. * r + 8.),
        Action::Pause,
    )
}
fn dash(g: &Game, u: &mut Ui<'_>) {
    let art = u.art;
    let s = &g.s;
    let phase = string(&s["boss"]["phase"]);
    let boss = phase != "NONE";
    let trial = phase == "RINGS";
    let elapsed = g.tick() - g.entered;
    let clock_tick = n(&s["world"]["platforms"][0]["tick"]);
    let leg = level(s);
    let wing_left = n(&s["player"]["wing"]);
    let b = &s["boss"];
    let r = if boss {
        n(&b["ringsMask"])
    } else {
        n(&s["objectives"]["ringMask"])
    };
    let height = u.h;
    let big = flag(&g.book.data["bold"]);
    let action = height - 140.;
    let mut top = String::new();
    if g.notice.1 > g.tick() {
        top.push_str(g.notice.0)
    } else if flag(&g.book.data["hints"]) {
        if leg == 1 {
            let msg = if r == 0 && g.tick() < 100 && wing_left == 64 {
                "Tap the left wing"
            } else if r == 0 && g.tick() < 420 {
                "Tap both wings to climb"
            } else if r == 1 && elapsed < 580 {
                "Bonk a rival from above"
            } else if wing_left <= 9 {
                "Land to refill your wings"
            } else {
                ""
            };
            top.push_str(msg)
        } else if leg == 3 && elapsed < 115 {
            if trial {
                top.push_str("Grab 3 Sparks in 19 seconds")
            } else if phase == "DUEL" {
                top.push_str("Dodge, then strike from above")
            }
        }
    }
    if !top.is_empty() {
        let len = (top.len() as f32 * 8.6 + 54.).min(324.);
        panel(195. - len / 2., 66., len, 34., 16., gold());
        panel(196. - len / 2., 67., len - 2., 32., 16., navy());
        art.type_at(
            &art.font,
            &top,
            208.,
            83.,
            if big { 19. } else { 17. },
            WHITE,
            len - 34.,
        );
        let x = 203. - len * 0.5;
        draw_circle(x, 83., 23., gold());
        draw_circle(x, 83., 21., hex(0x8edeff));
        art.portrait(9, 0, x, 83., 54.);
    }
    if phase == "TRANSITION" {
        let y = height * 0.32;
        panel(16., y - 45., 358., 90., 23., navy().with_alpha(0.96));
        art.text(RIVALS[g.stage().min(4)], 195., y - 16., 25., gold());
        art.type_at(
            &art.body,
            string(&art.story[&format!("BOSS_{}", n(&b["milestone"]))]),
            195.,
            y + 16.,
            15.,
            WHITE,
            335.,
        );
    }
    bevel(
        Rect::new(0., 0., 390., 52.),
        0.,
        hex(0x115dae),
        hex(0x04204b),
    );
    draw_rectangle(0., 0., 390., 2., hex(0x3eabf1));
    draw_rectangle(0., 50., 390., 2., gold());
    for (x, w) in [(6., 100.), (112., 78.), (196., 78.), (280., 104.)] {
        panel(x, 6., w, 38., 8., hex(0x427fbc));
        panel(x + 1., 7., w - 2., 36., 7., hex(0x041d47));
    }
    // The score, over the rooms of the climb: flown, in flight, still ahead.
    if let Some(rd) = g.round {
        art.type_at(
            &art.font,
            &clock(rd.total + g.tick()),
            56.,
            20.,
            18.,
            gold(),
            90.,
        );
    } else {
        art.type_at(
            &art.font,
            &format!("{:05}", n(&s["sim"]["score"])),
            56.,
            20.,
            20.,
            gold(),
            90.,
        )
    }
    // A rival waits in every third room of the climb. Rush is its five rivals.
    let (rooms, room) = match g.round {
        Some(rd) => (5, rd.index),
        None => (15, leg as usize - 1),
    };
    let pitch = 86. / rooms as f32;
    for i in 0..rooms {
        let rival = g.round.is_none() && i % 3 == 2;
        let tall = if rival { 8. } else { 4. };
        panel(
            13.6 + i as f32 * pitch,
            37. - tall / 2.,
            pitch - 1.8,
            tall,
            1.2,
            if i < room {
                gold()
            } else if i == room {
                WHITE
            } else {
                hex(0x2c5590)
            },
        )
    }
    star(128., 25., 10., gold());
    let size = if big { 19. } else { 17. };
    art.text(
        &format!("{}/{}", r.count_ones(), arr(&g.c["rings"]).len()),
        161.,
        25.,
        size,
        WHITE,
    );
    if trial {
        art.text(
            &format!("{}s", ((1140 - clock_tick).max(0) + 59) / 60),
            235.,
            25.,
            20.,
            if clock_tick >= 900 {
                hex(0xff9857)
            } else {
                WHITE
            },
        );
    } else if boss {
        art.text(&format!("{}/3", n(&b["hits"])), 247., 25., size, WHITE);
        art.portrait(g.stage().min(4) + 4, 0, 214., 25., 33.);
    } else {
        let count = (n(&s["objectives"]["spawnCursor"])
            - arr(&s["objectives"]["authorizedActorIds"]).len() as i64)
            .max(0);
        draw_ellipse(213., 25., 7., 10., 0., WHITE);
        draw_circle(214., 29., 2., navy());
        draw_circle(211., 21., 1.7, hex(0x448edf));
        art.text(
            &format!("{}/{}", count, arr(&g.c["rosterList"]).len()),
            247.,
            25.,
            size,
            WHITE,
        );
    }
    // Pidgin: the lives left, over the strength left in the wings.
    art.portrait(0, 0, 300., 25., 34.);
    art.text(&n(&s["sim"]["lives"]).to_string(), 348., 19., 18., WHITE);
    panel(318., 31., 60., 9., 4., hex(0x011331));
    for i in 0..16 {
        draw_rectangle(
            320. + i as f32 * 3.5,
            33.,
            2.7,
            5.,
            if wing_left > i * 4 {
                if wing_left > 10 {
                    gold()
                } else {
                    hex(0xff7952)
                }
            } else {
                hex(0x304463)
            },
        )
    }
    bevel(
        Rect::new(0., action, 390., 140.),
        0.,
        hex(0x0c5198),
        hex(0x031d40),
    );
    for x in [14., 376.] {
        for y in [action + 17., height - 16.] {
            draw_circle(x, y + 0.8, 4.8, hex(0x01152c));
            draw_circle(x, y, 3.3, hex(0xf8bb4b));
            draw_line(x - 1.7, y + 1.8, x + 1.7, y - 1.8, 1.2, hex(0x984b0b));
        }
        for i in 0..10 {
            for j in 0..3 {
                let px = x + (j as f32 - 1.) * 4.;
                let py = action + 49. + i as f32 * 4.6;
                draw_circle(px, py + 0.9, 1.4, hex(0x1263a5));
                draw_circle(px, py, 1.45, hex(0x011631));
            }
        }
    }
    draw_rectangle(0., action, 390., 2.5, gold());
    draw_rectangle(0., action + 4., 390., 1., blue());
    for (x, side) in [(91., -1i8), (299., 1)] {
        let down = g.wings.held(side);
        let y = action + 70. + if down { 3. } else { 0. };
        let k = if down { 0.95 } else { 1. };
        for (r, col) in [
            (60., 0x01183c),
            (57., 0x2364a3),
            (55., 0x061e46),
            (52., 0xffaa1b),
            (49., 0xfff5ae),
            (47., 0x04204b),
            (43., 0x228fe8),
        ] {
            draw_circle(x, y, k * r, hex(col))
        }
        for i in 0..28 {
            let a = i as f32 * std::f32::consts::TAU / 28.;
            draw_circle(
                x + a.sin() * 50. * k,
                y + a.cos() * 50. * k,
                1.,
                hex(0xb16b11),
            );
        }
        let (light, dark) = if down {
            (0xffe988, 0xe27808)
        } else {
            (0x3ed3ff, 0x022978)
        };
        bevel(
            Rect::new(x - 42. * k, y - 42. * k, 84. * k, 84. * k),
            42. * k,
            hex(light),
            hex(dark),
        );
        bevel(
            Rect::new(x - 34. * k, y - 39. * k, 68. * k, 41. * k),
            23. * k,
            WHITE.with_alpha(0.28),
            WHITE.with_alpha(0.),
        );
        if !down {
            let a = (u.t * 2.1 + side as f32 * 1.55).cos().max(0.).powi(8);
            glint(x - 30., y - 39., 9., a * 0.95)
        }
        wing(art, x, y - 2., 45. * k, -side as f32);
    }
    pause(u, 195., action + 35., 21.);
    // Both wings together: a winged arrow, which lifts while both are held.
    let y = action + 94.
        - if g.wings.held(-1) && g.wings.held(1) {
            5.
        } else {
            0.
        };
    for side in [-1., 1.] {
        wing(art, 195. + side * 17., y + 4., 13., -side);
    }
    draw_line(195., y + 11., 195., y - 8., 5., gold());
    draw_triangle(
        vec2(183., y - 3.),
        vec2(207., y - 3.),
        vec2(195., y - 15.),
        gold(),
    );
}
fn card(_u: &Ui<'_>, y: f32, h: f32) {
    panel(16., y - h * 0.5 + 6., 358., h, 30., hex(0x02153a));
    panel(16., y - h * 0.5, 358., h, 30., gold());
    panel(18., y - h * 0.5 + 2., 354., h - 4., 28., hex(0x1667ab));
    panel(19., y - h * 0.5 + 6., 352., h - 10., 26., navy());
}
fn result(g: &Game, u: &mut Ui<'_>, win: bool) {
    let art = u.art;
    let r = g.round.unwrap();
    let next = r.index < 4 && r.all && win;
    let y = u.h / 2.;
    let cup = r.all && win && !next;
    card(u, y, 546.);
    art.text(
        if cup {
            "Winged cup!"
        } else if win {
            "Rival defeated!"
        } else {
            "Out of lives"
        },
        195.,
        y - 218.,
        31.,
        gold(),
    );
    let i = if cup { 5 } else { r.index };
    if win {
        emblem(art, i, 195., y - 110., 149.)
    } else {
        blit(
            &art.flock,
            Some(Rect::new(
                (i % 3 * 384) as f32,
                (i / 3 * 384) as f32,
                384.,
                384.,
            )),
            Rect::new(123., y - 186., 144., 144.),
            false,
            WHITE,
        )
    }
    art.text(
        if cup {
            "All five rivals"
        } else {
            RIVALS[r.index]
        },
        195.,
        y - 8.,
        24.,
        WHITE,
    );
    art.body(
        &format!(
            "Round   {}      Total   {}",
            clock(g.tick()),
            clock(r.total)
        ),
        195.,
        y + 31.,
        16.,
        blue(),
    );
    if win {
        art.body(
            &format!("Personal best   {}", clock(n(&g.book.data["records"][i]))),
            195.,
            y + 65.,
            16.,
            gold(),
        )
    }
    u.button(
        195.,
        y + 136.,
        281.,
        55.,
        if next { "Next rival" } else { "Fly again" },
        if next { Action::Next } else { Action::Retry },
        true,
    );
    u.button(
        195.,
        y + 205.,
        251.,
        45.,
        "Back to Rush",
        Action::Rush,
        false,
    )
}
fn pause_menu(g: &Game, u: &mut Ui<'_>) {
    let art = u.art;
    let y = u.h / 2.;
    draw_rectangle(0., 0., 390., u.h, hex(0x021331).with_alpha(0.68));
    card(u, y, 552.);
    art.text("Paused", 195., y - 223., 36., gold());
    speaker(u, g, 330., y - 228.);
    let lvl = level(&g.s);
    let row = if let Some(r) = g.round {
        format!(
            "Rush   •   {}   •   {}",
            r.index + 1,
            clock(r.total + g.tick())
        )
    } else {
        format!(
            "Level {} of 15   •   {} points",
            lvl,
            n(&g.s["sim"]["score"])
        )
    };
    art.body(&row, 195., y - 175., 18., WHITE);
    let hint = if g.cinema() {
        "Tap to advance or hold to skip."
    } else {
        match string(&g.s["boss"]["phase"]) {
            "RINGS" => "Find three Sparks before time runs out.",
            "DUEL" | "TRANSITION" => string(&g.c["record"]["guide"]["tip"]),
            _ if n(&g.s["objectives"]["ringMask"]).count_ones() == 6 => "Catch the remaining eggs.",
            _ => string(&g.c["record"]["guide"]["tip"]),
        }
    };
    if !g.cinema() {
        art.body(
            string(&g.c["record"]["guide"]["area"]),
            195.,
            y - 145.,
            17.,
            gold(),
        );
    }
    art.type_at(&art.body, hint, 195., y - 120., 16., blue(), 322.);
    u.button(195., y - 61., 292., 55., "Resume", Action::Resume, true);
    u.button(
        195.,
        y + 9.,
        275.,
        47.,
        "Flight Book",
        Action::Page(0, 0),
        false,
    );
    u.button(
        195.,
        y + 73.,
        275.,
        47.,
        "Manual",
        Action::Page(4, 0),
        false,
    );
    if g.round.is_some() {
        u.button(195., y + 137., 275., 47., "End Rush", Action::Rush, false)
    } else {
        u.button(
            195.,
            y + 137.,
            275.,
            47.,
            "Save & exit",
            Action::Home,
            false,
        )
    }
    art.body(
        if g.book.failed {
            "Save unavailable"
        } else if g.round.is_some() {
            "Campaign save untouched"
        } else {
            "Flight saved on this device"
        },
        195.,
        y + 220.,
        15.,
        gold(),
    )
}
pub fn draw(g: &Game, u: &mut Ui<'_>) {
    let art = u.art;
    let y = u.h / 2.;
    match g.screen {
        Screen::Title => title(g, u),
        Screen::Play if !g.cinema() => dash(g, u),
        Screen::Play | Screen::Film(_) => film(g, u),
        Screen::Pause => {
            if g.cinema() {
                backdrop(u, g.stage())
            }
            pause_menu(g, u)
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
            rush(g, u)
        }
        Screen::Theater => {
            backdrop(u, 0);
            theater(u)
        }
        Screen::Result(win) => {
            backdrop(u, g.stage());
            result(g, u, win)
        }
        Screen::Won | Screen::Out => {
            let win = g.screen == Screen::Won;
            if win {
                backdrop(u, 5)
            } else {
                draw_rectangle(0., 0., 390., u.h, navy().with_alpha(0.6))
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
                &format!("{} points", n(&g.s["sim"]["score"])),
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
