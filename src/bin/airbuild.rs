//! Repository-specific builder. Only named recipes are accepted.
#[path = "../inspect.rs"]
mod inspect;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
type R<T> = Result<T, Box<dyn Error>>;
const HELP:&str="airbuild doctor | plan TARGET | build TARGET | test TARGET | inspect FILE | evidence FILE | package | release --submit
Targets: probes runtime sdk policy driverkit-host driverkit-native rom-test
package creates a local ad-hoc image. release --submit uses Developer ID and sends a signed DMG to Apple for notarization.";
fn run(c: &mut Command) -> R<()> {
    if !c.status()?.success() {
        return Err(format!("{} failed", c.get_program().to_string_lossy()).into());
    }
    Ok(())
}
fn stdout(c: &mut Command) -> R<String> {
    let o = c.output()?;
    if !o.status.success() {
        return Err(format!("{} failed", c.get_program().to_string_lossy()).into());
    }
    Ok(String::from_utf8(o.stdout)?.trim().to_string())
}
fn digest(file: &Path) -> R<String> {
    Ok(format!("{:x}", Sha256::digest(fs::read(file)?)))
}
fn write_json(path: &Path, value: &Value) -> R<()> {
    fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}
fn validate(file: &Path) -> R<()> {
    let v = inspect::inspect(file)?;
    if v["platform"] != 1 || v["file_type"] != 2 {
        return Err("Expected macOS ARM64 executable".into());
    }
    let libs = stdout(Command::new("/usr/bin/otool").arg("-L").arg(file))?;
    if !libs
        .lines()
        .skip(1)
        .all(|l| l.trim().starts_with("/usr/lib/") || l.trim().starts_with("/System/Library/"))
    {
        return Err("Non-system dependency".into());
    }
    run(Command::new("/usr/bin/codesign")
        .args(["--verify", "--strict"])
        .arg(file))
}
struct Distribution {
    identity: String,
    profile: String,
}
impl Distribution {
    fn approved() -> R<Self> {
        let rev = stdout(Command::new("git").args(["rev-parse", "HEAD"]))?;
        if !stdout(Command::new("git").args(["status", "--porcelain"]))?.is_empty()
            || env::var("AIR_APPROVED_REVISION").ok().as_ref() != Some(&rev)
        {
            return Err("A clean independently approved revision is required".into());
        }
        let identity = env::var("AIR_DEVELOPER_ID")?;
        let profile = env::var("AIR_NOTARY_PROFILE")?;
        if !identity.starts_with("Developer ID Application: ") || profile.is_empty() {
            return Err("Expected Developer ID Application and notary keychain profile".into());
        }
        if !Path::new("LICENSE").is_file() {
            return Err("Review and supply the project license before distribution".into());
        }
        Ok(Self { identity, profile })
    }
    fn notarize(&self, dmg: &Path) -> R<()> {
        run(Command::new("/usr/bin/codesign")
            .args(["--timestamp", "--sign", &self.identity])
            .arg(dmg))?;
        let response = stdout(
            Command::new("/usr/bin/xcrun")
                .args(["notarytool", "submit"])
                .arg(dmg)
                .args([
                    "--keychain-profile",
                    &self.profile,
                    "--wait",
                    "--output-format",
                    "json",
                ]),
        )?;
        if serde_json::from_str::<Value>(&response)?["status"] != "Accepted" {
            return Err("Notarization was not accepted".into());
        }
        for action in ["staple", "validate"] {
            run(Command::new("/usr/bin/xcrun")
                .args(["stapler", action])
                .arg(dmg))?;
        }
        run(Command::new("/usr/sbin/spctl")
            .args([
                "--assess",
                "--type",
                "open",
                "--context",
                "context:primary-signature",
            ])
            .arg(dmg))
    }
}
fn sign(file: &Path, release: Option<&Distribution>) -> R<()> {
    if let Some(r) = release {
        run(Command::new("/usr/bin/codesign")
            .args([
                "--force",
                "--options",
                "runtime",
                "--timestamp",
                "--sign",
                &r.identity,
            ])
            .arg(file))?;
        return validate(file);
    }
    run(Command::new("/usr/bin/codesign")
        .args(["--force", "--sign", "-", "--timestamp=none"])
        .arg(file))?;
    validate(file)
}
fn probes(dir: &Path, release: Option<&Distribution>) -> R<()> {
    let lib = dir.join("libexec");
    fs::create_dir_all(&lib)?;
    for name in ["check", "scale"] {
        let path = lib.join(format!("air-{name}"));
        run(Command::new("/usr/bin/clang")
            .args([
                "-arch",
                "arm64",
                "-mmacosx-version-min=11.0",
                "-O2",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-fobjc-arc",
                "-framework",
                "Foundation",
                "-framework",
                "IOKit",
            ])
            .arg(format!("power-{name}.m"))
            .arg("-o")
            .arg(&path))?;
        sign(&path, release)?;
    }
    Ok(())
}
fn runtime(dir: &Path, release: Option<&Distribution>) -> R<()> {
    probes(dir, release)?;
    run(Command::new("cargo")
        .args([
            "build",
            "--release",
            "--frozen",
            "--bin",
            "m1-air",
            "--target",
            "aarch64-apple-darwin",
        ])
        .env("MACOSX_DEPLOYMENT_TARGET", "11.0")
        .env("CARGO_TARGET_DIR", env::current_dir()?.join("target"))
        .env("AIR_CHECK_SHA", digest(&dir.join("libexec/air-check"))?)
        .env("AIR_SCALE_SHA", digest(&dir.join("libexec/air-scale"))?))?;
    let cli = dir.join("m1-air");
    fs::copy("target/aarch64-apple-darwin/release/m1-air", &cli)?;
    sign(&cli, release)?;
    let doctor: Value = serde_json::from_str(&stdout(Command::new(&cli).arg("doctor"))?)?;
    if doctor["check_probe"] != true || doctor["scale_probe"] != true {
        return Err("Helper identity check failed".into());
    }
    Ok(())
}
fn inventory(dir: &Path, release: Option<&Distribution>) -> R<()> {
    let meta: Value = serde_json::from_str(&stdout(Command::new("cargo").args([
        "metadata",
        "--frozen",
        "--format-version",
        "1",
    ]))?)?;
    let mut sbom = vec![];
    let mut text=String::from("M1 Air development candidate for local testing. No redistribution grant for project code.\nDependency notices follow.\n");
    if release.is_some() {
        text = fs::read_to_string("LICENSE")?;
    }
    for p in meta["packages"].as_array().ok_or("Missing packages")? {
        if p["name"] == "m1-air" {
            continue;
        }
        sbom.push(json!({"name":p["name"],"version":p["version"],"license":p["license"],"source":p["source"]}));
        let path = Path::new(p["manifest_path"].as_str().ok_or("Missing crate")?)
            .parent()
            .unwrap();
        text.push_str(&format!(
            "\n{} {} • {}\n",
            p["name"], p["version"], p["license"]
        ));
        let mut entries = fs::read_dir(path)?.collect::<Result<Vec<_>, _>>()?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let n = entry.file_name().to_string_lossy().to_uppercase();
            if (n.starts_with("LICENSE") || n.starts_with("COPYING") || n.starts_with("NOTICE"))
                && entry.file_type()?.is_file()
            {
                text.push_str(&fs::read_to_string(entry.path())?)
            }
        }
    }
    fs::write(dir.join("NOTICES.txt"), text)?;
    write_json(&dir.join("sbom.json"), &json!(sbom))?;
    fs::write(
        dir.join("README.txt"),
        include_str!("../../packaging/README.txt").replace(
            "This image is ad-hoc signed. It is not a notarized public release.",
            if release.is_some() {
                "Developer ID build. Check the published digest before use."
            } else {
                "This image is ad-hoc signed. It is not a notarized public release."
            },
        ),
    )?;
    let mut files = json!({});
    for name in [
        "m1-air",
        "libexec/air-check",
        "libexec/air-scale",
        "README.txt",
        "NOTICES.txt",
        "sbom.json",
    ] {
        files[name] = json!(digest(&dir.join(name))?);
    }
    let revision = fs::read_to_string("REVISION")
        .ok()
        .map(|s| s.trim().to_owned())
        .or_else(|| stdout(Command::new("git").args(["rev-parse", "HEAD"])).ok());
    let clean =
        stdout(Command::new("git").args(["status", "--porcelain"])).is_ok_and(|s| s.is_empty());
    write_json(
        &dir.join("manifest.json"),
        &json!({"schema":1,"version":env!("CARGO_PKG_VERSION"),"revision":revision,"clean_checkout":clean,"target":"aarch64-apple-darwin","candidate_build":"26C91","rustc":stdout(Command::new("rustc").arg("-V"))?,"lock_sha256":digest(Path::new("Cargo.lock"))?,"signature":if release.is_some(){"Developer ID Application"}else{"ad-hoc local testing only"},"sha256":files}),
    )
}
fn package(out: &Path, release: Option<&Distribution>) -> R<()> {
    let dir = out.join("M1Air");
    fs::create_dir(&dir)?;
    runtime(&dir, release)?;
    inventory(&dir, release)?;
    let filename = if release.is_some() {
        format!("M1Air-{}-arm64.dmg", env!("CARGO_PKG_VERSION"))
    } else {
        "M1Air-local-arm64.dmg".to_string()
    };
    let dmg = out.join(&filename);
    run(Command::new("/usr/bin/hdiutil")
        .args([
            "create",
            "-quiet",
            "-fs",
            "HFS+",
            "-volname",
            "M1Air",
            "-format",
            "UDZO",
            "-srcfolder",
        ])
        .arg(&dir)
        .arg(&dmg))?;
    run(Command::new("/usr/bin/hdiutil")
        .args(["verify", "-quiet"])
        .arg(&dmg))?;
    if let Some(r) = release {
        r.notarize(&dmg)?;
    }
    fs::write(
        out.join("SHA256SUMS"),
        format!("{}  {filename}\n", digest(&dmg)?),
    )?;
    println!("{}", dmg.display());
    Ok(())
}
fn recipe(name: &str) -> R<&'static str> {
    match name {
        "runtime" => Ok("probes → frozen Rust build → verify native executable and helper hashes"),
        "probes" => Ok("Clang → Foundation / IOKit → verify linkage"),
        "sdk" => Ok("./sdk/build.zsh"),
        "policy" => Ok("./driverkit/build-policy.zsh"),
        "driverkit-host" => Ok("./driverkit/check.zsh"),
        "driverkit-native" => Ok("./tools/rea-driverkit.zsh"),
        "rom-test" => Ok("firmware/verify.py"),
        _ => Err(HELP.into()),
    }
}
fn fresh() -> R<PathBuf> {
    let path = Path::new("local-captures").join(format!(
        "airbuild-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_millis()
    ));
    fs::create_dir_all("local-captures")?;
    fs::create_dir(&path)?;
    Ok(path)
}
fn build_target(target: &str, test: bool) -> R<()> {
    let r = recipe(target)?;
    match target {
        "runtime" | "probes" => {
            let dir = fresh()?;
            if target == "runtime" {
                runtime(&dir, None)?;
            } else {
                probes(&dir, None)?
            }
            if test {
                run(Command::new("cargo").args(["test", "--frozen"]))?;
            }
            println!("{}", dir.display());
        }
        "rom-test" => run(Command::new("python3").arg(r))?,
        _ => {
            run(Command::new("/bin/zsh")
                .args(["-f", r])
                .env_remove("MACOSX_DEPLOYMENT_TARGET"))?;
            if target == "policy" {
                let p = inspect::inspect(Path::new("local-captures/driverkit-policy/policy.o"))?;
                if p["platform"] != 10
                    || !p["defined"]
                        .as_array()
                        .is_some_and(|a| a.iter().any(|x| x == "_m1power_evaluate"))
                    || p["undefined"] != json!([])
                {
                    return Err("Policy verification failed".into());
                }
                if test {
                    run(Command::new("python3").arg("driverkit/test_verifier.py"))?;
                }
            }
        }
    }
    Ok(())
}
fn main() -> R<()> {
    let a = env::args().skip(1).collect::<Vec<_>>();
    let args = a.iter().map(String::as_str).collect::<Vec<_>>();
    match args.as_slice() {
        ["inspect", file] => println!(
            "{}",
            serde_json::to_string_pretty(&inspect::inspect(Path::new(file))?)?
        ),
        ["plan", target] => println!("{}", recipe(target)?),
        ["doctor"] => {
            for (name, opts) in [
                ("rustc", vec!["-V"]),
                ("cargo", vec!["-V"]),
                ("/usr/bin/xcode-select", vec!["-p"]),
                ("/usr/bin/xcrun", vec!["--sdk", "macosx", "--show-sdk-path"]),
                (
                    "/usr/bin/xcrun",
                    vec!["--sdk", "driverkit", "--show-sdk-path"],
                ),
            ] {
                let mut cmd = Command::new(name);
                let xcode = "/Applications/Xcode.app/Contents/Developer";
                if opts.contains(&"driverkit")
                    && env::var_os("DEVELOPER_DIR").is_none()
                    && Path::new(xcode).is_dir()
                {
                    cmd.env("DEVELOPER_DIR", xcode);
                }
                let value = stdout(cmd.args(&opts)).unwrap_or_else(|_| "unavailable".into());
                println!("{name} {opts:?} → {value}");
            }
        }
        ["build" | "test", target] => build_target(target, args[0] == "test")?,
        ["evidence", file] => {
            let out = fresh()?.canonicalize()?.join("rea.json");
            run(Command::new("rea")
                .arg("inspect-macho")
                .arg(fs::canonicalize(file)?)
                .args(["--detail", "summary", "--evidence_output"])
                .arg(&out)
                .arg("--json"))?;
            eprintln!("{}", out.display());
        }
        ["package"] => package(&fresh()?, None)?,
        ["release", "--submit"] => {
            let release = Distribution::approved()?;
            run(Command::new("cargo").args(["test", "--frozen"]))?;
            package(&fresh()?, Some(&release))?;
        }
        [] | ["--help"] => println!("{HELP}"),
        _ => return Err(HELP.into()),
    }
    Ok(())
}
