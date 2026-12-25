//! The pictures on the controls: a wing in its ring, and the arrow over the
//! word BOTH. They are pixel art and are kept as they were drawn, a letter to
//! a pixel. Each letter is an ink, and a [`Theme`] says what colour it is:
//!
//! | ink       | is                                                        |
//! |-----------|-----------------------------------------------------------|
//! | `W A B C` | the feathers, from their lit tips to their roots          |
//! | `Y G g`   | the metal of rings and letters: lit, plain and shaded     |
//! | `S s`     | the sparks that cross the ring, bright and dim            |
//! | `. R r`   | the dark inside the ring, and the rain that falls through |
//! | `o`       | a dash of the gauge around the ring                       |
use std::f32::consts::TAU;

use super::theme::Theme;
use crate::gfx::{Pixel, Rect, Surface};

/// The left wing. The right wing is its mirror image.
#[rustfmt::skip]
const WING: [&str; 41] = [
    "                  s G s                  ",
    "                    G                    ",
    "                  s S so                 ",
    "               oo   Y   o o              ",
    "            oo    YYYYY    o             ",
    "          o    YYYY S YYYY   oo          ",
    "         o  YYY     S     YYY  o         ",
    "           YY  ggg  G  ggg  YY  o        ",
    "       o  Y  gg ....R.... gg  Y  o       ",
    "      o  Y  g ...........r. g  Y         ",
    "        Y  g........R........g  Y  o     ",
    "     o G  g...................g  G o     ",
    "    o GG g.W........R..........g GG      ",
    "      G g .WWW................. g G o    ",
    "   o  G g...WWWWA...R...........g G  o   ",
    "   o G g ....WWAAAAAA........... g G o   ",
    "   o G g......WAAAAAABBBBB.......g G     ",
    "     G g.......AAAAAABBBBBBC.....g G  o  ",
    "s s GG  .........AAABBBBBBBCC....  GG s s",
    "    G   ....WW.......BBBBBCCCC.r.   G    ",
    "GGSYGSSG....WWWWA...R......CCCCr.GSSGYSGG",
    "    G   .....WWWAAAAA...r....CCr.   G    ",
    "s s GG  ......WWAAAAABBBB..r...r.  GG s s",
    "  o  G g........AAAABBBBBCCr...r.g G     ",
    "     G g.......W...ABBBBBCCC...r.g G o   ",
    "   o G g ......WWWA......CCCC... g G o   ",
    "   o  G g.......WAAAAB.....CC...g G  o   ",
    "    o G g .......AAABBBBC..r... g G      ",
    "      GG g.........ABBBCCC.....g GG o    ",
    "     o G  g............CCC....g  G o     ",
    "     o  G  g........R........g  G        ",
    "         G  g ............. g  G  o      ",
    "       o  G  gg ....R.... gg  G  o       ",
    "        o  GG  ggg  G  ggg  GG           ",
    "         o  GGG     S     GGG  o         ",
    "          oo   GGGG S GGGG    o          ",
    "             o    GGGGG    oo            ",
    "              o o   Y   oo               ",
    "                 os S s                  ",
    "                    G                    ",
    "                  s G s                  ",
];

/// The arrow that means both wings, beaten as one.
#[rustfmt::skip]
const BOTH: [&str; 25] = [
    "              G              ",
    "              W              ",
    "             WWW             ",
    "            WWWWW            ",
    "           SSSSSSS           ",
    "          SSSSSSSSS          ",
    "           s SSS s           ",
    "           s sss s s         ",
    "          Gs sss s s         ",
    "          G  sss  G          ",
    "         s  SsssS G          ",
    "         s  S   S            ",
    "                             ",
    "   YYYY   YYY  YYYYY Y   Y   ",
    "   Y   Y Y   Y   Y   Y   Y   ",
    "   Y   Y Y   Y   Y   Y   Y   ",
    "   YYYY  Y   Y   Y   YYYYY   ",
    "   G   G G   G   G   G   G   ",
    "   G   G G   G   G   G   G   ",
    "   GGGG   GGG    G   G   G   ",
    "                             ",
    "                             ",
    " GG GGG GGG Ggg GGG GGG GGG  ",
    "              S              ",
    "              G              ",
];

/// The width and height of the wing's picture, in pixels of the art.
pub const WING_SIDE: i32 = WING.len() as i32;
pub const BOTH_WIDTH: i32 = BOTH[0].len() as i32;
pub const BOTH_HEIGHT: i32 = BOTH.len() as i32;

/// The left wing with each pixel of its art `scale` pixels square, and the dashes of its gauge dark.
pub fn wing(theme: &Theme, scale: i32) -> Surface {
    painted(&WING, theme, scale)
}

/// The arrow for both wings, likewise.
pub fn both(theme: &Theme, scale: i32) -> Surface {
    painted(&BOTH, theme, scale)
}

fn painted(art: &[&str], theme: &Theme, scale: i32) -> Surface {
    let mut picture = Surface::new(art[0].len() * scale as usize, art.len() * scale as usize);
    for (x, y, ink) in inked(art) {
        picture.fill(Rect::new(x * scale, y * scale, scale, scale), colour_of(ink, theme));
    }
    picture
}

/// Every pixel of the art that is not clear: where it is, and its ink.
fn inked<'a>(art: &'a [&str]) -> impl Iterator<Item = (i32, i32, u8)> + 'a {
    (0..)
        .zip(art)
        .flat_map(|(y, row)| (0..).zip(row.bytes()).map(move |(x, ink)| (x, y, ink)))
        .filter(|dot| dot.2 != b' ')
}

fn colour_of(ink: u8, theme: &Theme) -> Pixel {
    match ink {
        b'W' => theme.feathers[0],
        b'A' => theme.feathers[1],
        b'B' => theme.feathers[2],
        b'C' => theme.feathers[3],
        b'Y' => theme.metal[0],
        b'G' => theme.metal[1],
        b'g' => theme.metal[2],
        b'S' => theme.sparks[0],
        b's' => theme.sparks[1],
        b'R' => theme.rain[0],
        b'r' | b'o' => theme.rain[1],
        _ => theme.well,
    }
}

/// One dash of the gauge around the left wing's ring. The right wing's gauge is its mirror image.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Dash {
    /// Its place in the wing's art.
    pub x: i32,
    pub y: i32,
    /// How far round the ring it is, from 0 at the top, anticlockwise, to 1: it is lit while more than
    /// this share of the wing's strength is left.
    pub along: f32,
}

/// The dashes of the gauge in order round the ring: it goes dark from the far end as a wing tires.
pub fn gauge() -> Vec<Dash> {
    let middle = WING_SIDE / 2;
    let turned = |x: i32, y: i32| ((middle - x) as f32).atan2((middle - y) as f32).rem_euclid(TAU) / TAU;
    let mut dashes: Vec<Dash> =
        inked(&WING).filter(|dot| dot.2 == b'o').map(|(x, y, _)| Dash { x, y, along: turned(x, y) }).collect();
    dashes.sort_by(|a, b| a.along.total_cmp(&b.along));
    dashes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::Plumage;

    #[test]
    fn the_art_is_drawn_square_and_in_inks_that_exist() {
        for (art, width) in [(&WING[..], WING_SIDE), (&BOTH[..], BOTH_WIDTH)] {
            assert!(art.iter().all(|row| row.len() as i32 == width), "every row is as wide as the first");
            assert!(inked(art).all(|dot| b"WABCYGgSs.Rro".contains(&dot.2)));
        }
    }

    #[test]
    fn a_picture_is_its_art_at_the_scale_asked_for() {
        let theme = Theme::of(Plumage::Blue);
        let picture = wing(&theme, 3);
        assert_eq!((picture.width() as i32, picture.height() as i32), (3 * WING_SIDE, 3 * WING_SIDE));
        assert_eq!(picture.at(0, 0), 0, "clear outside the ring");
        let top_of_the_cross = (3 * 20 + 1, 3 + 1);
        assert_eq!(picture.at(top_of_the_cross.0, top_of_the_cross.1), theme.metal[1]);
    }

    #[test]
    fn the_gauge_runs_the_whole_way_round_from_the_top() {
        let gauge = gauge();
        assert_eq!(gauge.len(), 56, "as many dashes as the old game's");
        assert!(gauge.iter().all(|dash| (0.0..1.0).contains(&dash.along)));
        assert!(gauge.is_sorted_by(|dash, next| dash.along <= next.along));
        let left_of_the_top = gauge.iter().find(|dash| (dash.x, dash.y) == (16, 3)).expect("a dash of the art");
        let right_of_the_top = gauge.iter().find(|dash| (dash.x, dash.y) == (24, 3)).expect("a dash of the art");
        assert!(left_of_the_top.along < 0.1 && right_of_the_top.along > 0.9);
    }
}
