//! Stereo game audio. One device worker owns the MP3 decoder, mixer and output.
//! The main loop only sends cues. Neither decoding nor a slow device blocks input.
use serde_json::Value;
#[cfg(any(test, not(target_arch = "wasm32")))]
use std::sync::mpsc::Receiver;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, SyncSender},
    Arc,
};
#[cfg(any(test, not(target_arch = "wasm32")))]
use std::time::Duration;
#[cfg(target_os = "android")]
#[path = "audio/android.rs"]
mod device;
#[cfg(target_os = "ios")]
#[path = "audio/apple.rs"]
mod device;
#[cfg(target_os = "linux")]
#[path = "audio/linux.rs"]
mod device;
mod mixer;
mod space;
#[cfg(target_arch = "wasm32")]
mod web;
use mixer::Cue;
#[cfg(not(target_arch = "wasm32"))]
use mixer::Mixer;

const RATE: u32 = 44100;
#[cfg(not(target_arch = "wasm32"))]
const FRAMES: usize = 256;
static IN_BACKGROUND: AtomicBool = AtomicBool::new(false);
/// Called by platform lifecycle callbacks, even when rendering is suspended.
#[cfg(any(target_os = "android", target_os = "ios"))]
pub fn background(value: bool) {
    IN_BACKGROUND.store(value, Ordering::Release);
}

fn spark_frequency(e: &Value) -> f32 {
    let order = e["order"]
        .as_u64()
        .unwrap_or_else(|| e["mask"].as_u64().unwrap_or(1).count_ones() as u64);
    [523., 659., 784., 880., 988., 1047.][order.clamp(1, 6) as usize - 1]
}

pub struct Audio {
    tx: Option<SyncSender<Cue>>,
    thread: Option<std::thread::JoinHandle<()>>,
    running: Arc<AtomicBool>,
    enabled: bool,
    held: bool,
    stage: usize,
}
impl Audio {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::sync_channel(48);
        let running = Arc::new(AtomicBool::new(false));
        let active = running.clone();
        #[cfg(not(target_arch = "wasm32"))]
        let thread = std::thread::Builder::new()
            .name("pidgins-mix".into())
            .spawn(move || worker(rx, active))
            .ok();
        #[cfg(target_arch = "wasm32")]
        let thread = {
            web::listen(rx, active);
            None
        };
        Self {
            tx: Some(tx),
            thread,
            running,
            enabled: true,
            held: false,
            stage: 0,
        }
    }
    fn sync(&self) {
        self.running
            .store(self.enabled && !self.held, Ordering::Release)
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.sync();
    }
    pub fn hold(&mut self, held: bool) {
        self.held = held;
        self.sync();
    }
    pub fn update(&mut self, _dt: f32, stage: usize) {
        self.stage = stage.min(5);
        self.sync();
    }
    fn send(&self, mut cue: Cue) {
        cue.stage = self.stage;
        if self.enabled && !self.held && !IN_BACKGROUND.load(Ordering::Acquire) {
            if let Some(tx) = &self.tx {
                let _ = tx.try_send(cue);
            }
        }
    }
    pub fn click(&mut self) {
        self.send(Cue::new(1080., 580., 0.060, 0.14, 0.19, 0.));
    }
    /// A short, unpitched-air onset with a descending cheep. Each bird has
    /// a different register. Messenger keeps the original cinema call.
    pub fn greet(&self, role: usize) {
        let pitch = [1.04, 1.12, 0.95, 0.87, 0.81, 0.91, 0.76, 1.07, 0.70, 1.0][role];
        self.send(Cue::new(
            1165. * pitch,
            691. * pitch,
            0.161,
            0.18,
            0.11,
            0.06,
        ));
        if role == 9 || role == 1 {
            self.send(Cue::new(1280. * pitch, 920. * pitch, 0.100, 0.12, 0.10, -0.06).after(162));
        }
    }
    pub fn events(&mut self, events: &[Value], player_x: f32) {
        for e in events {
            let kind = e["type"].as_str().unwrap_or("");
            if kind == "JOUST_WIN"
                && events
                    .iter()
                    .any(|h| h["type"] == "BOSS_HIT" && h["rival"] == e["rival"])
            {
                continue;
            }
            if kind == "JOUST_CLASH" && e["a"] != 0 && e["b"] != 0 {
                continue;
            }
            if kind == "FLAP" && events.iter().any(|h| h["type"] == "DART") {
                continue;
            }
            let x = e["x"].as_f64().map(|x| x as f32).unwrap_or(player_x);
            let mut pan = ((x - 128.) / 205.).clamp(-0.58, 0.58);
            let cue = if kind == "CINEMA_CUE" {
                e["cue"].as_str().unwrap_or("")
            } else {
                kind
            };
            let mut hit = match cue {
                "FLAP" | "DART" => {
                    let dart = kind == "DART";
                    let side = e["side"].as_str().or(e["kind"].as_str());
                    pan = 0.48 * pan
                        + match side {
                            Some("RIGHT") => 0.22,
                            Some("LEFT") => -0.22,
                            _ => 0.,
                        };
                    if dart {
                        Cue::new(490., 116., 0.22, 0.32, 0.72, pan)
                    } else {
                        Cue::new(340., 92., 0.14, 0.23, 0.81, pan)
                    }
                }
                "LAND" => {
                    let force =
                        (e["impact"].as_f64().unwrap_or(700.) as f32 / 1900.).clamp(0., 0.75);
                    Cue::new(391., 152., 0.117, 0.15 + 0.18 * force, 0.25, pan)
                }
                "HEAD_BUMP" => Cue::new(529., 282., 0.133, 0.25, 0.18, pan),
                "EGG" => Cue::new(443., 969., 0.21, 0.23, 0.06, pan),
                "HATCH" => Cue::new(1510., 655., 0.24, 0.24, 0.4, pan),
                "JOUST_CLASH" => Cue::new(1239., 274., 0.17, 0.32, 0.34, pan),
                "JOUST_WIN" => Cue::new(374., 125., 0.25, 0.36, 0.14, pan),
                "RING" => {
                    let f = spark_frequency(e);
                    Cue::new(f * 1.047, f, 0.39, 0.25, 0.025, pan)
                }
                "BOSS_WINDUP" => {
                    let f = [554., 349., 698., 440., 262., 262.][self.stage];
                    Cue::new(0.52 * f, 1.34 * f, 0.38, 0.39, 0.14, pan)
                }
                "BOSS_COMMIT" => {
                    let dir = e["direction"].as_i64().unwrap_or(0).signum() as f32;
                    Cue::new(421., 80., 0.24, 0.41, 0.7, pan - 0.20 * dir).sweep(pan + 0.69 * dir)
                }
                "BOSS_HIT" => Cue::new(479., 110., 0.35, 0.46, 0.19, pan),
                "BOSS_CLEAR" | "CIRCUIT_SYNC" | "EXTRA_LIFE" | "WINNER" => {
                    Cue::new(744., 819., 0.73, 0.33, 0.03, pan)
                }
                "BOSS_TRIAL_TIMEOUT" => Cue::new(555., 207., 0.38, 0.28, 0.09, pan),
                "BOSS_DUEL_UNLOCK" => Cue::new(358., 617., 0.34, 0.29, 0.08, pan),
                "PLAYER_DEATH" => Cue::new(662., 91., 0.51, 0.39, 0.21, pan),
                "CHIRP" | "HERO" => Cue::new(738., 1254., 0.164, 0.18, 0.085, -0.18),
                "MESSENGER" => Cue::new(1165., 691., 0.161, 0.18, 0.11, 0.18),
                "CUT" => Cue::new(623., 315., 0.09, 0.16, 0.61, 0.),
                "SPARK" => Cue::new(1082., 994., 0.27, 0.2, 0.02, 0.),
                _ => continue,
            };
            hit.duck = match cue {
                "PLAYER_DEATH" | "BOSS_CLEAR" | "BOSS_HIT" => 0.48,
                "BOSS_WINDUP" | "BOSS_COMMIT" | "JOUST_WIN" => 0.36,
                "RING" | "EGG" => 0.20,
                _ => 0.,
            };
            self.send(hit);
            // Secondary contacts share their parent position. Delays are in
            // samples, never tied to display cadence or simulation timing.
            let tap = |delay, from, to, time, amount, noise, side: f32| {
                self.send(
                    Cue::new(
                        from,
                        to,
                        time,
                        amount,
                        noise,
                        (pan + side).clamp(-0.80, 0.80),
                    )
                    .after(delay),
                );
            };
            match cue {
                "FLAP" => {
                    tap(5, 480., 105., 0.055, 0.081, 0.20, -0.06);
                    // The second brush crosses the dry stroke a little later.
                    let side = if pan < 0. { 0.21 } else { -0.21 };
                    tap(39, 1330., 562., 0.072, 0.057, 0.84, side);
                }
                "RING" => {
                    let f = spark_frequency(e);
                    // Two inharmonic contact partials from the original Spark cue.
                    tap(0, f * 4.3, f * 3.76, 0.114, 0.045, 0.04, -0.20);
                    tap(24, f * 1.64, f * 2.017, 0.26, 0.076, 0.02, 0.23);
                }
                "DART" => tap(1, 610., 126., 0.087, 0.117, 0.13, 0.04),
                "LAND" => {
                    tap(14, 1280., 608., 0.038, 0.080, 0.55, -0.12);
                    tap(28, 1640., 734., 0.033, 0.054, 0.64, 0.13);
                }
                "EGG" => tap(0, 1780., 1130., 0.053, 0.091, 0.25, -0.08),
                "HATCH" => tap(52, 711., 1610., 0.197, 0.143, 0.13, 0.06),
                "JOUST_WIN" => {
                    tap(0, 1540., 870., 0.034, 0.101, 0.28, 0.);
                    tap(32, 236., 545., 0.177, 0.124, 0.03, 0.08);
                }
                "BOSS_HIT" => {
                    tap(1, 1720., 914., 0.055, 0.15, 0.23, -0.09);
                    tap(43, 1480., 752., 0.149, 0.123, 0.25, 0.15);
                    tap(72, 910., 560., 0.088, 0.086, 0.41, -0.12);
                }
                // Keep each rival's wind-up and release recognizable even on mono speakers.
                "BOSS_WINDUP" | "BOSS_COMMIT" => {
                    let ready = cue == "BOSS_WINDUP";
                    match self.stage {
                        0 => tap(
                            14,
                            if ready { 644. } else { 1206. },
                            if ready { 1393. } else { 573. },
                            0.186,
                            0.123,
                            0.12,
                            0.09,
                        ),
                        1 => {
                            for i in 0..5 {
                                let ms = if ready {
                                    i * (58 - 5 * i)
                                } else {
                                    i * (21 + 3 * i)
                                };
                                tap(
                                    14 + ms,
                                    if i % 2 == 0 { 1340. } else { 738. },
                                    367.,
                                    0.059,
                                    0.118,
                                    0.33,
                                    if i % 2 == 0 { -0.10 } else { 0.10 },
                                );
                            }
                        }
                        2 => {
                            tap(14, 547., 299., 0.178, 0.104, 0.90, 0.16);
                            tap(73, 1520., 875., 0.16, 0.119, 0.05, -0.20);
                            tap(81, 1520., 1993., 0.16, 0.068, 0.05, 0.23);
                        }
                        3 => {
                            let f = if ready { 994. } else { 820. };
                            tap(14, f * 0.6, f, 0.091, 0.129, 0.07, -0.20);
                            tap(97, f * 1.4, f, 0.091, 0.129, 0.07, 0.20);
                        }
                        _ => {
                            for i in 0..8 {
                                let ms = 14 + 2 * i * i + 4 * i;
                                tap(
                                    ms,
                                    670. + (i * 379 % 729) as f32,
                                    425.,
                                    0.041,
                                    0.099 - 0.006 * i as f32,
                                    0.62,
                                    (i % 3) as f32 * 0.25 - 0.25,
                                );
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
}
impl Default for Audio {
    fn default() -> Self {
        Self::new()
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Release);
        // Disconnect the channel before joining. A parked worker may be
        // waiting to retry a lost audio device when Android destroys the app.
        self.tx.take();
        if let Some(thread) = self.thread.take() {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn worker(rx: Receiver<Cue>, running: Arc<AtomicBool>) {
    let mut mixer = Mixer::new();
    let mut out = None;
    let mut samples = [0.; FRAMES * 2];
    let active = || running.load(Ordering::Acquire) && !IN_BACKGROUND.load(Ordering::Acquire);
    loop {
        if !active() {
            out.take();
            mixer.quiet();
            match rx.recv_timeout(Duration::from_millis(15)) {
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
                Ok(cue) if active() => mixer.play(cue),
                _ => {}
            }
            continue;
        }
        if out.is_none() {
            out = device::Device::open();
            if out.is_none() {
                // A lost device may return, for example after disconnecting a headset.
                std::thread::park_timeout(Duration::from_millis(750));
                for _ in rx.try_iter() {}
                continue;
            }
        }
        for cue in rx.try_iter() {
            mixer.play(cue);
        }
        mixer.render(&mut samples);
        if !out.as_mut().unwrap().write(&samples) {
            out.take();
            std::thread::park_timeout(Duration::from_millis(60));
        }
    }
}

/// Offline rendering of the exact same stereo mix, with one block per game
/// tick. This bypasses the wall clock and the hardware output during capture.
#[cfg(target_os = "linux")]
pub fn offline() -> (Audio, impl FnMut(&mut [f32])) {
    let (tx, rx) = mpsc::sync_channel(48);
    let audio = Audio {
        tx: Some(tx),
        thread: None,
        running: Arc::new(AtomicBool::new(true)),
        enabled: true,
        held: false,
        stage: 0,
    };
    let mut mixer = Mixer::new();
    let running = audio.running.clone();
    (audio, move |samples| {
        if !running.load(Ordering::Acquire) {
            samples.fill(0.);
            for _ in rx.try_iter() {}
            mixer.quiet();
            return;
        }
        for cue in rx.try_iter() {
            mixer.play(cue);
        }
        mixer.render(samples)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn channel() -> (Audio, Receiver<Cue>) {
        let (tx, rx) = mpsc::sync_channel(48);
        (
            Audio {
                tx: Some(tx),
                thread: None,
                running: Arc::new(AtomicBool::new(false)),
                enabled: true,
                held: false,
                stage: 0,
            },
            rx,
        )
    }

    #[test]
    fn teardown_joins_the_worker_after_disconnecting_the_queue() {
        let (mut audio, rx) = channel();
        let finished = Arc::new(AtomicBool::new(false));
        let flag = finished.clone();
        audio.thread = Some(std::thread::spawn(move || {
            assert!(matches!(
                rx.recv_timeout(Duration::from_secs(2)),
                Err(mpsc::RecvTimeoutError::Disconnected)
            ));
            flag.store(true, Ordering::Release);
        }));
        drop(audio);
        assert!(finished.load(Ordering::Acquire));
    }

    #[test]
    fn menu_and_playback_share_mute_and_pause() {
        let (mut audio, rx) = channel();
        audio.set_enabled(false);
        audio.click();
        audio.hold(true);
        audio.set_enabled(true);
        audio.click();
        audio.events(&[json!({"type":"BOSS_HIT"})], 128.);
        assert!(rx.try_recv().is_err());
        assert!(!audio.running.load(Ordering::Acquire));
        audio.hold(false);
        audio.click();
        assert!(audio.running.load(Ordering::Acquire));
        assert_eq!(rx.try_iter().count(), 1);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn offline_render_honors_mute_and_pause() {
        let (mut audio, mut render) = offline();
        let mut samples = [0.; 1470];
        for _ in 0..10 {
            render(&mut samples);
        }
        assert!(samples.iter().any(|v| v.abs() > 0.001));
        audio.hold(true);
        render(&mut samples);
        assert!(samples.iter().all(|v| *v == 0.));
        audio.set_enabled(false);
        audio.hold(false);
        render(&mut samples);
        assert!(samples.iter().all(|v| *v == 0.));
        audio.set_enabled(true);
        audio.events(&[json!({"type":"RING","order":3})], 174.);
        render(&mut samples);
        assert!(samples.iter().any(|v| v.abs() > 0.05));
    }

    #[test]
    fn all_rival_warnings_are_distinct_and_bounded_in_stereo() {
        let mut shapes = std::collections::HashSet::new();
        for room in 0..5 {
            let (mut audio, rx) = channel();
            let mut mixer = Mixer::new();
            audio.update(1. / 60., room);
            audio.events(
                &[
                    json!({"type":"BOSS_WINDUP","x":5}),
                    json!({"type":"BOSS_COMMIT","x":247,"direction":-1}),
                ],
                128.,
            );
            for cue in rx.try_iter() {
                mixer.play(cue);
            }
            let mut samples = vec![0.; RATE as usize];
            mixer.render(&mut samples);
            let mut fingerprint = crc32fast::Hasher::new();
            for pair in samples.as_chunks::<2>().0 {
                for &value in pair {
                    assert!(value.is_finite() && value.abs() < 0.941);
                    fingerprint.update(&value.to_le_bytes());
                }
            }
            assert!(shapes.insert(fingerprint.finalize()));
        }
    }
}
