//! A test card for the drawing tools: lettering plain and chiselled, shading,
//! edges, lights. Writes a PNG to look at.
//!
//!     cargo run --example gfx_card -- card.png
use struthio::gfx::colour::{rgb, rgba};
use struthio::gfx::shape::glow;
use struthio::gfx::{Align, Lettering, Rect, Stamp, Surface, png};

const GOLD: u32 = 0xFFC83C;
const AMBER: u32 = 0xE2702A;
const CYAN: u32 = 0x40D6E8;
const INK: u32 = 0x01020A;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "gfx_card.png".into());
    let mut card = Surface::new(768, 900);
    card.shade(Rect::of(&card), rgb(0x0A1024), rgb(0x02030A));

    let light = glow(160);
    card.stamp(&light, 384 - 160, 40, Stamp::LIGHT.tinted(CYAN, 110));
    card.stamp(&light, 80, 520, Stamp::LIGHT.tinted(AMBER, 90));

    let title = |scale| Lettering::plain(scale, rgb(GOLD)).shaded(rgb(0xFFF2B0), rgb(AMBER)).edged(rgb(INK));
    card.write("STRUTHIO", 384, 60, Align::Centre, &title(14).chiselled().shadowed(rgba(0x000000, 160)));
    card.write("ROUND 7", 384, 200, Align::Centre, &title(9).chiselled());
    card.write("ROUND 7", 384, 290, Align::Centre, &title(9));
    card.write(
        "GAME OVER",
        384,
        390,
        Align::Centre,
        &Lettering::plain(10, rgb(0xFF5A36)).shaded(rgb(0xFFB199), rgb(0xB3261E)).edged(rgb(INK)).chiselled(),
    );
    card.write(
        "NEW HIGH SCORE",
        384,
        490,
        Align::Centre,
        &Lettering::plain(6, rgb(CYAN)).shaded(rgb(0xD8FBFF), rgb(0x1C8FB0)).edged(rgb(INK)).chiselled(),
    );
    card.write(
        "WAKING THE BIRDS · 1,234,567 × 4",
        384,
        570,
        Align::Centre,
        &Lettering::plain(3, rgb(0xF4F7FF)).edged(rgb(INK)),
    );
    card.write(
        "THE QUICK BROWN FOX JUMPS OVER THE LAZY DOG",
        384,
        610,
        Align::Centre,
        &Lettering::plain(2, rgb(0x7C8AA8)),
    );
    card.write("KNIGHT WAX QUIZ MVP /% &", 384, 660, Align::Centre, &title(7).chiselled());
    card.write("0123456789", 384, 740, Align::Centre, &title(8).chiselled());
    card.write("← → ↑ ↓ FLAP", 384, 830, Align::Centre, &Lettering::plain(5, rgb(CYAN)).edged(rgb(INK)).chiselled());

    std::fs::write(&path, png::encode(&card)).expect("the card could not be written");
    println!("{path}");
}
