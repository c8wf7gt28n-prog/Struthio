//! Surface patterns for the other nine birds.
use super::*;
pub(super) fn face_paint(role: Role, mood: Expression, col: V, mat: &mut Finish, t: V) -> V {
    let baby = role == Messenger;
    let hero = role == Pidgin;
    let kind = hero || baby;
    let sweet = kind
        || mood == Expression::Smile
        || mood == Expression::Curious
        || mood == Expression::Startled;
    let stern = !sweet && role != Bounder;
    *mat = Down;
    let side = if t.z < 0.0 { -1.0 } else { 1.0 };
    let z = f64::abs(t.z);
    let y = t.y;
    let a = f64::atan2(z, t.x);
    // Tapered cream face mask with soft coral under the outer corners.
    let brow = f64::cos((a - 0.52) * 5.0);
    let bib = sat((y + 0.027 + 0.048 * brow + 0.018 * f64::cos(17.0 * a)
        - 0.45 * f64::max(a - 1.04, 0.0))
        * 5.1)
        * sat((t.x + 0.1) * 2.8);
    let head_light = sat(-y * 1.32);
    let fleck: f64 =
        f64::sin(54.0 * a + 3.0 * f64::sin(3.0 * y) + 1.2 * f64::cos(a * 19.0 + y * 23.0)) * 0.019;
    let mut base = mix(
        col,
        rgb(0xe9edff),
        head_light * (if kind { 0.33 } else { 0.16 }),
    );
    let pad = if kind {
        rgb(0xfff6ed)
    } else if role == Bounder {
        rgb(0xffdc96)
    } else if role == Hunter {
        rgb(0xff8161)
    } else if role == Shadow {
        rgb(0xe9c1fc)
    } else {
        mix(col, rgb(0xd0d4eb), 0.64)
    };
    base = mix(
        base,
        pad,
        bib * (if kind || role == Bounder { 0.92 } else { 0.65 }),
    );
    let blush = f64::hypot((a - 0.79) * 4.23, (y - 0.207) * 9.4);
    base = mix(
        base,
        rgb(0xff8a78),
        sat(1.0 - 0.59 * blush)
            * (if kind {
                0.81
            } else if role == Bounder {
                0.49
            } else {
                0.12
            }),
    );
    if hero {
        let scarf: f64 =
            sat((y - 0.353 + 0.045 * f64::cos(14.0 * a) + 0.018 * f64::cos(31.0 * a)) * 3.65);
        let silk = mix(rgb(0x464193), rgb(0x2debd7), sat(t.x + 0.65 * z));
        base = mix(base, silk, scarf * sat((t.x + 0.91) * 1.8));
    }
    if t.x < 0.20 || !(-0.60..=0.34).contains(&y) {
        return base * (1.0 + fleck);
    }
    // Upper and lower eyelids share one local frame on the curved face.
    let center = if hero {
        0.477
    } else if baby {
        0.483
    } else if role == Shadow {
        0.54
    } else {
        0.525
    };
    let x = (center - a) * 22.6;
    let v = (y + (if kind { 0.076 } else { 0.125 })) * 22.6;
    let u = x - 0.08 * v;
    let width = if hero {
        5.45
    } else if baby {
        5.60
    } else if role == Bounder {
        5.8
    } else if role == Shadow {
        6.1
    } else {
        5.52
    };
    let height = if hero {
        5.95
    } else if baby {
        6.19
    } else if role == Doorkeeper {
        4.8
    } else if role == Bounder {
        5.12
    } else {
        5.66
    };
    let lid = height - f64::hypot(u * height / width, v);
    let mut low = if kind { 4.73 } else { 4.92 };
    let mut high = if kind {
        -5.35 + 0.056 * u * u
    } else {
        -height - 0.3
    };
    if stern {
        high = -3.64
            + u * (if role == Doorkeeper {
                0.31
            } else if role == Veteran {
                0.26
            } else {
                0.39
            })
            + u * u * 0.035;
    }
    if role == Bounder && !sweet {
        high = -4.05 - u * 0.071 + 0.05 * u * u;
    }
    if mood == Expression::LowerLid && (role != Shadow || side < 0.0) {
        high = 0.31 + 0.08 * u * u;
    }
    if mood == Expression::Brace {
        high += 2.0;
    }
    if mood == Expression::Smile {
        low -= 1.26;
    }
    if mood == Expression::Curious || mood == Expression::Startled {
        low -= 0.34;
    }
    if mood == Expression::InFlight {
        high += 0.56 + u * 0.19;
    }
    if mood == Expression::Blink
        || mood == Expression::Rest
        || mood == Expression::Wink && side > 0.0
    {
        // The eyelid curve is a fitted frequency in face space.
        #[allow(clippy::approx_constant)]
        let arc = if mood == Expression::Rest {
            -0.65 + 1.48 * f64::cos(u * 0.35)
        } else {
            1.04 - 2.2 * f64::cos(u * 0.318)
        };
        if f64::abs(u) < 5.12 && f64::abs(v - arc) < 0.55 + 0.53 * f64::cos(u * 0.34) {
            *mat = Eye;
            return rgb(0x291d35);
        }
        return base;
    }
    let lower = low - 0.055 * u * u - v;
    let upper = v - high;
    let clip = f64::min(upper, lower);
    let roundoff = f64::max(0.0, 1.68 - f64::abs(lid - clip));
    let inside = f64::min(lid, clip) - roundoff * roundoff / 6.72;
    let thick = 0.20 + 0.95 * sat(0.56 - v * 0.19);
    if inside < -thick {
        let shade = sat(1.0 + (inside + thick) * 0.7);
        let tint = if role == Doorkeeper {
            rgb(0xbe57eb)
        } else {
            rgb(0x43334b)
        };
        return mix(
            base,
            tint,
            shade
                * (if v < 0.0 {
                    if role == Doorkeeper {
                        0.98
                    } else {
                        0.28
                    }
                } else {
                    0.084
                }),
        ) * (1.0 + fleck);
    }
    *mat = Eye;
    if inside < 0.0 {
        return mix(rgb(0x130f24), rgb(0x724341), sat(0.09 + 0.152 * v));
    }
    let ivory = mix(rgb(0xb9abc0), rgb(0xfffcf3), sat((v + height) * 0.27))
        * (0.89 + 0.11 * sat(inside * 0.6));
    // The iris follows flight, recoils on a hit and comes back toward
    // the viewer at rest. Both eyes share one upper-left catchlight.
    let mut shift = if kind { 1.26 } else { 1.43 };
    let mut lift = 0.91;
    if mood == Expression::LowerLid {
        lift = 1.15;
    }
    if mood == Expression::Smile {
        shift -= 0.13;
        lift = -0.12;
    }
    if mood == Expression::Curious {
        shift = 1.04;
        lift = 0.22;
    }
    if mood == Expression::Dive {
        lift = 1.58;
        shift = 1.86;
    }
    if mood == Expression::InFlight {
        shift = 1.57;
        lift = -0.16;
    }
    if mood == Expression::Startled {
        lift = 0.05;
    }
    if mood == Expression::Wink {
        lift = -0.35;
    }
    let dx = x - shift;
    let dy = v - lift;
    let iris = if hero {
        3.76
    } else if baby {
        3.98
    } else if role == Shadow {
        4.28
    } else if role == Doorkeeper {
        3.85
    } else {
        3.82
    };
    let d = f64::hypot(dx, dy * 0.961);
    if d >= iris {
        return ivory;
    }
    let hue = if role == Doorkeeper {
        rgb(0xcd6bf2)
    } else if role == Shadow {
        rgb(0xfa9847)
    } else if hero {
        rgb(0xec8a30)
    } else {
        rgb(0xf2862f)
    };
    let light = sat(0.40 + 0.182 * dy - 0.009 * dx * dx);
    let mut eye = mix(rgb(0x2d1a39), hue, light * light);
    if d > iris - 0.38 {
        eye = rgb(0x351d2d);
    }
    if f64::hypot(dx, dy + 0.23) < iris - 0.96 {
        eye = mix(rgb(0x130e22), rgb(0x321730), sat(dy * 0.29));
    }
    let key = f64::hypot(dx + side * 1.27, dy + 1.56);
    eye = mix(eye, rgb(0x81abd2), sat((2.1 - key) * 0.5) * 0.5);
    let gleam = 1.0 - sat((key - (if kind { 0.995 } else { 0.91 })) * 8.0);
    eye = mix(eye, rgb(0xfffefd), gleam);
    eye
}
