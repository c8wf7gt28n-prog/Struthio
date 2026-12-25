//! The rules must never drift: four recorded runs (a full ten-round climb, a
//! run to its game over, and two wild ones) must replay digest for digest.
use struthio::sim::{Input, State, digest, step};

fn replay(frames: &[u8], chain: &str) {
    let mut lines = chain.lines();
    let mut number = || lines.next().unwrap().split(' ').next_back().unwrap().parse::<u32>().unwrap();
    let (seed, shielded) = (number(), number() == 1);
    let mut state = State::new(seed);
    let mut link = digest::chain_start(seed);
    for (i, byte) in frames.iter().enumerate() {
        if shielded {
            state.lives = state.lives.max(3);
            state.player.invulnerable = state.player.invulnerable.max(2);
        }
        let events = step(&mut state, &Input::from_byte(*byte));
        link = digest::chain_next(&link, &digest::tick_digest(&state, &events));
        let tick = i + 1;
        if tick % 600 == 0 {
            assert_eq!(lines.next(), Some(link.as_str()), "the run drifted in the 600 ticks before {tick}");
        }
    }
    assert_eq!(lines.next(), Some(link.as_str()), "the run ends differently");
}

macro_rules! golden {
    ($($name:ident)+) => {$(
        #[test]
        fn $name() {
            let frames = include_bytes!(concat!("golden/", stringify!($name), ".frames"));
            replay(frames, include_str!(concat!("golden/", stringify!($name), ".chain")));
        }
    )+};
}
golden! { climb mortal wild wild_mortal }
