//! A bird as an arcade sprite: small, seen from the side, in hard pixels and
//! few colors. Its frames are drawn ahead of time for every stage of a wing
//! beat at every lean, so what is shown follows the figure the animator holds
//! the bird in, tick by tick, and every pixel of it is a whole number of the
//! glass's own.
use super::super::{decoded, smooth};
use super::{Figure, Lids, Pose, STANDING, UPRIGHT};
use macroquad::prelude::*;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

/// How many steps of a stroke, of a lean, of a turn about and of a walk are
/// drawn.
const STROKES: usize = 11;
const TILTS: usize = 9;
const YAWS: usize = 5;
const STRIDES: usize = 8;
/// The leans the first and the last of them are drawn at, in radians from
/// level: a stoop, and straight up.
const LEANS: (f32, f32) = (-0.35, 1.15);
/// How far below the middle of a frame the toes of a standing bird are, in
/// its pixels.
const TOES: f32 = 24.;
/// How wide a bird shown end on is against one from the side, as the
/// animator turns it.
const END_ON: f32 = 0.4;
/// How wide it is at the least while it does not turn.
const SIDE_ON: f32 = 0.94;
/// Pixels of a sprite to one of the painting the animator measures in.
const HEAVE: f32 = 0.085;

/// How far a bird turns beyond what its frames show before it is tumbling,
/// and the steps it goes head over heels in.
const TUMBLING: f32 = 0.8;
const SPINS: f32 = 16.;

/// A frame on the sheet: where it is, and where its corner lies from the
/// middle of the bird.
type Frame = [f32; 6];

pub(super) struct Sprite {
    sheet: Texture2D,
    frames: HashMap<String, Frame>,
}

/// The step of `count` that is nearest to `part` of the way through them.
fn step(part: f32, count: usize) -> usize {
    (part.clamp(0., 1.) * (count - 1) as f32).round() as usize
}

/// How much of the lean of a bird that flies level shows, and how far one
/// that rises steeply rears up.
fn lean(figure: &Figure) -> f32 {
    let steep = smooth((UPRIGHT - figure.turn) / 0.2);
    0.5 + (UPRIGHT - figure.turn) * 1.1 + 0.4 * steep
}

/// How far round a bird that tumbles is, in steps, and none for any other.
fn spin(figure: &Figure) -> f32 {
    let turned = figure.turn - UPRIGHT;
    if figure.air < 0.5 || figure.turn < TUMBLING {
        0.
    } else {
        (turned / TAU * SPINS).round() / SPINS * TAU
    }
}

/// The name of the frame that shows a pose.
fn name(pose: &Pose) -> String {
    let figure = &pose.figure;
    // What a beat or a landing makes it wider it makes it as much lower, and
    // the two together leave the turn.
    let wide = pose.stretch.x.abs() * pose.stretch.y;
    let side_on = ((wide - END_ON) / (SIDE_ON - END_ON)).clamp(0., 1.);
    if figure.air < 0.5 {
        if figure.stride.abs() > 0.05 || figure.step.abs() > 0.05 {
            // The near foot goes ahead and back once in a pair of steps.
            let through = figure.step.atan2(figure.stride) / TAU;
            let at = (through.rem_euclid(1.) * STRIDES as f32).round() as usize % STRIDES;
            return format!("walk/{at}");
        }
        if figure.open > 0.12 {
            return format!("land/{}", step(1. - figure.open / 0.6, 4));
        }
        return match pose.mood.near {
            Lids::Shut => "blink",
            _ if figure.wave > 0.3 => "cheer",
            _ => "stand",
        }
        .into();
    }
    let stroke = step(figure.stroke, STROKES);
    let yaw = (side_on.acos() / FRAC_PI_2 * YAWS as f32).round() as usize;
    if yaw > 0 {
        return format!("turn/{yaw}/{stroke}");
    }
    if figure.down > 0.45 {
        return format!("brake/{stroke}");
    }
    if figure.turn > TUMBLING {
        return format!("turn/{YAWS}/{stroke}");
    }
    let tilt = step((lean(figure) - LEANS.0) / (LEANS.1 - LEANS.0), TILTS);
    let lag = match figure.lag {
        lag if lag < -0.3 => 0,
        lag if lag > 0.3 => 2,
        _ => 1,
    };
    format!("fly/{tilt}/{lag}/{stroke}")
}

impl Sprite {
    pub fn load(sheet: &[u8], frames: &str) -> Self {
        let image = decoded(sheet);
        let sheet = Texture2D::from_rgba8(image.width() as u16, image.height() as u16, &image);
        sheet.set_filter(FilterMode::Nearest);
        Self {
            sheet,
            frames: serde_json::from_str(frames).expect("an index of frames"),
        }
    }

    /// The bird in `pose`, its toes at `toes` when it stands. `density` is
    /// how many pixels of the glass a unit of the page is, and `grain` how
    /// many of them a pixel of the sprite is.
    pub fn draw(&self, pose: &Pose, toes: Vec2, density: f32, grain: f32, tint: Color) {
        let [x, y, w, h, left, top] = self.frames[&name(pose)];
        let flip = pose.flip != (pose.stretch.x < 0.);
        let heave = ((pose.figure.chest.y - STANDING.y) * HEAVE).round();
        let left = if flip { -left - w } else { left };
        let snapped = |at: f32| (at * density).round();
        let middle = vec2(snapped(toes.x), snapped(toes.y) + (heave - TOES) * grain);
        let at = (middle + vec2(left, top) * grain) / density;
        let spin = spin(&pose.figure);
        draw_texture_ex(
            &self.sheet,
            at.x,
            at.y,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(w, h) * grain / density),
                source: Some(Rect::new(x, y, w, h)),
                flip_x: flip,
                rotation: if flip { -spin } else { spin },
                pivot: Some(middle / density),
                ..Default::default()
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pose_a_bird_can_take_has_a_frame() {
        let frames: HashMap<String, Frame> =
            serde_json::from_str(include_str!("../../../assets/art/arcade/pidgin.json")).unwrap();
        let mut pose = Pose::painted(0, false);
        for air in [0., 1.] {
            for turn in -40..=40 {
                for stroke in 0..=20 {
                    for (lag, wide) in [(-1., 1.), (0., -1.), (1., 0.4), (0., -0.7), (0., 0.55)] {
                        for down in [0., 1.] {
                            pose.figure.air = air;
                            pose.figure.turn = turn as f32 * 0.1;
                            pose.figure.stroke = stroke as f32 / 20.;
                            pose.figure.lag = lag;
                            pose.figure.down = down;
                            pose.figure.stride = lag * stroke as f32 / 10.;
                            pose.figure.open = down * stroke as f32 / 20.;
                            pose.stretch.x = wide;
                            assert!(frames.contains_key(&name(&pose)), "{}", name(&pose));
                        }
                    }
                }
            }
        }
    }
}
