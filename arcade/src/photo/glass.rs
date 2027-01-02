//! The window of the box, its three panes, and what of the tower is seen where
//! through them.
use crate::art::islands::Islands;
use crate::gfx::{Point, Rect, Stamp, Surface};
use crate::host::FRAME_WIDTH;
use crate::sim::rules::{PIXEL, WORLD_WIDTH};
use crate::sim::tower::{ISLANDS, TOP_Y};
use crate::view::camera::{ACROSS, FLOOR_TOP, SCREEN};
use std::array::from_fn;

/// The panes, from the foot of the tower to its summit.
pub const PANES: usize = 3;

/// Where the window is on a box as wide as the frame, and how wide there the
/// strips of gold between its panes are.
const WINDOW: Rect = Rect::new(40, 306, 690, 802);
const LEAD_WIDTH: f32 = 4.0;

/// The world is this wide, in its own pixels, and ends this far down: at the
/// foot of the screen when the camera is at the floor.
pub const WORLD_WIDE: f32 = WORLD_WIDTH as f32;
const FOOT_Y: f32 = ((FLOOR_TOP + SCREEN) / PIXEL) as f32;
const WORLD_HEIGHT: f32 = FOOT_Y - TOP_Y as f32;

pub struct Glass {
    /// How many times as wide as the frame the box is.
    pub scale: f32,
    /// Where the window is on the box, and where its panes are.
    pub area: Rect,
    pub panes: [Rect; PANES],
}

impl Glass {
    /// The window of a box `width` pixels wide.
    pub fn of(width: usize) -> Glass {
        let scale = width as f32 / FRAME_WIDTH as f32;
        let area = enlarged(WINDOW, scale);
        let lead = (LEAD_WIDTH * scale).round() as i32;
        let left_of =
            |pane: usize| area.x + pane as i32 * (area.w + lead) / PANES as i32;
        let panes = from_fn(|pane| {
            let (left, next) = (left_of(pane), left_of(pane + 1));
            Rect::new(left, area.y, next - lead - left, area.h)
        });
        Glass { scale, area, panes }
    }

    /// How high in the tower a row of a pane is: 0 at the foot, 1 at the
    /// summit.
    pub fn height(&self, pane: usize, row: usize) -> f32 {
        (pane as f32 + 1.0 - row as f32 / self.area.h as f32) / PANES as f32
    }

    /// Where a place in the world is seen: through which pane, and where on it.
    pub fn seen(&self, [x, y]: Point) -> Option<(usize, Point)> {
        let climbed = (FOOT_Y - y) / WORLD_HEIGHT * PANES as f32;
        if !(0.0..PANES as f32).contains(&climbed) {
            return None;
        }
        let pane = climbed as usize;
        let Rect { w, h, .. } = self.panes[pane];
        let across = x.rem_euclid(WORLD_WIDE) / WORLD_WIDE * w as f32;
        Some((pane, [across, (1.0 - climbed.fract()) * h as f32]))
    }

    /// The islands behind a pane, at rest, on a clear ground.
    pub fn islands_behind(&self, pane: usize, islands: &Islands) -> Surface {
        let Rect { w, h, .. } = self.panes[pane];
        let mut behind = Surface::new(w as usize, h as usize);
        // An island keeps its shape: it shrinks as much from top to bottom as
        // from side to side.
        let shrunk = w as f32 / FRAME_WIDTH as f32;
        let summit = FOOT_Y - WORLD_HEIGHT * (pane + 1) as f32 / PANES as f32;
        for (number, island) in ISLANDS.iter().enumerate() {
            let art = islands.art(number);
            let [x, y, ..] = island.rect.map(|side| side as f32);
            let [across, down] = art.offset.map(|side| side as f32 * shrunk);
            let left = x * ACROSS as f32 * shrunk + across;
            let top =
                (y - summit) / WORLD_HEIGHT * (PANES as i32 * h) as f32 + down;
            let (left, top) = (left.round() as i32, top.round() as i32);
            let [width, height] = [art.cutout.width(), art.cutout.height()]
                .map(|side| (side as f32 * shrunk).round() as usize);
            if top < h && top + height as i32 > 0 {
                let picture = art.cutout.picture().resized(width, height);
                for around in [-w, 0, w] {
                    behind.stamp(&picture, (left + around, top), Stamp::OVER);
                }
            }
        }
        behind
    }
}

/// A rectangle of a box as wide as the frame, on one `scale` times as wide.
pub fn enlarged(Rect { x, y, w, h }: Rect, scale: f32) -> Rect {
    let [x, y, w, h] =
        [x, y, w, h].map(|side| (side as f32 * scale).round() as i32);
    Rect::new(x, y, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panes_fill_the_window_but_for_the_gold_between_them() {
        for width in [576, 650, 768, 1080] {
            let glass = Glass::of(width);
            let [foot, middle, summit] =
                [0, 1, 2].map(|pane| glass.panes[pane]);
            assert_eq!(
                (foot.x, summit.right()),
                (glass.area.x, glass.area.right()),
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
        let rows = glass.area.h;
        assert!(
            pane == 0
                && (across - glass.panes[0].w as f32 / 2.0).abs() < 0.01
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
                && high > glass.area.h as f32 - 0.1
        );
    }
}
