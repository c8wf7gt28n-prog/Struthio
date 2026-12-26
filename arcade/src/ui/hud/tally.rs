//! What the HUD counts: the lives that are left, beside a helmet, and the rivals unseated, beside crossed lances.
//!
//! Under each count are lamps. There is one for every life a player can have, and they go out as lives are lost. Under
//! the rivals, one is lit for each that is about now, in the colours it wears, and a pale one for an egg.
use super::pictures;
use super::write_name;
use crate::gfx::colour::{mix, rgb};
use crate::gfx::{Align, Lettering, Pixel, Rect, Stamp, Surface};
use crate::sim::State;
use crate::sim::rules::MAX_LIVES;
use crate::sim::state::{Actor, Class, Life};
use crate::ui::palette::{GOLD, GOLD_PALE, INK, LAVA, LAVA_PALE, WHITE};

/// Fewer lives than this and their count turns the colour of lava.
const FEW_LIVES: i64 = 3;
/// Rows from the top of the glass to the middle of its pictures, to the middle of its figures, and to its lamps.
const PICTURES: i32 = 24;
const FIGURES: i32 = 19;
const LAMPS: i32 = 37;
/// Columns between a picture and its figures.
const APART: i32 = 6;
/// The figures' shade at their foot, where they are white at the top.
const STEEL: Pixel = rgb(0x8FA9E0);
/// A lamp, from one lamp to the next, and one that is out.
const LAMP: Rect = Rect::new(0, 0, 6, 4);
const LAMP_STEP: (i32, i32) = (8, 6);
const UNLIT: Pixel = rgb(0x22345F);
/// A count shakes from side to side as its news grows older by so much.
const SHAKE: u32 = 17;
/// An egg about to hatch blinks: the ticks its lamp is on, and then off.
const HATCHING_BLINK: i64 = 6;

pub struct Tally {
    helmet: Surface,
    lances: Surface,
}

/// How fresh the news is of what is counted, of 255.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct News {
    /// A life lost or won, and which of the two it was.
    pub life: u32,
    pub lost: bool,
    /// A rival unseated.
    pub rival: u32,
}

/// One count, ready to draw.
struct Count<'a> {
    name: &'a str,
    picture: &'a Surface,
    number: i64,
    /// The colours of its figures, at the top and at the foot.
    inks: [Pixel; 2],
    lamps: Vec<Pixel>,
    lamps_a_row: usize,
    /// It stands a little aside: it is being shaken.
    shakes: bool,
}

impl Tally {
    pub fn new() -> Tally {
        Tally { helmet: pictures::helmet(), lances: pictures::lances() }
    }

    /// Draws both counts on the glass of a plate, with their names on row `names`, in the edge of its frame.
    pub fn draw(&self, frame: &mut Surface, glass: Rect, names: i32, state: &State, beat: f32, news: &News) {
        for (count, column) in [self.lives(state, beat, news), self.rivals(state, news)].into_iter().zip(0..) {
            let half = Rect::new(glass.x + glass.w / 2 * column, glass.y, glass.w / 2, glass.h);
            draw_count(frame, half, names, &count);
        }
    }

    fn lives(&self, state: &State, beat: f32, news: &News) -> Count<'_> {
        let left = state.lives.clamp(0, MAX_LIVES);
        let throb = (beat.clamp(0.0, 1.0) * 255.0) as u32;
        let few = left < FEW_LIVES;
        let resting = if few { [mix(LAVA, LAVA_PALE, throb), LAVA] } else { [WHITE, STEEL] };
        let fresh = if news.lost { LAVA } else { GOLD_PALE };
        let lamp = if few { mix(LAVA, LAVA_PALE, throb) } else { GOLD };
        Count {
            name: "JOUSTS",
            picture: &self.helmet,
            number: left,
            inks: resting.map(|ink| mix(ink, fresh, news.life)),
            lamps: (0..MAX_LIVES).map(|life| if life < left { lamp } else { UNLIT }).collect(),
            lamps_a_row: 6,
            shakes: news.lost && news.life / SHAKE % 2 == 1,
        }
    }

    fn rivals(&self, state: &State, news: &News) -> Count<'_> {
        let about = state.actors.iter().map(|actor| colours_of(actor, state.tick));
        let room = state.rules().cap.max(0) as usize;
        Count {
            name: "RIVALS",
            picture: &self.lances,
            number: state.climb.kills,
            inks: [WHITE, STEEL].map(|ink| mix(ink, GOLD, news.rival)),
            lamps: about.chain(std::iter::repeat(UNLIT)).take(room).collect(),
            lamps_a_row: 4,
            shakes: false,
        }
    }
}

/// The lamp of a rival, or of what is left of it.
fn colours_of(actor: &Actor, tick: i64) -> Pixel {
    match (actor.life, actor.class) {
        (Life::Hatching, _) if tick / HATCHING_BLINK % 2 == 1 => UNLIT,
        (Life::Dismounted | Life::Egg | Life::Hatching, _) => rgb(0xD8FBFF),
        (_, Class::Bounder) => rgb(0xD0925A),
        (_, Class::Hunter) => rgb(0xF4412F),
        (_, Class::Shadow) => rgb(0xA766FF),
    }
}

fn draw_count(frame: &mut Surface, half: Rect, names: i32, count: &Count) {
    let middle = half.x + half.w / 2;
    let name = Lettering::plain(2, GOLD_PALE);
    write_name(frame, count.name, middle - name.width(count.name) / 2, names, GOLD_PALE);

    // Three figures are written smaller.
    let scale = if count.number > 99 { 3 } else { 4 };
    let figures = Lettering::plain(scale, WHITE).shaded(count.inks[0], count.inks[1]).chiselled().shadowed(INK);
    let words = format!("{:02}", count.number);
    let lamps = LAMP_STEP.0 * count.lamps_a_row as i32 - (LAMP_STEP.0 - LAMP.w);
    let Rect { w: across, h: down, .. } = Rect::of(count.picture);
    // A life lost shakes its count.
    let shake = if count.shakes { APART / 2 } else { 0 };
    let left = middle - (across + APART + figures.width(&words).max(lamps)) / 2 + shake;
    let column = left + across + APART;
    frame.stamp(count.picture, left, half.y + PICTURES - down / 2, Stamp::OVER);
    frame.write(&words, column, half.y + FIGURES - figures.height() / 2, Align::Left, &figures);
    for (n, colour) in count.lamps.iter().enumerate() {
        let (along, row) = ((n % count.lamps_a_row) as i32, (n / count.lamps_a_row) as i32);
        let lamp = LAMP.moved(column + along * LAMP_STEP.0, half.y + LAMPS + row * LAMP_STEP.1);
        let gleam = if *colour == UNLIT { UNLIT } else { mix(*colour, WHITE, 120) };
        frame.shade(lamp, gleam, *colour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;
    use crate::sim::state::{Body, Ghost, Kind};

    const GLASS: Rect = Rect::new(12, 18, 198, 48);

    fn drawn(state: &State, news: &News) -> Surface {
        let mut frame = Surface::filled(222, 84, BLACK);
        Tally::new().draw(&mut frame, GLASS, 5, state, 0.0, news);
        frame
    }

    fn rival(class: Class, life: Life) -> Actor {
        Actor {
            id: 1,
            kind: Kind::Rival,
            class,
            ghost: Ghost::Clyde,
            tier: 1,
            life,
            body: Body::default(),
            facing: 1,
            phase: 0,
            timer: 0,
            rng_draws: 0,
            awarded: Some(false),
        }
    }

    fn lamps_out(count: &Count) -> usize {
        count.lamps.iter().filter(|lamp| **lamp == UNLIT).count()
    }

    #[test]
    fn a_lamp_goes_out_for_every_life_lost() {
        let (tally, mut state) = (Tally::new(), State::new(7));
        for lives in 0..=MAX_LIVES {
            state.lives = lives;
            let count = tally.lives(&state, 0.0, &News::default());
            assert_eq!((count.number, count.lamps.len() - lamps_out(&count)), (lives, lives as usize));
        }
    }

    #[test]
    fn a_lamp_is_lit_for_every_rival_about_and_says_which_it_is() {
        let (tally, mut state) = (Tally::new(), State::new(7));
        assert_eq!(lamps_out(&tally.rivals(&state, &News::default())), 3, "three at most in the first round");
        state.actors = vec![rival(Class::Bounder, Life::Mounted), rival(Class::Shadow, Life::Egg)];
        let count = tally.rivals(&state, &News::default());
        assert_eq!(lamps_out(&count), 1);
        assert_ne!(count.lamps[0], count.lamps[1]);
        state.actors = vec![rival(Class::Hunter, Life::Mounted); 9];
        assert_eq!(tally.rivals(&state, &News::default()).lamps.len(), 3, "never more lamps than there is room for");
    }

    #[test]
    fn an_egg_about_to_hatch_blinks() {
        let hatching = rival(Class::Bounder, Life::Hatching);
        let shown = [0, HATCHING_BLINK].map(|tick| colours_of(&hatching, tick));
        assert_eq!((shown[0] == UNLIT, shown[1] == UNLIT), (false, true));
    }

    #[test]
    fn everything_stays_on_the_glass_but_the_names() {
        let mut state = State::new(40);
        (state.climb.round, state.climb.kills) = (40, 99);
        state.actors = vec![rival(Class::Hunter, Life::Mounted); 8];
        let frame = drawn(&state, &News { life: 255, lost: true, rival: 255 });
        for (y, row) in frame.rows().enumerate().skip(GLASS.y as usize + 4) {
            for (x, pixel) in row.iter().enumerate() {
                assert!(*pixel == BLACK || GLASS.contains(x as i32, y as i32), "({x}, {y})");
            }
        }
    }
}
