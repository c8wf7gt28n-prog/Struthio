//! The flight deck: the score and the counts above the playfield, the two
//! wings under it.
use super::*;

pub(super) fn draw(g: &Game, u: &mut Ui<'_>) {
    let art = u.art;
    let s = &g.state;
    let phase = s.boss.phase;
    let boss = phase != Showdown::None;
    let trial = phase == Showdown::Rings;
    let elapsed = g.tick() - g.entered;
    let clock_tick = s.world.clock();
    let leg = level(s);
    let wing_left = s.player.wing;
    let r = if boss {
        s.boss.rings_mask
    } else {
        s.objectives.ring_mask
    };
    let height = u.h;
    let big = g.book.settings.bold;
    let action = height - 140.;
    let mut top = String::new();
    if g.notice.1 > g.tick() {
        top.push_str(g.notice.0)
    } else if g.book.settings.hints {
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
            } else if phase == Showdown::Duel {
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
        disc(x, 83., 23., gold());
        disc(x, 83., 21., hex(0x8edeff));
        art.portrait(9, 0, x, 83., 54.);
    }
    if phase == Showdown::Transition {
        let y = height * 0.32;
        panel(16., y - 45., 358., 90., 23., navy().with_alpha(0.96));
        art.text(RIVALS[g.stage().min(4)], 195., y - 16., 25., gold());
        art.type_at(
            &art.body,
            art.story.taunt(s.boss.milestone),
            195.,
            y + 16.,
            15.,
            WHITE,
            335.,
        );
    }
    // The bar runs on to the top of the glass, deepening as it goes: a notch
    // sits better in the dark. With no glass above it, it keeps its lit edge.
    let (bar, deep, lit) = (hex(0x115dae), hex(0x0a3b78), hex(0x3eabf1));
    bevel(Rect::new(0., -u.above, 390., u.above), 0., deep, bar);
    bevel(Rect::new(0., 0., 390., 52.), 0., bar, hex(0x04204b));
    if u.above == 0. {
        draw_rectangle(0., 0., 390., 2., lit)
    }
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
            &format!("{:05}", s.sim.score),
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
        None => (15, leg - 1),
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
        &format!("{}/{}", r.count_ones(), g.place.rings.len()),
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
        art.text(&format!("{}/3", s.boss.hits), 247., 25., size, WHITE);
        art.portrait(g.stage().min(4) + 4, 0, 214., 25., 33.);
    } else {
        let count = s.objectives.rivals_met();
        draw_ellipse(213., 25., 7., 10., 0., WHITE);
        disc(214., 29., 2., navy());
        disc(211., 21., 1.7, hex(0x448edf));
        art.text(
            &format!("{}/{}", count, g.place.roster.len()),
            247.,
            25.,
            size,
            WHITE,
        );
    }
    // Pidgin: the lives left, over the strength left in the wings.
    art.portrait(0, 0, 300., 25., 34.);
    art.text(&s.sim.lives.to_string(), 348., 19., 18., WHITE);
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
    draw_rectangle(0., height, 390., u.below, hex(0x031d40));
    for x in [14., 376.] {
        for y in [action + 17., height - 16.] {
            disc(x, y + 0.8, 4.8, hex(0x01152c));
            disc(x, y, 3.3, hex(0xf8bb4b));
            draw_line(x - 1.7, y + 1.8, x + 1.7, y - 1.8, 1.2, hex(0x984b0b));
        }
        for i in 0..10 {
            for j in 0..3 {
                let px = x + (j as f32 - 1.) * 4.;
                let py = action + 49. + i as f32 * 4.6;
                disc(px, py + 0.9, 1.4, hex(0x1263a5));
                disc(px, py, 1.45, hex(0x011631));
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
            disc(x, y, k * r, hex(col))
        }
        for i in 0..28 {
            let a = i as f32 * std::f32::consts::TAU / 28.;
            disc(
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
