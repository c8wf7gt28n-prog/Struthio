// Pack the film panels separately for on-demand decode. The sheet holds
// 8 × 14 panels of 768 × 438, twice the size of the first sheet's. Shots
// still name a panel by its place on that first sheet, so shots.json and
// save games stay valid.
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
};
const W: usize = 768;
const H: usize = 438;
const N: usize = 112;
fn main() {
    let mut used = [false; N];
    for slot in std::env::args().skip(1) {
        used[slot.parse::<usize>().unwrap()] = true;
    }
    assert_eq!(used.iter().filter(|&&p| p).count(), 96);
    let mut pixels = Vec::new();
    std::io::stdin().read_to_end(&mut pixels).unwrap();
    assert_eq!(pixels.len(), W * H * N * 3);
    let size = format!("{W}x{H}");
    // Little-endian offsets into this file, including a final end sentinel.
    let mut file = vec![0u8; (N + 1) * 4];
    for i in 0..=N {
        let offset = (file.len() as u32).to_le_bytes();
        file[4 * i..4 * i + 4].copy_from_slice(&offset);
        if i == N || !used[i] {
            continue;
        }
        let mut encoder = Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-threads",
                "1",
                "-f",
                "rawvideo",
                "-s",
                size.as_str(),
                "-pix_fmt",
                "rgb24",
                "-i",
                "pipe:0",
                "-frames:v",
                "1",
                "-threads",
                "1",
                "-pix_fmt",
                "bgra",
                "-c:v",
                "libwebp",
                "-compression_level",
                "5",
                "-quality",
                "80",
                "-f",
                "webp",
                "pipe:1",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = encoder.stdin.take().unwrap();
        for y in 0..H {
            let row = ((i / 8 * H + y) * W * 8 + i % 8 * W) * 3;
            input.write_all(&pixels[row..row + W * 3]).unwrap();
        }
        drop(input);
        let result = encoder.wait_with_output().unwrap();
        let mut picture = result.stdout;
        assert!(result.status.success() && picture.starts_with(b"RIFF"));
        // An encoder writing to a pipe cannot go back to say how long the
        // picture came out.
        let length = (picture.len() as u32 - 8).to_le_bytes();
        picture[4..8].copy_from_slice(&length);
        file.extend(picture);
    }
    std::fs::write("assets/film.bin", file).unwrap();
}
