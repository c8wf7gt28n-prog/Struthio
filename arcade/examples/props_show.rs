//! The small things, shown: every picture `art::props` and `art::rings`
//! paint, on one labelled sheet, and a film strip of a ring of each kind
//! arriving, turning and being taken, with the life of an egg beneath it.
//!
//!     cargo run --release --example props_show -- <directory>
//!
//! It writes `props_sheet.png` and `props_ring_life.png` there, and says how
//! long the painting took.
use std::path::Path;
use std::time::Instant;
use struthio::art::look::Look;
use struthio::art::props::{EggFrame, Placed, Props, SHIMMER_FLICKERS};

use struthio::art::rings::{
    RING_BURST_TICKS, RING_INTRO_TICKS, RingKind, RingPicture, Rings,
};

use struthio::gfx::colour::rgb;
use struthio::gfx::{Align, Pixel, Rect, Stamp, Surface, Typeface, png};
use struthio::sim::state::{Actor, Body, Class, Ghost, Kind, Life};

/// The night the game is played against.
const GROUND: Pixel = rgb(0x07131F);
static LABEL: Typeface = Typeface::light(14);
static TITLE: Typeface = Typeface::heavy(21);
const LABEL_INK: Pixel = rgb(0x9A9384);
const TITLE_INK: Pixel = rgb(0xFFC83C);
/// The space a label takes above a picture.
const LABEL_ROWS: i32 = 22;
const MARGIN: i32 = 24;

fn main() {
    let directory = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let began = Instant::now();
    let (props, rings) = (Props::load(), Rings::load_in(Look::Shown));
    println!("painted in {:.1} ms", began.elapsed().as_secs_f64() * 1000.0);
    for (name, picture) in [
        ("props_sheet.png", sheet(&props, &rings)),
        ("props_ring_life.png", lives(&props, &rings)),
    ] {
        let path = Path::new(&directory).join(name);
        std::fs::write(&path, png::encode(&picture))
            .expect("the picture could not be written");
        println!(
            "{} by {}: {}",
            picture.width(),
            picture.height(),
            path.display()
        );
    }
}

/// Lays placed pictures on a sheet, one over the other.
fn lay(sheet: &mut Surface, placed: &[Placed]) {
    let whole = Rect::of(sheet);
    placed.iter().for_each(|placed| placed.draw(sheet, whole));
}

/// Every picture, in rows, each under its name. The smallest are shown again
/// four times larger.
fn sheet(props: &Props, rings: &Rings) -> Surface {
    let mut sheet = Surface::filled(1760, 1680, GROUND);
    let mut row = Row { sheet: &mut sheet, x: MARGIN, y: MARGIN, height: 0 };
    for kind in RingKind::ALL {
        row.title(&format!(
            "THE {} RING: ITS BAND, TURNING, AND LOCKED",
            name(kind)
        ));
        row.ring_pictures(
            rings,
            kind,
            |picture| {
                matches!(
                    picture,
                    RingPicture::Band { .. } | RingPicture::Locked
                )
            },
            1,
        );
    }
    row.title("THE HALO, FAINT TO FULL");
    for kind in RingKind::ALL {
        row.ring_pictures(
            rings,
            kind,
            |picture| matches!(picture, RingPicture::Halo(_)),
            1,
        );
    }
    row.title("THE SHOCKWAVE, FAINT TO FULL");
    for kind in RingKind::ALL {
        row.ring_pictures(
            rings,
            kind,
            |picture| matches!(picture, RingPicture::Shock(_)),
            1,
        );
    }
    for kind in RingKind::ALL {
        row.title(&format!(
            "THE {} SPARKS: IN ORBIT, ARRIVING, BURSTING",
            name(kind)
        ));
        for magnified in [1, 4] {
            row.ring_pictures(
                rings,
                kind,
                |picture| matches!(picture, RingPicture::Spark(..)),
                magnified,
            );
        }
    }
    row.title("THE EGG: WHOLE, CRACKING, OPEN, TILTED, ROCKING. AND THE GLINT");
    for magnified in [1, 4] {
        EggFrame::ALL.into_iter().for_each(|frame| {
            row.show(
                &format!("{frame:?}").to_uppercase(),
                props.egg(frame),
                magnified,
            )
        });
        row.show("GLINT", props.glint(), magnified);
        row.new_line();
    }
    row.title("THE SHIMMER A RIDER ARRIVES IN");
    for magnified in [1, 2] {
        (0..SHIMMER_FLICKERS).for_each(|flicker| {
            row.show(
                &format!("FLICKER {flicker}"),
                props.shimmer(flicker),
                magnified,
            )
        });
    }
    sheet
}

fn name(kind: RingKind) -> &'static str {
    match kind {
        RingKind::Cyan => "CYAN",
        RingKind::Gold => "GOLD",
    }
}

/// A short name for a picture: what tells it from its neighbours.
fn label(picture: RingPicture) -> String {
    match picture {
        RingPicture::Band { step } => format!("STEP {step}"),
        RingPicture::Locked => "LOCKED".into(),
        RingPicture::Halo(strength) | RingPicture::Shock(strength) => {
            format!("{strength:?}").to_uppercase()
        }
        RingPicture::Spark(_, size) => {
            format!("{size:?}").to_uppercase().chars().take(1).collect()
        }
    }
}

/// Where the next picture of the sheet goes.
struct Row<'a> {
    sheet: &'a mut Surface,
    x: i32,
    y: i32,
    height: i32,
}

impl Row<'_> {
    /// Starts a new row under a title.
    fn title(&mut self, title: &str) {
        self.y += self.height + if self.height > 0 { MARGIN } else { 0 };
        self.sheet.write(title, MARGIN, self.y, Align::Left, &TITLE, TITLE_INK);
        (self.x, self.y, self.height) =
            (MARGIN, self.y + TITLE.height() + 10, 0);
    }

    fn new_line(&mut self) {
        (self.x, self.y, self.height) = (MARGIN, self.y + self.height + 8, 0);
    }

    /// Shows those of a ring's pictures that `wanted` picks out.
    fn ring_pictures(
        &mut self,
        rings: &Rings,
        kind: RingKind,
        wanted: fn(&RingPicture) -> bool,
        magnified: i32,
    ) {
        RingPicture::all().filter(wanted).for_each(|picture| {
            self.show(&label(picture), rings.picture(kind, picture), magnified)
        });
    }

    /// Shows a picture under its label, `magnified` times its size, on a new
    /// line if this one is full.
    fn show(&mut self, label: &str, picture: &Surface, magnified: i32) {
        let (width, height) = (
            picture.width() as i32 * magnified,
            picture.height() as i32 * magnified,
        );
        let across = width.max(LABEL.width(label)) + 12;
        if self.x + across > self.sheet.width() as i32 {
            self.new_line();
        }
        self.sheet.write(label, self.x, self.y, Align::Left, &LABEL, LABEL_INK);
        let onto = Rect::new(self.x, self.y + LABEL_ROWS, width, height);
        let whole = Rect::of(self.sheet);
        self.sheet.stamp_stretched(picture, onto, Stamp::OVER, whole);
        (self.x, self.height) =
            (self.x + across, self.height.max(height + LABEL_ROWS));
    }
}

/// A film cell is this many pixels square: room for the widest shockwave.
const CELL: i32 = 288;
const CELLS_ACROSS: i32 = 10;

/// One moment of a ring's life.
#[derive(Clone, Copy)]
enum Moment {
    Arriving { age: i64 },
    AtRest { tick: i64 },
    Taken { age: i64 },
}

/// The moments of the film: the arrival, a while at rest, and the burst.
fn film() -> Vec<Moment> {
    let arriving =
        [0, 2, 4, 7, 10, 13, 16, 19, 21].map(|age| Moment::Arriving { age });
    let at_rest =
        [RING_INTRO_TICKS, 36, 55].map(|tick| Moment::AtRest { tick });
    let taken = [0, 2, 4, 6, 9, 12, 15, 18].map(|age| Moment::Taken { age });
    arriving.into_iter().chain(at_rest).chain(taken).collect()
}

/// The film strip: two rows of cells for each kind of ring, and beneath
/// them an egg from laid to hatched and the rival back in its shimmer.
fn lives(props: &Props, rings: &Rings) -> Surface {
    let mut strip = Surface::filled(
        (CELLS_ACROSS * CELL) as usize,
        (5 * (CELL + LABEL_ROWS)) as usize,
        GROUND,
    );
    let corner = |cell: i32| {
        (
            (cell % CELLS_ACROSS) * CELL,
            (cell / CELLS_ACROSS) * (CELL + LABEL_ROWS),
        )
    };
    for (cell, (kind, moment)) in RingKind::ALL
        .into_iter()
        .flat_map(|kind| film().into_iter().map(move |m| (kind, m)))
        .enumerate()
    {
        let (x, y) = corner(cell as i32);
        let centre = (x + CELL / 2, y + LABEL_ROWS + CELL / 2);
        let (label, placed) = match moment {
            Moment::Arriving { age } => {
                (format!("ARRIVING {age}"), rings.live(kind, centre, age, age))
            }
            Moment::AtRest { tick } => (
                format!("AT REST, TICK {tick}"),
                rings.live(kind, centre, tick, tick),
            ),
            Moment::Taken { age } => {
                assert!(
                    age < RING_BURST_TICKS,
                    "the film shows the burst while it lasts"
                );
                (format!("TAKEN {age}"), rings.burst(kind, centre, age))
            }
        };
        strip.write(&label, x + 8, y + 4, Align::Left, &LABEL, LABEL_INK);
        lay(&mut strip, &placed);
    }
    for (cell, (life, timer)) in EGG_LIFE.into_iter().enumerate() {
        let (x, y) = corner(4 * CELLS_ACROSS + cell as i32);
        strip.write(
            &format!("{life:?} {timer}").to_uppercase(),
            x + 8,
            y + 4,
            Align::Left,
            &LABEL,
            LABEL_INK,
        );
        // The rider's cell at its own size, then shown three times larger.
        let mut rider_cell = Surface::filled(96, 96, GROUND);
        let tick = EGG_LIFE[0].1 - timer;
        lay(
            &mut rider_cell,
            &props.shown_for(&actor(life, timer), (0, 0), tick),
        );
        let whole = Rect::of(&strip);
        strip.stamp_stretched(
            &rider_cell,
            Rect::new(x, y + LABEL_ROWS, CELL, CELL),
            Stamp::REPLACE,
            whole,
        );
    }
    strip
}

/// An egg's life, and its rival's return: the life it is living and the ticks
/// left of it.
const EGG_LIFE: [(Life, i64); 10] = [
    (Life::Egg, 360),
    (Life::Egg, 200),
    (Life::Egg, 100),
    (Life::Egg, 44),
    (Life::Egg, 36),
    (Life::Hatching, 50),
    (Life::Hatching, 26),
    (Life::Hatching, 2),
    (Life::Remounting, 60),
    (Life::Remounting, 28),
];

fn actor(life: Life, timer: i64) -> Actor {
    Actor {
        id: 0,
        kind: Kind::Egg,
        class: Class::Bounder,
        ghost: Ghost::Blinky,
        tier: 0,
        life,
        body: Body::default(),
        facing: 1,
        phase: 0,
        timer,
        rng_draws: 0,
        awarded: None,
    }
}
