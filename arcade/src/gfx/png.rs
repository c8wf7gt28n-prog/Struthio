//! Writing a surface as a PNG file, for the programs in `examples` that save
//! pictures of the game's art. The pixels are stored, not squeezed: the files
//! are large and the code is small.
use super::Surface;

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
/// Eight bits a channel, red green blue alpha, no interlace.
const TRUECOLOUR_ALPHA: [u8; 5] = [8, 6, 0, 0, 0];
/// The most a stored deflate block holds.
const BLOCK: usize = 0xFFFF;

/// The surface as a PNG file. It must have a pixel, as every PNG has.
pub fn encode(surface: &Surface) -> Vec<u8> {
    let size = [surface.width(), surface.height()];
    let [width, height] = size.map(|side| (side as u32).to_be_bytes());
    let header = [&width[..], &height, &TRUECOLOUR_ALPHA].concat();

    let mut scanlines = Vec::new();
    for row in surface.to_rgba().chunks_exact(4 * surface.width()) {
        scanlines.push(0); // each row unfiltered
        scanlines.extend_from_slice(row);
    }

    let mut png = SIGNATURE.to_vec();
    chunk(&mut png, b"IHDR", &header);
    chunk(&mut png, b"IDAT", &stored(&scanlines));
    chunk(&mut png, b"IEND", &[]);
    png
}

fn chunk(png: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    png.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let checked = png.len();
    png.extend_from_slice(kind);
    png.extend_from_slice(data);
    let check = crc32(&png[checked..]);
    png.extend_from_slice(&check.to_be_bytes());
}

/// A zlib stream that holds the bytes as they are.
fn stored(bytes: &[u8]) -> Vec<u8> {
    let mut zlib = vec![0x78, 0x01];
    let mut blocks = bytes.chunks(BLOCK).peekable();
    while let Some(block) = blocks.next() {
        let is_last = blocks.peek().is_none();
        let length = block.len() as u16;
        zlib.push(u8::from(is_last));
        zlib.extend_from_slice(&length.to_le_bytes());
        zlib.extend_from_slice(&(!length).to_le_bytes());
        zlib.extend_from_slice(block);
    }
    zlib.extend_from_slice(&adler32(bytes).to_be_bytes());
    zlib
}

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |crc, &byte| {
        (0..8).fold(crc ^ u32::from(byte), |crc, _| {
            if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 }
        })
    })
}

fn adler32(bytes: &[u8]) -> u32 {
    const MODULUS: u32 = 65521;
    let (a, b) = bytes.iter().fold((1u32, 0u32), |(a, b), &byte| {
        let a = (a + u32::from(byte)) % MODULUS;
        (a, (b + a) % MODULUS)
    });
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksums_match_the_published_values() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
    }

    #[test]
    fn a_picture_becomes_a_well_formed_file() {
        let png = encode(&Surface::new(300, 250));
        assert_eq!(&png[..8], &SIGNATURE);
        assert_eq!(&png[12..16], b"IHDR");
        assert_eq!(&png[16..24], &[0, 0, 1, 44, 0, 0, 0, 250]);
        assert_eq!(&png[png.len() - 8..png.len() - 4], b"IEND");
        // 250 rows of 1201 bytes need five stored blocks, each with a five-byte
        // header.
        let data: usize = 250 * 1201;
        let idat =
            u32::from_be_bytes([png[33], png[34], png[35], png[36]]) as usize;
        assert_eq!(idat, 2 + data + 5 * data.div_ceil(BLOCK) + 4);
    }
}
