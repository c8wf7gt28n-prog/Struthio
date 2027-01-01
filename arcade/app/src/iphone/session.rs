//! How iOS shares out the loudspeaker among the apps.
use objc2::rc::Retained;
use objc2_avf_audio::{AVAudioSession, AVAudioSessionCategoryAmbient};

pub struct Session(Retained<AVAudioSession>);

impl Session {
    pub fn of_this_app() -> Session {
        // SAFETY: it is there as long as the app is.
        Session(unsafe { AVAudioSession::sharedInstance() })
    }

    /// Has the game's sounds go with the player's own music, and be silent when
    /// the phone is.
    pub fn mix_with_others(&self) {
        // SAFETY: a constant of the system, and a use that every app may make
        // of its session.
        if let Some(ambient) = unsafe { AVAudioSessionCategoryAmbient }
            && let Err(error) = unsafe { self.0.setCategory_error(ambient) }
        {
            eprintln!("the sound is not mixed with others: {error}");
        }
    }

    pub fn begin(&self) {
        // SAFETY: as above.
        if let Err(error) = unsafe { self.0.setActive_error(true) } {
            eprintln!("the phone keeps the sound to itself: {error}");
        }
    }

    /// Whether somebody else is playing music.
    pub fn hears_music(&self) -> bool {
        // SAFETY: as above.
        unsafe { self.0.secondaryAudioShouldBeSilencedHint() }
    }
}
