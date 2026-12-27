use crate::{
    dock::{Dock, Pair, Preferences},
    text, R,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, IsTerminal, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
        io::AsRawFd,
    },
    path::{Path, PathBuf},
};

const MANUAL:[(&str,&str,&str,&str,&str);7]=[
("A1","Reduce Motion","off","on","Accessibility → Motion or Display. Reduces animations."),
("A2","Reduce Transparency","off","on","Accessibility → Display. Changes background appearance."),
("A3","Auto-play animated images","on","off","Accessibility → Motion or Display. App support varies."),
("A4","Prefer non-blinking cursor","off","on","Accessibility → Motion or Display. App support varies."),
("O1","OrbStack","running","stopped","Use the local OrbStack UI only. Do not stop any workload."),
("H1","Empty Hopper session","open","closed","Only the empty diagnostic window. Skip if analyzing anything or unsure about unsaved work."),
("S1","Diagnostic System Settings window","open","closed","Close only the diagnostic window. Leave unrelated windows open.")];

#[derive(Serialize, Deserialize, Debug, PartialEq)]
enum Stage {
    Pending,
    Confirmed,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reminder {
    prior: String,
    target: String,
    stage: Stage,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    schema: u8,
    version: String,
    build: String,
    run: String,
    updated: u64,
    dock: Pair,
    manual: BTreeMap<String, Reminder>,
}
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
impl Journal {
    fn empty(build: &str) -> Self {
        Self {
            schema: 1,
            version: env!("CARGO_PKG_VERSION").into(),
            build: build.into(),
            run: format!("{}-{}", now(), std::process::id()),
            updated: now(),
            dock: Pair::default(),
            manual: BTreeMap::new(),
        }
    }
    fn read(dir: &Path, build: &str) -> R<Self> {
        let file = dir.join("profile.json");
        if !safe(&file, false)? {
            return Ok(Self::empty(build));
        }
        let raw = fs::read(file).map_err(|_| "Cannot read state")?;
        let j: Self = serde_json::from_slice(&raw).map_err(|_| "Malformed journal")?;
        if j.schema != 1
            || j.manual.iter().any(|(key, m)| {
                !MANUAL
                    .iter()
                    .any(|(id, _, a, b, _)| id == key && m.prior == *a && m.target == *b)
            })
        {
            return Err("Unknown journal format or action".into());
        }
        Ok(j)
    }
    fn save(&mut self, dir: &Path) -> R<()> {
        self.updated = now();
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        let temp = dir.join(format!(".pending-{}-{}", std::process::id(), self.updated));
        let mut out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temp)
            .map_err(|_| "Cannot stage journal")?;
        out.write_all(&bytes)
            .and_then(|_| out.sync_all())
            .and_then(|_| fs::rename(&temp, dir.join("profile.json")))
            .and_then(|_| File::open(dir)?.sync_all())
            .map_err(|_| "Could not persist journal".into())
    }
}
fn safe(path: &Path, dir: bool) -> R<bool> {
    let meta = match path.symlink_metadata() {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(_) => return Err("Cannot inspect state".into()),
    };
    if meta.uid() != unsafe { libc::geteuid() }
        || meta.mode() & 0o077 != 0
        || if dir {
            !meta.is_dir()
        } else {
            !meta.is_file() || meta.nlink() != 1 || meta.len() > 65536
        }
    {
        return Err("Unsafe state type, size, ownership or permissions".into());
    }
    Ok(true)
}
fn store(create: bool) -> R<PathBuf> {
    let home = unsafe {
        let pw = libc::getpwuid(libc::geteuid());
        if pw.is_null() {
            return Err("No account home".into());
        }
        PathBuf::from(std::ffi::OsStr::from_bytes(
            std::ffi::CStr::from_ptr((*pw).pw_dir).to_bytes(),
        ))
    };
    let base = home.join("Library/Application Support");
    if !base.is_absolute() || base.canonicalize().ok().as_ref() != Some(&base) {
        return Err("Unresolvable application support path".into());
    }
    let mut dir = base;
    for part in ["M1Air", "v1"] {
        dir.push(part);
        if !safe(&dir, true)? && create {
            fs::DirBuilder::new()
                .mode(0o700)
                .create(&dir)
                .map_err(|_| "Cannot create private state")?;
            safe(&dir, true)?;
        }
    }
    Ok(dir)
}
fn lock(dir: &Path) -> R<File> {
    let name = dir.join("lock");
    safe(&name, false)?;
    let f = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(name)
        .map_err(|_| "Cannot open lock")?;
    if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return Err("Another session owns the profile".into());
    }
    Ok(f)
}
fn ask(question: &str) -> R<bool> {
    print!("{question} [y/N] ");
    io::stdout().flush().map_err(|_| "Terminal unavailable")?;
    let mut s = String::new();
    if io::stdin().read_line(&mut s).map_err(|_| "Input failed")? == 0 {
        return Err("Cancelled".into());
    }
    Ok(matches!(
        s.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}
pub fn eligible() -> R<String> {
    let build = text("/usr/bin/sw_vers", &["-buildVersion"])?;
    if text("/usr/sbin/sysctl", &["-n", "hw.model"])? != "MacBookAir10,1"
        || text("/usr/sbin/sysctl", &["-n", "hw.optional.arm64"])? != "1"
        || build != "26C91"
    {
        return Err("Read-only on this model or OS build. Local candidate targets MacBookAir10,1 build 26C91.".into());
    }
    Ok(build)
}
pub fn session() -> R<()> {
    let uid = unsafe { libc::geteuid() };
    if uid == 0
        || !io::stdin().is_terminal()
        || !io::stdout().is_terminal()
        || std::env::var_os("SSH_CONNECTION").is_some()
        || std::env::var_os("SSH_TTY").is_some()
        || fs::metadata("/dev/console")
            .map_err(|_| "No console")?
            .uid()
            != uid
        || unsafe { libc::tcgetpgrp(0) != libc::getpgrp() }
    {
        return Err("Use a foreground local Terminal as the desktop user without sudo.".into());
    }
    Ok(())
}
fn legacy() -> bool {
    Path::new("local-captures/dock-profile-active")
        .symlink_metadata()
        .is_ok()
}
pub fn preview() -> R<Value> {
    let dir = store(false)?;
    let build = text("/usr/bin/sw_vers", &["-buildVersion"])?;
    let j = Journal::read(&dir, &build)?;
    let actions:Vec<_>=MANUAL.iter().map(|(id,name,prior,target,_)|json!({"id":id,"name":name,"prior_if_selected":prior,"target":target,"record":j.manual.get(*id)})).collect();
    Ok(
        json!({"model":text("/usr/sbin/sysctl",&["-n","hw.model"])?,"build":build,"eligible_build":eligible().is_ok(),
 "legacy_in_current_directory":legacy(),"dock":{"D1 launchanim → false":Dock.get(0)?,"D2 mineffect → scale":Dock.get(1)?,"journal":j.dock},"guided":actions,
 "recovery":"Use undo for owned changes. Preserve later edits. Review legacy checkout markers separately."}),
    )
}
fn manual(j: &mut Journal, dir: &Path, index: usize, apply: bool) -> R<bool> {
    let (id, name, prior, target, hint) = MANUAL[index];
    if let Some(m) = j.manual.get(id) {
        println!(
            "{id} {name}: {:?}, original {prior}, requested {target}.",
            m.stage
        );
        if apply {
            return Ok(m.stage == Stage::Confirmed);
        }
        println!("Restore manually only if still appropriate. Keep later edits. Reopening apps cannot recover previous work.");
        if id == "O1" {
            println!("Start OrbStack only if you stopped it here and want to resume it.")
        } else {
            println!("{hint}")
        }
        if ask("Restored or intentionally keeping your current choice? Clear this reminder?")? {
            j.manual.remove(id);
            j.save(dir)?;
            println!("{id} reminder cleared by user.");
            return Ok(true);
        }
        return Ok(false);
    }
    if !apply {
        return Ok(true);
    }
    println!("\n{id} {name} • {hint}");
    if !ask(&format!(
        "Currently {prior}, available, safe and you want it {target}?"
    ))? {
        println!("{id} skipped.");
        return Ok(true);
    }
    if id == "O1" {
        for question in [
            "Confirmed local instance with no running machines?",
            "No running or paused containers?",
            "Swarm and Kubernetes inactive?",
            "No builds or dependent clients? Rechecked that it is still idle?",
        ] {
            if !ask(question)? {
                println!("O1 skipped. Leave OrbStack running.");
                return Ok(true);
            }
        }
    }
    j.manual.insert(
        id.into(),
        Reminder {
            prior: prior.into(),
            target: target.into(),
            stage: Stage::Pending,
        },
    );
    j.save(dir)?;
    println!("Now manually change {name} to {target}. Skip on uncertainty.");
    if ask("Did you verify the change yourself?")? {
        j.manual.get_mut(id).unwrap().stage = Stage::Confirmed;
        j.save(dir)?;
        println!("{id} user-confirmed.");
        Ok(true)
    } else {
        println!("{id} pending. Review with undo.");
        Ok(false)
    }
}
// Consent is not evidence that a manual action has actually happened.
fn checklist(j: &Journal, apply: bool) -> bool {
    let mut complete = true;
    for offset in 0..MANUAL.len() {
        let index = if apply {
            offset
        } else {
            MANUAL.len() - 1 - offset
        };
        let (id, name, _, target, hint) = MANUAL[index];
        match j.manual.get(id) {
            Some(m) if !apply => {
                println!("{id} {name}: review original state ({}). Reminder retained. Use interactive undo to clear it.",m.prior);
                complete = false;
            }
            Some(m) if m.stage == Stage::Confirmed => {}
            old => {
                if old.is_some() {
                    complete = false;
                }
                println!("{id} {name} → {target}. {hint}");
                if id == "O1" {
                    println!("Only if no running VMs, running or paused containers, Swarm, Kubernetes, builds or dependent clients. Skip if uncertain.");
                }
            }
        }
    }
    complete
}

pub fn execute(apply: bool, yes: bool) -> R<i32> {
    let build = eligible()?;
    session()?;
    println!("No password needed. Skip unavailable, managed or uncertain actions. Search Accessibility in your language.");
    if !yes && !ask("Continue with individual choices?")? {
        return Ok(0);
    }
    let dir = store(true)?;
    let _lock = lock(&dir)?;
    let mut j = Journal::read(&dir, &build)?;
    let mut complete = true;
    let old_profile = legacy();
    if yes {
        println!("Automatic choices accepted. Manual checklist only. No recorded confirmations will change.");
        complete = checklist(&j, apply);
    }
    let measure = if !apply {
        false
    } else if yes {
        // Avoid a 30-second delay when the pair is ineligible or already set.
        !old_profile
            && !j.dock.active()
            && Dock.get(0)? == crate::dock::Value::Absent
            && Dock.get(1)? == crate::dock::Value::Absent
    } else {
        ask("Collect an optional 15-second private baseline and repeat afterwards?")?
    };
    let baseline = if measure {
        println!("Collecting a 15-second baseline…");
        Some(crate::metrics::capture(15)?)
    } else {
        None
    };
    if !apply && !yes {
        for index in (0..MANUAL.len()).rev() {
            complete &= manual(&mut j, &dir, index, false)?
        }
    }
    if old_profile
        || legacy()
        || (!yes && !ask("Confirmed no legacy checkout still manages these Dock settings?")?)
    {
        println!("D1/D2 skipped. Review the old checkout's dock-profile.zsh and ownership first.");
        if j.dock.active() {
            complete = false
        }
    } else if yes
        || ask(if apply {
            "Apply both Dock settings if absent? This restarts your Dock."
        } else {
            "Undo owned Dock settings? This may restart your Dock."
        })?
    {
        let mut pair = j.dock.clone();
        let msg = pair.transact(&Dock, apply, |p| {
            j.dock = p.clone();
            j.save(&dir)
        })?;
        println!("{msg}");
    } else {
        println!("D1/D2 skipped.")
    }
    if apply && !yes {
        for index in 0..MANUAL.len() {
            complete &= manual(&mut j, &dir, index, true)?
        }
    }
    if let Some(before) = baseline {
        println!("Collecting a 15-second follow-up…");
        let after = crate::metrics::capture(15)?;
        println!("{}", crate::metrics::compare(&before, &after)?)
    }
    println!(
        "Receipt • {} • {} manual records. Dock ownership {:?}. Run status or undo from any copy.",
        j.run,
        j.manual.len(),
        j.dock.ownership
    );
    Ok(if complete { 0 } else { 1 })
}

pub fn print_plan() -> R<()> {
    let view = preview()?;
    let field = |k: &str| view[k].as_str().unwrap_or("unknown");
    println!("M1 Air  •  {}  •  build {}", field("model"), field("build"));
    if !view["eligible_build"].as_bool().unwrap_or(false) {
        println!("Read-only on this model or build.")
    }
    println!("\nDock  ·  automatic only with consent");
    for (index, key) in ["D1 launchanim → false", "D2 mineffect → scale"]
        .iter()
        .enumerate()
    {
        let live = view["dock"][key].as_str().unwrap_or("unknown");
        let state = view["dock"]["journal"]["ownership"][index]
            .as_str()
            .unwrap_or("unknown");
        println!("  {key:<28} {live}  [{state}]");
    }
    if view["dock"]["journal"]["reload_pending"] == true {
        println!("  Dock reload pending. Check your Dock at next login.")
    }
    if view["legacy_in_current_directory"] == true {
        println!("  Legacy marker present. Dock changes will be skipped.")
    }
    println!("\nGuided  ·  manual, optional, no application is closed for you");
    for (index, (id, name, _, target, _)) in MANUAL.iter().enumerate() {
        let state = &view["guided"][index]["record"];
        let prior = state["prior"].as_str().unwrap_or("");
        let stage = state["stage"].as_str().unwrap_or("unrecorded");
        println!(
            "  {id} {name:<34} → {target:<8} {stage}{}",
            if prior.is_empty() {
                String::new()
            } else {
                format!(" (originally {prior})")
            }
        );
    }
    println!("\nReview with status. Use apply for guided choices or undo for recovery.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checklist_never_creates_verifications_or_clears_undo_records() {
        let mut j = Journal::empty("26C91");
        assert!(checklist(&j, true));
        assert!(j.manual.is_empty());
        j.manual.insert(
            "A1".into(),
            Reminder {
                prior: "off".into(),
                target: "on".into(),
                stage: Stage::Pending,
            },
        );
        assert!(!checklist(&j, true));
        assert_eq!(j.manual["A1"].stage, Stage::Pending);
        j.manual.get_mut("A1").unwrap().stage = Stage::Confirmed;
        assert!(checklist(&j, true));
        assert!(!checklist(&j, false));
        assert_eq!(j.manual["A1"].stage, Stage::Confirmed);
    }
    #[test]
    fn journal_roundtrip_and_exclusive_lock() {
        let dir = std::env::temp_dir().join(format!("m1air-test-{}-{}", std::process::id(), now()));
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        let owner = lock(&dir).unwrap();
        assert!(lock(&dir).is_err());
        let mut j = Journal::empty("26C91");
        j.manual.insert(
            "A1".into(),
            Reminder {
                prior: "off".into(),
                target: "on".into(),
                stage: Stage::Pending,
            },
        );
        j.save(&dir).unwrap();
        assert_eq!(
            Journal::read(&dir, "26C91").unwrap().manual["A1"].stage,
            Stage::Pending
        );
        j.schema = 2;
        j.save(&dir).unwrap();
        assert!(Journal::read(&dir, "26C91").is_err());
        fs::remove_file(dir.join("profile.json")).unwrap();
        std::os::unix::fs::symlink(dir.join("lock"), dir.join("profile.json")).unwrap();
        assert!(Journal::read(&dir, "26C91").is_err());
        drop(owner);
        fs::remove_dir_all(dir).unwrap();
    }
}
