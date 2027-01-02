//! The art and the sounds being made ready, a piece each frame: the title
//! first, to be looked at meanwhile.
use super::arcade::Arcade;
use super::cabinet::Cabinet;
use crate::audio::Instrument;
use crate::gfx::Surface;
use crate::ui::Title;
use crate::view::world::Loading;

/// What the arcade is made of, as far as it is ready.
#[derive(Default)]
pub struct Waking {
    title: Option<Title>,
    world: Loading,
    instrument: Option<Instrument>,
}

impl Waking {
    /// Makes the next piece ready. After the last, puts them together.
    pub fn step(&mut self, cabinet: &mut Cabinet) -> Option<Box<Arcade>> {
        if self.title.is_none() {
            self.title = Some(Title::load());
        } else if self.world.progress() < 1.0 {
            self.world.step();
        } else if self.instrument.is_none() {
            self.instrument = Some(Instrument::build());
        } else {
            return Some(Box::new(Arcade::new(
                self.world.finish()?,
                self.title.take()?,
                self.instrument.take()?,
                cabinet,
            )));
        }
        None
    }

    /// Shows how far it has got.
    pub fn draw(&self, frame: &mut Surface) {
        if let Some(title) = &self.title {
            title.draw_waking(frame, self.world.progress());
        }
    }
}
