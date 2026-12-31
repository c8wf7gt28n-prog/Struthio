//! The settings a player may change.
use super::*;

const OPTIONS: &[(Setting, &str, &str)] = &[
    (Setting::Sound, "Game sound", "Music and effects"),
    (Setting::Hints, "Flying tips", "Help on your first trip"),
    (Setting::Motion, "Motion", "Camera and bird motion"),
    (Setting::Bold, "Clear lettering", "Larger, bolder captions"),
    (Setting::Buzz, "Vibration", "Taps and impacts"),
];

/// The switches this device has a use for: only a phone can buzz.
fn offered() -> &'static [(Setting, &'static str, &'static str)] {
    let phone = cfg!(any(target_os = "android", target_os = "ios"));
    &OPTIONS[..if phone { 5 } else { 4 }]
}

fn setting_icon(a: &Art, setting: Setting, x: f32, y: f32, on: bool) {
    let ink = if on { gold() } else { light() };
    disc(x, y, 21., navy());
    match setting {
        Setting::Sound => {
            panel(x - 11., y - 4., 7., 8., 2., ink);
            draw_triangle(
                vec2(x - 10., y),
                vec2(x + 1., y - 10.),
                vec2(x + 1., y + 10.),
                ink,
            );
            for r in [5., 10.] {
                let mut prior = vec2(
                    x + 2. + r * std::f32::consts::FRAC_1_SQRT_2,
                    y - r * std::f32::consts::FRAC_1_SQRT_2,
                );
                for i in 1..=12 {
                    let angle = std::f32::consts::FRAC_PI_2 * (i as f32 / 12. - 0.5);
                    let next = vec2(x + 2. + r * angle.cos(), y + r * angle.sin());
                    draw_line(prior.x, prior.y, next.x, next.y, 2., ink);
                    prior = next;
                }
            }
        }
        Setting::Hints => {
            disc(x, y - 4., 8., ink);
            panel(x - 4., y - 1., 8., 8., 2., ink);
            panel(x - 3., y + 9., 6., 3., 1.5, ink);
            glint(x, y - 4., 5., navy());
        }
        Setting::Motion => crate::art::blit(
            &a.wing,
            None,
            Rect::new(x - 16., y - 16., 32., 32.),
            false,
            ink,
        ),
        Setting::Bold => a.text("Aa", x, y, 20., ink),
        Setting::Buzz => {
            panel(x - 7., y - 11., 14., 22., 3., ink);
            panel(x - 5., y - 8., 10., 13., 1., navy());
            for side in [-1., 1.] {
                chevron(x + side * 11., y, side * 4., ink);
            }
        }
    }
}

pub(super) fn draw(u: &mut Ui<'_>, settings: Settings, failed: bool, style: Style) {
    let top = 243. + (u.h - 700.) * 0.27;
    let step = (u.h - top - 80.) / offered().len() as f32;
    let mid = (top + 137.) / 2.;
    u.art
        .portrait(9, 6, 76., mid + style.wave(0.) * 2., (top - 145.).min(121.));
    u.art
        .type_at(&u.art.font, "Flight settings", 233., mid, 28., WHITE, 232.);
    for (i, &(setting, label, copy)) in offered().iter().enumerate() {
        let y = top + step * (i as f32 + 0.5);
        let on = settings.is_on(setting);
        let bg = Rect::new(22., y - step / 2. + 4., 346., step - 8.);
        panel(
            bg.x,
            bg.y,
            bg.w,
            bg.h,
            17.,
            if on { hex(0x2874b4) } else { hex(0x194770) },
        );
        panel(
            bg.x + 1.5,
            bg.y + 1.5,
            bg.w - 3.,
            bg.h - 3.,
            16.,
            if on { hex(0x10477e) } else { hex(0x0c325f) },
        );
        setting_icon(u.art, setting, 56., y, on);
        let center = 176.;
        u.art.type_at(
            &u.art.font,
            label,
            center,
            y - 12.,
            if style.bold { 22. } else { 21. },
            WHITE,
            179.,
        );
        style.note(u.art, copy, vec2(center, y + 13.), 15., 184., light());
        panel(
            280.,
            y - 18.,
            72.,
            36.,
            18.,
            if on { gold() } else { hex(0x5684ad) },
        );
        panel(
            282.,
            y - 16.,
            68.,
            32.,
            16.,
            if on { gold() } else { navy() },
        );
        let knob = if on { 338. } else { 298. };
        disc(knob, y + 1., 13., if on { navy() } else { hex(0x91c7e8) });
        disc(knob - 3., y - 4., 4., WHITE.with_alpha(0.21));
        u.art.text(
            if on { "On" } else { "Off" },
            if on { 303. } else { 331. },
            y,
            16.,
            if on { navy() } else { WHITE },
        );
        u.hit(bg, Action::Toggle(setting));
    }
    if failed {
        style.note(
            u.art,
            "Could not save. Check free space.",
            vec2(195., u.h - 50.),
            16.,
            320.,
            gold(),
        );
    } else {
        check(95., u.h - 50., 9.);
        style.note(
            u.art,
            "Saved on this device",
            vec2(210., u.h - 50.),
            16.,
            194.,
            light(),
        );
    }
}
