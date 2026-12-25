use std::time::Instant;
use struthio::sim::{Input, State, step};

fn main() {
    let golden = "/home/user/Struthio/.claude/worktrees/wf_f380b2f0-f8c-4/arcade/tests/golden";
    for (name, seed, shielded) in [("climb", 11, true), ("mortal", 77, false), ("wild", 2024, true), ("wild_mortal", 5, false)] {
        let frames = std::fs::read(format!("{golden}/{name}.frames")).unwrap();
        let started = Instant::now();
        let mut state = State::new(seed);
        let mut events = 0;
        let mut most_actors = 0;
        for byte in &frames {
            if shielded {
                state.lives = state.lives.max(3);
                state.player.invulnerable = state.player.invulnerable.max(2);
            }
            events += step(&mut state, &Input::from_byte(*byte)).len();
            most_actors = most_actors.max(state.actors.len());
        }
        let took = started.elapsed();
        let clone_started = Instant::now();
        let mut total = 0;
        for _ in 0..10000 {
            let copy = state.clone();
            total += copy.actors.len();
        }
        let clone_took = clone_started.elapsed();
        println!(
            "{name}: {} ticks in {:?} ({:.2} us a tick), {events} events, score {} round {} shell {:?} lives {} most actors {most_actors}; clone {:.0} ns ({total})",
            frames.len(),
            took,
            took.as_secs_f64() * 1e6 / frames.len() as f64,
            state.score,
            state.climb.round,
            state.shell,
            state.lives,
            clone_took.as_secs_f64() * 1e9 / 10000.0,
        );
    }
    println!("size of State: {} bytes", std::mem::size_of::<State>());
}
