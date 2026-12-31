//! The Field Manual: how to fly, page by page.
use super::*;

pub(super) fn draw(u: &mut Ui<'_>, selection: usize, style: Style) {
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
        disc(46., y - 27., 13., gold());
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
        disc(342., y - 27., 14., navy());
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
