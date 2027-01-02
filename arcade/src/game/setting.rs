//! What the player can set: what each setting is called, what it is set to, and
//! what turning it does.
use crate::save::{Settings, Volume};

/// Something the player can set.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Setting {
    Sound,
    Music,
    Shake,
    Flashes,
    Scanlines,
    Ghost,
    Vibration,
    Plumage,
}

impl Setting {
    /// In the order of their card.
    pub const ALL: [Setting; 8] = [
        Setting::Sound,
        Setting::Music,
        Setting::Shake,
        Setting::Flashes,
        Setting::Scanlines,
        Setting::Ghost,
        Setting::Vibration,
        Setting::Plumage,
    ];

    /// What it is called, and what it is set to.
    pub fn shown(self, settings: &Settings) -> (&'static str, String) {
        let switch = |on: bool| if on { "ON" } else { "OFF" }.to_string();
        let loudness = |volume: Volume| match volume {
            Volume::SILENT => switch(false),
            _ => volume.level().to_string(),
        };
        match self {
            Setting::Sound => ("SOUND", loudness(settings.sound)),
            Setting::Music => ("MUSIC", loudness(settings.music)),
            Setting::Shake => ("SCREEN SHAKE", switch(settings.shake)),
            Setting::Flashes => ("FLASHES", switch(!settings.reduced_flashing)),
            Setting::Scanlines => ("SCANLINES", switch(settings.scanlines)),
            Setting::Ghost => ("GHOST OF YOUR BEST", switch(settings.ghost)),
            Setting::Vibration => ("VIBRATION", switch(settings.vibration)),
            Setting::Plumage => {
                ("PLUMAGE", settings.plumage.name().to_string())
            }
        }
    }

    /// The settings with this one turned `by` one step, 1 for up and -1 for
    /// down. A switch is thrown by either. A finger can only turn things up, and
    /// so silence comes after the loudest.
    pub fn turned(self, mut settings: Settings, by: i32) -> Settings {
        let stepped = |volume: Volume| {
            if by < 0 {
                volume.quieter()
            } else if volume.level() == Volume::LOUDEST {
                Volume::SILENT
            } else {
                volume.louder()
            }
        };
        match self {
            Setting::Sound => settings.sound = stepped(settings.sound),
            Setting::Music => settings.music = stepped(settings.music),
            Setting::Shake => settings.shake ^= true,
            Setting::Flashes => settings.reduced_flashing ^= true,
            Setting::Scanlines => settings.scanlines ^= true,
            Setting::Ghost => settings.ghost ^= true,
            Setting::Vibration => settings.vibration ^= true,
            Setting::Plumage if by > 0 => {
                settings.plumage = settings.plumage.next()
            }
            Setting::Plumage => settings.plumage = settings.plumage.previous(),
        }
        settings
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// All that a setting is set to on the way, if it is turned `by` one step
    /// more often than any setting has steps.
    fn reached(setting: Setting, by: i32) -> BTreeSet<String> {
        let turn = |settings: &Settings| Some(setting.turned(*settings, by));
        std::iter::successors(Some(Settings::default()), turn)
            .take(24)
            .map(|settings| setting.shown(&settings).1)
            .collect()
    }

    #[test]
    fn a_finger_that_can_only_turn_up_reaches_all_that_keys_can() {
        for setting in Setting::ALL {
            let (up, down) = (reached(setting, 1), reached(setting, -1));
            assert!(up.is_superset(&down), "{setting:?}: {up:?}, not {down:?}");
        }
        for volume in [Setting::Sound, Setting::Music] {
            let up = reached(volume, 1);
            assert!(up.len() == 11 && up.contains("OFF"), "{up:?}");
        }
    }

    /// Somebody turns it down until nothing is heard, and once more to be sure.
    #[test]
    fn a_volume_that_is_off_is_not_turned_down_to_the_loudest() {
        let silent = Settings {
            sound: Volume::SILENT,
            music: Volume::SILENT,
            ..Settings::default()
        };
        for volume in [Setting::Sound, Setting::Music] {
            assert_eq!(volume.turned(silent, -1), silent, "{volume:?}");
        }
    }

    #[test]
    fn every_setting_can_be_turned_and_turned_back() {
        let made = Settings::default();
        for setting in Setting::ALL {
            let turned = setting.turned(made, -1);
            assert_ne!(turned, made, "{setting:?}");
            assert_eq!(setting.turned(turned, 1), made, "{setting:?}");
            assert_ne!(
                setting.shown(&turned),
                setting.shown(&made),
                "{setting:?}"
            );
        }
    }
}
