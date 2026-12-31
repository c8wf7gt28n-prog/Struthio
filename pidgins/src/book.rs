//! Flight Book and Field Manual. The selected page and item live in the UI,
//! separate from the campaign and Rush clocks.
use super::*;
use crate::game::{Action, Game};
use crate::ui::*;
use macroquad::prelude::*;

mod greetings;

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
const BIO: [(&str, &str); 10] = [
    ("Practices brave faces", "in shiny cart wheels."),
    ("Pecks twice at every crumb,", "just in case it pecks back."),
    ("Can hear a sunflower seed land", "three aisles away."),
    (
        "Wins every staring contest",
        "by blinking one eye at a time.",
    ),
    ("Wears shades so nobody can tell", "when he naps."),
    ("Combs his whiskers", "with a tiny receipt."),
    ("Holds the doors open", "for every last duckling."),
    ("Times each lap, then races", "his own echo."),
    ("Saves the softest seeds", "for the newest hatchlings."),
    (
        "Always saves a spot for Pidgin,",
        "even on the tiniest ledge.",
    ),
];
const HELLO: [(&str, &str); 10] = [
    ("You made it! I saved you", "the sunny end of my perch."),
    ("A crumb for you, one for me.", "Hang on. Yours just moved!"),
    (
        "Shhh! Hear that little rattle?",
        "Sunflower seeds. Aisle three.",
    ),
    (
        "First one to blink loses.",
        "Hey! Who turned off the lights?",
    ),
    ("I saw that flap from up here.", "Even with my shades on."),
    ("Fine day to fly, my friend.", "Mind the shopping carts!"),
    ("Come on through, little pilot.", "I'll hold the door."),
    (
        "You take the inside lane.",
        "Last one there buys the seeds!",
    ),
    (
        "You look hungry after that lap.",
        "Take a seed for the road.",
    ),
    ("Look who flew in!", "Come sit next to me."),
];
const FLOCK: [usize; 10] = [0, 9, 1, 2, 3, 4, 5, 6, 7, 8];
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
    draw_circle(x, y, r, hex(0x08224a));
    draw_circle_lines(x, y - r * 0.25, r * 0.34, r * 0.15, WHITE);
    panel(
        x - r * 0.48,
        y - r * 0.16,
        r * 0.96,
        r * 0.70,
        r * 0.15,
        WHITE,
    );
    draw_circle(x, y + r * 0.12, r * 0.12, navy());
}
fn check(x: f32, y: f32, r: f32) {
    draw_circle(x, y, r + 1.7, navy());
    draw_circle(x, y, r, hex(0x66ffce));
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
        draw_circle(a.x, a.y, 1.5, ink);
        draw_circle(b.x, b.y, 1.5, ink);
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
    let data = &g.book.data;
    let style = Style {
        bold: flag(&data["bold"]),
        time: flag(&data["motion"]).then_some(u.t),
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
        0 => route(u, data, pick.min(5), style),
        1 => medals(u, data, pick, style),
        2 => gallery(g, u, pick, style),
        3 => options(u, data, g.book.failed, style),
        _ => manual_page(u, pick, style),
    }
}

// Each destination shows a window onto the original stage painting.
fn route(u: &mut Ui<'_>, data: &V, pick: usize, style: Style) {
    let done = if flag(&data["won"]) {
        15
    } else {
        n(&data["level"]).clamp(1, 15) - 1
    };
    let reached = (done / 3) as usize;
    let checkpoint = &data["campaign"];
    let here = checkpoint["boss"]["cleared"]
        .as_array()
        .map_or(reached, |stages| stages.len().min(5));
    let extra = (u.h - 700.).max(0.);
    let height = 102. + extra * 0.16;
    let step = (u.h - 289. - height) / 5.;
    let pos = |i: usize| {
        vec2(
            if i.is_multiple_of(2) { 103. } else { 287. },
            150. + height / 2. + i as f32 * step,
        )
    };
    for i in 1..6 {
        let p = pos(i - 1);
        let q = pos(i);
        let side = (q.x - p.x).signum();
        let start = p + vec2(side * 55., -14.);
        let end = q + vec2(-side * 55., -14.);
        for j in 0..=16 {
            let k = j as f32 / 16.;
            let dot = vec2(
                start.x + (end.x - start.x) * k,
                start.y + (end.y - start.y) * (0.5 - 0.5 * (k * std::f32::consts::PI).cos()),
            );
            if i <= reached || j % 2 == 0 {
                draw_circle(
                    dot.x,
                    dot.y,
                    if i <= reached { 4. } else { 2.5 },
                    if i <= reached { gold() } else { hex(0x588dbb) },
                );
            }
        }
    }
    u.art.text(&format!("{done} / 15"), 288., 164., 26., gold());
    style.note(
        u.art,
        "levels cleared",
        vec2(288., 186.),
        15.,
        146.,
        light(),
    );
    for i in 0..15 {
        let x = 216. + i as f32 * 9. + (i / 3) as f32 * 2.;
        panel(
            x,
            199.,
            7.,
            6.,
            2.,
            if i < done { gold() } else { hex(0x32618a) },
        );
    }
    if checkpoint.is_null() {
        style.note(
            u.art,
            "Tap a stop",
            vec2(103., u.h - 166.),
            17.,
            144.,
            WHITE,
        );
        style.note(
            u.art,
            "to see its boss",
            vec2(103., u.h - 146.),
            15.,
            144.,
            light(),
        );
    } else {
        style.note(
            u.art,
            "Saved flight",
            vec2(103., u.h - 170.),
            15.,
            144.,
            light(),
        );
        u.art.text(
            &format!("Level {}", crate::game::level(checkpoint)),
            103.,
            u.h - 148.,
            18.,
            gold(),
        );
    }
    for (i, area) in AREA.iter().enumerate() {
        let center = pos(i);
        let x = center.x;
        let top = center.y - height / 2.;
        let selected = i == pick;
        let accent = if selected { gold() } else { hex(0x71bbf3) };
        panel(x - 77., top + 4., 154., height, 13., hex(0x021431));
        panel(x - 77., top, 154., height, 13., accent);
        panel(x - 75., top + 2., 150., height - 4., 11., navy());
        let painting = &u.art.map[i];
        let h = height - 38.;
        let sy = [0.67, 0.53, 0.77, 0.56, 0.60, 0.79][i];
        let src_h = h * painting.width() / 140.;
        let src = Rect::new(
            0.,
            (painting.height() - src_h) * sy,
            painting.width(),
            src_h,
        );
        crate::art::blit(
            painting,
            Some(src),
            Rect::new(x - 70., top + 7., 140., h),
            false,
            if i <= reached { WHITE } else { hex(0x92aeca) },
        );
        if i == here {
            u.art.bird(
                0,
                195,
                x,
                top + 7. + h / 2. + style.wave(0.) * 2.,
                h + 6.,
                false,
                WHITE,
            );
        }
        if i > reached {
            lock(x + 59., top + 17., 13.);
        } else if i < reached || done == 15 {
            check(x + 59., top + 17., 11.);
        }
        let end = top + height;
        panel(
            x - 75.,
            end - 32.,
            150.,
            31.,
            10.,
            if selected { gold() } else { hex(0x0e4f90) },
        );
        u.art.type_at(
            &u.art.font,
            area,
            x,
            end - 17.,
            if style.bold { 19. } else { 17. },
            if selected { navy() } else { WHITE },
            140.,
        );
        let cx = x - 61.;
        draw_circle(cx, top + 16., 14., navy());
        draw_circle(
            cx,
            top + 16.,
            12.,
            if i <= reached { gold() } else { hex(0xa7cee8) },
        );
        u.art.text(&(i + 1).to_string(), cx, top + 16., 16., navy());
        if i < 5 {
            for j in 0..3 {
                let gx = x - 17. + j as f32 * 17.;
                draw_circle(gx, end - 1., 6., navy());
                glint(
                    gx,
                    end - 1.,
                    5.5,
                    if (3 * i + j) < done as usize {
                        gold()
                    } else {
                        hex(0x6f96bf)
                    },
                );
            }
        }
        u.hit(
            Rect::new(x - 78., top, 156., height + 4.),
            Action::Page(0, i),
        );
    }
    let y = u.h - 78.;
    let dossier = Rect::new(19., y - 48., 352., 98.);
    panel(19., y - 48., 352., 98., 17., hex(0x2073b5));
    panel(21., y - 46., 348., 94., 15., hex(0x0b417c));
    let tag = if pick == 5 {
        "FINALE".into()
    } else {
        format!("Levels {}–{}", pick * 3 + 1, pick * 3 + 3)
    };
    let status = if pick < reached || done == 15 {
        "Cleared"
    } else if pick > reached {
        "Locked"
    } else {
        "Open"
    };
    let role = 4 + pick;
    draw_circle(65., y, 37., hex(0x175fa1));
    u.art.portrait(role, 7, 65., y, 84.);
    style.note(
        u.art,
        &format!("{tag}  •  {status}"),
        vec2(220., y - 27.),
        15.,
        224.,
        gold(),
    );
    let name = if pick == 5 {
        "The whole flock"
    } else {
        NAMES[pick + 4]
    };
    u.art
        .type_at(&u.art.font, name, 220., y - 3., 23., WHITE, 226.);
    let hint = if pick > reached {
        format!("Opens after level {}.", pick * 3)
    } else if pick == 5 {
        "The flock has its feast!".into()
    } else {
        BOSS_TIPS[pick].into()
    };
    style.note(u.art, &hint, vec2(220., y + 24.), 16., 226., light());
    chevron(350., y, 7., gold());
    u.hit(dossier, Action::Page(2, role));
}

fn browse(u: &mut Ui<'_>, page: usize, previous: usize, next: usize, y: f32) {
    for (x, sign, target) in [(50., -1., previous), (340., 1., next)] {
        draw_circle(x, y + 2., 22., hex(0x031b40));
        draw_circle(x, y, 22., hex(0x4da9e1));
        draw_circle(x, y, 20.5, hex(0x105694));
        chevron(x, y, sign * 8., WHITE);
        u.hit(
            Rect::new(x - 26., y - 29., 52., 58.),
            Action::Page(page, target),
        );
    }
}

fn bird_clue(role: usize, tip: bool) -> (&'static str, &'static str) {
    match (role, tip) {
        (1, false) => ("Find Bounder on level 1.", "Fly through the second Spark."),
        (2, false) => (
            "Hunter joins the chase on level 4.",
            "Keep collecting Sparks in the lot.",
        ),
        (3, false) => (
            "Look for Shadow at the entrance.",
            "Keep climbing on level 7.",
        ),
        (1, true) => (
            "Keep an eye on the shimmer.",
            "It marks a rival about to appear.",
        ),
        (2, true) => ("Clear the first few rivals", "to make room for Hunter."),
        (3, true) => (
            "Shadow arrives late in the climb.",
            "Catch eggs to keep rivals away.",
        ),
        (4..=8, true) => (BOSS_TIPS[role - 4], "Land three hits to win the duel."),
        (4..=8, false) => (
            [
                "Beat the boss on level 3",
                "Beat the boss on level 6",
                "Beat the boss on level 9",
                "Beat the boss on level 12",
                "Beat the boss on level 15",
            ][role - 4],
            "or win this duel in Rival Rush.",
        ),
        _ => ("Start a new flight to meet", "Pidgin and Messenger."),
    }
}

// A vector heart stays sharp at every display scale and needs no symbol font.
fn heart(center: Vec2, size: f32, h: greetings::Heart) {
    let center = center + vec2(0., h.dy * size);
    let r = size * h.scale * 0.5;
    let contour = |i: usize| {
        let t = i as f32 * std::f32::consts::TAU / 48.;
        let (s, c) = t.sin_cos();
        let height = 13. * c - 5. * (2. * t).cos() - 2. * (3. * t).cos() - (4. * t).cos();
        vec2(s * s * s, -(height + 2.5) / 16.)
    };
    for (dy, scale, color) in [
        (0.14, 1.08, hex(0x91183a)),
        (0., 1.1, WHITE),
        (0., 0.96, hex(0xff4262)),
    ] {
        let origin = center + vec2(0., dy * r);
        let edge = |i| origin + contour(i) * (r * scale);
        let mut previous = edge(0);
        for i in 1..=48 {
            let next = edge(i);
            draw_triangle(origin, previous, next, color.with_alpha(h.opacity));
            previous = next;
        }
    }
    draw_ellipse(
        center.x - r * 0.48,
        center.y - r * 0.52,
        0.20 * r,
        0.09 * r,
        -0.6,
        WHITE.with_alpha(0.86 * h.opacity),
    );
}

// The second set of picks opens a greeting or an extra clue without adding a
// new screen, changing the pause state or touching the saved collection.
fn gallery(g: &Game, u: &mut Ui<'_>, pick: usize, style: Style) {
    let known = n(&g.book.data["birds"]) as usize;
    let role = pick % FLOCK.len();
    let seen = known & (1 << role) != 0;
    let started = if seen { g.bird_started } else { None };
    let detail = if seen {
        started.is_some()
    } else {
        pick >= FLOCK.len()
    };
    let toggle = if detail { role } else { role + FLOCK.len() };
    let extra = (u.h - 700.).max(0.);
    let size = 171. + extra * 0.48;
    let cy = 206. + size / 2. + extra * 0.31;
    let frame = greetings::frame(
        role,
        u.t,
        g.bird_selected,
        started,
        seen && style.time.is_some(),
    );
    let part = match role {
        0 => "Your pilot",
        1..=3 => "Climb rival",
        6 => "Entrance",
        9 => "Best friend",
        _ => AREA[role - 4],
    };
    style.note(u.art, part, vec2(195., 159.), 16., 310., gold());
    u.art
        .type_at(&u.art.font, NAMES[role], 195., 188., 30., WHITE, 334.);
    burst(195., cy, size * 0.54, style);
    draw_ellipse(195., cy + size * 0.38, size * 0.47, 13., 0., hex(0x0b5696));
    draw_ellipse(195., cy + size * 0.38 - 4., size * 0.47, 11., 0., gold());
    // The pedestal stays still. The soft footprint fades with the height of
    // the jump, including both landings in Messenger's greeting.
    for ring in 1..=6 {
        let spread = ring as f32 / 6.;
        draw_ellipse(
            195.,
            cy + size * 0.38 - 6.,
            size * 0.29 * spread,
            6. * spread,
            0.,
            hex(0x602813).with_alpha(0.16 * frame.contact),
        );
    }
    if seen {
        u.art
            .portrait(role, frame.row, 195., cy - frame.lift * size, size);
        if let Some(h) = frame.heart {
            heart(vec2(281., cy - size * 0.24), 38., h);
        }
    } else {
        u.art.bird(role, 195, 195., cy, size, false, hex(0x3774ac));
        lock(195., cy, 24.);
    }
    let (first, second) = match (seen, detail) {
        (true, true) => HELLO[role],
        (true, false) => BIO[role],
        (false, tip) => bird_clue(role, tip),
    };
    let line = u.h - 193.;
    let y = line - 74.;
    let bubble = if detail && seen {
        hex(0xfff4ce)
    } else {
        hex(0x104779)
    };
    let ink = if detail && seen { navy() } else { WHITE };
    draw_triangle(
        vec2(180., y - 42.),
        vec2(195., y - 59.),
        vec2(209., y - 42.),
        bubble,
    );
    panel(23., y - 44., 344., 86., 17., bubble);
    style.note(u.art, first, vec2(195., y - 20.), 18., 321., ink);
    style.note(u.art, second, vec2(195., y + 3.), 18., 321., ink);
    let label = match (seen, detail) {
        (true, false) => "Say hello",
        (true, true) => "Back to bio",
        (false, false) => "Get a tip",
        (false, true) => "How to meet",
    };
    // As in 4.0, another portrait tap restarts the greeting immediately.
    // The explicit button above the flock can close the speech bubble.
    let tap = if seen { role + FLOCK.len() } else { toggle };
    u.hit(Rect::new(23., 139., 344., y - 80.), Action::Page(2, tap));
    u.button(
        195.,
        y + 39.,
        164.,
        36.,
        label,
        Action::Page(2, toggle),
        true,
    );
    let slot = FLOCK.iter().position(|&r| r == role).unwrap();
    browse(u, 2, FLOCK[(slot + 9) % 10], FLOCK[(slot + 1) % 10], cy);
    draw_line(31., line, 112., line, 1.5, hex(0x3573ab));
    draw_line(278., line, 359., line, 1.5, hex(0x3573ab));
    u.art.text(
        &format!("Flock   {} / 10", (known & 1023).count_ones()),
        195.,
        line,
        19.,
        WHITE,
    );
    for (i, r) in FLOCK.into_iter().enumerate() {
        let x = 61. + (i % 5) as f32 * 67.;
        let y = u.h - 137. + (i / 5) as f32 * 69.;
        let unlocked = known & (1 << r) != 0;
        draw_circle(x, y + 3., 30., hex(0x001b38));
        draw_circle(
            x,
            y,
            if role == r { 32. } else { 29. },
            if role == r { gold() } else { hex(0x397db2) },
        );
        draw_circle(x, y, 27., if unlocked { hex(0x8cdaff) } else { navy() });
        if unlocked {
            u.art.portrait(r, 0, x, y, 58.)
        } else {
            u.art.bird(r, 195, x, y, 57., false, hex(0x27547a));
            lock(x, y, 12.);
        }
        u.hit(Rect::new(x - 32., y - 32., 64., 64.), Action::Page(2, r));
    }
}

// Campaign medals use the flight art. Rush pins come from the original sheet.
fn medal(a: &Art, i: usize, x: f32, y: f32, size: f32, earned: bool) {
    let tint = if earned { WHITE } else { hex(0x6082a8) };
    if i >= 6 {
        emblem(a, i - 6, x, y, size, tint);
        return;
    }
    let color = [0x078cf8, 0xdf2f61, 0x8f50df, 0x069a87, 0xdd4018, 0x1460bf][i];
    let r = size / 2.;
    draw_circle(x, y + r * 0.09, r, navy());
    draw_circle(x, y, r, if earned { gold() } else { hex(0x6483a4) });
    draw_circle(
        x,
        y,
        r * 0.9,
        if earned { hex(0xfff09b) } else { hex(0x86a2ba) },
    );
    draw_circle(
        x,
        y,
        r * 0.82,
        if earned { hex(color) } else { hex(0x103e6d) },
    );
    for tick in 0..16 {
        let a = tick as f32 * std::f32::consts::TAU / 16.;
        draw_circle(
            x + r * 0.86 * a.cos(),
            y + r * 0.86 * a.sin(),
            r * 0.028,
            if earned { hex(0xbe7609) } else { hex(0x426585) },
        );
    }
    match i {
        0 => glint(x, y, r * 0.7, if earned { gold() } else { light() }),
        1 => {
            draw_ellipse(x, y, r * 0.41, r * 0.55, 0., WHITE);
            for (dx, dy) in [(0.12, -0.10), (-0.13, 0.22), (-0.07, -0.29), (0.17, 0.25)] {
                draw_circle(x + dx * r, y + dy * r, r * 0.09, hex(0x1565c5));
            }
        }
        2 => a.text("x4", x, y, r * 0.8, WHITE),
        3 => a.portrait(4, 7, x, y, r * 1.46),
        4 => a.portrait(9, 6, x, y, r * 1.46),
        _ => a.portrait(0, 7, x, y, r * 1.46),
    }
}
fn medals(u: &mut Ui<'_>, d: &V, pick: usize, style: Style) {
    let tip = pick >= 12;
    let pick = pick % 12;
    let birds = n(&d["birds"]);
    let got = [
        flag(&d["spark"]),
        flag(&d["egg"]),
        n(&d["chain"]) >= 4,
        birds & 496 != 0,
        birds & 1023 == 1023,
        flag(&d["won"]),
    ];
    let names = [
        "First Spark",
        "Egg snatcher",
        "On a roll",
        "Top bird",
        "All together",
        "Seed seeker",
        "Sky shades",
        "Golden cart",
        "Door key",
        "Blazing band",
        "Seed crown",
        "Winged cup",
    ];
    let earned = |i: usize| {
        if i < 6 {
            got[i]
        } else {
            n(&d["records"][i - 6]) > 0
        }
    };
    let chain = n(&d["chain"]);
    let flock = (birds & 1023).count_ones();
    let bosses = (birds & 496).count_ones();
    let progress = match pick {
        0 if earned(0) => "You caught your first gold Spark!".into(),
        0 => "Fly through a gold Spark.".into(),
        1 if earned(1) => "You caught an egg before it landed!".into(),
        1 => "Catch a spotted egg in the air.".into(),
        2 if earned(2) => format!("Your longest chain is {chain}."),
        2 => format!("Chain four moves • Best {chain} / 4"),
        3 if earned(3) => format!("Bosses beaten  {bosses} / 5"),
        3 => "Win a duel against any boss.".into(),
        4 if earned(4) => "All ten birds are in your flock!".into(),
        4 => format!("Meet every bird • Found {flock} / 10"),
        5 if earned(5) => "You brought the flock to the feast!".into(),
        5 => format!(
            "Reach the seed pallet • Level {} / 15",
            n(&d["level"]).clamp(1, 15)
        ),
        6..=11 if earned(pick) => {
            let t = n(&d["records"][pick - 6]);
            format!(
                "Best time  {}:{:02}.{:02}",
                t / 3600,
                t / 60 % 60,
                t % 60 * 100 / 60
            )
        }
        11 => "Win all five duels in a single Rush.".into(),
        _ => format!(
            "Rush • Beat the {}.",
            NAMES[pick - 2].trim_start_matches("The ")
        ),
    };
    let advice = match pick {
        0 => "Aim your feet at the glowing center.",
        1 => "Dive right after you bonk a rival.",
        2 => "Leave under two seconds between moves.",
        3 => "Flap both wings to strike from below.",
        4 => "Tap a locked bird to learn where to look.",
        5 => "Clear two climbs and a duel in each area.",
        6..=10 => BOSS_TIPS[pick - 6],
        _ => "Start all five rounds together in Rush.",
    };
    let extra = (u.h - 700.).max(0.);
    let y = 220. + extra * 0.54;
    let size = 115. + extra * 0.40;
    burst(195., y, size * 0.67, style);
    let offset = style.wave(0.) * 2.;
    medal(u.art, pick, 195., y + offset, size, true);
    let marker = 0.34 * size;
    if earned(pick) {
        check(195. + marker, y + marker + offset, 15.);
    } else {
        lock(195. + marker, y + marker + offset, 16.);
    }
    let baseline = y + size * 0.5 + 23.;
    u.art.text(names[pick], 195., baseline, 25., WHITE);
    style.note(
        u.art,
        if tip { advice } else { &progress },
        vec2(195., baseline + 26.),
        17.,
        333.,
        light(),
    );
    let (state, fill) = match (earned(pick), tip) {
        (true, false) => ("Earned   •   Get a tip", hex(0x77fbd5)),
        (false, false) => ("Locked   •   Get a tip", gold()),
        (_, true) => ("Back to details", light()),
    };
    panel(99., baseline + 42., 192., 31., 15., hex(0x001633));
    panel(99., baseline + 39., 192., 31., 15., fill);
    u.art.type_at(
        &u.art.font,
        state,
        195.,
        baseline + 54.,
        if style.bold { 18. } else { 17. },
        navy(),
        176.,
    );
    u.hit(
        Rect::new(80., 151., 230., baseline - 75.),
        Action::Page(1, if tip { pick } else { pick + 12 }),
    );
    browse(u, 1, (pick + 11) % 12, (pick + 1) % 12, y);
    for row in 0..2 {
        let y = u.h - 305. + row as f32 * 93.;
        let count = (row * 6..row * 6 + 6).filter(|&i| earned(i)).count();
        let title = if row == 0 {
            "Flight medals"
        } else {
            "Rival Rush pins"
        };
        draw_line(31., y, 80., y, 1.5, hex(0x3479ad));
        draw_line(310., y, 359., y, 1.5, hex(0x3479ad));
        u.art.type_at(
            &u.art.font,
            &format!("{title}    {count} / 6"),
            195.,
            y,
            20.,
            WHITE,
            218.,
        );
        for col in 0..6 {
            let i = row * 6 + col;
            let x = 55. + col as f32 * 56.;
            if i == pick {
                draw_circle(x, y + 41., 26., gold());
                draw_circle(x, y + 41., 24., navy());
            }
            medal(u.art, i, x, y + 41., 42., earned(i));
            if earned(i) {
                check(x + 14., y + 55., 7.);
            }
            u.hit(Rect::new(x - 27., y + 16., 54., 54.), Action::Page(1, i));
        }
    }
    panel(24., u.h - 121., 342., 90., 18., hex(0x104984));
    draw_line(195., u.h - 108., 195., u.h - 46., 1., hex(0x4c80b1));
    for (x, k, name) in [(111., "score", "Best score"), (279., "chain", "Best chain")] {
        style.note(u.art, name, vec2(x, u.h - 94.), 17., 150., light());
        u.art.type_at(
            &u.art.font,
            &n(&d[k]).to_string(),
            x,
            u.h - 62.,
            27.,
            gold(),
            150.,
        );
    }
}
const OPTIONS: &[(&str, &str, &str)] = &[
    ("sound", "Game sound", "Music and effects"),
    ("hints", "Flying tips", "Help on your first trip"),
    ("motion", "Motion", "Camera and bird motion"),
    ("bold", "Clear lettering", "Larger, bolder captions"),
    #[cfg(any(target_os = "android", target_os = "ios"))]
    ("buzz", "Vibration", "Taps and impacts"),
];

fn setting_icon(a: &Art, key: &str, x: f32, y: f32, on: bool) {
    let ink = if on { gold() } else { light() };
    draw_circle(x, y, 21., navy());
    match key {
        "sound" => {
            panel(x - 11., y - 4., 7., 8., 2., ink);
            draw_triangle(
                vec2(x - 10., y),
                vec2(x + 1., y - 10.),
                vec2(x + 1., y + 10.),
                ink,
            );
            for r in [5., 10.] {
                let mut prior = vec2(
                    x + 2. + r * std::f32::consts::FRAC_1_SQRT_2,
                    y - r * std::f32::consts::FRAC_1_SQRT_2,
                );
                for i in 1..=12 {
                    let angle = std::f32::consts::FRAC_PI_2 * (i as f32 / 12. - 0.5);
                    let next = vec2(x + 2. + r * angle.cos(), y + r * angle.sin());
                    draw_line(prior.x, prior.y, next.x, next.y, 2., ink);
                    prior = next;
                }
            }
        }
        "hints" => {
            draw_circle(x, y - 4., 8., ink);
            panel(x - 4., y - 1., 8., 8., 2., ink);
            panel(x - 3., y + 9., 6., 3., 1.5, ink);
            glint(x, y - 4., 5., navy());
        }
        "motion" => crate::art::blit(
            &a.wing,
            None,
            Rect::new(x - 16., y - 16., 32., 32.),
            false,
            ink,
        ),
        "bold" => a.text("Aa", x, y, 20., ink),
        _ => {
            panel(x - 7., y - 11., 14., 22., 3., ink);
            panel(x - 5., y - 8., 10., 13., 1., navy());
            for side in [-1., 1.] {
                chevron(x + side * 11., y, side * 4., ink);
            }
        }
    }
}
fn options(u: &mut Ui<'_>, d: &V, failed: bool, style: Style) {
    let top = 243. + (u.h - 700.) * 0.27;
    let step = (u.h - top - 80.) / OPTIONS.len() as f32;
    let mid = (top + 137.) / 2.;
    u.art
        .portrait(9, 6, 76., mid + style.wave(0.) * 2., (top - 145.).min(121.));
    u.art
        .type_at(&u.art.font, "Flight settings", 233., mid, 28., WHITE, 232.);
    for (i, &(key, label, copy)) in OPTIONS.iter().enumerate() {
        let y = top + step * (i as f32 + 0.5);
        let on = flag(&d[key]);
        let bg = Rect::new(22., y - step / 2. + 4., 346., step - 8.);
        panel(
            bg.x,
            bg.y,
            bg.w,
            bg.h,
            17.,
            if on { hex(0x2874b4) } else { hex(0x194770) },
        );
        panel(
            bg.x + 1.5,
            bg.y + 1.5,
            bg.w - 3.,
            bg.h - 3.,
            16.,
            if on { hex(0x10477e) } else { hex(0x0c325f) },
        );
        setting_icon(u.art, key, 56., y, on);
        let center = 176.;
        u.art.type_at(
            &u.art.font,
            label,
            center,
            y - 12.,
            if style.bold { 22. } else { 21. },
            WHITE,
            179.,
        );
        style.note(u.art, copy, vec2(center, y + 13.), 15., 184., light());
        panel(
            280.,
            y - 18.,
            72.,
            36.,
            18.,
            if on { gold() } else { hex(0x5684ad) },
        );
        panel(
            282.,
            y - 16.,
            68.,
            32.,
            16.,
            if on { gold() } else { navy() },
        );
        let knob = if on { 338. } else { 298. };
        draw_circle(knob, y + 1., 13., if on { navy() } else { hex(0x91c7e8) });
        draw_circle(knob - 3., y - 4., 4., WHITE.with_alpha(0.21));
        u.art.text(
            if on { "On" } else { "Off" },
            if on { 303. } else { 331. },
            y,
            16.,
            if on { navy() } else { WHITE },
        );
        u.hit(bg, Action::Toggle(key));
    }
    if failed {
        style.note(
            u.art,
            "Could not save. Check free space.",
            vec2(195., u.h - 50.),
            16.,
            320.,
            gold(),
        );
    } else {
        check(95., u.h - 50., 9.);
        style.note(
            u.art,
            "Saved on this device",
            vec2(210., u.h - 50.),
            16.,
            194.,
            light(),
        );
    }
}

fn manual_page(u: &mut Ui<'_>, selection: usize, style: Style) {
    let pick = selection % 4;
    let flipped = selection / 4;
    let extra = (u.h - 700.).max(0.);
    let mid = 211. + 0.17 * extra;
    let hero = 107. + extra * 0.24;
    let title = [
        "Your first flight",
        "Bonk, catch, climb",
        "Beat the clock",
        "Beyond the climb",
    ][pick];
    match pick {
        0 => {
            for i in 0..3 {
                let x = 90. + i as f32 * 105.;
                let sign = i as f32 - 1.;
                let y = mid + sign.abs() * 15. + style.wave(sign * 1.25) * 3.;
                u.art.portrait(0, [1, 7, 2][i], x, y, hero * 0.74);
                let p = vec2(x + sign * 22., y - hero * 0.31);
                let d = vec2(sign, -1.).normalize();
                let tip = p + d * 23.;
                let n = vec2(-d.y, d.x) * 8.;
                draw_line(p.x, p.y, tip.x, tip.y, 5., gold());
                draw_triangle(tip + d * 8., tip - n - d * 5., tip + n - d * 5., gold());
            }
        }
        1 => {
            u.art.portrait(1, 7, 104., mid, hero);
            glint(195., mid, 31. + style.wave(0.) * 4., gold());
            u.art.portrait(2, 8, 286., mid, hero);
        }
        2 => {
            for i in 0..5 {
                u.art.portrait(
                    4 + i,
                    7,
                    60. + i as f32 * 67.5,
                    mid + (i as f32 - 2.).abs() * 10. + style.wave(i as f32) * 3.,
                    hero.min(96.),
                );
            }
        }
        _ => {
            emblem(u.art, 5, 195., mid + style.wave(0.) * 3., hero, WHITE);
            u.art.portrait(0, 7, 79., mid + 8., hero * 0.84);
            u.art.portrait(9, 6, 311., mid + 8., hero * 0.84);
        }
    }
    let top = 310. + extra * 0.33;
    u.art.text(title, 195., top - 26., 29., gold());
    let cards = [
        [
            (
                "Left, right or both",
                "Tap a wing to flap that way.",
                "Tap both together to fly straight up.",
            ),
            (
                "Turn or dive",
                "Hold to steer. Release and tap the",
                "other wing to turn. Slide down to dart.",
            ),
            (
                "Refill your wings",
                "Fly up through a perch and land on top.",
                "In a boss room, go around solid shelves.",
            ),
        ],
        [
            (
                "Follow the gold",
                "Fly through six Sparks per climb.",
                "A dim Spark waits for a rival to clear.",
            ),
            (
                "Bonk a rival",
                "Drop onto a rival from above or tap",
                "both wings to strike straight up.",
            ),
            (
                "Catch the spotted egg",
                "Grab it in the air or on a perch.",
                "If it hatches, the rival returns.",
            ),
        ],
        [
            (
                "Three Sparks in 19 seconds",
                "Take them in any order. If time runs",
                "out, try again without losing a life.",
            ),
            (
                "Watch the dash",
                "Dodge the charge, then strike as the",
                "boss slows down. Land three hits to win.",
            ),
            (
                "Head for the seed pallet",
                "Each area has two climbs and a boss.",
                "Cross all five areas to feed the flock.",
            ),
        ],
        [
            (
                "Checkpoints",
                "Pause between the wings. Continue",
                "from the title screen to return later.",
            ),
            (
                "Rival Rush",
                "Practice one duel or race all five.",
                "Each round starts with three lives.",
            ),
            (
                "Cinema",
                "Tap to reveal a line or advance.",
                "Hold the screen to skip the story.",
            ),
        ],
    ][pick];
    let tips = [
        [
            (
                "Fly with one thumb",
                "Tap the up arrow under Pause",
                "for a straight flap.",
            ),
            (
                "Dart down",
                "Keep a thumb on one wing, then",
                "slide it down for a quick dive.",
            ),
            (
                "Plan the next landing",
                "Rest on a perch before a long climb.",
                "Start again with full wings.",
            ),
        ],
        [
            (
                "Make a chain",
                "Bonk, grab eggs or catch Sparks",
                "less than two seconds apart.",
            ),
            (
                "Strike from below",
                "Flap both wings as you move up",
                "to knock a rival out of the air.",
            ),
            (
                "Egg snatcher medal",
                "Catch the egg before it lands",
                "to earn a medal in the Flight Book.",
            ),
        ],
        [
            (
                "Plan your route",
                "Try the lower Spark first, then",
                "use the sides to reach the top two.",
            ),
            (
                "Leave room to dodge",
                "Let the boss come to you.",
                "Move aside just before the dash.",
            ),
            (
                "Track your progress",
                "Open the map in the Flight Book.",
                "Each gold star marks a level cleared.",
            ),
        ],
        [
            (
                "Protect your progress",
                "Use Continue to keep your flight.",
                "Starting over keeps your medals.",
            ),
            (
                "Winged cup",
                "Win five rounds in one Rival Rush.",
                "Your best time goes in the Book.",
            ),
            (
                "Replay a story",
                "Choose Cinema on the title screen.",
                "Replays leave your flight untouched.",
            ),
        ],
    ][pick];
    let step = (u.h - top - 29.) / 3.;
    for (i, (heading, first, second)) in cards.into_iter().enumerate() {
        let y = top + (i as f32 + 0.5) * step;
        let showing_tip = flipped == i + 1;
        let (heading, first, second) = if showing_tip {
            tips[i]
        } else {
            (heading, first, second)
        };
        let card = Rect::new(21., y - step * 0.5 + 4., 348., step - 8.);
        let rim = if showing_tip { gold() } else { hex(0x2571ab) };
        panel(card.x, card.y, card.w, card.h, 17., rim);
        panel(
            card.x + 1.5,
            card.y + 1.5,
            card.w - 3.,
            card.h - 3.,
            16.,
            if showing_tip {
                hex(0x194e86)
            } else {
                hex(0x0c3b70)
            },
        );
        draw_circle(46., y - 27., 13., gold());
        u.art.text(&(i + 1).to_string(), 46., y - 27., 16., navy());
        u.art.type_at(
            &u.art.font,
            heading,
            191.,
            y - 27.,
            if style.bold { 22. } else { 20. },
            if showing_tip { gold() } else { WHITE },
            249.,
        );
        draw_circle(342., y - 27., 14., navy());
        if showing_tip {
            chevron(342., y - 27., -5., gold());
        } else {
            u.art.text("?", 342., y - 27., 18., light());
        }
        style.note(u.art, first, vec2(195., y + 3.), 17., 321., light());
        style.note(u.art, second, vec2(195., y + 26.), 17., 321., light());
        u.hit(
            card,
            Action::Page(
                4,
                if showing_tip {
                    pick
                } else {
                    pick + 4 * (i + 1)
                },
            ),
        );
    }
}
