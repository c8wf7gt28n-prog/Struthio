//! NativeActivity APK builder. Android loads libpidgins.so directly.
use super::*;
use std::{collections::BTreeSet, fs::File, io::Write};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

#[derive(Clone, Copy)]
struct Abi {
    name: &'static str,
    target: &'static str,
}
const ARM: Abi = Abi {
    name: "arm64-v8a",
    target: "aarch64-linux-android",
};
const INTEL: Abi = Abi {
    name: "x86_64",
    target: "x86_64-linux-android",
};
fn pick(key: &str, fallback: PathBuf) -> PathBuf {
    env::var_os(key).map(PathBuf::from).unwrap_or(fallback)
}
fn symbols(list: &str) -> BTreeSet<&str> {
    list.lines()
        .filter_map(|line| line.split_whitespace().last()?.split('@').next())
        .collect()
}
fn check_elf(bin: &Path, lib: &Path, abi: Abi) -> Result {
    let nm = bin.join("llvm-nm");
    let readelf = bin.join("llvm-readelf");
    let exports = read(tool(&nm).args(["-D", "--defined-only"]).arg(lib))?;
    if !symbols(&exports).contains("ANativeActivity_onCreate") {
        return Err("Missing Android NativeActivity entry".into());
    }
    let headers = read(tool(&readelf).arg("-lW").arg(lib))?;
    let mut segments = 0;
    for line in headers.lines().filter(|s| s.trim().starts_with("LOAD ")) {
        let align = line.split_whitespace().last().ok_or("missing alignment")?;
        if u64::from_str_radix(align.trim_start_matches("0x"), 16)? < 16384 {
            return Err("ELF segment lacks 16 KiB alignment".into());
        }
        segments += 1;
    }
    if segments == 0 {
        return Err("ELF contains no load segments".into());
    }
    let deps = read(tool(&readelf).arg("-dW").arg(lib))?;
    let stubs = bin
        .parent()
        .unwrap()
        .join("sysroot/usr/lib")
        .join(abi.target)
        .join("28");
    let libs: Vec<_> = deps
        .lines()
        .filter(|s| s.contains("NEEDED"))
        .filter_map(|line| line.split_once('[')?.1.split_once(']').map(|p| p.0))
        .collect();
    if !libs.contains(&"libaaudio.so") || !libs.contains(&"libandroid.so") {
        return Err("Missing Android platform dependencies".into());
    }
    let provided = read(
        tool(&nm)
            .args(["-D", "--defined-only"])
            .args(libs.iter().map(|file| stubs.join(file))),
    )?;
    let needed = read(tool(&nm).args(["-D", "--undefined-only"]).arg(lib))?;
    let needed = needed
        .lines()
        .filter(|line| line.contains(" U "))
        .collect::<Vec<_>>()
        .join("\n");
    let missing: Vec<_> = symbols(&needed)
        .difference(&symbols(&provided))
        .copied()
        .collect();
    if !missing.is_empty() {
        return Err(format!("Unresolved Android 9 symbols: {missing:?}").into());
    }
    println!(
        "{} • {segments} aligned segments, {} Android 9 imports",
        abi.name,
        symbols(&needed).len()
    );
    Ok(())
}
pub fn package(arch: &str, out: Option<&PathBuf>) -> Result {
    let abis: &[Abi] = match arch {
        "arm64-v8a" => &[ARM],
        "x86_64" => &[INTEL],
        "both" => &[ARM, INTEL],
        _ => return Err(USAGE.into()),
    };
    let out = out
        .cloned()
        .unwrap_or_else(|| PathBuf::from(format!("PIDGINS-{arch}.apk")));
    if out.extension() != Some(OsStr::new("apk")) {
        return Err("Output must be an .apk file".into());
    }
    let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is missing")?);
    let sdk = pick(
        "ANDROID_HOME",
        pick("ANDROID_SDK_ROOT", home.join("Android/Sdk")),
    );
    let tools = pick("BUILD_TOOLS", sdk.join("build-tools/35.0.0"));
    let platform = pick("ANDROID_JAR", sdk.join("platforms/android-35/android.jar"));
    let ndk = pick("ANDROID_NDK_HOME", sdk.join("ndk/27.3.13750724"));
    let key = pick(
        "PIDGINS_DEBUG_KEY",
        home.join(".android/pidgins-native-debug.jks"),
    );
    let host = if cfg!(target_os = "macos") {
        "darwin-x86_64"
    } else {
        "linux-x86_64"
    };
    let bin = ndk.join("toolchains/llvm/prebuilt").join(host).join("bin");
    if !tools.join("aapt2").is_file() || !platform.is_file() || !bin.join("llvm-nm").is_file() {
        return Err("Install the Android SDK and NDK as described in android/README.md".into());
    }
    let build = Work::new()?;
    let target = target_dir()?;
    let mut command = cargo();
    command.args(["build", "--locked", "--release", "--lib"]);
    for abi in abis {
        let name = abi.target.to_uppercase().replace('-', "_");
        command
            .args(["--target", abi.target])
            .env(
                format!("CARGO_TARGET_{name}_LINKER"),
                bin.join(format!("{}28-clang", abi.target)),
            )
            .env(
                format!("CARGO_TARGET_{name}_RUSTFLAGS"),
                "-C link-arg=-Wl,-z,max-page-size=16384",
            );
    }
    run(&mut command)?;
    let aapt = tools.join("aapt2");
    let res = build.path("res.zip");
    let base = build.path("base.apk");
    run(tool(&aapt)
        .args(["compile", "--dir", "android/res", "-o"])
        .arg(&res))?;
    run(tool(&aapt)
        .args(["link", "-o"])
        .arg(&base)
        .arg("-I")
        .arg(platform)
        .args(["--manifest", "android/AndroidManifest.xml"])
        .arg(res))?;
    // Rebuild the directory and local headers together. AAPT may use
    // streaming descriptors, which must agree with the directory at alignment.
    let mut resources = ZipArchive::new(File::open(&base)?)?;
    let complete = build.path("complete.apk");
    let mut apk = ZipWriter::new(File::create(&complete)?);
    for i in 0..resources.len() {
        let mut entry = resources.by_index(i)?;
        let options = SimpleFileOptions::default().compression_method(entry.compression());
        apk.start_file(entry.name(), options)?;
        io::copy(&mut entry, &mut apk)?;
    }
    for abi in abis {
        let lib = target.join(abi.target).join("release/libpidgins.so");
        check_elf(&bin, &lib, *abi)?;
        let bytes = fs::read(&lib)?;
        verify_assets(&bytes)?;
        apk.start_file(
            format!("lib/{}/libpidgins.so", abi.name),
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )?;
        apk.write_all(&bytes)?;
    }
    drop(apk.finish()?);
    let aligned = build.path("aligned.apk");
    let zipalign = tools.join("zipalign");
    run(tool(&zipalign)
        .args(["-P", "16", "-f", "4"])
        .arg(complete)
        .arg(&aligned))?;
    if !key.exists() {
        create_parent(&key)?;
        run(tool("keytool")
            .args(["-genkeypair", "-alias", "androiddebugkey", "-keystore"])
            .arg(&key)
            .args([
                "-storepass",
                "android",
                "-keypass",
                "android",
                "-keyalg",
                "RSA",
                "-keysize",
                "2048",
                "-validity",
                "10000",
                "-dname",
                "CN=Android Debug,O=Android,C=US",
            ]))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&key, fs::Permissions::from_mode(0o600))?;
        }
    }
    let signed = build.path("signed.apk");
    let signer = tools.join("apksigner");
    run(tool(&signer)
        .args(["sign", "--ks"])
        .arg(key)
        .args([
            "--ks-key-alias",
            "androiddebugkey",
            "--ks-pass",
            "pass:android",
            "--key-pass",
            "pass:android",
            "--v4-signing-enabled",
            "false",
            "--out",
        ])
        .arg(&signed)
        .arg(aligned))?;
    run(tool(&signer).args(["verify", "--verbose"]).arg(&signed))?;
    run(tool(&zipalign).args(["-c", "-P", "16", "4"]).arg(&signed))?;
    let mut archive = ZipArchive::new(File::open(&signed)?)?;
    if archive.file_names().any(|f| f.ends_with(".dex")) {
        return Err("DEX code in native-only package".into());
    }
    for abi in abis {
        let so = archive.by_name(&format!("lib/{}/libpidgins.so", abi.name))?;
        if so.compression() != CompressionMethod::Stored || so.data_start() % 16384 != 0 {
            return Err("Native library cannot be mapped directly".into());
        }
    }
    create_parent(&out)?;
    let bytes = fs::copy(&signed, &out)?;
    println!("Verified native APK • {bytes} bytes • {}", out.display());
    Ok(())
}
