//! The window of the box, its three panes, and what of the tower is seen where
//! through them.
use crate::art::islands::Islands;
use crate::gfx::colour::{mix, rgb, scaled};
use crate::gfx::{Pixel, Rect, Stamp, Surface};
use crate::host::FRAME_WIDTH;
use crate::sim::tower::{ISLANDS, TOP_Y};

/// The panes, from the foot of the tower to its summit.
pub const PANES: usize = 3;

/// Where the painting is on a box as wide as the frame, and how round its
/// corners are.
const AREA: Rect = Rect::new(40, 306, 690, 802);
const CORNER: f32 = 26.0;
/// The strip of gold between two panes is this wide there.
const LEAD: f32 = 4.0;
/// The painted frame around the window, where it meets the glass.
const FRAME: Pixel = rgb(0xD41B34);
/// The glass lies behind its frame, which throws a shadow this far in, in the
/// same measure, and this dark at its edge.
const SHADOW: f32 = 26.0;
const DARKEST: f32 = 0.7;
/// The star over the window hangs into it: the column of its tip, half its
/// width at the edge, and its rows.
const TIP: (f32, f32, f32) = (383.5, 6.5, 22.0);

/// The world is this wide, in its own pixels, wraps around, and ends this far
/// down.
const WORLD_WIDTH: f32 = 256.0;
const FOOT_Y: f32 = 360.0;
const WORLD_HEIGHT: f32 = FOOT_Y - TOP_Y as f32;
/// Columns of the frame to a pixel of the world.
const COLUMNS_A_PIXEL: f32 = FRAME_WIDTH as f32 / WORLD_WIDTH;
/// No bird gets this far in a tick, in pixels of the world: one that does was
/// put there.
const CARRIED: f32 = 24.0;
/// The lamp is caught this often on its way, in pixels of the world.
const STRIDE: f32 = 0.4;

pub struct Glass {
    scale: f32,
    area: Rect,
    panes: [Rect; PANES],
}

impl Glass {
    /// The window of a box `width` pixels wide.
    pub fn of(width: usize) -> Glass {
        let scale = width as f32 / FRAME_WIDTH as f32;
        let [x, y, w, h] = [AREA.x, AREA.y, AREA.w, AREA.h]
            .map(|side| (side as f32 * scale).round() as i32);
        let lead = (LEAD * scale).round().max(2.0) as i32;
        let left_of = |pane: usize| x + pane as i32 * (w + lead) / PANES as i32;
        let panes = std::array::from_fn(|pane| {
            Rect::new(
                left_of(pane),
                y,
                left_of(pane + 1) - lead - left_of(pane),
                h,
            )
        });
        Glass { scale, area: Rect::new(x, y, w, h), panes }
    }

    /// How many times as wide as the frame the box is.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Where the window is on the box.
    pub fn area(&self) -> Rect {
        self.area
    }

    /// Where a pane is on the box.
    pub fn pane(&self, number: usize) -> Rect {
        self.panes[number]
    }

    /// How high in the tower a row of a pane is: 0 at the foot, 1 at the
    /// summit.
    pub fn height(&self, pane: usize, row: usize) -> f32 {
        (pane as f32 + 1.0 - row as f32 / self.area.h as f32) / PANES as f32
    }

    /// Where a place in the world is seen: through which pane, and where on it.
    pub fn seen(&self, [x, y]: [f32; 2]) -> Option<(usize, [f32; 2])> {
        let climbed = (FOOT_Y - y) / WORLD_HEIGHT * PANES as f32;
        let pane =
            self.panes.get(climbed as usize).filter(|_| climbed >= 0.0)?;
        let across = x.rem_euclid(WORLD_WIDTH) / WORLD_WIDTH * pane.w as f32;
        Some((
            climbed as usize,
            [across, (1.0 - climbed.fract()) * pane.h as f32],
        ))
    }

    /// The islands behind a pane, at rest, on a clear ground.
    pub fn islands_behind(&self, pane: usize, islands: &Islands) -> Surface {
        let area = self.panes[pane];
        let mut behind = Surface::new(area.w as usize, area.h as usize);
        // An island keeps its shape: it shrinks as much from top to bottom as
        // from side to side.
        let shrunk = area.w as f32 / FRAME_WIDTH as f32;
        let summit = FOOT_Y - WORLD_HEIGHT * (pane + 1) as f32 / PANES as f32;
        for (number, island) in ISLANDS.iter().enumerate() {
            let art = islands.art(number);
            let [x, y, ..] = island.rect.map(|side| side as f32);
            let [across, down] = art.offset.map(|side| side as f32 * shrunk);
            let left = (x * COLUMNS_A_PIXEL * shrunk + across).round() as i32;
            let top = ((y - summit) / WORLD_HEIGHT
                * (PANES as i32 * area.h) as f32
                + down)
                .round() as i32;
            let [width, height] = [art.cutout.width(), art.cutout.height()]
                .map(|side| (side as f32 * shrunk).round().max(1.0) as usize);
            if top < area.h && top + height as i32 > 0 {
                let picture = art.picture().resized(width, height);
                for around in [-area.w, 0, area.w] {
                    behind.stamp(&picture, left + around, top, Stamp::OVER);
                }
            }
        }
        behind
    }

    /// The tip of the star painted over the window, which hangs in front of the
    /// glass, and where on the box it goes.
    pub fn tip_of_the_star(&self, cover: &Surface) -> (Surface, [i32; 2]) {
        let [middle, half, rows] =
            [TIP.0, TIP.1, TIP.2].map(|side| side * self.scale);
        let at = [(middle - half).round() as i32, self.area.y];
        let mut tip =
            Surface::new((2.0 * half).round() as usize, rows as usize);
        for row in 0..rows as i32 {
            let reach = half * (1.0 - row as f32 / rows);
            let left = (half - reach).round() as i32;
            let part = Rect::new(
                at[0] + left,
                at[1] + row,
                (2.0 * reach).round() as i32,
                1,
            );
            tip.stamp_part(cover, part, left, row, Stamp::REPLACE);
        }
        (tip, at)
    }

    /// Lays the strips of gold between the panes.
    pub fn draw_leads(&self, cover: &mut Surface) {
        const SHADES: [Pixel; 4] =
            [rgb(0x3A2A08), rgb(0xFFDB62), rgb(0xD09A1A), rgb(0x2A1C04)];
        for pair in self.panes.windows(2) {
            let (left, width) = (pair[0].right(), pair[1].x - pair[0].right());
            for column in 0..width {
                let shade =
                    SHADES[column as usize * SHADES.len() / width as usize];
                cover.fill(
                    Rect::new(left + column, self.area.y, 1, self.area.h),
                    shade,
                );
            }
        }
    }

    /// What the frame does to a row of the glass.
    pub fn edge(&self, row: usize) -> Edge {
        let height = self.area.h as f32;
        Edge {
            up: (row as f32 + 0.5).min(height - row as f32 - 0.5),
            across: self.area.w as f32,
            corner: CORNER * self.scale,
            shadow: SHADOW * self.scale,
        }
    }
}

/// The frame around one row of the glass.
pub struct Edge {
    /// How far the row is from the top or the foot of the window, whichever is
    /// nearer.
    up: f32,
    across: f32,
    corner: f32,
    shadow: f32,
}

impl Edge {
    /// What is seen at a column of the window: `glass`, in the shadow of the
    /// frame, or behind a round corner what is `painted` there.
    pub fn around(&self, column: usize, glass: Pixel, painted: Pixel) -> Pixel {
        let side = (column as f32 + 0.5).min(self.across - column as f32 - 0.5);
        let inside = if side < self.corner && self.up < self.corner {
            self.corner - (self.corner - side).hypot(self.corner - self.up)
        } else {
            side.min(self.up)
        };
        if inside >= self.shadow {
            return glass;
        }
        if inside <= -0.5 {
            return painted;
        }
        let shade = DARKEST * (1.0 - (inside / self.shadow).max(0.0)).powi(2);
        let glass = scaled(glass, ((1.0 - shade) * 255.0) as u32) | 0xFF00_0000;
        mix(FRAME, glass, ((inside + 0.5).min(1.0) * 255.0) as u32)
    }
}

/// Swings the lamp a `share` of the way to where the bird is, the shorter way
/// around the world. Hands `caught` every place it is seen at on the way, and
/// answers where it is then.
pub fn follow(
    lamp: [f32; 2],
    bird: [f32; 2],
    share: f32,
    mut caught: impl FnMut([f32; 2]),
) -> [f32; 2] {
    let half = WORLD_WIDTH / 2.0;
    let way = [
        (bird[0] - lamp[0] + half).rem_euclid(WORLD_WIDTH) - half,
        bird[1] - lamp[1],
    ];
    if way[0].abs().max(way[1].abs()) > CARRIED {
        return bird;
    }
    let swung =
        |share: f32| [lamp[0] + way[0] * share, lamp[1] + way[1] * share];
    let strides = (way[0].hypot(way[1]) * share / STRIDE).round();
    for stride in 1..=strides as usize {
        caught(swung(share * stride as f32 / strides));
    }
    swung(share)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::WHITE;

    #[test]
    fn the_panes_fill_the_window_but_for_the_gold_between_them() {
        for width in [576, 650, 768, 1080] {
            let glass = Glass::of(width);
            let [foot, middle, summit] = [0, 1, 2].map(|pane| glass.pane(pane));
            assert_eq!(
                (foot.x, summit.right()),
                (glass.area().x, glass.area().right()),
                "{width}"
            );
            let leads = [middle.x - foot.right(), summit.x - middle.right()];
            assert!(
                leads.iter().all(|lead| (2..=6).contains(lead)),
                "{width}: {leads:?}"
            );
            assert!(
                (foot.w - summit.w).abs() <= 1
                    && (foot.w - middle.w).abs() <= 1,
                "{width}"
            );
        }
    }

    #[test]
    fn the_foot_of_the_tower_is_low_on_the_left_and_its_summit_high_on_the_right()
     {
        let glass = Glass::of(768);
        let (pane, [across, down]) = glass
            .seen([128.0, FOOT_Y - 1.0])
            .expect("the floor is in the picture");
        let rows = glass.area().h;
        assert!(
            pane == 0
                && (across - glass.pane(0).w as f32 / 2.0).abs() < 0.01
                && down > rows as f32 - 4.0
        );
        let (pane, [_, down]) = glass
            .seen([128.0, TOP_Y as f32 + 1.0])
            .expect("the summit is in the picture");
        assert!(pane == 2 && down < 4.0);
        assert!(
            glass.seen([0.0, FOOT_Y + 1.0]).is_none()
                && glass.seen([0.0, TOP_Y as f32 - 1.0]).is_none()
        );
        assert_eq!(
            (glass.height(0, rows as usize), glass.height(2, 0)),
            (0.0, 1.0)
        );
    }

    #[test]
    fn what_leaves_a_pane_at_its_top_enters_the_next_at_its_foot() {
        let glass = Glass::of(768);
        let edge = FOOT_Y - WORLD_HEIGHT / 3.0;
        let [(below, [_, low]), (above, [_, high])] =
            [edge + 0.01, edge - 0.01]
                .map(|y| glass.seen([9.0, y]).expect("inside the tower"));
        assert!(
            below == 0
                && above == 1
                && low < 0.1
                && high > glass.area().h as f32 - 0.1
        );
    }

    #[test]
    fn the_lamp_swings_the_shorter_way_around_the_world() {
        let mut seen = Vec::new();
        let lamp =
            follow([254.0, 0.0], [2.0, 0.0], 0.5, |place| seen.push(place));
        assert_eq!(
            lamp,
            [256.0, 0.0],
            "over the edge, not back across the world"
        );
        assert!(
            seen.len() >= 4
                && seen.iter().all(|place| (254.0..=256.0).contains(&place[0]))
        );
        assert_eq!(seen.last(), Some(&lamp));
    }

    #[test]
    fn a_bird_that_is_put_somewhere_leaves_no_light_on_the_way() {
        let lamp = follow([10.0, 300.0], [90.0, 300.0], 0.5, |_| {
            panic!("nothing flew there")
        });
        assert_eq!(lamp, [90.0, 300.0]);
    }

    #[test]
    fn the_frame_covers_the_corners_of_the_glass_and_shades_its_edge() {
        let glass = Glass::of(768);
        let painted = rgb(0x123456);
        let at = |column, row| glass.edge(row).around(column, WHITE, painted);
        let [last, foot] =
            [glass.area().w, glass.area().h].map(|side| side as usize - 1);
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
