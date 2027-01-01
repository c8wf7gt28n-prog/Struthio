//! What the phone does for the game beyond showing and sounding, and what it
//! says about itself.
use super::java::{
    Activity, AudioManager, Collections, ContentValues, Downloads,
    GlobalSettings, Images, Intent, Rect, Uri, VibrationEffect, Vibrator,
    WindowInsetsType,
};

use crate::room::Room;
use crate::shell::Phone;
use android_activity::AndroidApp;
use jni::objects::{JCharSequence, JObject};
use jni::sys::{jint, jobject};
use jni::{Env, JavaVM, errors};
use ndk::asset::Asset;

use ndk::bitmap::{
    Bitmap, BitmapCompressError, BitmapCompressFormat, BitmapFormat, BitmapInfo,
};

use ndk::data_space::DataSpace;
use std::error::Error;
use std::ffi::CStr;
use std::fs::File;
use std::io::{self, Write};
use std::os::fd::FromRawFd;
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
/// `Intent.FLAG_GRANT_READ_URI_PERMISSION`.
const MAY_BE_READ: jint = 1;

#[derive(Clone)]
pub struct Device {
    app: AndroidApp,
}

impl Device {
    pub fn new(app: AndroidApp) -> Device {
        Device { app }
    }

    /// Whether the player asked the phone for less motion.
    pub fn is_calm(&self) -> bool {
        self.ask("how much may move", |env, activity| {
            let resolver = activity.get_content_resolver(env)?;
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

    /// The width and height of the window, and the part of it that no camera
    /// looks out of. At the foot that goes to the edge.
    pub fn window(&self) -> Option<(f64, f64, Room)> {
        self.ask("how large the window is", |env, activity| {
            let metrics = activity
                .get_window_manager(env)?
                .get_current_window_metrics(env)?;
            let bounds = metrics.get_bounds(env)?;
            let (width, height) =
                (f64::from(bounds.width(env)?), f64::from(bounds.height(env)?));
            let camera = WindowInsetsType::display_cutout(env)?;
            let edges =
                metrics.get_window_insets(env)?.get_insets(env, camera)?;
            let [left, top, right] =
                [edges.left(env)?, edges.top(env)?, edges.right(env)?]
                    .map(f64::from);
            Ok((
                width,
                height,
                Room {
                    x: left,
                    y: top,
                    width: width - left - right,
                    height: height - top,
                },
            ))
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

    /// Puts a file among the player's own, and offers to send it to somebody or
    /// to open it.
    fn keep(
        &self,
        about: &About<'_>,
        write: impl FnOnce(&mut File) -> io::Result<()>,
    ) -> Result<(), Box<dyn Error>> {
        self.with_activity(|env, activity| {
            let (uri, mut file) = new_file(env, activity, about)?;
            write(&mut file)?;
            drop(file);
            Ok(offer_to_send(env, activity, &uri, about.kind)?)
        })
    }

    /// One of the files that the app was packed with, if it was.
    fn packed(&self, extra: Extra) -> Option<Asset> {
        self.app.asset_manager().open(packed_as(extra).1)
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
        let device = self.clone();
        self.app.run_on_java_main_thread(Box::new(move || {
            if let Err(error) = device.with_activity(tell) {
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

impl Phone for Device {
    fn buzz(&self, ms: u16) {
        self.tell("to shake", move |env, activity| {
            let effect = match ms {
                0..=10 => VibrationEffect::create_predefined(env, TICK)?,
                11..=30 => VibrationEffect::create_predefined(env, CLICK)?,
                _ => {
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
        let (device, name, picture) =
            (self.clone(), name.to_string(), picture.clone());
        thread::spawn(move || {
            let about = About {
                name: &name,
                kind: "image/png",
                folder: Folder::Pictures,
            };
            let kept = png_of(&picture).map_err(Into::into).and_then(|png| {
                device.keep(&about, |file| file.write_all(&png))
            });
            if let Err(error) = kept {
                eprintln!("the picture could not be kept: {error}");
            }
        });
    }

    fn has_extras(&self) -> bool {
        [Extra::Book, Extra::Stencil]
            .into_iter()
            .all(|extra| self.packed(extra).is_some())
    }

    fn hand_over(&self, extra: Extra) {
        let device = self.clone();
        thread::spawn(move || {
            let Some(mut packed) = device.packed(extra) else { return };
            let (name, _, kind) = packed_as(extra);
            let about = About { name, kind, folder: Folder::Downloads };
            if let Err(error) = device
                .keep(&about, |file| io::copy(&mut packed, file).map(drop))
            {
                eprintln!("{name} could not be kept: {error}");
            }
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

/// Where a file goes among the player's own.
#[derive(Clone, Copy)]
enum Folder {
    Pictures,
    Downloads,
}

/// A file for the player: its name, what Android calls its kind, and where it
/// goes.
struct About<'a> {
    name: &'a str,
    kind: &'a str,
    folder: Folder,
}

/// What an extra is called among the player's files, where `common.sh` packed
/// it in the app, and its kind.
fn packed_as(extra: Extra) -> (&'static str, &'static CStr, &'static str) {
    match extra {
        Extra::Book => {
            ("STRUTHIO The Source Code.pdf", c"book.pdf", "application/pdf")
        }
        Extra::Stencil => (
            "STRUTHIO Make your own stencil.zip",
            c"stencil.zip",
            "application/zip",
        ),
    }
}

/// A new file among the player's own, still empty.
fn new_file<'local>(
    env: &mut Env<'local>,
    activity: &Activity<'_>,
    about: &About<'_>,
) -> errors::Result<(Uri<'local>, File)> {
    let path = match about.folder {
        Folder::Pictures => "Pictures/STRUTHIO",
        Folder::Downloads => "Download/STRUTHIO",
    };
    let values = ContentValues::new(env)?;
    for (key, value) in [
        ("_display_name", about.name),
        ("mime_type", about.kind),
        ("relative_path", path),
    ] {
        let (key, value) = (env.new_string(key)?, env.new_string(value)?);
        values.put(env, key, value)?;
    }
    let resolver = activity.get_content_resolver(env)?;
    let folder = match about.folder {
        Folder::Pictures => Images::external_content_uri(env)?,
        Folder::Downloads => Downloads::external_content_uri(env)?,
    };
    let uri = resolver.insert(env, folder, values)?;
    let to_write = env.new_string("w")?;
    let file =
        resolver.open_file_descriptor(env, &uri, to_write)?.detach_fd(env)?;
    // SAFETY: Java has let go of the file.
    Ok((uri, unsafe { File::from_raw_fd(file) }))
}

/// Shows the player whom, and with which of their apps, they can send the file
/// to.
fn offer_to_send(
    env: &mut Env<'_>,
    activity: &Activity<'_>,
    file: &Uri<'_>,
    kind: &str,
) -> errors::Result<()> {
    let send = env.new_string("android.intent.action.SEND")?;
    let kind = env.new_string(kind)?;
    let stream = env.new_string("android.intent.extra.STREAM")?;
    let intent = Intent::new(env, send)?;
    intent.set_type(env, kind)?;
    intent.put_extra(env, stream, file)?;
    intent.add_flags(env, MAY_BE_READ)?;
    let sheet = Intent::create_chooser(env, intent, JCharSequence::null())?;
    activity.start_activity(env, sheet)
}

fn png_of(picture: &Surface) -> Result<Vec<u8>, BitmapCompressError> {
    let (width, height) = (picture.width() as u32, picture.height() as u32);
    let info =
        BitmapInfo::new(width, height, width * 4, BitmapFormat::RGBA_8888);
    let mut png = Vec::new();
    let write = |bytes: &[u8]| {
        png.extend_from_slice(bytes);
        Ok(())
    };
    let pixels = picture.pixels().as_ptr().cast();
    // SAFETY: there are as many pixels as `info` says.
    unsafe {
        Bitmap::compress_raw(
            &info,
            DataSpace::Srgb,
            pixels,
            BitmapCompressFormat::Png,
            100,
            write,
        )?
    };
    Ok(png)
}
