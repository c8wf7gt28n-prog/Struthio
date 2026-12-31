# Soundtrack and effects

The game streams a compact stereo copy of the remastered **Wings Above the Plaza** recording from `assets/music.mp3`. It keeps the original sample rate, stereo channels and playback speed. High-quality variable bitrate encoding with LAME at quality 1 averages 204.5 kbps. This lossy encoding reduces the bundled track from 17,133,753 bytes to 4,530,721 bytes. The lossless master remains a separate download.

## Rebuild the soundtrack

With stable Rust and FFmpeg including libmp3lame on the path, run the following from the root of the Rust project. Substitute the location of the extracted 4.0 package.

```sh
cargo xtask audio /path/to/4.0/episodes/pidgins/assets/wings_above_the_plaza.mp3
```

The Rust tool decodes the supplied MP3 to 32-bit floating point, runs the offline Rust processor, encodes the master to FLAC, decodes it and checks every output byte against the rendered PCM. It encodes the mobile MP3 with gapless playback metadata, checks the decoded frame count, then replaces `assets/music.mp3`. Add a second argument specifying an output directory outside the project to write both master.flac and music.mp3 there and leave the game assets untouched. Rebuild the app to embed the updated MP3. The phone runs the mixer and decoder without the offline tools or the original MP3.

## Processing and measurements

* The Rust processor rolls off subsonic energy below 25 Hz and tightens the stereo bass by filtering the side signal below 86 Hz. It gently raises upper bass, reduces congestion around 380 Hz, and adds presence at 3.15 and 8.79 kHz.
* A linked high-frequency detector controls a dynamic 5.18 kHz cut. Slower stereo gain control reduced the loudest sections by up to 1.46 dB. Triangular dithering precedes final 16-bit quantization.
* The original recording fades almost to silence. The last 2.516 seconds of decay overlap the opening at a quiet stereo crossing. Symphonia trims encoder delay and padding. MP3 encoding adds a small residual offset at the loop. The Rust mixer cancels that offset at each endpoint and tapers the correction to zero over 16 samples (0.36 ms per side).
* The Rust decoder test plays through all 7,814,812 stereo frames and verifies that the next 8,192 frames reproduce the opening exactly. Run `cargo test --release --lib audio` on Linux.

| Measurement | Supplied MP3 decoded | Remastered FLAC | Mobile MP3 decoded |
|---|---:|---:|---:|
| Duration | 179.722 s | 177.207 s | 177.207 s |
| Sample rate | 44,100 Hz | 44,100 Hz | 44,100 Hz |
| Integrated loudness | −15.9 LUFS | −15.8 LUFS | −15.8 LUFS |
| Loudness range | 7.7 LU | 7.3 LU | 7.3 LU |
| True peak | −3.3 dBTP | −2.4 dBTP | −2.5 dBTP |
| Sample peak | −3.27 dBFS | −2.44 dBFS | −2.52 dBFS |
| Stereo RMS | −18.68 dBFS | −18.59 dBFS | −18.59 dBFS |
| Crest factor | 15.40 dB | 16.15 dB | 16.06 dB |

Loudness, range and true peak were measured using FFmpeg's EBU R128 filter. Peak, RMS and crest factor were calculated on floating-point samples before gameplay effects.

## Runtime mix

The device decodes MP3 in blocks of up to 1,152 stereo frames. The mixer adds feather brushes and Spark resonances to the stereo cues, selects short filtered reflections for six locations and blends between them over 85 ms. During important warnings or hits, the mixer temporarily lowers the music more above 500 Hz than in the bass. Both channels share the output limiter to preserve the direction of flight sounds. The mixer keeps salient contacts ahead of quieter tails when the available voices fill.
