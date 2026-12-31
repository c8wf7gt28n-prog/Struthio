//! The title screen: the cover, the way into a flight, and the four doors
//! under it.
use super::*;

pub(super) fn draw(g: &Game, u: &mut Ui<'_>) {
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
    if u.above > 0. {
        // More sky over the painting, and a soft end to the clouds its edge cuts.
        use art::sky::{FEATHER, ROWS, STEP};
        let row = STEP as f32 * 390. / 1024.;
        let rows = (u.above / row).min(ROWS as f32);
        blit(
            &art.sky,
            Some(Rect::new(
                0.,
                ROWS as f32 - rows,
                art.sky.width(),
                rows + FEATHER as f32,
            )),
            Rect::new(0., -u.above, 390., u.above + FEATHER as f32 * row),
            false,
            WHITE,
        );
    }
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
    if let Some(flight) = &g.book.flight {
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
            &format!("Level {}   •   {} pts", lvl, flight.sim.score),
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
    draw_rectangle(0., h, 390., u.below, hex(0x021836));
    for i in 0..4 {
        for j in [-1., 1.] {
            disc(195. + j * (122. + i as f32 * 13.), shelf + 26., 2., gold())
        }
    }
    let saved = g.saved();
    if saved {
        u.button(195., shelf + 23., 211., 33., "New Game", Action::New, false);
    } else {
        // The edition is the crate's own number.
        let edition = concat!(
            env!("CARGO_PKG_VERSION_MAJOR"),
            ".",
            env!("CARGO_PKG_VERSION_MINOR"),
            "  •  Flight Edition"
        );
        art.text(edition, 195., shelf + 26., 21., WHITE)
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
        disc(35., y + 2., 20., hex(0x031331));
        disc(35., y, 20., gold());
        disc(35., y, 18.5, navy());
        for dy in [-8., 8.] {
            draw_line(28., y, 41., y + dy, 2.2, WHITE);
            disc(41., y + dy, 3.5, WHITE)
        }
        disc(28., y, 3.5, WHITE);
        u.hit(Rect::new(11., y - 22., 48., 44.), Action::Share);
    }
    speaker(u, g, 355., h - 27.);
}
