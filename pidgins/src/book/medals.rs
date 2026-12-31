//! The medals, earned and still to earn.
use super::*;

// Campaign medals use the flight art. Rush pins come from the original sheet.
fn medal(a: &Art, i: usize, x: f32, y: f32, size: f32, earned: bool) {
    let tint = if earned { WHITE } else { hex(0x6082a8) };
    if i >= 6 {
        emblem(a, i - 6, x, y, size, tint);
        return;
    }
    let color = [0x078cf8, 0xdf2f61, 0x8f50df, 0x069a87, 0xdd4018, 0x1460bf][i];
    let r = size / 2.;
    disc(x, y + r * 0.09, r, navy());
    disc(x, y, r, if earned { gold() } else { hex(0x6483a4) });
    disc(
        x,
        y,
        r * 0.9,
        if earned { hex(0xfff09b) } else { hex(0x86a2ba) },
    );
    disc(
        x,
        y,
        r * 0.82,
        if earned { hex(color) } else { hex(0x103e6d) },
    );
    for tick in 0..16 {
        let a = tick as f32 * std::f32::consts::TAU / 16.;
        disc(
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
                disc(x + dx * r, y + dy * r, r * 0.09, hex(0x1565c5));
            }
        }
        2 => a.text("x4", x, y, r * 0.8, WHITE),
        3 => a.portrait(4, 7, x, y, r * 1.46),
        4 => a.portrait(9, 6, x, y, r * 1.46),
        _ => a.portrait(0, 7, x, y, r * 1.46),
    }
}

pub(super) fn draw(u: &mut Ui<'_>, feats: &Feats, pick: usize, style: Style) {
    let tip = pick >= 12;
    let pick = pick % 12;
    let (chain, flock, bosses) = (feats.chain, feats.flock(), feats.bosses());
    let got = [
        feats.spark,
        feats.egg,
        chain >= 4,
        bosses > 0,
        flock == 10,
        feats.won,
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
            feats.records[i - 6] > 0
        }
    };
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
            feats.level.clamp(1, 15)
        ),
        6..=11 if earned(pick) => {
            let t = feats.records[pick - 6];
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
                disc(x, y + 41., 26., gold());
                disc(x, y + 41., 24., navy());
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
    for (x, best, name) in [
        (111., feats.score, "Best score"),
        (279., chain, "Best chain"),
    ] {
        style.note(u.art, name, vec2(x, u.h - 94.), 17., 150., light());
        u.art.type_at(
            &u.art.font,
            &best.to_string(),
            x,
            u.h - 62.,
            27.,
            gold(),
            150.,
        );
    }
}
