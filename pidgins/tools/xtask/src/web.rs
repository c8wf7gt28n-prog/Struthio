//! The browser build: the game as WebAssembly, beside the page that hosts it.
use super::*;

/// A browser starts nothing but a page, so the page, its glue and the engine's
/// own loader are the only implementation files here that are not Rust.
pub const SHELL: [&str; 3] = [PAGE, "web/pidgins.js", "vendor/miniquad/js/gl.js"];
const PAGE: &str = "web/index.html";
/// Where the page as written says that it does not know the game's size.
const UNSIZED: &str = "data-bytes=\"0\"";
const TARGET: &str = "wasm32-unknown-unknown";

pub fn build(out: &Path) -> Result {
    run(cargo().args([
        "build",
        "--locked",
        "--release",
        "--bin",
        "pidgins",
        "--target",
        TARGET,
    ]))?;
    fs::create_dir_all(out)?;
    for file in SHELL {
        let name = Path::new(file)
            .file_name()
            .ok_or("A shell file has no name")?;
        fs::copy(file, out.join(name))?;
    }
    let game = target_dir()?.join(TARGET).join("release/pidgins.wasm");
    let size = fs::copy(game, out.join("pidgins.wasm"))?;
    // The page measures the wait against the game's true size: a server that
    // compresses on the way reports another.
    let page = fs::read_to_string(PAGE)?;
    if page.matches(UNSIZED).count() != 1 {
        return Err(format!("{PAGE} must say {UNSIZED} exactly once").into());
    }
    let sized = page.replace(UNSIZED, &format!("data-bytes=\"{size}\""));
    fs::write(out.join("index.html"), sized)?;
    println!(
        "The browser build is in {}. Serve that folder to play it.",
        out.display()
    );
    Ok(())
}
