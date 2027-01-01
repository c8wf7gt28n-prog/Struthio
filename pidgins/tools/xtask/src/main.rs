//! Project-specific build and production tasks. See cargo xtask help.
mod android;
mod apple;
mod fonts;
mod media;
mod release;
mod trailer;
mod web;

use std::{
    env,
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
    process::{Command, Output},
};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const USAGE: &str = "PIDGINS • cargo xtask
  android arm64-v8a|x86_64|both [output.apk]  Compile, check and sign a test build
  ios device|simulator|check                  Make an archive or run Xcode checks
  ios strip input.a output.a                  Verify and compact an iOS static library
  web [output-dir]                            Build the game and its page for a browser
  birds [output-dir]                          Render and encode every bird sheet
  fonts path/to/4.0 [output-dir]              Bake both variable typefaces
  audio original.mp3 [output-dir]             Remaster, loop and encode music
  textures path/to/masters [output-tree]      Encode film panels and other textures
  film path/to/cinema-panels [output-tree]    Pack the film panels from their sheet
  trailer [output.mp4]                        Film the game's trailer, on Linux
  split output-dir                            Make PIDGINS.zip and art.zip for Files
  package phone.apk device.a output-dir      Make source ZIP, Xcode kit and combined TAR.XZ
  audit                                       Check source and game resources";
fn main() -> Result {
    let args: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    // A shared Cargo target directory may reuse a binary from another
    // checkout. Always inspect and package the caller's current project.
    let cwd = env::current_dir()?;
    let root = cwd
        .ancestors()
        .find(|p| p.join("Cargo.toml").is_file() && p.join("tools/xtask/Cargo.toml").is_file())
        .ok_or("Run cargo xtask from the PIDGINS project directory.")?;
    env::set_current_dir(root)?;
    let first = args.first().and_then(|v| v.to_str()).unwrap_or("help");
    let rest = args.get(1..).unwrap_or_default();
    match (first, rest) {
        ("help" | "--help" | "-h", []) => println!("{USAGE}"),
        ("android", [abi, ..]) if rest.len() <= 2 => {
            android::package(abi.to_str().ok_or(USAGE)?, rest.get(1))?
        }
        ("ios", [verb]) => apple::build(verb.to_str().ok_or(USAGE)?)?,
        ("ios", [cmd, src, dst]) if cmd == Path::new("strip") => apple::compact(src, dst)?,
        ("web", []) => web::build(&target_dir()?.join("web"))?,
        ("web", [out]) => web::build(out)?,
        ("birds", []) => media::birds(Path::new("assets/art/birds"))?,
        ("birds", [dest]) => media::birds(dest)?,
        ("fonts", [tree, ..]) if rest.len() <= 2 => fonts::bake(tree, &output(rest, "assets"))?,
        ("audio", [src, ..]) if rest.len() <= 2 => {
            media::audio(src, &output(rest, "assets"), rest.len() == 2)?
        }
        ("textures", [src, ..]) if rest.len() <= 2 => media::textures(src, &output(rest, "."))?,
        ("film", [sheet, ..]) if rest.len() <= 2 => media::film(sheet, &output(rest, "."))?,
        ("trailer", []) => trailer::film(&target_dir()?.join("pidgins-trailer.mp4"))?,
        ("trailer", [out]) => trailer::film(out)?,
        ("split", [out]) => release::split(out)?,
        ("package", [apk, lib, out]) => release::package(apk, lib, out)?,
        ("audit", []) => audit()?,
        _ => return Err(USAGE.into()),
    }
    Ok(())
}
fn output(rest: &[PathBuf], fallback: &str) -> PathBuf {
    rest.get(1)
        .cloned()
        .unwrap_or_else(|| PathBuf::from(fallback))
}

fn cargo() -> Command {
    Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}
fn target_dir() -> Result<PathBuf> {
    let meta = read(cargo().args(["metadata", "--format-version=1", "--no-deps", "--locked"]))?;
    let value: serde_json::Value = serde_json::from_str(&meta)?;
    Ok(PathBuf::from(
        value["target_directory"]
            .as_str()
            .ok_or("Missing Cargo target directory")?,
    ))
}
fn run(cmd: &mut Command) -> Result {
    let status = cmd
        .status()
        .map_err(|e| format!("Cannot start {cmd:?}: {e}"))?;
    if !status.success() {
        return Err(format!("Failed ({status}) running {cmd:?}").into());
    }
    Ok(())
}
fn capture(cmd: &mut Command) -> Result<Output> {
    let out = cmd
        .output()
        .map_err(|e| format!("Cannot start {cmd:?}: {e}"))?;
    if !out.status.success() {
        return Err(format!("Failed {cmd:?}: {}", String::from_utf8_lossy(&out.stderr)).into());
    }
    Ok(out)
}
fn read(cmd: &mut Command) -> Result<String> {
    Ok(String::from_utf8(capture(cmd)?.stdout)?)
}
fn tool(name: impl AsRef<OsStr>) -> Command {
    Command::new(name)
}
fn create_parent(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    Ok(())
}
/// Write to a unique work directory. Never erase pre-existing paths.
struct Work(PathBuf);
impl Work {
    fn new() -> Result<Self> {
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        for i in 0..100 {
            let dir = env::temp_dir().join(format!("pidgins-{}-{i}", std::process::id()));
            match builder.create(&dir) {
                Ok(()) => return Ok(Self(dir)),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
        Err("Could not reserve a working directory".into())
    }
    fn path(&self, name: impl AsRef<Path>) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn desktop_metadata(name: &OsStr) -> bool {
    name.to_str().is_some_and(|s| {
        matches!(s, ".DS_Store" | "__MACOSX" | "Thumbs.db" | "desktop.ini") || s.starts_with("._")
    })
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result {
    for entry in fs::read_dir(dir)? {
        let f = entry?;
        if desktop_metadata(&f.file_name()) {
            continue;
        }
        if f.file_type()?.is_symlink() {
            return Err(format!("Unexpected symlink: {:?}", f.path()).into());
        }
        if f.file_type()?.is_dir() {
            if !matches!(
                f.file_name().to_str(),
                Some("target" | ".git" | "xcuserdata")
            ) && !matches!(f.path().to_str(), Some("./ios/lib" | "./ios/build"))
            {
                walk(&f.path(), out)?
            }
        } else {
            out.push(f.path())
        }
    }
    Ok(())
}
/// The files the game is built from: art, sound, words and the world.
const RESOURCES: usize = 58;

fn assets() -> Result<Vec<PathBuf>> {
    for group in ["birds", "backgrounds", "arena"] {
        let folder = Path::new("assets/art").join(group);
        if !folder.is_dir() {
            return Err(format!(
                "Missing {}. Unzip art.zip and move the entire art folder into PIDGINS/assets.",
                folder.display()
            )
            .into());
        }
    }
    let mut files = Vec::new();
    walk(Path::new("assets"), &mut files)?;
    files.retain(|p| p.extension() != Some(OsStr::new("txt")) && !p.ends_with("icon-512.png"));
    files.sort();
    if files.len() != RESOURCES {
        return Err(format!("Expected {RESOURCES} game resources, found {}", files.len()).into());
    }
    Ok(files)
}
fn verify_assets(library: &[u8]) -> Result {
    let files = assets()?;
    for path in &files {
        let bytes = fs::read(path)?;
        if bytes.is_empty() || memchr::memmem::find(library, &bytes).is_none() {
            return Err(format!("Missing embedded asset: {}", path.display()).into());
        }
    }
    println!("All {} runtime resources are embedded.", files.len());
    Ok(())
}
/// One number for the edition wherever it is written down: the game, these
/// tools, the Android manifest and the Xcode project. The two phones count
/// their builds alike as well.
fn edition() -> Result<String> {
    const MANIFEST: &str = "android/AndroidManifest.xml";
    const XCODE: &str = "ios/Pidgins.xcodeproj/project.pbxproj";
    // Every value that follows `before` in a file, up to `end`.
    let written = |file: &str, before: &str, end: char| -> Result<Vec<String>> {
        let text = fs::read_to_string(file)?;
        let found: Vec<String> = text
            .split(before)
            .skip(1)
            .filter_map(|rest| rest.split(end).next())
            .map(|value| value.trim().to_owned())
            .collect();
        if found.is_empty() {
            return Err(format!("{file} has no {before}").into());
        }
        Ok(found)
    };
    let game = written("Cargo.toml", "\nversion = \"", '"')?.swap_remove(0);
    for (file, versions) in [
        (
            "tools/xtask/Cargo.toml",
            vec![env!("CARGO_PKG_VERSION").to_owned()],
        ),
        (MANIFEST, written(MANIFEST, "android:versionName=\"", '"')?),
        (XCODE, written(XCODE, "MARKETING_VERSION = ", ';')?),
    ] {
        if let Some(other) = versions.iter().find(|version| **version != game) {
            return Err(format!("{file} says {other}; the game is {game}").into());
        }
    }
    let builds = [
        written(MANIFEST, "android:versionCode=\"", '"')?,
        written(XCODE, "CURRENT_PROJECT_VERSION = ", ';')?,
    ]
    .concat();
    if builds.iter().any(|build| build != &builds[0]) {
        return Err(format!("The phones count their builds differently: {builds:?}").into());
    }
    Ok(format!("{game}, build {}", builds[0]))
}

fn audit() -> Result {
    let mut paths = Vec::new();
    walk(Path::new("."), &mut paths)?;
    let mut rust = 0;
    for p in &paths {
        if web::SHELL
            .iter()
            .any(|shell| p == &Path::new(".").join(shell))
        {
            continue;
        }
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        match ext.as_str() {
            "rs" => {
                if !p.starts_with("./vendor") {
                    rust += 1;
                }
            }
            "c" | "cc" | "cxx" | "cpp" | "h" | "hpp" | "m" | "mm" | "swift" | "java" | "kt"
            | "kts" | "class" | "dex" | "py" | "js" | "mjs" | "cjs" | "wasm" | "html" | "patch"
            | "sh" | "rb" | "ps1" | "bat" | "cmd" | "pl" | "lua" | "ts" | "gradle" => {
                return Err(format!("Unexpected implementation file: {}", p.display()).into())
            }
            _ => {}
        }
    }
    for p in assets()? {
        if p.extension() == Some(OsStr::new("webp")) {
            let b = fs::read(&p)?;
            if b.len() < 12
                || !b.starts_with(b"RIFF")
                || &b[8..12] != b"WEBP"
                || u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize + 8 != b.len()
            {
                return Err(format!("Invalid WebP container size: {p:?}").into());
            }
        }
        if fs::metadata(&p)?.len() == 0 {
            return Err(format!("Empty asset: {p:?}").into());
        }
    }
    println!(
        "{rust} first-party Rust files. {RESOURCES} runtime resources. No legacy implementation files."
    );
    println!(
        "PIDGINS {} in the game, its tools and both phone projects.",
        edition()?
    );
    println!(
        "The browser shell is the only code outside Rust: {} files.",
        web::SHELL.len()
    );
    Ok(())
}
