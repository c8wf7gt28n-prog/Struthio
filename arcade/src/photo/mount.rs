//! The mount: the front of the box a photograph is in, and what of it lies
//! before the picture.
use super::glass::Glass;
use crate::art::decode;
use crate::gfx::colour::{BLACK, dimmed, mix, over, rgb};
use crate::gfx::{Pixel, Rect, Stamp, Surface, covered};

/// The red of the painted frame where it meets the glass, and how round the
/// corners of the window are on a box as wide as the game's own frame.
const FRAME_RED: Pixel = rgb(0xD41B34);
const CORNER: f32 = 26.0;
/// The glass lies behind the painted frame, which throws a shadow this far in,
/// in the same measure, and this dark at its edge.
const SHADOW: f32 = 26.0;
const DARKEST: f32 = 0.7;
/// The star over the window hangs into it: the column of its tip, half its
/// width at the edge, and its rows, in the same measure.
const TIP_COLUMN: f32 = 383.5;
const TIP_HALF: f32 = 6.5;
const TIP_ROWS: f32 = 22.0;
/// A strip of gold between two panes, from left to right.
const LEAD: [Pixel; 4] =
    [rgb(0x3A2A08), rgb(0xFFDB62), rgb(0xD09A1A), rgb(0x2A1C04)];

/// The box a photograph is mounted in, for [`super::Photograph::of`]: painted
/// for it, with its frame where the glass goes.
pub fn mount(width: usize, height: usize) -> Surface {
    decode(include_bytes!("../../art/photo-frame.webp")).resized(width, height)
}

/// Lays the strips of gold between the panes.
pub fn draw_leads(cover: &mut Surface, glass: &Glass) {
    let lead = Surface::painted(LEAD.len(), 1, |[x, _]| LEAD[x as usize]);
    for pair in glass.panes.windows(2) {
        let (left, right) = (pair[0].right(), pair[1].x);
        let strip = Rect { x: left, w: right - left, ..glass.area };
        cover.stamp_stretched(&lead, strip, Stamp::REPLACE);
    }
}

/// The tip of the star painted over the window, which hangs in front of the
/// glass, and where on the box it goes.
pub fn tip_of_the_star(
    cover: &Surface,
    glass: &Glass,
) -> (Surface, (i32, i32)) {
    let [middle, half, rows] =
        [TIP_COLUMN, TIP_HALF, TIP_ROWS].map(|side| side * glass.scale);
    let (x, y) = ((middle - half).round() as i32, glass.area.y);
    let mut tip = Surface::new((2.0 * half).round() as usize, rows as usize);
    for row in 0..rows as i32 {
        let reach = half * (1.0 - row as f32 / rows);
        let left = (half - reach).round() as i32;
        let run = Rect::new(left, row, (2.0 * reach).round() as i32, 1);
        tip.stamp_within(cover, (-x, -y), Stamp::REPLACE, run);
    }
    (tip, (x, y))
}

/// What is seen at a place of the window: what is `behind` the glass, in the
/// shadow of the frame, or beyond a round corner what is `painted` there.
pub fn framed(
    glass: &Glass,
    column: usize,
    row: usize,
    behind: Pixel,
    painted: Pixel,
) -> Pixel {
    let [corner, shadow] = [CORNER, SHADOW].map(|side| side * glass.scale);
    // How far it is from the nearer side, and from the nearer end.
    let [side, end] = [(column, glass.area.w), (row, glass.area.h)]
        .map(|(at, size)| (at as f32 + 0.5).min(size as f32 - at as f32 - 0.5));
    let inside = if side < corner && end < corner {
        corner - (corner - side).hypot(corner - end)
    } else {
        side.min(end)
    };
    if inside >= shadow {
        return behind;
    }
    if inside <= -0.5 {
        return painted;
    }
    let shade = DARKEST * (1.0 - (inside / shadow).max(0.0)).powi(2);
    let shaded = over(BLACK, dimmed(behind, 1.0 - shade));
    mix(FRAME_RED, shaded, covered(-inside))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{WHITE, unpack};

    #[test]
    fn the_mount_has_its_frame_where_the_glass_goes() {
        let (mount, glass) = (mount(768, 1364), Glass::of(768).area);
        let (middle, level) = glass.middle();
        let around = [
            (glass.x - 6, level),
            (glass.right() + 5, level),
            (150, glass.y - 6),
            (middle, glass.bottom() + 5),
        ];
        for (x, y) in around {
            let [red, green, blue, _] =
                unpack(mount.at(x as usize, y as usize));
            assert!(
                red > 180 && green < 90 && blue < 90,
                "no frame at {x}, {y}: {red} {green} {blue}"
            );
        }
        assert!(
            unpack(mount.at(middle as usize, level as usize))[..3]
                .iter()
                .all(|ink| *ink < 8)
        );
    }

    #[test]
    fn the_frame_covers_the_corners_of_the_glass_and_shades_its_edge() {
        let glass = Glass::of(768);
        let painted = rgb(0x123456);
        let at = |column, row| framed(&glass, column, row, WHITE, painted);
        let [last, foot] =
            [glass.area.w, glass.area.h].map(|side| side as usize - 1);
        assert_eq!(
            [at(0, 0), at(last, 0), at(0, foot), at(last, foot)],
            [painted; 4]
        );
        assert_eq!(at(325, 380), WHITE);
        assert!(
            at(1, 380) < at(12, 380) && at(12, 380) < WHITE,
            "darkest at the edge"
        );
    }
}
