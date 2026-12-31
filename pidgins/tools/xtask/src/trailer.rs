//! The trailer: the game films itself on an iPhone's glass, and FFmpeg keeps
//! the film. For a Linux desk with `xvfb-run` and FFmpeg.
use super::*;

/// The glass the game is filmed on, and the size the film is kept at.
const GLASS: &str = "1206x2622";
const KEPT: &str = "804:1748";
/// The sound comes as stereo floats at the mixer's rate.
const RATE: &str = "44100";
const BYTES_A_SECOND: f64 = 44100. * 2. * 4.;

pub fn film(out: &Path) -> Result {
    run(cargo().args(["build", "--locked", "--release", "--bin", "pidgins"]))?;
    let game = target_dir()?.join("release/pidgins");
    let work = Work::new()?;
    // The frames come to some thirty gigabytes. They pass through a pipe
    // to the encoder and are never on a disk.
    let frames = work.path("trailer.rgba");
    run(tool("mkfifo").arg(&frames))?;
    let silent = work.path("silent.mp4");
    let mut encoder = tool("ffmpeg")
        .args(["-v", "error", "-nostdin", "-y"])
        .args(["-f", "rawvideo", "-pix_fmt", "rgba", "-video_size", GLASS])
        .args(["-framerate", "60", "-i"])
        .arg(&frames)
        .args(["-vf", &format!("vflip,scale={KEPT}:flags=lanczos")])
        .args(["-c:v", "libx264", "-preset", "medium", "-crf", "17"])
        .args(["-pix_fmt", "yuv420p"])
        .arg(&silent)
        .spawn()
        .map_err(|e| format!("Cannot start FFmpeg: {e}"))?;
    let filmed = run(tool("xvfb-run")
        .args(["-a", "-s", "-screen 0 1400x2800x24"])
        .arg(&game)
        .arg("--trailer")
        .arg(&work.0));
    if filmed.is_err() {
        // Nothing will ever open the pipe: the encoder would wait for good.
        let _ = encoder.kill();
    }
    let kept = encoder.wait()?;
    filmed?;
    if !kept.success() {
        return Err("FFmpeg could not keep the frames".into());
    }
    // The sound goes under the picture, and leaves as the title holds.
    let sound = work.path("trailer.pcm");
    let seconds = fs::metadata(&sound)?.len() as f64 / BYTES_A_SECOND;
    let fades = format!(
        "afade=t=in:d=0.25,afade=t=out:st={:.2}:d=1.1",
        seconds - 1.1
    );
    create_parent(out)?;
    run(tool("ffmpeg")
        .args(["-v", "error", "-nostdin", "-y", "-i"])
        .arg(&silent)
        .args(["-f", "f32le", "-ar", RATE, "-ac", "2", "-i"])
        .arg(&sound)
        .args(["-c:v", "copy", "-c:a", "aac", "-b:a", "192k", "-af", &fades])
        .args(["-movflags", "+faststart"])
        .arg(out))?;
    println!("The trailer is {}: {seconds:.1} seconds.", out.display());
    Ok(())
}
