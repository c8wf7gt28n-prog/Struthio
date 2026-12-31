//! The browser build: the game as WebAssembly, beside the page that hosts it.
use super::*;

/// A browser starts nothing but a page, so the page, its glue and the engine's
/// own loader are the only implementation files here that are not Rust.
pub const SHELL: [&str; 3] = [
    "web/index.html",
    "web/pidgins.js",
    "vendor/miniquad/js/gl.js",
];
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
    fs::copy(game, out.join("pidgins.wasm"))?;
    println!(
        "The browser build is in {}. Serve that folder to play it.",
        out.display()
    );
    Ok(())
}
