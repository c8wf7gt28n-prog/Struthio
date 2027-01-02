//! The phone: what it says about itself, and what it does for the game beyond
//! showing and sounding.
use super::java::{
    Activity, AudioManager, Collections, GlobalSettings, Rect, VibrationEffect,
    Vibrator, WindowInsetsType,
};
use super::souvenir::{Souvenir, png_of};
use crate::host::{LICENCES, Phone, Shake};
use crate::room::Measures;
use android_activity::AndroidApp;
use jni::objects::JObject;
use jni::sys::{jint, jobject};
use jni::{Env, JavaVM, errors};
use std::error::Error;
use std::io::{Cursor, Read};
use std::thread;
use struthio::gfx::Surface;
use struthio::host::Extra;

/// `VibrationEffect.EFFECT_TICK` and `EFFECT_CLICK`: what a phone's maker found
/// to feel like one.
const TICK: jint = 2;
const CLICK: jint = 0;
/// `VibrationEffect.DEFAULT_AMPLITUDE`.
const AS_USUAL: jint = -1;
/// `WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE`: they come
/// for a moment, and lie over the game.
const COME_WHEN_ASKED: jint = 2;

#[derive(Clone)]
pub struct Handset {
    app: AndroidApp,
}

impl Handset {
    pub fn new(app: AndroidApp) -> Handset {
        Handset { app }
    }

    /// Whether the player asked the phone for less motion.
    pub fn is_calm(&self) -> bool {
        self.ask("how much may move", |env, activity| {
            let resolver = activity.get_content_resolver(env)?;
            // How long the phone's own movements take: 1 is as usual, and for
            // such a player they are over at once.
            let name = env.new_string("animator_duration_scale")?;
            Ok(GlobalSettings::get_float(env, resolver, name, 1.0)? == 0.0)
        })
        .unwrap_or(false)
    }

    /// Whether somebody else is playing music.
    pub fn hears_music(&self) -> bool {
        self.ask("whether there is music", |env, activity| {
            let audio = service(env, activity, "audio")?;
            AudioManager::cast_local(env, audio)?.is_music_active(env)
        })
        .unwrap_or(false)
    }

    /// The measures of the app's window, in the screen's own pixels.
    pub fn window(&self) -> Option<Measures> {
        self.ask("how large the window is", |env, activity| {
            let metrics = activity
                .get_window_manager(env)?
                .get_current_window_metrics(env)?;
            let bounds = metrics.get_bounds(env)?;
            let (width, height) = (bounds.width(env)?, bounds.height(env)?);
            let camera = WindowInsetsType::display_cutout(env)?;
            let edges =
                metrics.get_window_insets(env)?.get_insets(env, camera)?;
            Ok(Measures {
                width: width.into(),
                height: height.into(),
                left: edges.left(env)?.into(),
                top: edges.top(env)?.into(),
                right: edges.right(env)?.into(),
            })
        })
    }

    /// Hides the system's bars, and has a thumb that comes in from the edge
    /// beat a wing and not leave the game.
    pub fn fill_the_screen(&self) {
        self.tell("to leave the screen to the game", |env, activity| {
            let window = activity.get_window(env)?;
            let bars = window.get_insets_controller(env)?;
            let all = WindowInsetsType::system_bars(env)?;
            bars.set_system_bars_behavior(env, COME_WHEN_ASKED)?;
            bars.hide(env, all)?;

            let view = window.get_decor_view(env)?;
            let (width, height) = (view.get_width(env)?, view.get_height(env)?);
            let everywhere = Rect::new(env, 0, 0, width, height)?;
            let everywhere = Collections::singleton_list(env, everywhere)?;
            view.set_system_gesture_exclusion_rects(env, everywhere)
        });
    }

    /// What is in one of the extras, if the app has it. `common.sh` packs the
    /// book and the stencil, where they are at hand.
    fn contents(&self, extra: Extra) -> Option<Box<dyn Read>> {
        let packed = match extra {
            Extra::Book => c"book.pdf",
            Extra::Stencil => c"stencil.zip",
            Extra::Licences => return Some(Box::new(LICENCES.as_bytes())),
        };
        let file = self.app.asset_manager().open(packed)?;
        Some(Box::new(file))
    }

    /// Gives the player something to keep, with what `open` finds to be in it.
    /// It has a thread of its own: this takes a while, and the game goes on.
    fn give<R, F>(&self, souvenir: Souvenir, open: F)
    where
        R: Read,
        F: FnOnce(&Handset) -> Result<R, Box<dyn Error>> + Send + 'static,
    {
        let handset = self.clone();
        thread::spawn(move || {
            let kept = open(&handset).and_then(|mut contents| {
                handset.with_activity(|env, activity| {
                    souvenir.keep(env, activity, &mut contents)
                })
            });
            if let Err(error) = kept {
                eprintln!("{} could not be kept: {error}", souvenir.name);
            }
        });
    }

    /// Asks Android something, on this thread.
    fn ask<T>(
        &self,
        what: &str,
        ask: impl FnOnce(&mut Env<'_>, &Activity<'_>) -> errors::Result<T>,
    ) -> Option<T> {
        self.with_activity(ask)
            .inspect_err(|error| {
                eprintln!("Android does not say {what}: {error}")
            })
            .ok()
    }

    /// Tells Android something, on the thread that windows live on, in a
    /// moment.
    fn tell(
        &self,
        what: &'static str,
        tell: impl FnOnce(&mut Env<'_>, &Activity<'_>) -> errors::Result<()>
        + Send
        + 'static,
    ) {
        let handset = self.clone();
        self.app.run_on_java_main_thread(Box::new(move || {
            if let Err(error) = handset.with_activity(tell) {
                eprintln!("Android was told {what}: {error}");
            }
        }));
    }

    fn with_activity<T, E: From<errors::Error>>(
        &self,
        act: impl FnOnce(&mut Env<'_>, &Activity<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        // SAFETY: it is Android's own, and there for as long as the app is.
        let java = unsafe { JavaVM::from_raw(self.app.vm_as_ptr().cast()) };
        java.attach_current_thread(|env| {
            let activity = self.app.activity_as_ptr() as jobject;
            // SAFETY: that is what it is, and the app keeps it for as long as
            // anybody keeps the app.
            let activity = unsafe { env.as_cast_raw::<Activity>(&activity)? };
            act(env, &activity)
        })
    }
}

impl Phone for Handset {
    fn shake(&self, shake: Shake) {
        self.tell("to shake", move |env, activity| {
            let effect = match shake {
                Shake::Light => VibrationEffect::create_predefined(env, TICK)?,
                Shake::Firm => VibrationEffect::create_predefined(env, CLICK)?,
                Shake::Long { ms } => {
                    VibrationEffect::create_one_shot(env, ms.into(), AS_USUAL)?
                }
            };
            let vibrator = service(env, activity, "vibrator")?;
            Vibrator::cast_local(env, vibrator)?.vibrate(env, effect)
        });
    }

    fn announce(&self, words: &str) {
        let words = words.to_string();
        self.tell("to say something", move |env, activity| {
            let words = env.new_string(words)?;
            activity
                .get_window(env)?
                .get_decor_view(env)?
                .announce_for_accessibility(env, words)
        });
    }

    fn offer(&self, name: &str, picture: &Surface) {
        let picture = picture.clone();
        self.give(Souvenir::picture(name), move |_| {
            Ok(Cursor::new(png_of(&picture)?))
        });
    }

    fn has(&self, extra: Extra) -> bool {
        self.contents(extra).is_some()
    }

    fn hand_over(&self, extra: Extra) {
        self.give(Souvenir::extra(extra), move |handset| {
            handset.contents(extra).ok_or_else(|| "it was not packed".into())
        });
    }

    fn leave(&self) {
        self.ask("goodbye", |env, activity| {
            activity.move_task_to_back(env, true)
        });
    }
}

fn service<'local>(
    env: &mut Env<'local>,
    activity: &Activity<'_>,
    name: &str,
) -> errors::Result<JObject<'local>> {
    let name = env.new_string(name)?;
    activity.get_system_service(env, name)
}
