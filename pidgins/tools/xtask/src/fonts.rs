//! Freeze the two supplied variable WOFF2 fonts at game weights, write
//! static TrueType quadratic outlines and center the HUD numerals.
//! This deliberately targets the PIDGINS fonts, not arbitrary OpenType files.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use ttf_parser::{Face, GlyphId, OutlineBuilder, Tag};
type Tables = BTreeMap<[u8; 4], Vec<u8>>;
#[derive(Default)]
struct Shape {
    points: Vec<(i16, i16, bool)>,
    ends: Vec<u16>,
    unsupported: bool,
}
impl OutlineBuilder for Shape {
    fn move_to(&mut self, x: f32, y: f32) {
        self.line_to(x, y)
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.points.push((x.round() as i16, y.round() as i16, true))
    }
    fn quad_to(&mut self, x: f32, y: f32, x2: f32, y2: f32) {
        self.points
            .push((x.round() as i16, y.round() as i16, false));
        self.line_to(x2, y2);
    }
    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {
        self.unsupported = true;
    }
    fn close(&mut self) {
        let start = self.ends.last().map_or(0, |i| *i as usize + 1);
        if self.points.len() > start + 1 && self.points.get(start) == self.points.last() {
            self.points.pop();
        }
        if self.points.len() > start {
            self.ends.push((self.points.len() - 1) as u16)
        }
    }
}
fn word(v: &mut Vec<u8>, n: u16) {
    v.extend(n.to_be_bytes())
}
fn put(v: &mut [u8], at: usize, n: u16) {
    v[at..at + 2].copy_from_slice(&n.to_be_bytes());
}
fn component(delta: i16, axis: u8, dst: &mut Vec<u8>) -> u8 {
    // TrueType uses a zero/same bit or a signed short coordinate delta.
    match delta {
        0 => 16 << axis,
        -255..=255 => {
            dst.push(delta.unsigned_abs() as u8);
            (if delta > 0 { 18 } else { 2 }) << axis
        }
        _ => {
            dst.extend(delta.to_be_bytes());
            0
        }
    }
}
impl Shape {
    fn append(&self, glyf: &mut Vec<u8>, offset: i16) -> Result<i16> {
        if self.unsupported {
            return Err("Expected quadratic outlines".into());
        }
        if self.points.is_empty() {
            return Ok(0);
        }
        if self.ends.last().copied().map(usize::from) != Some(self.points.len() - 1) {
            return Err("Open glyph contour".into());
        }
        let min_x = self.points.iter().map(|p| p.0).min().unwrap() + offset;
        let max_x = self.points.iter().map(|p| p.0).max().unwrap() + offset;
        let min_y = self.points.iter().map(|p| p.1).min().unwrap();
        let max_y = self.points.iter().map(|p| p.1).max().unwrap();
        word(glyf, self.ends.len().try_into()?);
        for n in [min_x, min_y, max_x, max_y] {
            glyf.extend(n.to_be_bytes())
        }
        for &end in &self.ends {
            word(glyf, end)
        }
        word(glyf, 0);
        let (mut x, mut y) = (0, 0);
        let (mut xs, mut ys) = (vec![], vec![]);
        for &(px, py, on) in &self.points {
            let next = px + offset;
            glyf.push(on as u8 | component(next - x, 0, &mut xs) | component(py - y, 1, &mut ys));
            x = next;
            y = py;
        }
        glyf.extend(xs);
        glyf.extend(ys);
        if glyf.len() % 2 == 1 {
            glyf.push(0);
        }
        Ok(min_x)
    }
}
fn checksum(bytes: &[u8]) -> u32 {
    bytes.chunks(4).fold(0u32, |sum, chunk| {
        let mut word = [0; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}
fn sfnt(tables: Tables) -> Result<Vec<u8>> {
    let len = tables.len() as u16;
    let pow = len.ilog2() as u16;
    let search = 16 << pow;
    let mut data = vec![0, 1, 0, 0];
    for n in [len, search, pow, len * 16 - search] {
        word(&mut data, n)
    }
    let mut addr = 12 + 16 * tables.len();
    let mut head = None;
    for (key, value) in &tables {
        if key == b"head" {
            head = Some(addr);
        }
        data.extend(key);
        data.extend(checksum(value).to_be_bytes());
        data.extend((addr as u32).to_be_bytes());
        data.extend((value.len() as u32).to_be_bytes());
        addr += value.len().next_multiple_of(4);
    }
    for value in tables.into_values() {
        data.extend(value);
        data.resize(data.len().next_multiple_of(4), 0);
    }
    let k = head.ok_or("Missing head table")? + 8;
    let adjustment = 0xb1b0_afbau32.wrapping_sub(checksum(&data));
    data[k..k + 4].copy_from_slice(&adjustment.to_be_bytes());
    Ok(data)
}
fn names(face: &Face<'_>, family: &str) -> Result<Vec<u8>> {
    // Preserve copyright, attribution, license and links from the source.
    let mut labels: BTreeMap<u16, String> = face
        .names()
        .into_iter()
        .filter(|n| matches!(n.name_id, 0 | 5 | 7..=14))
        .filter_map(|n| n.to_string().map(|v| (n.name_id, v)))
        .collect();
    labels.extend([
        (1, family.to_owned()),
        (2, "Regular".into()),
        (3, format!("6.0 {family}")),
        (4, family.to_owned()),
        (6, family.replace(' ', "")),
    ]);
    let mut out = vec![0, 0];
    let mut strings = vec![];
    word(&mut out, labels.len().try_into()?);
    word(&mut out, (6 + 12 * labels.len()).try_into()?);
    for (id, text) in labels {
        let bytes: Vec<_> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
        for n in [
            3,
            1,
            0x409,
            id,
            bytes.len().try_into()?,
            strings.len().try_into()?,
        ] {
            word(&mut out, n)
        }
        strings.extend(bytes);
    }
    out.extend(strings);
    Ok(out)
}
fn build(src: &Path, weight: u16, family: &str, tracking: u16, tabular: bool) -> Result<Vec<u8>> {
    let bytes = wuff::decompress_woff2(&fs::read(src)?)?;
    let mut face = Face::parse(&bytes, 0)?;
    face.set_variation(Tag::from_bytes(b"wght"), f32::from(weight))
        .ok_or("Missing weight axis")?;
    let count = face.number_of_glyphs();
    let table = |tag: &[u8; 4]| -> Result<Vec<u8>> {
        Ok(face
            .raw_face()
            .table(Tag::from_bytes(tag))
            .ok_or("Missing TrueType table")?
            .to_vec())
    };
    let ascii: BTreeSet<_> = (' '..='~').filter_map(|c| face.glyph_index(c)).collect();
    let digits: BTreeSet<_> = ('0'..='9').filter_map(|c| face.glyph_index(c)).collect();
    if digits.len() != 10 {
        return Err("Incomplete digit set".into());
    }
    let width = digits
        .iter()
        .filter_map(|&id| face.glyph_hor_advance(id))
        .max()
        .ok_or("Missing digit advances")?;
    let (mut points, mut contours, mut max_width) = (0, 0, 0);
    let (mut glyf, mut loca, mut hmtx) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..count {
        let id = GlyphId(i);
        let mut shape = Shape::default();
        face.outline_glyph(id, &mut shape);
        let mut advance = face.glyph_hor_advance(id).ok_or("Missing advance")?;
        let mut offset = 0;
        if tabular && digits.contains(&id) {
            offset = ((width - advance) / 2) as i16;
            advance = width;
        }
        if ascii.contains(&id) {
            advance += tracking
        }
        max_width = max_width.max(advance);
        points = points.max(shape.points.len());
        contours = contours.max(shape.ends.len());
        loca.extend((glyf.len() as u32).to_be_bytes());
        let bearing = shape.append(&mut glyf, offset)?;
        word(&mut hmtx, advance);
        hmtx.extend(bearing.to_be_bytes());
    }
    loca.extend((glyf.len() as u32).to_be_bytes());
    let mut head = table(b"head")?;
    head[8..12].fill(0);
    put(&mut head, 50, 1);
    let mut hhea = table(b"hhea")?;
    put(&mut hhea, 10, max_width);
    put(&mut hhea, 34, count);
    let mut os2 = table(b"OS/2")?;
    put(&mut os2, 4, weight);
    let mut maxp = vec![0; 32];
    maxp[1] = 1;
    put(&mut maxp, 4, count);
    put(&mut maxp, 6, points.try_into()?);
    put(&mut maxp, 8, contours.try_into()?);
    put(&mut maxp, 14, 1);
    let mut post = table(b"post")?;
    post.truncate(32);
    post[0..4].copy_from_slice(&[0, 3, 0, 0]);
    let font = sfnt(BTreeMap::from([
        (*b"cmap", table(b"cmap")?),
        (*b"head", head),
        (*b"hhea", hhea),
        (*b"hmtx", hmtx),
        (*b"loca", loca),
        (*b"glyf", glyf),
        (*b"post", post),
        (*b"maxp", maxp),
        (*b"name", names(&face, family)?),
        (*b"OS/2", os2),
    ]))?;
    let baked = Face::parse(&font, 0)?;
    for c in ('!'..='~').chain("–•".chars()) {
        let id = baked
            .glyph_index(c)
            .ok_or_else(|| format!("Missing character {c:?}"))?;
        if baked.glyph_bounding_box(id).is_none() {
            return Err(format!("Blank character {c:?}").into());
        }
    }
    if checksum(&font) != 0xb1b0_afba {
        return Err("Invalid SFNT checksum".into());
    }
    Ok(font)
}
pub fn bake(source: &Path, out: &Path) -> Result {
    let dir = source.join("src/ui/fonts");
    let a = build(&dir.join("fredoka.woff2"), 640, "Pidgins Display", 6, true)?;
    let b = build(&dir.join("nunito.woff2"), 790, "Pidgins Reading", 14, false)?;
    fs::create_dir_all(out)?;
    fs::write(out.join("fredoka.ttf"), a)?;
    fs::write(out.join("nunito.ttf"), b)?;
    println!("Display and reading faces generated in {}", out.display());
    Ok(())
}
