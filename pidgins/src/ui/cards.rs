//! The cards laid over a flight: how a duel came out, and the pause.
use super::*;

pub(super) fn result(g: &Game, u: &mut Ui<'_>, win: bool) {
    let art = u.art;
    let r = g.round.unwrap();
    let next = r.index < 4 && r.all && win;
    let y = u.h / 2.;
    let cup = r.all && win && !next;
    card(u, y, 546.);
    art.text(
        if cup {
            "Winged cup!"
        } else if win {
            "Rival defeated!"
        } else {
            "Out of lives"
        },
        195.,
        y - 218.,
        31.,
        gold(),
    );
    let i = if cup { 5 } else { r.index };
    if win {
        emblem(art, i, 195., y - 110., 149.)
    } else {
        blit(
            &art.flock,
            Some(Rect::new(
                (i % 3 * 384) as f32,
                (i / 3 * 384) as f32,
                384.,
                384.,
            )),
            Rect::new(123., y - 186., 144., 144.),
            false,
            WHITE,
        )
    }
    art.text(
        if cup {
            "All five rivals"
        } else {
            RIVALS[r.index]
        },
        195.,
        y - 8.,
        24.,
        WHITE,
    );
    art.body(
        &format!(
            "Round   {}      Total   {}",
            clock(g.tick()),
            clock(r.total)
        ),
        195.,
        y + 31.,
        16.,
        blue(),
    );
    if win {
        art.body(
            &format!("Personal best   {}", clock(g.book.feats.records[i])),
            195.,
            y + 65.,
            16.,
            gold(),
        )
    }
    u.button(
        195.,
        y + 136.,
        281.,
        55.,
        if next { "Next rival" } else { "Fly again" },
        if next { Action::Next } else { Action::Retry },
        true,
    );
    u.button(
        195.,
        y + 205.,
        251.,
        45.,
        "Back to Rush",
        Action::Rush,
        false,
    )
}
pub(super) fn pause_menu(g: &Game, u: &mut Ui<'_>) {
    let art = u.art;
    let y = u.h / 2.;
    draw_rectangle(0., 0., 390., u.h, hex(0x021331).with_alpha(0.68));
    card(u, y, 552.);
    art.text("Paused", 195., y - 223., 36., gold());
    speaker(u, g, 330., y - 228.);
    let lvl = level(&g.state);
    let row = if let Some(r) = g.round {
        format!(
            "Rush   •   {}   •   {}",
            r.index + 1,
            clock(r.total + g.tick())
        )
    } else {
        format!("Level {} of 15   •   {} points", lvl, g.state.sim.score)
    };
    art.body(&row, 195., y - 175., 18., WHITE);
    let hint = if g.cinema() {
        "Tap to advance or hold to skip."
    } else {
        match g.state.boss.phase {
            Showdown::Rings => "Find three Sparks before time runs out.",
            Showdown::Duel | Showdown::Transition => g.place.guide.tip.as_str(),
            _ if g.state.objectives.ring_mask.count_ones() == 6 => "Catch the remaining eggs.",
            _ => g.place.guide.tip.as_str(),
        }
    };
    if !g.cinema() {
        art.body(&g.place.guide.area, 195., y - 145., 17., gold());
    }
    art.type_at(&art.body, hint, 195., y - 120., 16., blue(), 322.);
    u.button(195., y - 61., 292., 55., "Resume", Action::Resume, true);
    u.button(
        195.,
        y + 9.,
        275.,
        47.,
        "Flight Book",
        Action::Page(0, 0),
        false,
    );
    u.button(
        195.,
        y + 73.,
        275.,
        47.,
        "Manual",
        Action::Page(4, 0),
        false,
    );
    if g.round.is_some() {
        u.button(195., y + 137., 275., 47., "End Rush", Action::Rush, false)
    } else {
        u.button(
            195.,
            y + 137.,
            275.,
            47.,
            "Save & exit",
            Action::Home,
            false,
        )
    }
    art.body(
        if g.book.failed {
            "Save unavailable"
        } else if g.round.is_some() {
            "Campaign save untouched"
        } else {
            "Flight saved on this device"
        },
        195.,
        y + 220.,
        15.,
        gold(),
    )
}
