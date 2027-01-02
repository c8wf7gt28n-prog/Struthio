//! A choice: one thing to pick, as the words on a plate. A setting says what it
//! is set to as well.
use super::palette::{CREAM, GOLD, NIGHT};
use super::plate;
use super::trim::halfway_down;
use crate::gfx::colour::mix;
use crate::gfx::{Pixel, Rect, Surface, Typeface};

/// What is written on a grand choice, a plain and a small one: the largest that
/// fits.
static LABELS: [Typeface; 5] = [
    Typeface::heavy(42),
    Typeface::heavy(34),
    Typeface::heavy(30),
    Typeface::heavy(24),
    Typeface::heavy(20),
];

/// The least columns between the words on a plate and its ends: on a small one,
/// on a setting's, and on any other, where the stripes need them.
const SMALL_MARGIN: i32 = 12;
pub(super) const SETTING_MARGIN: i32 = 30;
const STRIPED_MARGIN: i32 = 94;
/// The words on a plate that is not lit.
const UNLIT: Pixel = mix(NIGHT, CREAM, 196);

/// One thing to pick, and what it is set to if it is a setting.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Choice {
    pub label: String,
    pub value: Option<String>,
    pub size: Size,
}

/// How large a choice is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    /// The one thing most players came to do.
    Grand,
    Plain,
    /// Shares a row with the small choices beside it.
    Small,
}

impl Size {
    /// Rows the choice takes, with the gap below it, and rows of its plate:
    /// tall enough for a thumb.
    pub(super) fn rows(self) -> (i32, i32) {
        match self {
            Size::Grand => (108, 94),
            Size::Plain => (88, 78),
            Size::Small => (78, 66),
        }
    }

    /// The typefaces its label may be set in.
    fn labels(self) -> &'static [Typeface] {
        match self {
            Size::Grand => &LABELS,
            Size::Plain => &LABELS[2..],
            Size::Small => &LABELS[4..],
        }
    }
}

impl Choice {
    pub fn new(label: impl Into<String>) -> Choice {
        Choice { label: label.into(), value: None, size: Size::Plain }
    }

    pub fn grand(label: impl Into<String>) -> Choice {
        Choice { size: Size::Grand, ..Choice::new(label) }
    }

    pub fn small(label: impl Into<String>) -> Choice {
        Choice { size: Size::Small, ..Choice::new(label) }
    }

    pub fn set_to(
        label: impl Into<String>,
        value: impl Into<String>,
    ) -> Choice {
        Choice { value: Some(value.into()), ..Choice::new(label) }
    }

    /// What it says: its label, and what it is set to if it is a setting.
    pub fn words(&self) -> String {
        match &self.value {
            Some(value) => format!("{}, {value}", self.label),
            None => self.label.clone(),
        }
    }

    /// The least columns between its words and the ends of its plate.
    pub(super) fn margin(&self) -> i32 {
        match (self.size, &self.value) {
            (_, Some(_)) => SETTING_MARGIN,
            (Size::Small, None) => SMALL_MARGIN,
            (Size::Grand | Size::Plain, None) => STRIPED_MARGIN,
        }
    }

    /// Its label is set as large as fits its plate.
    pub(super) fn face(&self, spot: Rect) -> &'static Typeface {
        let room = spot.w - 2 * self.margin();
        Typeface::that_fits(self.size.labels(), &self.label, room)
    }

    /// Draws it on its plate, which glows by so much if it is the one that is
    /// lit.
    pub(super) fn draw(
        &self,
        frame: &mut Surface,
        spot: Rect,
        glow: Option<f32>,
    ) {
        let ink = if let Some(glow) = glow {
            plate::draw_lit(frame, spot, glow);
            CREAM
        } else {
            plate::draw_dark(frame, spot);
            UNLIT
        };
        let (face, margin) = (self.face(spot), self.margin());
        let level = halfway_down(spot, face.height());
        if let Some(value) = &self.value {
            let (left, right) = (spot.x + margin, spot.right() - margin);
            frame.write(&self.label, (left, level), face.left(ink));
            frame.write(value, (right, level), face.right(GOLD));
            return;
        }
        if glow.is_some() && self.size != Size::Small {
            plate::lay_stripes(frame, spot, face.width(&self.label));
        }
        let middle = spot.x + spot.w / 2;
        frame.write(&self.label, (middle, level), face.centred(ink));
    }
}
