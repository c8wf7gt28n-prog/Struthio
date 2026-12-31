//! Reproducible release membership. Use the exact same source in both
//! archives. No target output, signing keys, editor state or home files.
use super::*;
use std::{
    fs::File,
    io::{Read, Write},
    process::Stdio,
};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};
/// The edition, from these tools' own number. The audit holds that number
/// to the game's.
const EDITION: &str = concat!(
    env!("CARGO_PKG_VERSION_MAJOR"),
    ".",
    env!("CARGO_PKG_VERSION_MINOR")
);
const VERSION: &str = concat!(
    "PIDGINS-",
    env!("CARGO_PKG_VERSION_MAJOR"),
    ".",
    env!("CARGO_PKG_VERSION_MINOR")
);
const STATIC: &str = "ios/lib/aarch64-apple-ios/libpidgins.a";
/// What the iPhone kit says first.
fn iphone_note() -> String {
    format!(
        "PIDGINS {EDITION} for iPhone

Open ios/Pidgins.xcodeproj on a Mac with Xcode 26.x.
Choose your signing team and connected iPhone, then press Command-R.
The ARM64 library includes the Rust entry point and the complete game.
Keep the ios folder intact. See ios/README.md for setup and signing.
"
    )
}
fn source(path: &Path) -> bool {
    if path.components().any(|p| p.as_os_str() == "xcuserdata") {
        return false;
    }
    let Some(raw) = path.to_str() else {
        return false;
    };
    let normalized = raw.replace('\\', "/");
    let name = normalized.as_str();
    if matches!(
        name,
        "README.md"
            | "UPGRADE.md"
            | "ART_CREDITS.md"
            | "Cargo.toml"
            | "Cargo.lock"
            | ".gitignore"
            | ".cargo/config.toml"
            | ".github/workflows/ios.yml"
            | "reports/bird-report.json"
            | "reports/texture-report.json"
            | "reports/mobile-textures.txt"
    ) {
        return true;
    }
    if [
        "notices/",
        "src/",
        "tools/",
        "examples/",
        "tests/",
        "assets/",
        "ios/Pidgins/",
        "ios/Pidgins.xcodeproj/",
        "android/",
        "audio-tools/",
        "vendor/miniquad/",
        "web/",
    ]
    .iter()
    .any(|s| name.starts_with(s))
        || name == "ios/README.md"
    {
        return matches!(
            path.extension().and_then(|s| s.to_str()),
            Some(
                "rs" | "lock"
                    | "toml"
                    | "md"
                    | "txt"
                    | "webp"
                    | "bin"
                    | "mp3"
                    | "png"
                    | "json"
                    | "ttf"
                    | "plist"
                    | "xcprivacy"
                    | "pbxproj"
                    | "xcscheme"
                    | "xml"
            )
        ) || web::SHELL.contains(&name)
            || name == "notices/symphonia-source.zip"
            || path.file_name().is_some_and(|s| {
                s.to_string_lossy().starts_with("LICENSE")
                    || s.to_string_lossy().starts_with("COPYING")
                    || matches!(s.to_str(), Some("COPYRIGHT" | "UNLICENSE"))
            });
    }
    false
}
fn in_kit(p: &Path) -> bool {
    p.starts_with("ios")
        || p.starts_with("notices")
        || p == Path::new("ART_CREDITS.md")
        || p.ends_with("fredoka-LICENSE.txt")
        || p.ends_with("nunito-LICENSE.txt")
}
fn make_zip(to: &Path, base: &str, root: &str, files: &[PathBuf], kit: Option<&Path>) -> Result {
    let mut z = ZipWriter::new(File::create(to)?);
    let options = SimpleFileOptions::default()
        .unix_permissions(0o644)
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(6));
    if let Some(lib) = kit {
        z.start_file(format!("{base}/START-HERE.txt"), options)?;
        z.write_all(iphone_note().as_bytes())?;
        z.start_file(format!("{base}/{STATIC}"), options)?;
        io::copy(&mut File::open(lib)?, &mut z)?;
    }
    for path in files {
        if kit.is_some() && !in_kit(path) {
            continue;
        }
        let relative = path
            .strip_prefix(root)?
            .to_str()
            .ok_or("Invalid project filename")?;
        let entry = format!("{base}/{}", relative.replace('\\', "/"));
        let opt = match path.extension().and_then(|s| s.to_str()) {
            Some("mp3" | "webp" | "zip") => options
                .compression_method(CompressionMethod::Stored)
                .compression_level(None),
            _ => options,
        };
        z.start_file(entry, opt)?;
        io::copy(&mut File::open(path)?, &mut z)?;
    }
    drop(z.finish()?);
    let mut zip = ZipArchive::new(File::open(to)?)?;
    for i in 0..zip.len() {
        let mut member = zip.by_index(i)?;
        let mut bytes = Vec::new();
        member.read_to_end(&mut bytes)?;
        let name = member
            .name()
            .strip_prefix(&format!("{base}/"))
            .ok_or("Missing project prefix")?;
        let expected = match name {
            STATIC => fs::read(kit.ok_or("Library in source ZIP")?)?,
            "START-HERE.txt" => iphone_note().into_bytes(),
            _ => fs::read(Path::new(root).join(name))?,
        };
        if bytes != expected {
            return Err(format!("ZIP verification failure: {name}").into());
        }
    }
    println!("Verified {} entries in {}", zip.len(), to.display());
    Ok(())
}
fn source_files() -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    walk(Path::new("."), &mut paths)?;
    let mut files: Vec<_> = paths
        .into_iter()
        .map(|p| p.strip_prefix(".").unwrap().to_owned())
        .filter(|p| source(p))
        .collect();
    files.sort();
    Ok(files)
}

/// Give each archive a distinct root so Files never needs to merge folders.
pub fn split(out: &Path) -> Result {
    audit()?;
    let (art, project): (Vec<_>, Vec<_>) = source_files()?
        .into_iter()
        .partition(|p| p.starts_with("assets/art"));
    let work = Work::new()?;
    let names = ["PIDGINS.zip", "art.zip"];
    for name in names {
        if out.join(name).try_exists()? {
            return Err(format!(
                "{} already exists. Choose a fresh output directory.",
                out.join(name).display()
            )
            .into());
        }
    }
    make_zip(&work.path(names[0]), "PIDGINS", "", &project, None)?;
    make_zip(&work.path(names[1]), "art", "assets/art", &art, None)?;
    fs::create_dir_all(out)?;
    for name in names {
        let mut dest = File::create_new(out.join(name))?;
        io::copy(&mut File::open(work.path(name))?, &mut dest)?;
    }
    Ok(())
}

pub fn package(apk: &Path, lib: &Path, out: &Path) -> Result {
    audit()?;
    let mut zip = ZipArchive::new(File::open(apk)?)?;
    let mut so = Vec::new();
    zip.by_name("lib/arm64-v8a/libpidgins.so")?
        .read_to_end(&mut so)?;
    verify_assets(&so)?;
    verify_assets(&fs::read(lib)?)?;
    let files = source_files()?;
    let work = Work::new()?;
    let rust = format!("{VERSION}-Rust.zip");
    let phone = format!("{VERSION}-iPhone.zip");
    let archive = format!("{VERSION}.tar.xz");
    make_zip(&work.path(&rust), VERSION, "", &files, None)?;
    make_zip(&work.path(&phone), "PIDGINS-iPhone", "", &files, Some(lib))?;
    // A single 64 MiB XZ dictionary shares the media bytes across the APK,
    // the source directory, and the Apple static library.
    let tree = work.path(VERSION);
    fs::create_dir_all(&tree)?;
    let name = format!("{VERSION}-Android.apk");
    fs::copy(apk, tree.join(&name))?;
    for path in &files {
        let dst = tree.join(path);
        create_parent(&dst)?;
        fs::copy(path, dst)?;
    }
    create_parent(&tree.join(STATIC))?;
    fs::copy(lib, tree.join(STATIC))?;
    fs::write(tree.join("START-HERE.txt"),format!("PIDGINS {EDITION}\n\nAndroid 9 or later on ARM64\nOpen {name} to install the development-signed build.\n\n{}\nRust developers\nAll sources and tools are included. See README.md.\n", iphone_note()))?;
    let tar = work.path("project.tar");
    run(tool("tar")
        .current_dir(&work.0)
        .args(["-cf", "project.tar", VERSION]))?;
    run(tool("xz")
        .args(["-T1", "--lzma2=preset=3,dict=64MiB", "-c"])
        .arg(tar)
        .stdout(Stdio::from(File::create(work.path(&archive))?)))?;
    run(tool("xz").arg("-t").arg(work.path(&archive)))?;
    fs::create_dir_all(out)?;
    for path in [rust, phone, archive] {
        let size = fs::copy(work.path(&path), out.join(&path))?;
        println!("{path} • {size} bytes");
    }
    Ok(())
}
