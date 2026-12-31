//! Environmental reflections for contact cues. A few filtered early echoes
//! carry the room shape. Dry impact positions and the soundtrack stay clear.
use super::RATE;
type Stereo = [f32; 2];

#[derive(Clone, Copy)]
struct Space {
    left: usize,
    right: usize,
    back: usize,
    filter: f32,
    wet: f32,
    decay: f32,
}
const fn space(left: usize, right: usize, back: usize, filter: f32, wet: f32, decay: f32) -> Space {
    Space {
        left: left * RATE as usize / 1000,
        right: right * RATE as usize / 1000,
        back: back * RATE as usize / 1000,
        filter,
        wet,
        decay,
    }
}
// Painted plaza, shaded yard, glass doors, shop aisles, freight hall and grain.
const SPACES: [Space; 6] = [
    space(12, 19, 38, 0.42, 0.095, 0.08),
    space(9, 15, 32, 0.29, 0.119, 0.11),
    space(7, 12, 26, 0.58, 0.138, 0.13),
    space(15, 24, 49, 0.37, 0.144, 0.17),
    space(20, 31, 65, 0.30, 0.168, 0.24),
    space(8, 14, 28, 0.21, 0.108, 0.09),
];
pub(super) struct Room {
    ring: Vec<Stereo>,
    low: Stereo,
    index: usize,
    from: usize,
    to: usize,
    blend: f32,
}
impl Room {
    pub(super) fn new() -> Self {
        Self {
            ring: vec![[0.; 2]; 3072],
            low: [0.; 2],
            index: 0,
            from: 0,
            to: 0,
            blend: 1.,
        }
    }
    pub(super) fn place(&mut self, stage: usize) {
        if stage != self.to {
            self.from = self.to;
            self.to = stage.min(5);
            self.blend = 0.;
        }
    }
    pub(super) fn clear(&mut self) {
        self.ring.fill([0.; 2]);
        self.low.fill(0.);
    }
    fn read(&self, length: usize) -> Stereo {
        self.ring[(self.index + self.ring.len() - length) % self.ring.len()]
    }
    fn taps(&self, space: Space) -> (Stereo, Stereo) {
        let a = self.read(space.left);
        let b = self.read(space.right);
        let c = self.read(space.back);
        let wet = [
            a[1] + b[0] * 0.32 + c[0] * 0.43,
            b[0] + a[1] * 0.32 + c[1] * 0.43,
        ];
        (
            wet.map(|x| x * space.wet),
            [c[1] * space.decay, c[0] * space.decay],
        )
    }
    pub(super) fn render(&mut self, dry: Stereo) -> Stereo {
        let space = SPACES[self.to];
        let (mut wet, mut feedback) = self.taps(space);
        if self.blend < 1. {
            let (old, previous) = self.taps(SPACES[self.from]);
            for ch in 0..2 {
                wet[ch] = old[ch] + self.blend * (wet[ch] - old[ch]);
                feedback[ch] = previous[ch] + self.blend * (feedback[ch] - previous[ch]);
            }
            self.blend += 1. / (0.085 * RATE as f32);
        }
        for ch in 0..2 {
            self.low[ch] += (dry[ch] + feedback[ch] - self.low[ch]) * space.filter;
        }
        self.ring[self.index] = self.low;
        self.index = (self.index + 1) % self.ring.len();
        [dry[0] + wet[0], dry[1] + wet[1]]
    }
}
