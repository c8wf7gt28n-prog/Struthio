//! The procedural renderer, font engine, mastering and orchestration are Rust.
//! FFmpeg supplies the same media codecs as the shipped assets.
use super::*;
use std::io::Write;
use std::process::Stdio;
fn compile(file: &str, exe: &Path) -> Result {
    run(tool("rustc")
        .args(["--edition=2021", "-O", file, "-o"])
        .arg(exe))
}
fn codec() -> Command {
    let mut cmd = tool("ffmpeg");
    cmd.args(["-v", "error", "-nostdin", "-y", "-threads", "1"]);
    cmd
}
fn webp(cmd: &mut Command, q: &str, level: &str, out: &Path) -> Result {
    create_parent(out)?;
    run(cmd
        .args([
            "-frames:v",
            "1",
            "-threads",
            "1",
            "-pix_fmt",
            "bgra",
            "-c:v",
            "libwebp",
            "-lossless",
            "0",
            "-quality",
            q,
            "-compression_level",
            level,
        ])
        .arg(out))?;
    let bytes = fs::read(out)?;
    if !bytes.starts_with(b"RIFF") || bytes.get(8..12) != Some(b"WEBP") {
        return Err("Expected a WebP image".into());
    }
    Ok(())
}
fn encode(src: &Path, dst: &Path, q: &str) -> Result {
    webp(codec().arg("-i").arg(src), q, "6", dst)
}
fn raw(src: &Path, dst: &Path, w: u64, h: u64, q: &str) -> Result {
    if fs::metadata(src)?.len() != 4 * w * h {
        return Err(format!("Incorrect sheet size: {}", src.display()).into());
    }
    let mut cmd = codec();
    cmd.args([
        "-f",
        "rawvideo",
        "-s",
        &format!("{w}x{h}"),
        "-pix_fmt",
        "rgba",
        "-i",
    ])
    .arg(src);
    webp(&mut cmd, q, "5", dst)
}
pub fn birds(dest: &Path) -> Result {
    let work = Work::new()?;
    let studio = work.path("studio");
    let icons = work.path("icons");
    compile("tools/birds/main.rs", &studio)?;
    compile("tools/birds/icons.rs", &icons)?;
    run(tool(studio).arg(&work.0))?;
    let mut files = Vec::new();
    for id in 0..10 {
        for (bank, width) in [("flight", 1728), ("face", 1536), ("parts", 512)] {
            let stem = format!("{bank}{id}");
            let name = format!("{stem}.webp");
            // The studio makes a sheet as tall as its drawings need.
            let sheet = work.path(format!("{stem}.rgba"));
            let height = fs::metadata(&sheet)?.len() / (4 * width);
            raw(
                &sheet,
                &work.path(&name),
                width,
                height,
                if id == 0 { "96" } else { "90" },
            )?;
            files.push(name);
        }
    }
    let rgba = work.path("icons.rgba");
    run(tool(icons).arg(&work.0).stdout(fs::File::create(&rgba)?))?;
    raw(&rgba, &work.path("icons.webp"), 1280, 1792, "92")?;
    files.push("icons.webp".into());
    // The studio says how large it made the sheet of moods.
    let moods: serde_json::Value = serde_json::from_slice(&fs::read(work.path("moods.json"))?)?;
    let side = |i: usize| moods["sheet"][i].as_u64().ok_or("the size of the moods");
    raw(
        &work.path("moods.rgba"),
        &work.path("moods.webp"),
        side(0)?,
        side(1)?,
        "96",
    )?;
    files.extend(
        [
            "moods.webp",
            "moods.json",
            "carriage.json",
            "parts.json",
            "figures.json",
        ]
        .map(String::from),
    );
    // Only replace existing art after all sheets are encoded.
    fs::create_dir_all(dest)?;
    for name in &files {
        fs::copy(work.path(name), dest.join(name))?;
    }
    let carriage: Vec<serde_json::Value> =
        serde_json::from_slice(&fs::read(work.path("carriage.json"))?)?;
    println!(
        "10 birds • {} drawings • 140 portraits • 35 moods • 32 sheets written to {}",
        10 * carriage.len(),
        dest.display()
    );
    Ok(())
}
pub fn audio(src: &Path, dest: &Path, save_master: bool) -> Result {
    let work = Work::new()?;
    let original = work.path("input.f32");
    let master = work.path("master.s16");
    let lossless = work.path("master.flac");
    let mp3 = work.path("music.mp3");
    let check = work.path("check.s16");
    let processor = work.path("master");
    compile("audio-tools/master.rs", &processor)?;
    run(codec()
        .arg("-i")
        .arg(src)
        .args(["-vn", "-ac", "2", "-ar", "44100", "-f", "f32le"])
        .arg(&original))?;
    run(tool(&processor).args([&original, &master]))?;
    run(codec()
        .args(["-f", "s16le", "-ac", "2", "-ar", "44100", "-i"])
        .arg(&master)
        .args([
            "-map_metadata",
            "-1",
            "-c:a",
            "flac",
            "-sample_fmt",
            "s16",
            "-compression_level",
            "9",
            "-frame_size",
            "4096",
        ])
        .arg(&lossless))?;
    run(codec()
        .arg("-i")
        .arg(&lossless)
        .args(["-f", "s16le"])
        .arg(&check))?;
    if fs::read(&check)? != fs::read(&master)? {
        return Err("FLAC differs from rendered PCM".into());
    }
    run(codec()
        .arg("-i")
        .arg(&lossless)
        .args([
            "-codec:a",
            "libmp3lame",
            "-q:a",
            "1",
            "-map_metadata",
            "-1",
            "-write_xing",
            "1",
        ])
        .arg(&mp3))?;
    run(codec()
        .arg("-i")
        .arg(&mp3)
        .args(["-f", "s16le"])
        .arg(&check))?;
    if fs::metadata(&check)?.len() != fs::metadata(&master)?.len() {
        return Err("Unexpected MP3 frame count".into());
    }
    for file in [src, &lossless, &mp3] {
        let data = capture(
            tool("ffmpeg")
                .args(["-hide_banner", "-nostats", "-i"])
                .arg(file)
                .args(["-af", "ebur128=peak=true", "-f", "null", "-"]),
        )?;
        let stats = String::from_utf8_lossy(&data.stderr);
        println!("{}", file.display());
        for row in stats
            .lines()
            .map(str::trim)
            .filter(|s| s.starts_with("I:") || s.starts_with("LRA:") || s.starts_with("Peak:"))
        {
            println!("  {row}");
        }
    }
    fs::create_dir_all(dest)?;
    fs::copy(&mp3, dest.join("music.mp3"))?;
    if save_master {
        fs::copy(&lossless, dest.join("master.flac"))?;
    }
    Ok(())
}
/// Pack the film from its sheet of 8 × 14 panels.
pub fn film(sheet: &Path, dst: &Path) -> Result {
    let cuts: serde_json::Value = serde_json::from_slice(&fs::read("assets/shots.json")?)?;
    let work = Work::new()?;
    let pack = work.path("film");
    compile("tools/film.rs", &pack)?;
    let mut cmd = tool(pack);
    for cut in cuts.as_array().ok_or("Malformed shots.json")? {
        for pose in cut["presentation"]["poses"]
            .as_array()
            .ok_or("Missing film poses")?
        {
            let rect = &pose["rect"];
            let x = rect[0].as_u64().ok_or("Missing panel x")?;
            let y = rect[1].as_u64().ok_or("Missing panel y")?;
            if x % 384 != 0 || y % 219 != 0 || x >= 3072 || y >= 3066 {
                return Err("Invalid film rectangle".into());
            }
            cmd.arg((y / 219 * 8 + x / 384).to_string());
        }
    }
    let pixels = capture(
        codec()
            .arg("-i")
            .arg(sheet)
            .args(["-pix_fmt", "rgb24", "-f", "rawvideo", "pipe:1"]),
    )?
    .stdout;
    let mut worker = cmd.current_dir(dst).stdin(Stdio::piped()).spawn()?;
    worker.stdin.take().unwrap().write_all(&pixels)?;
    if !worker.wait()?.success() {
        return Err("Film packing failed".into());
    }
    Ok(())
}
pub fn textures(src: &Path, dst: &Path) -> Result {
    fs::create_dir_all(dst)?;
    if src.canonicalize()? == dst.canonicalize()? {
        return Err("Select a separate master directory".into());
    }
    for i in 0..6 {
        for path in [
            format!("backgrounds/stage-{i}-near.webp"),
            format!("backgrounds/stage-{i}-rear.webp"),
            format!("arena/map-{i}.webp"),
        ] {
            encode(
                &src.join("assets").join(&path),
                &dst.join("assets/art").join(&path),
                "82",
            )?;
        }
    }
    for name in ["rush", "start-screen", "flock", "medals"] {
        let file = format!("assets/{name}.webp");
        encode(&src.join(&file), &dst.join(&file), "86")?;
    }
    for name in ["decks", "fx"] {
        let out = dst.join("assets/art/arena");
        encode(
            &src.join(format!("assets/arena/{name}.png")),
            &out.join(format!("{name}.webp")),
            "87",
        )?;
        fs::copy(
            src.join(format!("assets/arena/{name}.json")),
            out.join(format!("{name}.json")),
        )?;
    }
    encode(
        &src.join("assets/icon-512.png"),
        &dst.join("android/res/drawable-nodpi/pidgins.webp"),
        "90",
    )?;
    for name in [
        "assets/wing.png",
        "assets/icon-512.png",
        "ios/Pidgins/Assets.xcassets/AppIcon.appiconset/AppIcon.png",
    ] {
        let file = dst.join(name);
        create_parent(&file)?;
        fs::copy(src.join(name), file)?;
    }
    let report = dst.join("reports/texture-report.json");
    create_parent(&report)?;
    fs::copy(src.join("texture-report.json"), report)?;
    film(&src.join("assets/cinema-panels.webp"), dst)
}
