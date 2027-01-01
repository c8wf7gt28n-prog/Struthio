//! The Cinema: the six films on their shelf, and a film as it plays.
use super::*;

/// The dark a film begins in.
const INK: u32 = 0x041631;
/// The ticks a caption takes to go as the next shot comes on, and the ticks
/// the next one's speaker then takes to come.
const PASSING: f32 = 4.;

/// How large a picture stands on a field `h` tall: as wide as the glass lets
/// it, and no taller than the caption and the title leave room for.
fn standing(part: Rect, h: f32) -> Vec2 {
    let height = (368. * part.h / part.w).min(h * 0.46);
    vec2((height * part.w / part.h).min(368.), height)
}
/// The middle of a part of a picture that fills a frame of another shape.
fn filling(part: Rect, frame: Vec2) -> Rect {
    let shape = frame.x / frame.y;
    let size = if part.w > part.h * shape {
        vec2(part.h * shape, part.h)
    } else {
        vec2(part.w, part.w / shape)
    };
    Rect::new(
        part.x + (part.w - size.x) / 2.,
        part.y + (part.h - size.y) / 2.,
        size.x,
        size.y,
    )
}
/// How much to paint of two drawings of one thing as the second comes on
/// over the first, so that nothing shows through where both are solid.
fn crossed(on: f32) -> (f32, f32) {
    ((2. - 2. * on).min(1.), (2. * on).min(1.))
}
/// A piece of a picture as it lies in its frame, by the corners of the piece
/// on the glass.
fn piece(picture: &Texture2D, part: Rect, frame: Rect, corners: &[Vec2]) {
    let vertex = |at: &Vec2| {
        let texel = part.point() + (*at - frame.point()) / frame.size() * part.size();
        let across = texel / picture.size();
        Vertex::new(at.x, at.y, 0., across.x, across.y, WHITE)
    };
    let fan = (2..corners.len() as u16).flat_map(|i| [0, i - 1, i]);
    draw_mesh(&Mesh {
        vertices: corners.iter().map(vertex).collect(),
        indices: fan.collect(),
        texture: Some(picture.clone()),
    })
}
/// What a wipe has yet to clear of the frame with `left` of its way to go:
/// the shot before, where the film ran on from one, and the dark where it
/// began.
fn uncleared(
    frame: Rect,
    wipe: Wipe,
    left: f32,
    before: Option<(&Texture2D, Rect)>,
    accent: Color,
) {
    // A wipe slows as it clears the frame.
    let q = left * left;
    let (l, r, t, b) = (frame.x, frame.right(), frame.y, frame.bottom());
    let cover = |corners: &[Vec2]| match before {
        Some((picture, part)) => piece(picture, part, frame, corners),
        None => {
            for far in corners.windows(2).skip(1) {
                draw_triangle(corners[0], far[0], far[1], hex(INK))
            }
        }
    };
    match wipe {
        Wipe::PanelCollide => {
            let w = frame.w * 0.5 * q;
            for x in [l, r - w] {
                cover(&[vec2(x, t), vec2(x + w, t), vec2(x + w, b), vec2(x, b)])
            }
        }
        Wipe::BlueKnife => {
            // The blade leans to the right, and sets out clear of the frame.
            const LEAN: f32 = 38.;
            let foot = r - (frame.w + LEAN) * q;
            let head = vec2((foot + LEAN).min(r), t);
            let heel = vec2(foot.max(l), b - (l - foot).max(0.) / LEAN * frame.h);
            cover(&[heel, head, vec2(r, t), vec2(r, b), vec2(heel.x, b)]);
            let edge = hex(0x53d8ff).with_alpha(left);
            draw_line(heel.x, heel.y, head.x, head.y, 4., edge);
        }
        Wipe::Receipt => {
            let y = b - frame.h * q;
            cover(&[vec2(l, y), vec2(r, y), vec2(r, b), vec2(l, b)]);
            draw_line(l, y, r, y, 2., accent.with_alpha(left));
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
    let place = Story::place(&showing.film_id);
    let film = &art.story.films()[place];
    let index = showing.shot_index as usize;
    let shot = &film.shots[index];
    let count = film.shots.len();
    let still = !g.book.settings.motion;
    // The rules count whole ticks, and the glass is painted between them.
    let time = (showing.shot_tick as f32 - 1. + u.alpha).max(0.);
    let picture = shot.picture(time, still);
    // The last that was shown of the shot before. While this shot comes on,
    // it is still on the screen.
    let last = art.panels.seen.before((place, index)).filter(|_| !still);
    let coming = shot.coming(time, still);
    let before = coming.and(last);
    let size = standing(picture.part, u.h);
    let size = match (before, coming) {
        (Some(before), Some((_, come))) => before.size.lerp(size, eased(come)),
        _ => size,
    };
    art.panels.seen.show(Shown {
        shot: (place, index),
        panel: picture.panel,
        part: picture.part,
        size,
    });
    let film_texture = art.panels.frame(picture.panel);
    // A frame on its way from one shape to another shows the middle of each
    // picture.
    let src = before.map_or(picture.part, |_| filling(picture.part, size));
    // What the picture comes on over, and how far it has come through where
    // it dissolves: the shot before, the dark a film begins in, or the panel
    // before it in its shot.
    let (beneath, through) = match (coming, before, picture.under) {
        (Some((_, come)), Some(before), _) => {
            let part = filling(before.part, size);
            (Some((art.panels.behind(before.panel), part)), eased(come))
        }
        (Some((_, come)), None, _) => (None, eased(come)),
        (None, _, Some((panel, shows))) => {
            (Some((art.panels.behind(panel), picture.part)), 1. - shows)
        }
        (None, _, None) => (None, 1.),
    };
    let card = &film.card;
    let accent = hex(card.accent);
    let cy = u.h * 0.44;
    let (width, height) = (size.x, size.y);
    let top = cy - height / 2.;
    let end = cy + height / 2.;
    // Keep the caption and controls outside the illustration.
    let dst = Rect::new(195. - width / 2., top, width, height);
    let wide = |part: Rect| {
        let bw = part.h * 390. / u.h;
        Rect::new(part.x + (part.w - bw) * 0.5, part.y, bw.min(part.w), part.h)
    };
    if let Some((behind, part)) = beneath {
        blit(behind, Some(wide(part)), u.glass(), false, WHITE)
    }
    let faint = WHITE.with_alpha(through);
    blit(film_texture, Some(wide(src)), u.glass(), false, faint);
    u.wash(hex(0x02173c).with_alpha(0.87));
    bevel(
        Rect::new(0., end, 390., u.h - end),
        0.,
        hex(0x011532).with_alpha(0.),
        hex(0x011532).with_alpha(0.89),
    );
    draw_rectangle(0., u.h, 390., u.below, hex(0x011532).with_alpha(0.89));
    panel(
        dst.x - 4.,
        top + 1.,
        width + 8.,
        height + 9.,
        5.,
        hex(0x010e2e),
    );
    panel(dst.x - 2., top - 2., width + 4., height + 4., 3., accent);
    match coming {
        Some((wipe, come)) if wipe != Wipe::Cut => {
            blit(film_texture, Some(src), dst, false, WHITE);
            uncleared(dst, wipe, 1. - come, beneath, accent)
        }
        _ => {
            match beneath {
                Some((behind, part)) => blit(behind, Some(part), dst, false, WHITE),
                None if through < 1. => draw_rectangle(dst.x, dst.y, dst.w, dst.h, hex(INK)),
                None => {}
            }
            blit(film_texture, Some(src), dst, false, faint)
        }
    }
    // With nothing beneath, the Cinema's second plate is free to get the
    // next panel ready before its time.
    let next = || film.shots.get(index + 1).map(Shot::opens);
    if let (None, Some(next)) = (beneath, picture.next.or_else(next)) {
        art.panels.behind(next);
    }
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
    caption(
        u,
        shot,
        last.map(|last| &film.shots[last.shot.1]),
        time,
        Caption {
            y: (end + u.h - 102.) * 0.5,
            accent,
            size: if g.book.settings.bold { 30. } else { 25. },
            still,
        },
    );
    for i in 0..count {
        let w = 334. / count as f32;
        let x = 28. + i as f32 * w;
        panel(x, u.h - 88., w - 3., 4., 2., hex(0x4072a6));
        if i <= index {
            let f = if i < index { 1. } else { shot.progress(time) };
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

/// Where a caption stands and how it is lettered.
struct Caption {
    y: f32,
    accent: Color,
    size: f32,
    still: bool,
}
/// A shot's line, and its speaker in a ring above it. As the shot comes on,
/// the caption of the shot before goes and then this one comes. A speaker
/// who speaks on keeps the ring and the face they were left with, and only
/// the line changes; and where one speaker follows another, the ring stays.
fn caption(u: &Ui<'_>, shot: &Shot, before: Option<&Shot>, time: f32, at: Caption) {
    let art = u.art;
    let Caption {
        y,
        accent,
        size,
        still,
    } = at;
    let speaker = shot.voice().speaker();
    // A shot before that said nothing leaves nothing to wait for.
    let before = before.filter(|before| !before.line().is_empty());
    let spoke = before.and_then(|before| before.voice().speaker());
    let goes = before
        .filter(|_| time < PASSING)
        .map(|_| 1. - eased(time / PASSING));
    let since = time - before.map_or(0., |_| PASSING);
    let comes = if still {
        1.
    } else {
        eased((since / PASSING).clamp(0., 1.))
    };
    let band = |alpha: f32| {
        disc(195., y - 26., 27., navy().with_alpha(alpha));
        ring(195., y - 26., 26., 28., accent.with_alpha(alpha))
    };
    let face = |role: usize, face: usize, alpha: f32| {
        if alpha > 0. {
            art.glimpse(role, face, 195., y - 26., 60., alpha)
        }
    };
    let name = |name: &str, alpha: f32| {
        art.body(name, 195., y + 17., 14., accent.with_alpha(alpha));
    };
    let line = |shot: &Shot, rise: f32, alpha: f32| {
        let y = if shot.voice().speaker().is_none() {
            y
        } else {
            y + 46.
        };
        let ink = WHITE.with_alpha(alpha);
        art.type_at(&art.font, shot.line(), 195., y + rise, size, ink, 364.)
    };
    let kept = spoke.is_some() && spoke == speaker;
    match (spoke, speaker, goes) {
        (Some(_), Some(_), _) => band(1.),
        (None, Some(_), _) => band(comes),
        (Some(_), None, Some(goes)) => band(goes),
        _ => {}
    }
    if let (Some((was, role)), Some(goes), false) = (spoke, goes, kept) {
        face(role, before.map_or(0, Shot::expression), goes);
        name(was, goes)
    }
    if let Some((is, role)) = speaker {
        let comes = if kept { 1. } else { comes };
        let rest = before.filter(|_| kept).map_or(0, Shot::expression);
        let (under, over) = crossed(shot.expressed(time, still));
        face(role, rest, under * comes);
        face(role, shot.expression(), over * comes);
        name(is, comes)
    }
    if let (Some(before), Some(goes)) = (before, goes) {
        line(before, 0., goes)
    }
    let said = eased(shot.spoken(since, still));
    line(shot, 5. * (1. - said), said)
}
