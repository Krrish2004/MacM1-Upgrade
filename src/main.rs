mod bench;
mod dock;
mod jobs;
mod metrics;
mod profile;
mod replay;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::Read,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

type R<T> = Result<T, String>;
const HELP: &str = "M1 Air • local candidate
  plan | status | doctor [--json]     Read-only checks
  apply | undo [-y | --yes]           Guided local choices and recovery
  -y accepts automatic steps without prompts. Manual steps remain a checklist.
  measure snapshot | gpu [1..60] | capture [--seconds 1..300] | bench | check
  measure capture --seconds N --export NEW_DIR   Also saves process names
  compare BEFORE.json AFTER.json      Compare equal duration on the same source
  replay-power                        Replay recorded AC and battery trials
  replay PASSES.csv                   Summarize archived arithmetic passes
  run --jobs N -- COMMAND [ARGS...]   Per-child build hints
Save a capture with output redirection. No administrator password required.
Only the two Dock keys can be written. The remaining steps are manual.
Recovery: stop if ownership is uncertain. Keep ~/Library/Application Support/M1Air/v1,
review status and run undo. Never delete unrelated settings.";
fn output(program: &str, args: &[&str], secs: u64) -> R<Vec<u8>> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped());
    let mut child = cmd.spawn().map_err(|_| format!("Cannot run {program}"))?;
    let pipe = child.stdout.take().ok_or("Output unavailable")?;
    const LIMIT: u64 = 16 * 1024 * 1024;
    let reader = thread::spawn(move || {
        let mut v = vec![];
        pipe.take(LIMIT + 1).read_to_end(&mut v).map(|_| v)
    });
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|_| "Wait failed")? {
            if !status.success() {
                return Err(format!("{program} failed ({status})"));
            }
            break;
        }
        if start.elapsed() > Duration::from_secs(secs) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{program} timed out"));
        }
        thread::sleep(Duration::from_millis(10))
    }
    let v = reader
        .join()
        .map_err(|_| "Capture thread interrupted")?
        .map_err(|_| "Could not read output")?;
    if v.len() as u64 > LIMIT {
        return Err("Output over limit".into());
    }
    Ok(v)
}
fn text(program: &str, args: &[&str]) -> R<String> {
    String::from_utf8(output(program, args, 10)?)
        .map(|s| s.trim().to_owned())
        .map_err(|_| "Invalid text".into())
}
fn helper(name: &str, hash: Option<&str>) -> R<PathBuf> {
    let root = env::current_exe()
        .and_then(fs::canonicalize)
        .map_err(|_| "No executable path")?
        .parent()
        .ok_or("No package root")?
        .to_owned();
    let path = root.join("libexec").join(name);
    let expected = hash.ok_or("Use a packaged build for native helpers")?;
    if path.canonicalize().ok().as_ref() != Some(&path)
        || fs::metadata(&path).map_err(|_| "Missing helper")?.len() > 8 * 1024 * 1024
    {
        return Err("Missing or redirected native probe".into());
    }
    let actual = format!(
        "{:x}",
        Sha256::digest(fs::read(&path).map_err(|_| "Unreadable probe")?)
    );
    if expected != actual {
        return Err("Native probe digest mismatch".into());
    }
    Ok(path)
}
fn check() -> R<PathBuf> {
    helper("air-check", option_env!("AIR_CHECK_SHA"))
}
fn scale() -> R<PathBuf> {
    helper("air-scale", option_env!("AIR_SCALE_SHA"))
}
fn probe(scaling: bool) -> R<Value> {
    let source = metrics::source().ok_or("Unknown power source")?;
    let path = if scaling { scale()? } else { check()? };
    let raw = output(
        path.to_str().ok_or("Invalid package path")?,
        if scaling { &[] } else { &["--probe"] },
        90,
    )?;
    let data = String::from_utf8(raw).map_err(|_| "Invalid workload output")?;
    if metrics::source() != Some(source) {
        return Err("Power source changed".into());
    }
    let report = if scaling {
        bench::summarize(&data)?
    } else {
        json!(data)
    };
    Ok(
        json!({"source_at_boundaries":source,"report":report,"limitations":"Short process measurements cannot establish a hardware power cap."}),
    )
}
fn read(path: &str) -> R<String> {
    let mut data = String::new();
    fs::File::open(path)
        .map_err(|_| "Cannot open input")?
        .take(4_194_305)
        .read_to_string(&mut data)
        .map_err(|_| "Cannot read input")?;
    if data.len() > 4_194_304 {
        return Err("Input exceeds 4 MiB".into());
    }
    Ok(data)
}
fn display(v: &Value) {
    println!("{}", serde_json::to_string_pretty(v).unwrap())
}
fn profile_action(args: &[&str]) -> Option<(bool, bool)> {
    match args {
        [action @ ("apply" | "undo")] => Some((*action == "apply", false)),
        [action @ ("apply" | "undo"), "-y" | "--yes"]
        | ["-y" | "--yes", action @ ("apply" | "undo")] => Some((*action == "apply", true)),
        _ => None,
    }
}

#[test]
fn yes_flag_only_for_profile_commands() {
    assert_eq!(profile_action(&["apply"]), Some((true, false)));
    assert_eq!(profile_action(&["undo"]), Some((false, false)));
    for flag in ["-y", "--yes"] {
        assert_eq!(profile_action(&["apply", flag]), Some((true, true)));
        assert_eq!(profile_action(&[flag, "undo"]), Some((false, true)));
        assert_eq!(profile_action(&[flag]), None);
        assert_eq!(profile_action(&["status", flag]), None);
        assert_eq!(profile_action(&["apply", flag, flag]), None);
    }
}

fn cli() -> R<i32> {
    let mut os = env::args_os().skip(1).collect::<Vec<_>>();
    if os.first().is_some_and(|x| x == "run") {
        return jobs::run(&os[1..]);
    }
    unsafe {
        libc::umask(0o077);
    }
    let json_mode = os.last().is_some_and(|x| x == "--json");
    if json_mode {
        os.pop();
    }
    let args: Vec<_> = os
        .iter()
        .map(|s| s.to_str().ok_or("Invalid argument"))
        .collect::<Result<_, _>>()?;
    let parse = |p: &str| -> R<Value> {
        serde_json::from_str(&read(p)?).map_err(|_| "Invalid capture JSON".into())
    };
    if let Some((apply, yes)) = profile_action(&args) {
        profile::session()?;
        profile::eligible()?;
        check()?;
        scale()?;
        if json_mode {
            return Err("Use --json for read-only checks".into());
        }
        profile::print_plan()?;
        return match profile::execute(apply, yes) {
            Err(e) if e == "Cancelled" => Ok(130),
            Err(e) => {
                eprintln!("{e} • review status and undo.");
                Ok(1)
            }
            v => v,
        };
    }
    let result = match args.as_slice() {
        ["--help"] | ["-h"] => {
            println!("{HELP}");
            return Ok(0);
        }
        [] | ["plan"] | ["status"] if !json_mode => {
            profile::print_plan()?;
            return Ok(0);
        }
        [] | ["plan"] | ["status"] => profile::preview()?,
        ["doctor"] => {
            json!({"version":env!("CARGO_PKG_VERSION"),"supported_candidate":profile::eligible().is_ok(),"check_probe":check().is_ok(),"scale_probe":scale().is_ok(),"profile":profile::preview()?})
        }
        ["measure", "snapshot"] => metrics::snapshot(),
        ["measure", "gpu"] => metrics::gpus(10)?,
        ["measure", "gpu", n] => metrics::gpus(n.parse().map_err(|_| "Invalid count")?)?,
        ["measure", "capture"] => metrics::capture(30)?,
        ["measure", "capture", "--seconds", n] => {
            metrics::capture(n.parse().map_err(|_| "Invalid seconds")?)?
        }
        ["measure", "capture", "--seconds", n, "--export", folder] => {
            metrics::collect(n.parse().map_err(|_| "Invalid seconds")?, Some(folder))?
        }
        ["measure", "bench"] => probe(true)?,
        ["measure", "check"] => probe(false)?,
        ["compare", a, b] => metrics::compare(&parse(a)?, &parse(b)?)?,
        ["replay-power"] => replay::archived()?,
        ["replay", file] => bench::summarize(&read(file)?)?,
        _ => return Err(HELP.into()),
    };
    display(&result);
    Ok(0)
}
fn main() {
    std::process::exit(cli().unwrap_or_else(|e| {
        eprintln!("{e}");
        2
    }))
}
