//! The wings on either side of the medallion. They beat as the player's do: the left with the left thumb, the
//! right with the right.
use super::pictures::SCALE;
use crate::gfx::{Cutout, Rect, Stamp, Surface};
use crate::ui::palette::INK;
use crate::ui::pixel_art::painted;
use crate::ui::theme::Theme;

/// The left wing in one pose of its beat, and the row of its art where it joins the medallion: that is the last
/// column. The right wing is its mirror image.
struct Pose {
    art: &'static [&'static str],
    root: i32,
}

#[rustfmt::skip]
const DOWN: Pose = Pose {
    root: 5,
    art: &[
        "                        kkkk    ",
        "                    kkkkWWWWkkkk",
        "                  kkWWWWWWWWWWWW",
        "                kkWWWWWWWWWWWWWW",
        "              kkWWWWWAAAAAAAAAWW",
        "             kBWWWWAAAAAAAAAAAAA",
        "            kBBAAAAAACCBCCBCAAAA",
        "          kkBBBBAACCCCCBCBBCBCCA",
        "         kABBBCCCCCCBCBBCABCAABk",
        "        kAAABCCCCCCABCABBABBAABk",
        "       kAAABBCBCABAABAABAABkAAk ",
        "      kWAABBABAABAABBAABAABkWWk ",
        "     kWWBBWABWABkAABkWBkWWAkkWk ",
        "     kWAkWWAkWAkWWAkWWAkkWk  k  ",
        "      kkkWkkWWkkWWk kWk  k      ",
        "         k  kk  kk   k          ",
    ],
};

#[rustfmt::skip]
const LEVEL: Pose = Pose {
    root: 8,
    art: &[
        "           kkkkkkkkkkkkkk       ",
        "     kkkkkkBBBBWWWWWWWWWWkkk    ",
        "   kkAAAAABBBBWWWWWWWWWWWWWWkk  ",
        "  kWWAAAAABBBBAAAAAAAAAWWWWWWWkk",
        "  kAABBBBBCCCCCAAAAAAAAAAAWWWWWW",
        "   kkWWWAABBCCCBCCCBCCBAAAAAWWWW",
        "    kWAABBBAAABCCBBCCBBCBAAAAWWW",
        "     kkkkWWABBBAAACCABCCBBCAAAAW",
        "       kWWABkkAABBAAABCABCCBAAAA",
        "        kkkkkWABBkAABBAAABAABCAA",
        "           kWWAkkWAABkAABkAABkkA",
        "            kkk kWWBkkWABkAABk k",
        "                kWAk kWAkkWWk   ",
        "                 kk  kWk kWWk   ",
        "                      k   kk    ",
    ],
};

#[rustfmt::skip]
const UP: Pose = Pose {
    root: 16,
    art: &[
        "     kAAAAAABkk                 ",
        "      kBBAAABBBkk               ",
        "     kWWABBCBBBBBkkk            ",
        "      kABAACCCBBWWWWkkk         ",
        "       kkBBBBCCWWWWWWWWk        ",
        "       kWWAACCCCAAAAWWWWkk      ",
        "      kWWWAAAAABCAAAAWWWWWk     ",
        "       kkkkBBBBCCCCAAAAWWWWk    ",
        "          kkWAAAABBCCAAAWWWWk   ",
        "         kWWWAABBCCCCBAAAAWWWkk ",
        "         kWWABBBkkAABBCCAAAWWWWk",
        "          kkkkkkAAAACCCBBAAWWWWk",
        "              kWAABBBkBBBCAAAWWW",
        "             kWWWBBkkAABCCBAAWWW",
        "              kAkkkkAAABCBBAAAWW",
        "               k  kWWABkkAACAAAA",
        "                  kWWAkkAAABkAAA",
        "                  kWkk kWABk kAA",
        "                   k   kWWAk  kA",
        "                       kWAk    k",
        "                        kk      ",
    ],
};

const POSES: [Pose; 3] = [DOWN, LEVEL, UP];
/// A beat goes down, through level and up: how many ticks after the flap each of the poses ends. Then the wings are
/// level again.
const BEAT: [u32; 3] = [5, 8, 13];
const AT_REST: usize = 1;
/// From the middle of the medallion to where the wings join it.
const ROOTS: (i32, i32) = (48, 44);

pub struct Wings {
    /// The poses of the left wing.
    poses: [Cutout; 3],
}

impl Wings {
    pub fn new(theme: &Theme) -> Wings {
        let colour_of = |ink| match ink {
            b'W' => theme.feathers[0],
            b'A' => theme.feathers[1],
            b'B' => theme.feathers[2],
            b'C' => theme.feathers[3],
            _ => INK,
        };
        Wings { poses: POSES.map(|pose| Cutout::of(painted(pose.art, SCALE, colour_of))) }
    }

    /// Draws the wings of a medallion whose middle is at (`x`, `y`), so many ticks `since` the player beat the
    /// left one and the right.
    pub fn draw(&self, frame: &mut Surface, (x, y): (i32, i32), since: [u32; 2]) {
        let whole = Rect::of(frame);
        for (since, mirrored) in since.into_iter().zip([false, true]) {
            let pose = BEAT.iter().position(|end| since < *end).unwrap_or(AT_REST);
            let (wing, top) = (&self.poses[pose], y + ROOTS.1 - POSES[pose].root * SCALE);
            let left = if mirrored { x + ROOTS.0 } else { x - ROOTS.0 - wing.picture().width() as i32 };
            frame.lay(wing, left, top, Stamp::OVER.mirrored(mirrored), whole);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;
    use crate::save::Plumage;

    #[test]
    fn every_pose_joins_the_medallion_with_its_last_column() {
        for pose in &POSES {
            assert!(pose.art.iter().all(|row| row.len() == pose.art[0].len()));
            assert_ne!(pose.art[pose.root as usize].as_bytes().last(), Some(&b' '));
        }
    }

    #[test]
    fn each_wing_beats_by_itself_and_comes_to_rest() {
        let wings = Wings::new(&Theme::of(Plumage::Blue));
        let drawn = |since| {
            let mut frame = Surface::filled(400, 240, BLACK);
            wings.draw(&mut frame, (200, 100), since);
            frame
        };
        let half = |frame: &Surface, side: usize| frame.part(Rect::new(200 * side as i32, 0, 200, 240));
        let (rest, beating) = (drawn([99, 99]), drawn([0, 99]));
        assert_ne!(half(&rest, 0), half(&beating, 0));
        assert_eq!(half(&rest, 1), half(&beating, 1));
        assert_eq!(drawn([BEAT[2], 99]), rest);
        let poses = [0, BEAT[0], BEAT[1]].map(|since| drawn([since, since]));
        assert!(poses[0] != poses[1] && poses[1] != poses[2] && poses[2] != poses[0]);
        assert_eq!(poses[1], rest, "a beat passes through the pose at rest");
    }
}
