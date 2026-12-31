//! The Cinema: the six films on their shelf, and a film as it plays.
use super::*;

/// A shot's wipe, drawn over its picture: what the wipe still covers.
fn reveal(rect: Rect, wipe: Option<(Wipe, f32)>, accent: Color) {
    let Some((wipe, q)) = wipe else {
        return;
    };
    let ink = hex(0x041631);
    match wipe {
        Wipe::PanelCollide => {
            let w = rect.w * 0.5 * q;
            for x in [rect.x, rect.right() - w] {
                draw_rectangle(x, rect.y, w, rect.h, ink);
            }
        }
        Wipe::BlueKnife => {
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
        Wipe::Receipt => {
            let y = rect.bottom() - rect.h * q;
            draw_rectangle(rect.x, y, rect.w, rect.h * q, ink);
            draw_line(rect.x, y, rect.right(), y, 2., accent.with_alpha(q.sqrt()));
        }
        Wipe::Cut => {}
    }
}
pub(super) fn theater(u: &mut Ui<'_>) {
    header(u, "Cinema");
    let art = u.art;
    let step = (u.h - 189.) / 6.;
    for (i, film) in art.story.films().iter().enumerate() {
        let y = 75. + step * (i as f32 + 0.5);
        let card = &film.card;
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
            art.panels.cover(i),
            None,
            Rect::new(25., y - 30., 105., 60.),
            false,
            WHITE,
        );
        art.type_at(&art.font, &card.title, 248., y - 9., 17., WHITE, 213.);
        art.type_at(
            &art.body,
            if i == 0 { "Prologue" } else { &card.boss },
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
pub(super) fn film(g: &Game, u: &mut Ui<'_>) {
    let art = u.art;
    let showing = &g.state.cinema;
    let film = art.story.film(&showing.film_id);
    let index = showing.shot_index as usize;
    let tick = showing.shot_tick;
    let shot = &film.shots[index];
    let count = film.shots.len();
    let still = !g.book.settings.motion;
    let (pose, src) = shot.view(tick, still);
    let film_texture = art.panels.frame(pose);
    let card = &film.card;
    let accent = hex(card.accent);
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
    reveal(dst, shot.wipe(tick, still), accent);
    let head = (top * 0.59).max(78.);
    art.body(
        &format!(
            "{}   /   {}",
            if showing.film_id == FILMS[0] {
                "PROLOGUE"
            } else {
                &card.numeral
            },
            card.route
        ),
        195.,
        head - 17.,
        13.,
        accent,
    );
    art.text(&card.title, 195., head + 17., 33., WHITE);
    let speaker = shot.voice().speaker();
    let line = shot.line();
    let y = (end + u.h - 102.) * 0.5;
    let premium = g.book.settings.bold;
    if let Some((name, role)) = speaker {
        disc(195., y - 26., 28., accent);
        disc(195., y - 26., 26., navy());
        art.portrait(role, shot.face(tick, still), 195., y - 26., 60.);
        art.body(name, 195., y + 17., 14., accent)
    }
    if !line.is_empty() {
        let y = if speaker.is_none() { y } else { y + 46. };
        let k = shot.spoken(tick, still);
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
        if i <= index {
            let f = if i < index { 1. } else { shot.progress(tick) };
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
    let held = showing.skip_ticks;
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
