//! Device and simulator Rust archives. Xcode supplies the final SDK and signing.
use super::*;
const DEVICE: &str = "aarch64-apple-ios";
fn archive(target: &str) -> Result {
    let installed = read(tool("rustup").args(["target", "list", "--installed"]))?;
    if !installed.lines().any(|s| s == target) {
        run(tool("rustup").args(["target", "add", target]))?;
    }
    run(cargo().env("IPHONEOS_DEPLOYMENT_TARGET", "16.0").args([
        "rustc",
        "--locked",
        "--release",
        "--lib",
        "--crate-type",
        "staticlib",
        "--target",
        target,
    ]))?;
    let input = target_dir()?.join(target).join("release/libpidgins.a");
    verify_assets(&fs::read(&input)?)?;
    let dest = PathBuf::from("ios/lib").join(target).join("libpidgins.a");
    create_parent(&dest)?;
    fs::copy(input, &dest)?;
    println!("Ready for Xcode • {}", dest.display());
    Ok(())
}
fn xcode(sim: bool) -> Result {
    let (profile, dst, sdk) = if sim {
        ("Debug", "generic/platform=iOS Simulator", "iphonesimulator")
    } else {
        ("Release", "generic/platform=iOS", "iphoneos")
    };
    let mut cmd = tool("xcodebuild");
    cmd.current_dir("ios").args([
        "-project",
        "Pidgins.xcodeproj",
        "-scheme",
        "Pidgins",
        "-configuration",
        profile,
        "-destination",
        dst,
        "-derivedDataPath",
        "build",
        "CODE_SIGNING_ALLOWED=NO",
    ]);
    if sim {
        cmd.arg(format!("ARCHS={}", read(tool("uname").arg("-m"))?.trim()))
            .arg("ONLY_ACTIVE_ARCH=NO");
    }
    run(cmd.arg("build"))?;
    let app = PathBuf::from(format!(
        "ios/build/Build/Products/{profile}-{sdk}/Pidgins.app"
    ));
    if fs::metadata(app.join("Pidgins"))?.len() == 0 {
        return Err("Xcode did not produce an executable".into());
    }
    println!("Unsigned {sdk} application • {}", app.display());
    Ok(())
}
pub fn build(cmd: &str) -> Result {
    if matches!(cmd, "simulator" | "check") {
        let arch = read(tool("uname").arg("-m"))?;
        let target = match arch.trim() {
            "aarch64" | "arm64" => "aarch64-apple-ios-sim",
            "x86_64" => "x86_64-apple-ios",
            _ => return Err("Unknown simulator architecture".into()),
        };
        archive(target)?;
        xcode(true)?;
    }
    match cmd {
        "device" => archive(DEVICE),
        "check" => {
            archive(DEVICE)?;
            xcode(false)
        }
        "simulator" => Ok(()),
        _ => Err(USAGE.into()),
    }
}

fn fixture(file: &Path, out: &Path) -> Result<Vec<String>> {
    let nm = read(tool("llvm-nm").args(["--no-llvm-bc", "-g"]).arg(file))?;
    let mut names = Vec::new();
    for line in nm.lines() {
        let mut fields = line.split_whitespace().rev();
        if let (Some(name), Some(kind)) = (fields.next(), fields.next()) {
            names.push(format!("{kind} {name}"))
        }
    }
    names.sort_unstable();
    if !names.iter().any(|s| s == "T _main") {
        return Err("No exported Rust entry point".into());
    }
    // Compare arm64 output, leaving system framework references unresolved.
    // This is an integrity test of the archive, not a deployable application.
    run(tool("ld64.lld")
        .args([
            "-S",
            "-x",
            "-arch",
            "arm64",
            "-dylib",
            "-dead_strip",
            "-undefined",
            "dynamic_lookup",
            "-platform_version",
            "ios",
            "16.0",
            "26.0",
            "-u",
            "_main",
            "-exported_symbol",
            "_main",
            "-no_uuid",
            "-install_name",
            "libcheck.dylib",
            "-o",
        ])
        .arg(out)
        .arg(file))?;
    Ok(names)
}
pub fn compact(src: &Path, dst: &Path) -> Result {
    if dst.exists() {
        return Err("Choose a new archive name".into());
    }
    let root = PathBuf::from(read(tool("rustc").args(["--print", "sysroot"]))?.trim());
    let version = read(tool("rustc").arg("-vV"))?;
    let host = version
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .ok_or("Missing Rust host")?;
    let copy = root.join("lib/rustlib").join(host).join("bin/rust-objcopy");
    let work = Work::new()?;
    let slim = work.path("small.a");
    let mut cmd = tool(copy);
    for key in ["LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH"] {
        let mut paths = vec![root.join("lib")];
        if let Some(value) = env::var_os(key) {
            paths.extend(env::split_paths(&value));
        }
        cmd.env(key, env::join_paths(paths)?);
    }
    run(cmd
        .args([
            "--strip-debug",
            "--remove-section=__LLVM,__bitcode",
            "--remove-section=__LLVM,__cmdline",
        ])
        .arg(src)
        .arg(&slim))?;
    let a = work.path("before.dylib");
    let b = work.path("after.dylib");
    if fixture(src, &a)? != fixture(&slim, &b)? || fs::read(a)? != fs::read(b)? {
        return Err("iPhone symbol list or linked test image changed".into());
    }
    verify_assets(&fs::read(&slim)?)?;
    let best = if fs::metadata(&slim)?.len() < fs::metadata(src)?.len() {
        slim.as_path()
    } else {
        src
    };
    create_parent(dst)?;
    let bytes = fs::copy(best, dst)?;
    println!("Matching symbols and arm64 test images • {bytes} bytes");
    Ok(())
}
