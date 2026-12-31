//! The route: the fifteen rooms of the climb, and what waits in each.
use super::*;

// Each destination shows a window onto the original stage painting.
pub(super) fn draw(u: &mut Ui<'_>, book: &Book, pick: usize, style: Style) {
    let done = if book.feats.won {
        15
    } else {
        book.feats.level.clamp(1, 15) - 1
    };
    let reached = done / 3;
    let checkpoint = book.flight.as_ref();
    let here = checkpoint.map_or(reached, |flight| flight.boss.cleared.len().min(5));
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
                disc(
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
    if let Some(checkpoint) = checkpoint {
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
    } else {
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
        disc(cx, top + 16., 14., navy());
        disc(
            cx,
            top + 16.,
            12.,
            if i <= reached { gold() } else { hex(0xa7cee8) },
        );
        u.art.text(&(i + 1).to_string(), cx, top + 16., 16., navy());
        if i < 5 {
            for j in 0..3 {
                let gx = x - 17. + j as f32 * 17.;
                disc(gx, end - 1., 6., navy());
                glint(
                    gx,
                    end - 1.,
                    5.5,
                    if (3 * i + j) < done {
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
    disc(65., y, 37., hex(0x175fa1));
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
