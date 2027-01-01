//! All art is embedded in the executable and decoded by Rust.
use crate::story::{Panels, Story};
use macroquad::prelude::*;
use std::cell::{Ref, RefCell};
include!("frames.rs");
mod birds;
pub mod sky;
use birds::Setting;
pub use birds::{Bill, Lids, Mood, Pose, TOES};

type Plates = (Texture2D, Texture2D);

/// The light of a room, read from its own painting: what falls on a bird
/// from above, and the shade that gathers under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub above: Color,
    pub below: Color,
}

impl Light {
    /// The sky of a painting is its top third. The light is sunlight with
    /// a quarter of that sky in it, and the shade is the whole painting at
    /// dusk.
    fn of(rear: &::image::RgbaImage) -> Self {
        let mean = |rows: u32| {
            let cells = (0..rows / 8).flat_map(|j| (0..rear.width() / 8).map(move |i| (i, j)));
            let mut sum = [0f32; 3];
            let mut count = 0.;
            for (i, j) in cells {
                let pixel = rear.get_pixel(i * 8, j * 8);
                for (sum, level) in sum.iter_mut().zip(pixel.0) {
                    *sum += level as f32 / 255.;
                }
                count += 1.;
            }
            sum.map(|sum| sum / count)
        };
        let (sky, all) = (mean(rear.height() / 3), mean(rear.height()));
        let peak = sky.into_iter().fold(0.01, f32::max);
        let (warm, dusk) = ([1., 0.94, 0.78], [0.03, 0.06, 0.20]);
        let above: [f32; 3] = std::array::from_fn(|c| warm[c] * 0.75 + sky[c] / peak * 0.25);
        let below: [f32; 3] = std::array::from_fn(|c| dusk[c] * 0.6 + all[c] * 0.12);
        Self {
            above: Color::new(above[0], above[1], above[2], 1.),
            below: Color::new(below[0], below[1], below[2], 1.),
        }
    }
}

/// Ease from 0 to 1 as `t` does, slow at both ends.
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
macro_rules! stage {
    ($i:literal) => {
        (
            include_bytes!(concat!(
                "../assets/art/backgrounds/stage-",
                $i,
                "-rear.webp"
            )),
            include_bytes!(concat!(
                "../assets/art/backgrounds/stage-",
                $i,
                "-near.webp"
            )),
            include_bytes!(concat!("../assets/art/arena/map-", $i, ".webp")),
        )
    };
}
const STAGES: [(&[u8], &[u8], &[u8]); 6] = [
    stage!(0),
    stage!(1),
    stage!(2),
    stage!(3),
    stage!(4),
    stage!(5),
];
pub fn hex(rgb: u32) -> Color {
    Color::from_rgba((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255)
}
/// A filled circle that stays round on a sharp screen. The engine's own has
/// twenty sides, and a wing button that size shows every one of them.
pub fn disc(x: f32, y: f32, r: f32, color: Color) {
    let sides = (8. * r.abs().sqrt()).ceil().clamp(20., 72.) as u8;
    draw_poly(x, y, sides, r, 0., color);
}
/// A band between two circles, as round as a `disc` of its outer size.
pub fn ring(x: f32, y: f32, inner: f32, outer: f32, color: Color) {
    let sides = (8. * outer.abs().sqrt()).ceil().clamp(20., 72.) as u16;
    let mut band = Mesh {
        vertices: Vec::new(),
        indices: Vec::new(),
        texture: None,
    };
    for i in 0..=sides {
        let about = Vec2::from_angle(i as f32 / sides as f32 * std::f32::consts::TAU);
        for r in [inner, outer] {
            let at = vec2(x, y) + about * r;
            band.vertices
                .push(Vertex::new(at.x, at.y, 0., 0., 0., color));
        }
        if i > 0 {
            let j = 2 * i;
            band.indices
                .extend_from_slice(&[j - 2, j - 1, j, j, j - 1, j + 1]);
        }
    }
    draw_mesh(&band)
}
/// The gold of a title.
pub fn gold() -> Color {
    hex(0xffd34d)
}
/// The navy of a card.
pub fn navy() -> Color {
    hex(0x062557)
}
/// A rectangle with round corners.
pub fn panel(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    let r = r.min(w * 0.5).min(h * 0.5);
    draw_rectangle(x + r, y, w - r * 2., h, c);
    for sign in [0., 1.] {
        let edge = x + sign * (w - r);
        draw_rectangle(edge, y + r, r, h - 2. * r, c);
        for top in [0., 1.] {
            let center = vec2(x + r + (w - r * 2.) * sign, y + r + (h - r * 2.) * top);
            let mut last = center + vec2(r * (sign * 2. - 1.), 0.);
            for i in 1..=8 {
                let theta = (i as f32) * std::f32::consts::FRAC_PI_2 / 8.;
                let p = center
                    + r * vec2(
                        theta.cos() * (sign * 2. - 1.),
                        theta.sin() * (top * 2. - 1.),
                    );
                draw_triangle(center, last, p, c);
                last = p
            }
        }
    }
}
pub fn texture(data: &[u8]) -> Texture2D {
    uploaded(&decoded(data))
}
fn decoded(data: &[u8]) -> ::image::RgbaImage {
    ::image::load_from_memory(data)
        .expect("embedded artwork")
        .into_rgba8()
}
fn uploaded(img: &::image::RgbaImage) -> Texture2D {
    let t = Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img);
    t.set_filter(FilterMode::Linear);
    t
}
fn medals() -> Texture2D {
    // The six original pins are packed edge to edge on an opaque blue sheet.
    // Fade the outer pixel of each circular rim into the page below.
    let mut img = ::image::load_from_memory(include_bytes!("../assets/medals.webp"))
        .unwrap()
        .into_rgba8();
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let dx = (x % 240) as f32 - 119.5;
        let dy = (y % 240) as f32 - 119.5;
        let coverage = (120.0 - (dx * dx + dy * dy).sqrt()).clamp(0., 1.);
        pixel[3] = (255. * coverage).round() as u8;
    }
    let pins = Texture2D::from_rgba8(img.width() as u16, img.height() as u16, &img);
    pins.set_filter(FilterMode::Linear);
    pins
}

const SMALL: u16 = 60;
const LARGE: u16 = 108;

// Macroquad rasterizes ceil(font_size * dpi) pixels, then draws in logical
// units. Keep both atlases near the desired physical size on Retina screens.
fn glyph_size(target: u16, dpi: f32) -> (u16, u16) {
    let logical = (target as f32 / dpi).round().max(1.) as u16;
    (logical, (logical as f32 * dpi).ceil() as u16)
}

fn warm_fonts(font: &Font, body: &Font) {
    // Growing an atlas in the middle of a draw invalidates UVs already queued
    // for that frame. Include both sizes and the story punctuation up front.
    let chars = (' '..='~').chain("–•".chars()).collect::<Vec<_>>();
    for target in [SMALL, LARGE] {
        let (_, pixels) = glyph_size(target, screen_dpi_scale());
        font.populate_font_cache(&chars, pixels);
        body.populate_font_cache(&chars, pixels);
    }
}
pub struct Art {
    birds: birds::Birds,
    pub font: Font,
    pub body: Font,
    pub title: Texture2D,
    /// More of the title's sky, for the glass above the field.
    pub sky: Texture2D,
    pub story: Story,
    pub panels: Panels,
    pub medals: Texture2D,
    pub wing: Texture2D,
    pub rush: Texture2D,
    pub flock: Texture2D,
    background: RefCell<(usize, Plates, Light)>,
    pub map: Vec<Texture2D>,
}
/// Draw with everything `by` times as wide and as tall as it would be, about
/// a point of the glass.
fn stretched(about: Vec2, by: Vec2, draw: impl FnOnce()) {
    if by == Vec2::ONE {
        return draw();
    }
    let about = about.extend(0.);
    let model = Mat4::from_translation(about)
        * Mat4::from_scale(by.extend(1.))
        * Mat4::from_translation(-about);
    // SAFETY: the renderer belongs to the thread that paints, which is this
    // one, and neither borrow of it outlives its own statement.
    unsafe { get_internal_gl() }
        .quad_gl
        .push_model_matrix(model);
    draw();
    unsafe { get_internal_gl() }.quad_gl.pop_model_matrix();
}
pub fn blit(tex: &Texture2D, src: Option<Rect>, rect: Rect, flip: bool, tint: Color) {
    draw_texture_ex(
        tex,
        rect.x,
        rect.y,
        tint,
        DrawTextureParams {
            source: src,
            dest_size: Some(vec2(rect.w, rect.h)),
            flip_x: flip,
            ..Default::default()
        },
    );
}
/// A piece of a sheet on the glass, turned clockwise by `turn` radians
/// about a point of it.
#[derive(Clone, Copy)]
struct Placed {
    src: Rect,
    rect: Rect,
    flip: bool,
    turn: f32,
    about: Vec2,
}

impl Placed {
    /// The piece moved across the glass, and its pivot with it.
    fn slipped(self, by: Vec2) -> Self {
        Self {
            rect: self.rect.offset(by),
            about: self.about + by,
            ..self
        }
    }
    /// Draw the piece in one colour.
    fn plain(&self, tex: &Texture2D, tint: Color) {
        draw_texture_ex(
            tex,
            self.rect.x,
            self.rect.y,
            tint,
            DrawTextureParams {
                source: Some(self.src),
                dest_size: Some(self.rect.size()),
                flip_x: self.flip,
                rotation: self.turn,
                pivot: Some(self.about),
                ..Default::default()
            },
        );
    }
    /// Draw the piece in the colour `ink` gives each height of the glass.
    /// The colours lie level however the piece is turned, as light from the
    /// sky does.
    fn graded(&self, tex: &Texture2D, ink: impl Fn(f32) -> Color) {
        const ROWS: u16 = 6;
        let (sin, cos) = self.turn.sin_cos();
        let size = vec2(tex.width(), tex.height());
        let mut mesh = Mesh {
            vertices: Vec::with_capacity(((ROWS + 1) * (ROWS + 1)) as usize),
            indices: Vec::with_capacity((ROWS * ROWS * 6) as usize),
            texture: Some(tex.clone()),
        };
        for j in 0..=ROWS {
            for i in 0..=ROWS {
                let at = vec2(i as f32, j as f32) / ROWS as f32;
                let across = if self.flip { 1. - at.x } else { at.x };
                let uv = (self.src.point() + self.src.size() * vec2(across, at.y)) / size;
                let arm = self.rect.point() + self.rect.size() * at - self.about;
                let place = self.about + vec2(cos * arm.x - sin * arm.y, sin * arm.x + cos * arm.y);
                mesh.vertices
                    .push(Vertex::new(place.x, place.y, 0., uv.x, uv.y, ink(place.y)));
                if i < ROWS && j < ROWS {
                    let a = j * (ROWS + 1) + i;
                    let b = a + ROWS + 1;
                    mesh.indices
                        .extend_from_slice(&[a, a + 1, b, b, a + 1, b + 1]);
                }
            }
        }
        draw_mesh(&mesh);
    }
}
impl Art {
    pub async fn load() -> Self {
        macro_rules! asset {
            ($p:literal) => {
                texture(include_bytes!(concat!("../assets/", $p)))
            };
        }
        let cover = decoded(include_bytes!("../assets/start-screen.webp"));
        let title = uploaded(&cover);
        let sky = uploaded(&sky::above(&cover));
        let font = load_ttf_font_from_bytes(include_bytes!("../assets/fredoka.ttf")).unwrap();
        let body = load_ttf_font_from_bytes(include_bytes!("../assets/nunito.ttf")).unwrap();
        macro_rules! progress {
            ($p:expr) => {{
                clear_background(hex(0x062550));
                let t = (screen_height() / 600.).min(screen_width() / 390.);
                let w = t * 390.;
                let x = (screen_width() - w) * 0.5;
                let y = (screen_height() - 600. * t) * 0.5;
                blit(&title, None, Rect::new(x, y, w, w * 1.5), false, WHITE);
                draw_rectangle(
                    x + 35. * t,
                    y + 555. * t,
                    w - 70. * t,
                    7. * t,
                    hex(0x123156),
                );
                draw_rectangle(
                    x + 35. * t,
                    y + 555. * t,
                    (w - 70. * t) * $p,
                    7. * t,
                    hex(0xffcc32),
                );
                next_frame().await;
            }};
        }
        progress!(0.08);
        warm_fonts(&font, &body);
        let birds = birds::Birds::load();
        progress!(0.28);
        let story = Story::authored();
        let panels = Panels::load(&story);
        progress!(0.64);
        let map = STAGES.iter().map(|s| texture(s.2)).collect();
        progress!(0.76);
        let rear = decoded(STAGES[0].0);
        let plates = (uploaded(&rear), texture(STAGES[0].1));
        let background = RefCell::new((0, plates, Light::of(&rear)));
        progress!(0.92);
        Self {
            medals: medals(),
            wing: asset!("wing.png"),
            rush: asset!("rush.webp"),
            flock: asset!("flock.webp"),
            birds,
            font,
            body,
            title,
            sky,
            story,
            panels,
            background,
            map,
        }
    }
    /// Keep a single pair of GPU textures. The map has its own small pictures,
    /// so a page with all six destinations never cycles the active stage.
    pub fn bg(&self, stage: usize) -> Ref<'_, Plates> {
        let stage = stage.min(STAGES.len() - 1);
        if self.background.borrow().0 != stage {
            let mut cached = self.background.borrow_mut();
            let (rear, near, _) = STAGES[stage];
            let (rear_tex, near_tex) = &cached.1;
            // Both layers have a fixed size across stages. Decode and upload one
            // at a time so the next chapter doesn't allocate a second GPU pair.
            let pixels = decoded(rear);
            rear_tex.update_from_bytes(pixels.width(), pixels.height(), &pixels);
            let light = Light::of(&pixels);
            let pixels = decoded(near);
            near_tex.update_from_bytes(pixels.width(), pixels.height(), &pixels);
            (cached.0, cached.2) = (stage, light);
        }
        Ref::map(self.background.borrow(), |cached| &cached.1)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn bird(
        &self,
        role: usize,
        frame: usize,
        cx: f32,
        cy: f32,
        size: f32,
        flip: bool,
        tint: Color,
    ) {
        self.birds.draw(
            role,
            Pose::painted(frame, flip),
            Rect::new(cx - size / 2., cy - size / 2., size, size),
            tint,
            Setting::Page,
        )
    }
    /// The light of the room whose plates are up.
    fn light(&self) -> Light {
        self.background.borrow().2
    }
    /// One of the flock in a room.
    pub fn flying_bird(&self, role: usize, pose: Pose, cx: f32, cy: f32, size: f32) {
        self.birds.draw(
            role,
            pose,
            Rect::new(cx - size / 2., cy - size / 2., size, size),
            WHITE,
            Setting::Room(self.light()),
        )
    }
    /// Pidgin in a room, as the bird the player flies.
    pub fn pilot(&self, pose: Pose, cx: f32, cy: f32, size: f32) {
        self.birds.draw(
            0,
            pose,
            Rect::new(cx - size / 2., cy - size / 2., size, size),
            WHITE,
            Setting::Pilot(self.light()),
        )
    }
    pub fn bird_rect(&self, role: usize, frame: usize, rect: Rect, flip: bool, tint: Color) {
        self.birds
            .draw(role, Pose::painted(frame, flip), rect, tint, Setting::Page)
    }
    pub fn portrait(&self, role: usize, pose: usize, x: f32, y: f32, size: f32) {
        self.glimpse(role, pose, x, y, size, 1.)
    }
    /// A portrait seen through, as it comes or goes.
    pub fn glimpse(&self, role: usize, pose: usize, x: f32, y: f32, size: f32, alpha: f32) {
        self.birds.portrait(
            role,
            pose,
            Rect::new(x - size / 2., y - size / 2., size, size),
            false,
            WHITE.with_alpha(alpha),
        )
    }
    pub fn text(&self, label: &str, cx: f32, cy: f32, size: f32, color: Color) {
        self.type_at(&self.font, label, cx, cy, size, color, 380.);
    }
    pub fn body(&self, label: &str, cx: f32, cy: f32, size: f32, color: Color) {
        self.type_at(&self.body, label, cx, cy, size, color, 358.);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn type_at(
        &self,
        font: &Font,
        label: &str,
        cx: f32,
        cy: f32,
        size: f32,
        color: Color,
        max_width: f32,
    ) {
        if label.is_empty() {
            return;
        }
        // Cache a small number of glyph sizes, independent of animation scale.
        let dpi = screen_dpi_scale();
        let (px, raster) = glyph_size(if size > 25. { LARGE } else { SMALL }, dpi);
        let scale = size * dpi / raster as f32;
        let metrics = measure_text(label, Some(font), px, scale);
        let factor = (max_width / metrics.width.max(1.)).min(1.);
        let x = cx - metrics.width * factor / 2.;
        let y = cy + (metrics.offset_y - metrics.height * 0.5) * factor;
        // A thin ink shadow keeps bright text legible over moving highlights.
        if color.r > 0.65 && color.g > 0.64 && color.a > 0.1 {
            draw_text_ex(
                label,
                x,
                y + (size * 0.057).clamp(0.65, 1.9),
                TextParams {
                    font: Some(font),
                    font_size: px,
                    font_scale: scale * factor,
                    color: hex(0x001333).with_alpha(color.a * 0.67),
                    ..Default::default()
                },
            );
        }
        draw_text_ex(
            label,
            x,
            y,
            TextParams {
                font: Some(font),
                font_size: px,
                font_scale: scale * factor,
                color,
                ..Default::default()
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyph_cache_tracks_the_device_scale() {
        for dpi in [1.0, 1.25, 1.5, 2., 2.625, 3., 3.5, 4.] {
            for target in [SMALL, LARGE] {
                let (logical, raster) = glyph_size(target, dpi);
                assert!(target.abs_diff(raster) <= 2);
                assert_eq!(raster, (logical as f32 * dpi).ceil() as u16);
            }
        }
    }

    #[test]
    fn all_world_layers_can_reuse_the_same_texture_pair() {
        for (rear, near, map) in STAGES {
            for (src, size) in [(rear, (768, 2112)), (near, (768, 3584)), (map, (192, 528))] {
                let reader = ::image::ImageReader::new(std::io::Cursor::new(src))
                    .with_guessed_format()
                    .unwrap();
                assert_eq!(reader.into_dimensions().unwrap(), size);
            }
        }
    }
}
