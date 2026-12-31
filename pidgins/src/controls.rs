//! Normalize real pointer edges, even if a press and release arrive during
//! the same frame. A second thumb can complete a stroke already in flight.
use super::*;
use crate::sim::{Showdown, State};
use macroquad::{
    miniquad as mq,
    prelude::{vec2, KeyCode, MouseButton, Vec2},
};
use std::collections::{HashMap, VecDeque};
#[derive(Clone, Copy, Debug)]
pub enum Event {
    Down(u64, Vec2),
    Move(u64, Vec2),
    Up(u64, bool),
    Key(KeyCode, bool),
    Away,
}
#[derive(Default)]
pub struct Raw(pub Vec<Event>);
impl mq::EventHandler for Raw {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn touch_event(&mut self, phase: mq::TouchPhase, id: u64, x: f32, y: f32) {
        use mq::TouchPhase::*;
        self.0.push(match phase {
            Started => Event::Down(id, vec2(x, y)),
            Moved => Event::Move(id, vec2(x, y)),
            Ended => Event::Up(id, false),
            Cancelled => Event::Up(id, true),
        })
    }
    fn mouse_button_down_event(&mut self, b: MouseButton, x: f32, y: f32) {
        if b == MouseButton::Left {
            self.0.push(Event::Down(u64::MAX, vec2(x, y)))
        }
    }
    fn mouse_button_up_event(&mut self, b: MouseButton, _: f32, _: f32) {
        if b == MouseButton::Left {
            self.0.push(Event::Up(u64::MAX, false))
        }
    }
    fn mouse_motion_event(&mut self, x: f32, y: f32) {
        self.0.push(Event::Move(u64::MAX, vec2(x, y)))
    }
    fn key_down_event(&mut self, k: KeyCode, _: mq::KeyMods, repeat: bool) {
        if !repeat {
            self.0.push(Event::Key(k, true))
        }
    }
    fn key_up_event(&mut self, k: KeyCode, _: mq::KeyMods) {
        self.0.push(Event::Key(k, false))
    }
    fn window_minimized_event(&mut self) {
        self.0.push(Event::Away)
    }
}
// The 4.0 control deck allows a shorter two-thumb roll after the first
// finger lifts. Held wings and keyboard controls get the full 130 ms.
const CHORD: f64 = 0.130;
const ROLL: f64 = 0.065;
const BUFFER_TICKS: u8 = 10;
const QUEUE_MAX: usize = 4;

#[derive(Clone, Copy)]
struct Press {
    id: u64,
    serial: u64,
    side: i8,
    time: f64,
}
impl Press {
    fn key(self) -> bool {
        // game.rs reserves MAX for the mouse and MAX - 1 - keycode for keys.
        // Miniquad keycodes span all 16 bits, including arrows at 0xff5x.
        (u64::MAX - 1 - u64::from(u16::MAX)..u64::MAX).contains(&self.id)
    }
}
struct Finger {
    press: Press,
    at: Vec2,
    darted: bool,
}
struct Edge {
    first: Press,
    second: Option<Press>,
    upgrade: bool, // the engine has already charged the first wing
    age: u8,
}
impl Edge {
    fn side(&self) -> i8 {
        if self.second.is_some() {
            0
        } else {
            self.first.side
        }
    }
}
#[derive(Default)]
pub struct Wings {
    fingers: HashMap<u64, Finger>,
    serial: u64,
    queue: VecDeque<Edge>,
    last: Option<(Press, bool)>, // most recent unpaired wing and whether sent
    darts: VecDeque<Press>,
}
impl Wings {
    fn active(&self, p: Press) -> bool {
        self.fingers
            .get(&p.id)
            .is_some_and(|f| f.press.serial == p.serial)
    }
    pub fn down(&mut self, id: u64, side: i8, pos: Vec2, time: f64) {
        // Touch IDs may be recycled even while the old tap is still waiting
        // for cooldown. Give each press a separate lifetime.
        self.serial = self.serial.wrapping_add(1);
        let press = Press {
            id,
            serial: self.serial,
            side,
            time,
        };
        if let Some(old) = self.fingers.get(&id) {
            if press.key() || (old.press.side == side && old.press.time == time && old.at == pos) {
                return;
            }
            // A new touch on an occupied ID supersedes a missed release.
            self.up(id, true);
        }
        let alias = press.key()
            && self
                .fingers
                .values()
                .any(|f| f.press.key() && (f.press.side == side || f.press.side == 0));
        self.fingers.insert(
            id,
            Finger {
                press,
                at: pos,
                darted: false,
            },
        );
        if alias {
            return;
        }

        if let Some((first, sent)) = self.last {
            let grace = if !press.key() && !first.key() && !self.active(first) {
                ROLL
            } else {
                CHORD
            };
            if side * first.side < 0 && time <= first.time + grace {
                self.last = None;
                if sent {
                    // Correct the existing impulse even during cooldown or
                    // after spending the last wing. No second energy charge.
                    self.queue.push_back(Edge {
                        first,
                        second: Some(press),
                        upgrade: true,
                        age: 0,
                    });
                } else if let Some(edge) = self.queue.back_mut() {
                    // Pair in place so the first thumb keeps its deadline.
                    edge.second = Some(press);
                }
                return;
            }
        }
        if self.queue.len() < QUEUE_MAX {
            self.last = (side != 0).then_some((press, false));
            self.queue.push_back(Edge {
                first: press,
                second: None,
                upgrade: false,
                age: 0,
            });
        }
    }

    fn cancel_pending(&mut self, p: Press) {
        if self.last.is_some_and(|(last, _)| last.serial == p.serial) {
            self.last = None;
        }
        self.darts.retain(|d| d.serial != p.serial);
        let Some(i) = self.queue.iter().position(|edge| {
            (!edge.upgrade && edge.first.serial == p.serial)
                || edge.second.is_some_and(|s| s.serial == p.serial)
        }) else {
            return;
        };
        let latest = i + 1 == self.queue.len() && self.last.is_none();
        let edge = &mut self.queue[i];
        let Some(second) = edge.second.take() else {
            self.queue.remove(i);
            return;
        };
        // Unpair only the canceled half. A replacement can join the other
        // thumb at its original timestamp, never reaching past a newer beat.
        if edge.first.serial == p.serial {
            edge.first = second;
        }
        let kept = edge.first;
        let sent = edge.upgrade;
        if sent {
            self.queue.remove(i);
        }
        if latest && !kept.key() && self.active(kept) {
            self.last = Some((kept, sent));
        }
    }
    pub fn drag(&mut self, id: u64, pos: Vec2) {
        let Some(f) = self.fingers.get_mut(&id) else {
            return;
        };
        if f.darted || f.press.side == 0 || self.darts.len() >= QUEUE_MAX {
            return;
        }
        // Down at least 12% of a 120-unit wing button, within 35° of vertical.
        let d = pos - f.at;
        if d.y >= 0.12 * 120. && d.x.abs() <= d.y * 35_f32.to_radians().tan() {
            f.darted = true;
            let press = f.press;
            self.cancel_pending(press);
            self.darts.push_back(press);
        }
    }
    pub fn up(&mut self, id: u64, cancel: bool) {
        if let Some(f) = self.fingers.remove(&id) {
            if cancel {
                self.cancel_pending(f.press);
            }
        }
    }
    pub fn held(&self, side: i8) -> bool {
        self.fingers
            .values()
            .any(|f| f.press.side == side || f.press.side == 0)
    }
    pub fn frame(&mut self, s: &State, film: bool) -> PilotInput {
        let pilot = &s.player;
        let ready = film
            || (s.boss.phase != Showdown::Transition
                && pilot.flap_cooldown <= 1
                && pilot.wing > 0
                && pilot.flies());
        let edge = if ready || self.queue.front().is_some_and(|e| e.upgrade) {
            self.queue.pop_front()
        } else {
            None
        };
        if let (Some(e), Some((last, sent))) = (&edge, &mut self.last) {
            if e.first.serial == last.serial {
                *sent = true;
            }
        }
        for queued in &mut self.queue {
            queued.age += 1;
        }
        while self.queue.front().is_some_and(|e| e.age >= BUFFER_TICKS) {
            let expired = self.queue.pop_front().unwrap();
            if self
                .last
                .is_some_and(|(p, _)| p.serial == expired.first.serial)
            {
                self.last = None;
            }
        }
        let l = self.held(-1);
        let r = self.held(1);
        PilotInput {
            steer: if film {
                None
            } else {
                PilotInput::steering(l, r)
            },
            held: l || r,
            flap: edge.map(|e| match (e.side(), e.upgrade) {
                (0, true) => Flap::Straighten,
                (0, false) => Flap::Climb,
                (-1, _) => Flap::Bank(Wing::Left),
                _ => Flap::Bank(Wing::Right),
            }),
            dart: self
                .darts
                .pop_front()
                .map(|p| if p.side < 0 { Wing::Left } else { Wing::Right }),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{self, Boss, Pilot, Rules};

    fn tick(rules: &mut Rules, s: &mut State, w: &mut Wings) -> Vec<sim::Event> {
        let frame = w.frame(s, false);
        rules.tick(s, &frame)
    }
    fn count(events: &[sim::Event], kind: fn(&sim::Event) -> bool) -> usize {
        events.iter().filter(|e| kind(e)).count()
    }
    fn flap(event: &sim::Event) -> bool {
        matches!(event, sim::Event::Flap(_))
    }
    fn chord(event: &sim::Event) -> bool {
        matches!(event, sim::Event::FlapChord)
    }
    fn dart(event: &sim::Event) -> bool {
        matches!(event, sim::Event::Dart(_))
    }
    /// A flight whose pilot has one wing beat left, and what else is asked.
    fn pilot(wing: i64, invulnerable_ticks: i64, phase: Showdown) -> State {
        State {
            player: Pilot {
                wing,
                invulnerable_ticks,
                ..Pilot::default()
            },
            boss: Boss {
                phase,
                ..Boss::default()
            },
            ..State::default()
        }
    }
    fn ready() -> State {
        pilot(1, 0, Showdown::None)
    }

    // Reproduce the 4.0 two-thumb and handling checks through the live engine.
    #[test]
    fn simultaneous_and_staggered_chords_use_one_impulse_and_one_wing() {
        let mut rules = Rules::authored();
        for delay in [0, 1, 3, 6, 7] {
            let mut s = rules.begin();
            s.player.wing = 1;
            let mut w = Wings::default();
            let mut events = vec![];
            w.down(1, -1, Vec2::ZERO, 0.);
            for t in 0..9 {
                if t == delay {
                    w.down(2, 1, Vec2::ZERO, t as f64 / 60.);
                }
                events.extend(tick(&mut rules, &mut s, &mut w));
                if t >= delay {
                    assert_eq!(s.player.body.vx, 0);
                    assert_eq!(s.player.body.vy, -333 + 21 * (t + 1));
                }
            }
            assert_eq!(count(&events, flap), 1);
            assert_eq!(count(&events, chord), usize::from(delay > 0));
            assert_eq!(s.player.wing, 0);
        }
    }
    #[test]
    fn holding_steers_without_repeating_and_reverses_on_tick_22() {
        let mut rules = Rules::authored();
        for sign in [-1, 1] {
            let mut s = rules.begin();
            let mut w = Wings::default();
            w.down(1, sign, Vec2::ZERO, 0.);
            for _ in 0..16 {
                tick(&mut rules, &mut s, &mut w);
            }
            let direction = i64::from(sign);
            assert_eq!(s.player.body.vx * direction, 444);
            assert_eq!(s.player.wing, 63);
            w.up(1, false);
            w.down(1, -sign, Vec2::ZERO, 16. / 60.);
            let x = s.player.body.x;
            let mut overrun = 0;
            for t in 17..=22 {
                tick(&mut rules, &mut s, &mut w);
                let vx = s.player.body.vx * direction;
                assert_eq!(vx < 0, t == 22);
                overrun = overrun.max((s.player.body.x - x) * direction);
            }
            assert_eq!(s.player.body.vx * direction, -6);
            assert_eq!(overrun, 358);
            assert_eq!(s.player.wing, 62);
        }
    }
    #[test]
    fn released_rolls_and_held_chords_have_distinct_deadlines() {
        let s = ready();
        for sent in [false, true] {
            for (release, limit) in [(true, 65), (false, 130)] {
                for elapsed in [1, limit, limit + 1, 160] {
                    let mut w = Wings::default();
                    w.down(1, -1, Vec2::ZERO, 0.);
                    if sent {
                        assert_eq!(w.frame(&s, false).flap.map(Flap::label).unwrap(), "LEFT");
                    }
                    if release {
                        w.up(1, false);
                    }
                    // Android often gives the new thumb the same numeric ID.
                    w.down(
                        if release { 1 } else { 2 },
                        1,
                        Vec2::ZERO,
                        elapsed as f64 / 1000.,
                    );
                    if elapsed <= limit {
                        let f = w.frame(&s, false);
                        assert_eq!(f.flap.map(Flap::label).unwrap(), "STRAIGHT");
                        assert_eq!(f.steer, release.then_some(Wing::Right));
                        assert_eq!(f.flap == Some(Flap::Straighten), sent);
                    } else {
                        if !sent {
                            assert_eq!(w.frame(&s, false).flap.map(Flap::label).unwrap(), "LEFT");
                        }
                        assert_eq!(w.frame(&s, false).flap.map(Flap::label).unwrap(), "RIGHT");
                    }
                    assert!(w.frame(&s, false).flap.is_none());
                }
            }
        }
    }
    #[test]
    fn either_thumb_can_be_replaced_at_the_original_deadline() {
        let mut rules = Rules::authored();
        for (sent, lost) in [(false, 1), (false, 2), (true, 2)] {
            for expired in [false, true] {
                let mut s = rules.begin();
                let mut w = Wings::default();
                let mut events = vec![];
                w.down(1, -1, Vec2::ZERO, 0.);
                if sent {
                    events.extend(tick(&mut rules, &mut s, &mut w));
                }
                w.down(2, 1, Vec2::ZERO, 0.024);
                w.up(lost, true);
                let at = if lost == 1 { 0.024 } else { 0. };
                w.down(
                    lost,
                    if lost == 1 { -1 } else { 1 },
                    Vec2::ZERO,
                    at + if expired { 0.131 } else { 0.130 },
                );
                for _ in 0..8 {
                    events.extend(tick(&mut rules, &mut s, &mut w));
                }
                assert_eq!(count(&events, flap), 1 + usize::from(expired));
                assert_eq!(count(&events, chord), usize::from(sent && !expired));
                assert_eq!(s.player.wing, if expired { 62 } else { 63 });
            }
        }
    }
    #[test]
    fn cooldown_buffers_quick_taps_but_never_refreshes_a_stale_chord() {
        let mut rules = Rules::authored();
        let mut s = rules.begin();
        let mut w = Wings::default();
        w.down(1, -1, Vec2::ZERO, 0.);
        w.up(1, false);
        assert_eq!(count(&tick(&mut rules, &mut s, &mut w), flap), 1);
        w.down(1, -1, Vec2::ZERO, 0.02);
        w.up(1, false);
        for wait in 1..=10 {
            let events = tick(&mut rules, &mut s, &mut w);
            assert_eq!(count(&events, flap), usize::from(wait == 7));
        }
        assert_eq!(s.player.wing, 62);
        w.down(1, -1, Vec2::ZERO, 1.);
        w.down(2, 1, Vec2::ZERO, 1.);
        for _ in 1..10 {
            w.frame(&State::default(), false);
        }
        w.up(1, true);
        w.down(1, -1, Vec2::ZERO, 1.1);
        w.frame(&State::default(), false);
        assert!(w.frame(&ready(), false).flap.is_none());
    }
    #[test]
    fn queued_taps_keep_separate_deadlines_and_a_four_edge_cap() {
        let mut w = Wings::default();
        let s = ready();
        for blocked in [
            pilot(1, 91, Showdown::None),
            pilot(1, 0, Showdown::Transition),
            pilot(0, 0, Showdown::None),
        ] {
            for t in 0..10 {
                if t == 0 || t == 3 {
                    w.down(1, -1, Vec2::ZERO, t as f64 / 60.);
                    w.up(1, false);
                }
                assert!(w.frame(&blocked, false).flap.is_none());
            }
            assert_eq!(w.frame(&s, false).flap.map(Flap::label).unwrap(), "LEFT");
            assert!(w.frame(&s, false).flap.is_none());
        }
        for t in 0..5 {
            w.down(1, -1, Vec2::ZERO, t as f64 / 60.);
            w.up(1, false);
        }
        for t in 0..5 {
            assert_eq!(w.frame(&s, false).flap.is_some(), t < 4);
        }
    }
    #[test]
    fn lifting_one_thumb_restores_steering_without_an_extra_flap() {
        let mut rules = Rules::authored();
        let mut s = rules.begin();
        let mut w = Wings::default();
        w.down(1, -1, Vec2::ZERO, 0.);
        w.down(2, 1, Vec2::ZERO, 0.);
        tick(&mut rules, &mut s, &mut w);
        assert_eq!(s.player.body.vx, 0);
        w.up(1, false);
        for _ in 0..8 {
            assert_eq!(count(&tick(&mut rules, &mut s, &mut w), flap), 0);
        }
        assert!(s.player.body.vx > 0);
        assert_eq!(s.player.wing, 63);
        w.up(2, false);
        let f = w.frame(&s, false);
        assert!(!f.held);
        assert_ne!(f.steer, Some(Wing::Right));
    }
    #[test]
    fn dart_is_once_per_thumb_and_preserves_the_other_wing() {
        let mut rules = Rules::authored();
        let mut s = rules.begin();
        let mut w = Wings::default();
        w.down(1, -1, Vec2::ZERO, 0.);
        w.down(2, 1, Vec2::ZERO, 0.);
        w.drag(1, vec2(210., 24.)); // crossing the deck cannot change sides
        w.drag(1, vec2(0., 14.));
        assert!(w.held(-1) && w.held(1) && w.darts.is_empty());
        w.drag(1, vec2(10., 15.));
        w.drag(1, vec2(0., 48.));
        w.up(1, false);
        let events = tick(&mut rules, &mut s, &mut w);
        assert!(events.contains(&sim::Event::Dart(Wing::Left)));
        assert!(events.contains(&sim::Event::Flap(Some(Wing::Right))));
        assert_eq!(count(&tick(&mut rules, &mut s, &mut w), dart), 0);
        assert!(w.held(1) && !w.held(-1));
        w.drag(2, vec2(0., 28.));
        w.up(2, true);
        let f = w.frame(&s, false);
        assert!(f.dart.is_none());
        assert!(!f.held);
    }
    #[test]
    fn two_darts_are_independent_and_cancel_only_their_own_flaps() {
        let mut w = Wings::default();
        w.down(1, -1, Vec2::ZERO, 0.);
        w.down(2, 1, Vec2::ZERO, 0.);
        for id in [2, 1] {
            w.drag(id, vec2(0., 20.));
            w.up(id, false);
        }
        for side in [Some(Wing::Right), Some(Wing::Left), None] {
            let f = w.frame(&ready(), false);
            assert_eq!(f.dart, side);
            assert!(f.flap.is_none());
        }
    }
    #[test]
    fn recycled_ids_cannot_cancel_an_earlier_tap_or_keep_a_stale_wing() {
        let mut w = Wings::default();
        let s = ready();
        w.down(1, -1, Vec2::ZERO, 0.);
        w.up(1, false);
        w.down(1, -1, Vec2::ZERO, 0.1);
        w.up(1, true);
        assert_eq!(w.frame(&s, false).flap.map(Flap::label).unwrap(), "LEFT");
        assert!(w.frame(&s, false).flap.is_none());
        w.down(2, -1, Vec2::ZERO, 1.);
        w.down(2, 1, Vec2::ZERO, 1.01); // missed release
        let f = w.frame(&s, false);
        assert_eq!(f.flap.map(Flap::label).unwrap(), "RIGHT");
        assert_eq!(f.steer, Some(Wing::Right));
        w.up(2, false);
        assert!(!w.frame(&s, false).held);
    }
    #[test]
    fn keyboard_aliases_and_repeat_share_one_flap_and_keep_full_grace() {
        let mut w = Wings::default();
        let s = ready();
        let key = |k: KeyCode| u64::MAX - 1 - k as u64;
        w.down(key(KeyCode::A), -1, Vec2::ZERO, 0.);
        w.down(key(KeyCode::Left), -1, Vec2::ZERO, 0.01);
        w.down(key(KeyCode::A), -1, Vec2::ZERO, 0.02);
        w.up(key(KeyCode::A), false);
        assert!(w.held(-1));
        w.up(key(KeyCode::Left), false);
        w.down(key(KeyCode::Right), 1, Vec2::ZERO, 0.130);
        assert_eq!(
            w.frame(&s, false).flap.map(Flap::label).unwrap(),
            "STRAIGHT"
        );
        assert!(w.frame(&s, false).flap.is_none());
    }
}
