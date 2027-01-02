//! The show: what turns a tick of the rules into something seen, and felt in
//! the hand. The same show plays for a run being flown and for one being
//! watched again. What is heard is the director's business.
use super::words;
use crate::art::riders::Feathers;
use crate::gfx::{Rect, Surface};
use crate::host::Request;
use crate::save::Settings;
use crate::sim::State;
use crate::sim::event::Event;
use crate::sim::state::PLAYER;
use crate::ui::Hud;
use crate::ui::banner::Banner;
use crate::view::fx::Effects;
use crate::view::shot::Shot;
use crate::view::world::World;
use std::collections::VecDeque;

/// Whatever arrives as a run begins is in its place after so many ticks.
const ARRIVAL_TICKS: usize = 60;
/// How long the cabinet buzzes in the hand when the bird lands, in
/// milliseconds.
const LANDING_BUZZ_MS: u16 = 6;

pub struct Show {
    pub world: World,
    pub hud: Hud,
    effects: Effects,
    /// The news being told, and behind it what has yet to be told.
    news: VecDeque<Banner>,
    /// At the last tick the player's bird was there, and in the air.
    present: bool,
    aloft: bool,
}

impl Show {
    pub fn new(world: World, hud: Hud) -> Show {
        Show {
            world,
            hud,
            effects: Effects::load(),
            news: VecDeque::new(),
            present: false,
            aloft: false,
        }
    }

    /// A run, or a replay of one, begins at `state`: nothing is left in the
    /// air.
    pub fn begin(&mut self, state: &State) {
        self.world.begin();
        self.hud.begin(state);
        self.effects.clear();
        self.news.clear();
        self.present = state.player.active();
        self.aloft = false;
    }

    /// Shows a run as it stands at `state`, in the middle of it: whatever would
    /// arrive with a new one is there.
    pub fn take_up(&mut self, state: &State) {
        self.begin(state);
        for _ in 0..ARRIVAL_TICKS {
            self.tick(state, &[], 0.0, 1.0);
        }
    }

    /// Dresses the player's bird in feathers of these colours: those it wears,
    /// and those it loses.
    pub fn dress_player(&mut self, feathers: &Feathers) {
        self.world.dress_player(feathers);
        self.effects.dress_player(feathers);
    }

    /// A tick has passed, or in slow motion the `pace` of one, leaving `state`.
    /// Answers how it feels in the hand, if it is felt at all.
    pub fn tick(
        &mut self,
        state: &State,
        events: &[Event],
        beat: f32,
        pace: f64,
    ) -> Option<Request> {
        self.world.tick(state, events, beat, pace);
        self.hud.tick(state, events);
        self.effects.tick(pace as f32);
        self.effects.take_in(events, state);
        let landed = self.comes_and_goes(state);
        self.tell_the_news(events);

        let landing = landed.then_some(LANDING_BUZZ_MS);
        let longest = events.iter().filter_map(buzz_ms).chain(landing).max();
        longest.map(|ms| Request::Buzz { ms })
    }

    /// The player's bird arrives in a flurry and lands in a puff of dust. True
    /// if it landed.
    fn comes_and_goes(&mut self, state: &State) -> bool {
        let (present, standing) =
            (state.player.active(), state.player.grounded.is_some());
        if present && !self.present {
            self.effects.arrive(state);
        }
        let landed = self.aloft && standing;
        if landed {
            self.effects.land(state);
        }
        (self.present, self.aloft) = (present, present && !standing);
        landed
    }

    /// The news of this tick takes the place of older news, and is told one
    /// piece after the other.
    fn tell_the_news(&mut self, events: &[Event]) {
        if self.news.front_mut().is_some_and(|banner| !banner.tick()) {
            self.news.pop_front();
        }
        let fresh: VecDeque<Banner> =
            events.iter().filter_map(words::banner_for).collect();
        if !fresh.is_empty() {
            self.news = fresh;
        }
    }

    /// Tells this, and nothing of what was being told.
    pub fn announce(&mut self, banner: Banner) {
        self.news = [banner].into();
    }

    /// Draws the world of `state` and everything in the air over it, jolted and
    /// lit as the player allows.
    pub fn draw(
        &mut self,
        frame: &mut Surface,
        state: &State,
        shot: &Shot,
        settings: &Settings,
    ) {
        self.world.draw(frame, state, shot);
        let flashing = shot.lively && !settings.reduced_flashing;
        self.effects.draw(frame, shot, flashing);
        if settings.shake && shot.lively {
            let [across, down] = self.effects.jolt();
            if (across, down) != (0, 0) {
                frame.nudge(across, down);
            }
        }
    }

    /// Draws the news of the run, if there is any, over the world.
    pub fn draw_news(&self, frame: &mut Surface, playfield: Rect) {
        if let Some(banner) = self.news.front() {
            banner.draw(frame, playfield);
        }
    }
}

/// How long the cabinet buzzes in the hand for an event, in milliseconds.
fn buzz_ms(event: &Event) -> Option<u16> {
    match event {
        Event::Ring { .. } => Some(8),
        Event::JoustClash { a: PLAYER, .. } => Some(12),
        Event::JoustWin { .. } => Some(25),
        Event::RoundClear { .. } => Some(60),
        Event::PlayerDeath { .. } => Some(70),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{BLACK, WHITE};
    use crate::pilot::{Pilot, Skill};
    use crate::save::Plumage;
    use crate::sim::step;
    use crate::view::camera::Camera;
    use crate::view::places::Places;

    const PLAYFIELD: Rect = Rect::new(0, 200, 768, 1152);

    const LIFE: Event = Event::ExtraLife { lives: 4 };
    const GOLD_RING_OPEN: Event = Event::GoldRingOpen { round: 1 };
    const CLEAR: Event =
        Event::RoundClear { round: 1, blasted: 4, clean: false };

    /// What the show tells if this happens in its next tick, until it has no
    /// more to say.
    fn told(show: &mut Show, events: &[Event]) -> Vec<String> {
        let state = State::new(7);
        show.tick(&state, events, 0.0, 1.0);
        let mut told = Vec::new();
        while let Some(banner) = show.news.front() {
            told.push(banner.words().to_string());
            show.tick(&state, &[], 0.0, 1.0);
        }
        told.dedup();
        told
    }

    #[test]
    fn news_that_comes_at_once_is_told_one_after_the_other() {
        let all = [LIFE, GOLD_RING_OPEN, CLEAR];
        let each = all.each_ref().map(|event| {
            told(&mut show(), std::slice::from_ref(event)).concat()
        });
        assert_eq!(told(&mut show(), &all), each);
    }

    #[test]
    fn what_is_told_gives_way_to_what_is_new() {
        let mut show = show();
        show.tick(&State::new(7), &[LIFE, GOLD_RING_OPEN], 0.0, 1.0);
        assert_eq!(
            told(&mut show, &[CLEAR]),
            ["ROUND 1 CLEAR"],
            "the gold ring is not at the moon any more"
        );
    }

    fn show() -> Show {
        let world = World::load();
        let hud = Hud::new(Plumage::Azure, world.rings());
        Show::new(world, hud)
    }

    fn shot_of(places: &Places, lively: bool) -> Shot<'_> {
        let (beat, playfield) = (if lively { 0.5 } else { 0.0 }, PLAYFIELD);
        Shot {
            places,
            share: 1.0,
            ghost: None,
            playfield,
            beat,
            lively,
            scanlines: false,
        }
    }

    /// The moon never stands still. True if nothing else has moved from one
    /// picture to the next: the places where they differ lie no further apart
    /// than the moon is wide.
    fn only_the_moon_moved(
        show: &Show,
        before: &Surface,
        after: &Surface,
    ) -> bool {
        let places = (0..before.height())
            .flat_map(|y| (0..before.width()).map(move |x| [x, y]));
        let moved: Vec<[usize; 2]> = places
            .filter(|&[x, y]| before.at(x, y) != after.at(x, y))
            .collect();
        [0, 1].into_iter().all(|way| {
            let (least, most) = (
                moved.iter().map(|at| at[way]).min(),
                moved.iter().map(|at| at[way]).max(),
            );
            most.zip(least).is_none_or(|(most, least)| {
                most - least < show.world.moon().width()
            })
        })
    }

    #[test]
    fn a_run_that_is_taken_up_is_shown_as_it_goes_on_to_look() {
        let (mut show, state) = (show(), State::new(11));
        let places = Places::of(&state, None, Camera::on(&state).view());
        let picture = |show: &mut Show| {
            let mut frame = Surface::filled(768, 1600, BLACK);
            show.draw(
                &mut frame,
                &state,
                &shot_of(&places, false),
                &Settings::default(),
            );
            frame
        };
        show.take_up(&state);
        let taken_up = picture(&mut show);
        for _ in 0..ARRIVAL_TICKS {
            show.tick(&state, &[], 0.0, 1.0);
        }
        let later = picture(&mut show);
        assert!(
            only_the_moon_moved(&show, &taken_up, &later),
            "something was still on its way"
        );
        show.begin(&state);
        assert!(later != picture(&mut show), "with a new run its rings arrive");
    }

    /// A frame is drawn over the last one, of which nothing may be left.
    #[test]
    fn the_show_covers_whatever_was_on_the_frame_before() {
        let (mut show, mut state, mut pilot) =
            (show(), State::new(11), Pilot::new(Skill::Clumsy, 11));
        let mut camera = Camera::on(&state);
        for _ in 0..2400 {
            let input = pilot.fly(&state);
            let events = step(&mut state, &input);
            show.tick(&state, &events, 0.5, 1.0);
            let view = camera.follow(&state);
            // Drawing is most of the work.
            if state.tick % 23 != 0 {
                continue;
            }
            let places = Places::of(&state, None, view);
            let [over_black, over_white] = [BLACK, WHITE].map(|before| {
                let mut frame = Surface::filled(768, 1600, before);
                show.draw(
                    &mut frame,
                    &state,
                    &shot_of(&places, true),
                    &Settings::default(),
                );
                frame
            });
            assert!(
                over_black == over_white,
                "tick {}: what was there before shows through",
                state.tick
            );
        }
    }
}
