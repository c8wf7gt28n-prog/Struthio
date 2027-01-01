//! The app sounds as the page does. A browser played the same sounds at the
//! same moments through the nodes that `struthio.js` wires up (in an
//! OfflineAudioContext, 48,000 samples a second); below is how loud each side
//! of it was in every 25th of a second.
use struthio::audio::Instrument;
use struthio::host::{Music, Request};
use struthio_app::sound::{Jukebox, Mixer};

/// A browser hands out its samples in blocks of so many, and starts sounds only
/// between two of them.
const BLOCK: usize = 128;
/// Blocks in a 25th of a second.
const WINDOW: usize = 15;

/// Sounds as they were played: the block before which each began, its number,
/// gain, pan and pitch.
const CALLS: [(usize, u16, f32, f32, f32); 8] = [
    (0, 0, 0.9, 0.0, 1.0),
    (40, 2, 0.8, -0.7, 1.0),
    (80, 5, 1.0, 0.5, 1.12),
    (84, 0, 0.6, 1.0, 0.94),
    (150, 9, 1.0, 0.0, 1.0),
    (152, 2, 1.0, -1.0, 1.5),
    (230, 5, 0.25, 0.2, 1.0),
    (300, 9, 0.7, -0.3, 1.26),
];

/// The first two windows are left out: a browser starts with its compressor
/// clamped down and swallows the first sound.
const SOUNDS_FROM: usize = 3;

const SOUNDS: [[f32; 2]; 35] = [
    [0.2847, 0.0684],
    [0.2319, 0.0557],
    [0.2008, 0.2366],
    [0.1575, 0.2390],
    [0.1214, 0.1042],
    [0.0969, 0.0405],
    [0.0736, 0.0208],
    [0.2940, 0.1645],
    [0.2724, 0.1684],
    [0.2293, 0.1582],
    [0.1977, 0.1501],
    [0.1670, 0.1431],
    [0.1592, 0.1559],
    [0.1429, 0.1435],
    [0.1315, 0.1310],
    [0.1253, 0.1248],
    [0.1178, 0.1175],
    [0.2131, 0.1497],
    [0.1985, 0.1392],
    [0.1719, 0.1205],
    [0.1530, 0.1071],
    [0.1367, 0.0946],
    [0.1232, 0.0840],
    [0.1123, 0.0754],
    [0.1043, 0.0688],
    [0.0980, 0.0634],
    [0.0883, 0.0569],
    [0.0697, 0.0452],
    [0.0551, 0.0360],
    [0.0432, 0.0283],
    [0.0339, 0.0223],
    [0.0263, 0.0174],
    [0.0204, 0.0136],
    [0.0160, 0.0108],
    [0.0126, 0.0086],
];

/// The music from its start, loud and bright; from the 26th window on muffled
/// and softer; from the 51st loud again.
const MUSIC: [[f32; 2]; 75] = [
    [0.0514, 0.0516],
    [0.0658, 0.0639],
    [0.0592, 0.0596],
    [0.0601, 0.0631],
    [0.0556, 0.0591],
    [0.0505, 0.0539],
    [0.0467, 0.0465],
    [0.0504, 0.0478],
    [0.0442, 0.0435],
    [0.0433, 0.0450],
    [0.0442, 0.0368],
    [0.0423, 0.0352],
    [0.0398, 0.0358],
    [0.0437, 0.0397],
    [0.0439, 0.0430],
    [0.0463, 0.0502],
    [0.0386, 0.0428],
    [0.0379, 0.0382],
    [0.0398, 0.0422],
    [0.0491, 0.0444],
    [0.0395, 0.0377],
    [0.0418, 0.0415],
    [0.0405, 0.0427],
    [0.0374, 0.0388],
    [0.0368, 0.0403],
    [0.0457, 0.0441],
    [0.0428, 0.0411],
    [0.0364, 0.0348],
    [0.0397, 0.0390],
    [0.0380, 0.0369],
    [0.0364, 0.0368],
    [0.0384, 0.0393],
    [0.0461, 0.0444],
    [0.0438, 0.0422],
    [0.0466, 0.0446],
    [0.0447, 0.0434],
    [0.0512, 0.0514],
    [0.0452, 0.0450],
    [0.0499, 0.0481],
    [0.0481, 0.0447],
    [0.0502, 0.0473],
    [0.0460, 0.0455],
    [0.0487, 0.0481],
    [0.0425, 0.0409],
    [0.0448, 0.0457],
    [0.0407, 0.0408],
    [0.0416, 0.0418],
    [0.0367, 0.0374],
    [0.0366, 0.0384],
    [0.0336, 0.0347],
    [0.0414, 0.0425],
    [0.0496, 0.0478],
    [0.0541, 0.0536],
    [0.0552, 0.0529],
    [0.0556, 0.0495],
    [0.0527, 0.0501],
    [0.0523, 0.0527],
    [0.0490, 0.0514],
    [0.0509, 0.0532],
    [0.0504, 0.0530],
    [0.0487, 0.0543],
    [0.0419, 0.0493],
    [0.0434, 0.0493],
    [0.0417, 0.0458],
    [0.0348, 0.0426],
    [0.0373, 0.0426],
    [0.0400, 0.0412],
    [0.0343, 0.0331],
    [0.0375, 0.0361],
    [0.0444, 0.0426],
    [0.0438, 0.0428],
    [0.0534, 0.0509],
    [0.0625, 0.0595],
    [0.0574, 0.0569],
    [0.0616, 0.0616],
];

/// How loud each side is in each window, `act` being called before every block.
fn loudness(
    mixer: &mut Mixer,
    windows: usize,
    mut act: impl FnMut(usize),
) -> Vec<[f32; 2]> {
    let window = |window: usize| {
        let mut power = [0.0_f64; 2];
        for block in 0..WINDOW {
            act(window * WINDOW + block);
            let mut samples = [0.0; 2 * BLOCK];
            mixer.fill(&mut samples);
            for both in samples.as_chunks::<2>().0 {
                power[0] += f64::from(both[0]).powi(2);
                power[1] += f64::from(both[1]).powi(2);
            }
        }
        power.map(|power| (power / (WINDOW * BLOCK) as f64).sqrt() as f32)
    };
    (0..windows).map(window).collect()
}

fn compare(ours: &[[f32; 2]], browser: &[[f32; 2]]) {
    for (window, (ours, browser)) in ours.iter().zip(browser).enumerate() {
        for side in 0..2 {
            let off = (ours[side] - browser[side]).abs();
            assert!(
                off < 0.0001 + 0.002 * browser[side],
                "window {window}: {ours:?}, and in a browser {browser:?}"
            );
        }
    }
}

#[test]
fn the_sounds() {
    let (mut sound, mut mixer) = Jukebox::new();
    for lesson in Instrument::build().lessons() {
        let Request::Learn { sound: id, rate, samples } = lesson else {
            panic!("not a lesson")
        };
        sound.learn(id, rate, samples);
    }
    let ours = loudness(&mut mixer, SOUNDS_FROM + SOUNDS.len(), |block| {
        for (_, id, gain, pan, pitch) in
            CALLS.into_iter().filter(|call| call.0 == block)
        {
            sound.play(id, gain, pan, pitch);
        }
    });
    compare(&ours[SOUNDS_FROM..], &SOUNDS);
}

#[test]
fn the_music() {
    let (mut sound, mut mixer) = Jukebox::new();
    let ours = loudness(&mut mixer, MUSIC.len(), |block| match block {
        0 => sound.music(Music {
            playing: true,
            gain: 0.5,
            brightness: 1.0,
            glide_ms: 0,
        }),
        375 => sound.music(Music {
            playing: true,
            gain: 0.3,
            brightness: 0.35,
            glide_ms: 300,
        }),
        750 => sound.music(Music {
            playing: true,
            gain: 0.6,
            brightness: 1.0,
            glide_ms: 120,
        }),
        _ => {}
    });
    compare(&ours, &MUSIC);
}
