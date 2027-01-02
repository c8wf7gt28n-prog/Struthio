//! The lives that are left, on the right of the HUD, and the player's own jouster
//! beside them. A life lost shakes the figure and the jouster reels; with one
//! won it lands. The last of them are the colour of lava.
use super::{FIGURES, FIGURES_AT, MARGIN, Notes, Since};
use crate::art::riders::{Action, Pose, Rider};
use crate::gfx::colour::{mix, of_255};
use crate::gfx::{Stamp, Surface};
use crate::host::FRAME_WIDTH;
use crate::sim::state::Side;
use crate::ui::palette::{CREAM, GOLD, LAVA, LAVA_PALE};
use crate::ui::theme::Theme;

/// The figure ends here where there is a button beside it.
const BEFORE_THE_BUTTON: i32 = 690;
/// The jouster: how large it is beside those in the tower, how far the middle
/// of its feet is from the figure, and the row it stands on.
const JOUSTER_SHARE: f32 = 0.75;
const JOUSTER_AHEAD: i32 = 50;
const JOUSTER_AT: i32 = 56;

/// Fewer lives than this and the figure turns the colour of lava.
const FEW_LIVES: i64 = 3;
/// Ticks for which a life lost or won is seen. The jouster reels from one lost
/// for so many of them, and then finds its feet.
const LIFE_TICKS: u32 = 45;
const REELING_TICKS: u32 = 15;
/// A lost life shakes the figure by so much, from side to side as its news
/// grows older by so much.
const SHAKES_BY: i32 = 4;
const SHAKE: u32 = 17;

pub struct Lives {
    /// The player's own bird and rider, made small.
    jouster: Rider,
    left: i64,
    /// Since there were more or fewer, and whether there were fewer.
    changed: Since,
    lost: bool,
}

impl Lives {
    pub fn new(theme: &Theme) -> Lives {
        let jouster = Rider::of_the_player(&theme.feathers, JOUSTER_SHARE);
        Lives { jouster, left: 0, changed: Since::LONG_AGO, lost: false }
    }

    pub fn dress(&mut self, theme: &Theme) {
        self.jouster = Rider::of_the_player(&theme.feathers, JOUSTER_SHARE);
    }

    pub fn begin(&mut self, left: i64) {
        (self.left, self.changed) = (left, Since::LONG_AGO);
    }

    pub fn tick(&mut self, left: i64) {
        self.changed.tick(left != self.left);
        if left != self.left {
            self.lost = left < self.left;
            self.left = left;
        }
    }

    pub fn draw(&self, frame: &mut Surface, notes: &Notes) {
        let news = self.changed.fresh(LIFE_TICKS);
        let resting = if self.left < FEW_LIVES {
            mix(LAVA, LAVA_PALE, of_255(notes.beat))
        } else {
            CREAM
        };
        let ink = mix(resting, if self.lost { LAVA } else { GOLD }, news);
        let mut end = if notes.touch {
            BEFORE_THE_BUTTON
        } else {
            FRAME_WIDTH as i32 - MARGIN
        };
        if self.lost && news / SHAKE % 2 == 1 {
            end += SHAKES_BY;
        }
        let (figure, [large, _]) = (self.left.to_string(), &FIGURES);
        frame.write(&figure, (end, FIGURES_AT), large.right(ink));
        let feet = (end - large.width(&figure) - JOUSTER_AHEAD, JOUSTER_AT);
        let jouster = self.jouster.picture(self.bearing());
        jouster.draw(frame, feet, Side::Right, Stamp::OVER);
    }

    /// How the jouster holds itself: it stands at rest, unless a life was just
    /// won, when it lands with its wings thrown up, or lost, when it reels
    /// before it does.
    fn bearing(&self) -> Pose {
        let reeling = if self.lost { REELING_TICKS } else { 0 };
        let share = |ticks: u32, of: u32| f64::from(ticks) / f64::from(of);
        match self.changed.0 {
            since if since < reeling => Action::Reel.at(share(since, reeling)),
            since if since < LIFE_TICKS => {
                Action::Land.at(share(since - reeling, LIFE_TICKS - reeling))
            }
            _ => Pose::IDLE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Rect;
    use crate::gfx::colour::BLACK;
    use crate::save::Plumage;

    fn lives(left: i64) -> Lives {
        let mut lives = Lives::new(&Theme::of(Plumage::Azure));
        lives.begin(left);
        lives
    }

    fn drawn(lives: &Lives, beat: f32) -> Surface {
        let notes = Notes {
            beat,
            moon_turn: 0.2,
            lively: true,
            touch: true,
            pausable: true,
            to_beat: None,
        };
        let mut frame = Surface::filled(FRAME_WIDTH, 112, BLACK);
        lives.draw(&mut frame, &notes);
        frame.part(Rect::new(560, 0, 140, JOUSTER_AT))
    }

    #[test]
    fn a_life_lost_shakes_and_the_last_lives_are_red() {
        let mut shaken = lives(6);
        shaken.tick(5);
        let news: Vec<Surface> = std::iter::repeat_with(|| {
            shaken.tick(5);
            drawn(&shaken, 0.5)
        })
        .take(LIFE_TICKS as usize + 1)
        .collect();
        let quiet = drawn(&lives(5), 0.5);
        assert!(news[0] != quiet && news[LIFE_TICKS as usize] == quiet);
        let reds = |left| {
            let shown = drawn(&lives(left), 0.0);
            shown.pixels().iter().filter(|pixel| **pixel == LAVA).count()
        };
        assert!(reds(FEW_LIVES) == 0 && reds(FEW_LIVES - 1) > 100);
    }

    #[test]
    fn the_jouster_reels_from_a_life_lost_lands_with_one_won_and_then_stands_still()
     {
        let mut lives = lives(6);
        assert_eq!(lives.bearing(), Pose::IDLE);
        for (left, at_first) in [(5, Action::Reel), (6, Action::Land)] {
            let poses: Vec<Pose> = std::iter::repeat_with(|| {
                lives.tick(left);
                lives.bearing()
            })
            .take(LIFE_TICKS as usize + 1)
            .collect();
            assert_eq!(poses[0].action, at_first);
            assert_eq!(
                poses[LIFE_TICKS as usize - 1],
                Action::Land.at(1.0),
                "on its feet"
            );
            assert_eq!(poses[LIFE_TICKS as usize], Pose::IDLE);
        }
    }
}
