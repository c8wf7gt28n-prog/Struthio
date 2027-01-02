//! The jolt of a hit: for a few ticks the picture of the world is knocked off
//! its place.

/// What jolts the picture, and for how many ticks: the harder, the longer.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Debug)]
pub enum Hit {
    Landing = 3,
    Clash = 5,
    Win = 8,
    Death = 11,
}

/// Where the picture sits on each tick of a hit, in frame pixels. These are the
/// old game's steps, and a pixel of its art is three of the frame.
const STEPS: [[i32; 2]; 6] =
    [[3, 0], [-3, 3], [0, -3], [3, 3], [-3, 0], [0, 3]];
/// A win, or worse, jolts twice as far for its first ticks.
const HARD_TICKS: usize = 3;

/// The hit that is still felt, if any, and how many ticks ago it was.
#[derive(Default)]
pub struct Jolt {
    felt: Option<(Hit, usize)>,
}

impl Jolt {
    /// A hit is felt at once, unless a harder one still is.
    pub fn hit(&mut self, hit: Hit) {
        if self.felt.is_none_or(|(last, _)| last <= hit) {
            self.felt = Some((hit, 0));
        }
    }

    pub fn tick(&mut self) {
        let later = self.felt.map(|(hit, age)| (hit, age + 1));
        self.felt = later.filter(|(hit, age)| *age < *hit as usize);
    }

    /// How far off its place the picture is, in frame pixels.
    pub fn offset(&self) -> [i32; 2] {
        let Some((hit, age)) = self.felt else { return [0, 0] };
        let far = if hit >= Hit::Win && age < HARD_TICKS { 2 } else { 1 };
        STEPS[age % STEPS.len()].map(|step| far * step)
    }
}
