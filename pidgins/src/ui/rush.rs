//! Rival Rush: the five bosses in a row, each with its best time.
use super::*;

pub(super) fn draw(g: &Game, u: &mut Ui<'_>) {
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
        let t = g.book.feats.records[i];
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
            disc(45., y, 23., hex(0x1266ac));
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
    let best = g.book.feats.records[5];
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
