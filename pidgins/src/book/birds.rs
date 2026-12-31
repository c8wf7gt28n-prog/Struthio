//! The birds: the flock met so far, each with a word and a greeting.
use super::*;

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
pub(super) fn draw(g: &Game, u: &mut Ui<'_>, pick: usize, style: Style) {
    let feats = &g.book.feats;
    let role = pick % FLOCK.len();
    let seen = feats.knows(role);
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
        &format!("Flock   {} / 10", feats.flock()),
        195.,
        line,
        19.,
        WHITE,
    );
    for (i, r) in FLOCK.into_iter().enumerate() {
        let x = 61. + (i % 5) as f32 * 67.;
        let y = u.h - 137. + (i / 5) as f32 * 69.;
        let unlocked = feats.knows(r);
        disc(x, y + 3., 30., hex(0x001b38));
        disc(
            x,
            y,
            if role == r { 32. } else { 29. },
            if role == r { gold() } else { hex(0x397db2) },
        );
        disc(x, y, 27., if unlocked { hex(0x8cdaff) } else { navy() });
        if unlocked {
            u.art.portrait(r, 0, x, y, 58.)
        } else {
            u.art.bird(r, 195, x, y, 57., false, hex(0x27547a));
            lock(x, y, 12.);
        }
        u.hit(Rect::new(x - 32., y - 32., 64., 64.), Action::Page(2, r));
    }
}
