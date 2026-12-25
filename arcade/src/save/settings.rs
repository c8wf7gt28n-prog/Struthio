//! How the player likes the game: loudness, and the effects that can be
//! switched off. Each setting is read on its own, so one that is missing or
//! makes no sense takes its default and costs none of the others.
use super::json::Json;

/// A loudness the player chose, from 0 (silent) to `Volume::LOUDEST`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Volume(u8);

impl Volume {
    pub const LOUDEST: u8 = 10;
    pub const SILENT: Volume = Volume(0);
    pub const FULL: Volume = Volume(Volume::LOUDEST);

    /// The volume at `level`, or the loudest if `level` is beyond it.
    pub fn new(level: u8) -> Volume {
        Volume(level.min(Volume::LOUDEST))
    }

    /// 0 to `Volume::LOUDEST`.
    pub fn level(self) -> u8 {
        self.0
    }

    pub fn louder(self) -> Volume {
        Volume::new(self.0 + 1)
    }

    pub fn quieter(self) -> Volume {
        Volume(self.0.saturating_sub(1))
    }

    /// What to multiply a sound's gain by: 0 to 1, and 1 at the loudest, so
    /// that a game nobody has turned down sounds as it was made. The steps
    /// follow a square law, which is how even steps of loudness are heard.
    pub fn gain(self) -> f32 {
        let fraction = f32::from(self.0) / f32::from(Volume::LOUDEST);
        fraction * fraction
    }
}

/// What the wings under the player's thumbs are feathered in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Plumage {
    /// As the player's own bird.
    #[default]
    Blue,
    Ember,
    Violet,
    Jade,
    Moon,
}

impl Plumage {
    pub const ALL: [Plumage; 5] = [Plumage::Blue, Plumage::Ember, Plumage::Violet, Plumage::Jade, Plumage::Moon];

    /// What it is called, on the settings screen and in what is stored.
    pub fn name(self) -> &'static str {
        match self {
            Plumage::Blue => "BLUE",
            Plumage::Ember => "EMBER",
            Plumage::Violet => "VIOLET",
            Plumage::Jade => "JADE",
            Plumage::Moon => "MOON",
        }
    }

    /// The next one, and after the last the first again.
    pub fn next(self) -> Plumage {
        Plumage::ALL[(self as usize + 1) % Plumage::ALL.len()]
    }

    /// The one before, and before the first the last.
    pub fn previous(self) -> Plumage {
        Plumage::ALL[(self as usize + Plumage::ALL.len() - 1) % Plumage::ALL.len()]
    }

    fn named(name: &str) -> Option<Plumage> {
        Plumage::ALL.into_iter().find(|plumage| plumage.name() == name)
    }
}

/// Everything the settings screen can change.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Settings {
    /// Wing beats, jousts, rings.
    pub sound: Volume,
    pub music: Volume,
    /// The screen shakes at a hard landing or a joust.
    pub shake: bool,
    /// Flashes are softened, for eyes that flashing troubles.
    pub reduced_flashing: bool,
    /// The picture is drawn with the dark lines of an arcade tube.
    pub scanlines: bool,
    /// The best run flies beside this one as a ghost.
    pub ghost: bool,
    /// The device buzzes, where it can.
    pub vibration: bool,
    /// How the wings under the thumbs look.
    pub plumage: Plumage,
}

impl Default for Settings {
    /// The game as it was before there were settings: full volume, shake,
    /// flashes and vibration as made, no scanlines; and the ghost shown.
    fn default() -> Settings {
        Settings {
            sound: Volume::FULL,
            music: Volume::FULL,
            shake: true,
            reduced_flashing: false,
            scanlines: false,
            ghost: true,
            vibration: true,
            plumage: Plumage::Blue,
        }
    }
}

impl Settings {
    /// The settings stored text holds, with the default for each one it lacks.
    pub(super) fn read(text: Option<&str>) -> Settings {
        let defaults = Settings::default();
        let Some(json) = text.and_then(|text| Json::read(text).ok()) else { return defaults };
        let volume = |key: &str, default: Volume| {
            let level = json.field(key).and_then(Json::number).and_then(|level| u8::try_from(level).ok());
            level.filter(|level| *level <= Volume::LOUDEST).map_or(default, Volume::new)
        };
        let switch = |key: &str, default: bool| json.field(key).and_then(Json::bool).unwrap_or(default);
        Settings {
            sound: volume("sound", defaults.sound),
            music: volume("music", defaults.music),
            shake: switch("shake", defaults.shake),
            reduced_flashing: switch("reducedFlashing", defaults.reduced_flashing),
            scanlines: switch("scanlines", defaults.scanlines),
            ghost: switch("ghost", defaults.ghost),
            vibration: switch("vibration", defaults.vibration),
            plumage: json.field("plumage").and_then(Json::text).and_then(Plumage::named).unwrap_or(defaults.plumage),
        }
    }

    /// The settings as text to store.
    pub(super) fn written(&self) -> String {
        Json::object([
            ("sound", Json::Number(i64::from(self.sound.level()))),
            ("music", Json::Number(i64::from(self.music.level()))),
            ("shake", Json::Bool(self.shake)),
            ("reducedFlashing", Json::Bool(self.reduced_flashing)),
            ("scanlines", Json::Bool(self.scanlines)),
            ("ghost", Json::Bool(self.ghost)),
            ("vibration", Json::Bool(self.vibration)),
            ("plumage", Json::Text(self.plumage.name().to_string())),
        ])
        .written()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_volume_stays_between_silent_and_the_loudest() {
        assert_eq!(Volume::new(200), Volume::FULL);
        assert_eq!(Volume::FULL.louder(), Volume::FULL);
        assert_eq!(Volume::SILENT.quieter(), Volume::SILENT);
        assert_eq!(Volume::new(4).louder().level(), 5);
        assert_eq!(Volume::new(4).quieter().level(), 3);
    }

    #[test]
    fn the_loudest_volume_leaves_a_sound_as_it_was_made_and_each_step_down_is_quieter() {
        assert_eq!(Volume::FULL.gain(), 1.0);
        assert_eq!(Volume::SILENT.gain(), 0.0);
        let gains: Vec<f32> = (0..=Volume::LOUDEST).map(|level| Volume::new(level).gain()).collect();
        assert!(gains.is_sorted_by(|quiet, loud| quiet < loud));
    }

    #[test]
    fn with_nothing_stored_the_settings_are_the_defaults() {
        assert_eq!(Settings::read(None), Settings::default());
        for junk in ["", "not json", "[]", "7", "{}", "{\"sound\":\"loud\",\"shake\":1}"] {
            assert_eq!(Settings::read(Some(junk)), Settings::default(), "{junk}");
        }
    }

    #[test]
    fn every_setting_comes_back_as_it_was_stored() {
        let changed = Settings {
            sound: Volume::new(3),
            music: Volume::SILENT,
            shake: false,
            reduced_flashing: true,
            scanlines: true,
            ghost: false,
            vibration: false,
            plumage: Plumage::Moon,
        };
        assert_eq!(Settings::read(Some(&changed.written())), changed);
        assert_eq!(Settings::read(Some(&Settings::default().written())), Settings::default());
    }

    #[test]
    fn the_plumages_go_round_both_ways() {
        for plumage in Plumage::ALL {
            assert_eq!(plumage.next().previous(), plumage);
            assert_eq!(Plumage::named(plumage.name()), Some(plumage));
        }
        assert_eq!(Plumage::Moon.next(), Plumage::Blue);
    }

    #[test]
    fn a_setting_that_makes_no_sense_takes_its_default_and_the_rest_are_kept() {
        let stored =
            r#"{"sound":11,"music":4,"shake":"no","reducedFlashing":true,"ghost":null,"plumage":"PLAID","later":[1]}"#;
        let expected = Settings { music: Volume::new(4), reduced_flashing: true, ..Settings::default() };
        assert_eq!(Settings::read(Some(stored)), expected);
        assert_eq!(Settings::read(Some(r#"{"sound":-1,"music":0}"#)).music, Volume::SILENT);
        assert_eq!(Settings::read(Some(r#"{"sound":-1,"music":0}"#)).sound, Volume::FULL);
    }
}
