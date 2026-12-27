use std::ffi::{OsStr, OsString};
use std::os::unix::{ffi::OsStrExt, process::CommandExt};
use std::process::Command;

const MAX_JOBS: usize = 8;
const CHILD_HINTS: [&str; 3] = [
    "CMAKE_BUILD_PARALLEL_LEVEL",
    "CARGO_BUILD_JOBS",
    "RAYON_NUM_THREADS",
];
const MAKE_FLAGS: [&str; 3] = ["MAKEFLAGS", "MFLAGS", "GNUMAKEFLAGS"];

pub fn run(args: &[OsString]) -> Result<i32, String> {
    let (requested, program, arguments) = parse(args)?;
    if unsafe { libc::geteuid() } == 0 {
        return Err("Run workload commands without sudo".into());
    }

    let hints = child_hints(program);
    if hints.is_empty() {
        if make_job_conflict(arguments.iter().map(|arg| arg.as_os_str().as_bytes())) {
            return Err("Remove make jobs and jobserver options from command arguments".into());
        }
        for name in MAKE_FLAGS {
            if std::env::var_os(name).is_some_and(|flags| inherited_make_conflict(&flags)) {
                return Err(format!(
                    "Remove make jobs and jobserver options from {name}"
                ));
            }
        }
    }

    let jobs = cap(requested, active_cpus()?).to_string();
    let mut command = Command::new(program);
    if hints.is_empty() {
        command.arg(format!("-j{jobs}"));
    } else {
        for &hint in hints {
            command.env(hint, &jobs);
        }
    }
    let error = command.args(arguments).exec();
    Err(format!("Failed to execute {program:?}: {error}"))
}

fn parse(args: &[OsString]) -> Result<(usize, &OsStr, &[OsString]), String> {
    let [option, count, separator, program, arguments @ ..] = args else {
        return Err("Usage: run --jobs N -- COMMAND [ARG ...]".into());
    };
    if option.as_os_str() != OsStr::new("--jobs")
        || separator.as_os_str() != OsStr::new("--")
        || program.is_empty()
    {
        return Err("Usage: run --jobs N -- COMMAND [ARG ...]".into());
    }

    let count = count.as_os_str().as_bytes();
    let digits = count.strip_prefix(b"+").unwrap_or(count);
    let mut requested = 0usize;
    for &digit in digits {
        if !digit.is_ascii_digit() {
            return Err("--jobs requires a positive integer".into());
        }
        requested = requested
            .saturating_mul(10)
            .saturating_add(usize::from(digit - b'0'));
    }
    if requested == 0 {
        return Err("--jobs requires a positive integer".into());
    }
    Ok((requested, program, arguments))
}

fn cap(requested: usize, active: usize) -> usize {
    requested.min(active).min(MAX_JOBS)
}

#[cfg(target_os = "macos")]
fn active_cpus() -> Result<usize, String> {
    let mut count: libc::c_int = 0;
    let mut size = std::mem::size_of_val(&count);
    let result = unsafe {
        libc::sysctlbyname(
            b"hw.activecpu\0".as_ptr().cast(),
            std::ptr::addr_of_mut!(count).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if result != 0 {
        return Err(format!(
            "Cannot read hw.activecpu: {}",
            std::io::Error::last_os_error()
        ));
    }
    if size != std::mem::size_of_val(&count) || count <= 0 {
        return Err("hw.activecpu returned an invalid CPU count".into());
    }
    Ok(count as usize)
}

#[cfg(not(target_os = "macos"))]
fn active_cpus() -> Result<usize, String> {
    std::thread::available_parallelism()
        .map(|count| count.get())
        .map_err(|error| format!("Cannot detect active CPUs: {error}"))
}

fn child_hints(program: &OsStr) -> &'static [&'static str] {
    let basename = program.as_bytes().rsplit(|&byte| byte == b'/').next();
    match basename {
        Some(b"make" | b"gmake") => &[],
        _ => &CHILD_HINTS,
    }
}

fn make_job_conflict<'a>(arguments: impl IntoIterator<Item = &'a [u8]>) -> bool {
    let mut arguments = arguments.into_iter();
    while let Some(arg) = arguments.next() {
        // Make versions disagree on abbreviated options that consume "--".
        // Reject job flags even after a possible end-of-options marker.
        if arg == b"--" {
            continue;
        }
        if let Some(long) = arg.strip_prefix(b"--") {
            let name = long.split(|&byte| byte == b'=').next().unwrap_or_default();
            let job_options: &[&[u8]] = &[
                b"jobs",
                b"jobserver-auth",
                b"jobserver-fds",
                b"jobserver-style",
            ];
            if name.starts_with(b"j") && job_options.iter().any(|option| option.starts_with(name)) {
                return true;
            }
            if !long.contains(&b'=')
                && matches!(
                    name,
                    b"directory"
                        | b"file"
                        | b"makefile"
                        | b"include-dir"
                        | b"old-file"
                        | b"assume-old"
                        | b"what-if"
                        | b"new-file"
                        | b"assume-new"
                        | b"eval"
                )
            {
                arguments.next();
            }
        } else if let Some(short) = arg.strip_prefix(b"-") {
            for (index, &option) in short.iter().enumerate() {
                match option {
                    b'j' | b'J' => return true,
                    // These options take a value, so any remaining bytes are its argument.
                    b'C' | b'E' | b'f' | b'I' | b'o' | b'W' => {
                        if index + 1 == short.len() {
                            arguments.next();
                        }
                        break;
                    }
                    b'l' | b'O' => break, // Optional values can be attached.
                    _ => {}
                }
            }
        }
    }
    false
}

fn inherited_make_conflict(flags: &OsStr) -> bool {
    // GNU make splits flag words on whitespace and uses backslash to quote the next byte.
    let mut words = Vec::new();
    let mut word = Vec::new();
    let mut bytes = flags.as_bytes().iter().copied();
    while let Some(byte) = bytes.next() {
        if byte.is_ascii_whitespace() {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
        } else {
            word.push(if byte == b'\\' {
                bytes.next().unwrap_or(byte)
            } else {
                byte
            });
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    // The first word can be a cluster of single-letter flags with no leading dash.
    if let Some(first) = words.first_mut() {
        if !first.starts_with(b"-") && !first.contains(&b'=') {
            first.insert(0, b'-');
        }
    }
    make_job_conflict(words.iter().map(Vec::as_slice))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStringExt;

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(|&value| OsString::from(value)).collect()
    }

    #[test]
    fn parses_positive_jobs_and_preserves_command_bytes() {
        let mut input = args(&["--jobs", "+12", "--"]);
        input.push(OsString::from_vec(b"bin/\xff".to_vec()));
        input.push(OsString::from_vec(b"\xfe *".to_vec()));
        input.push(OsString::new());
        let (jobs, program, arguments) = parse(&input).unwrap();
        assert_eq!(jobs, 12);
        assert_eq!(program.as_bytes(), b"bin/\xff");
        assert_eq!(arguments, &input[4..]);

        for count in ["0", "-1", "1.2", "", "+", " 2"] {
            assert!(parse(&args(&["--jobs", count, "--", "make"])).is_err());
        }
        assert!(parse(&args(&["--jobs", "2", "make", "all"])).is_err());
        assert!(parse(&args(&["--jobs", "2", "--"])).is_err());
        assert!(parse(&args(&["--jobs", "2", "--", ""])).is_err());
    }

    #[test]
    fn caps_jobs_by_request_cpu_count_and_absolute_limit() {
        let input = args(&["--jobs", "999999999999999999999999999999", "--", "make"]);
        let (jobs, _, _) = parse(&input).unwrap();
        assert_eq!(cap(jobs, 16), 8);
        assert_eq!(cap(10, 4), 4);
        assert_eq!(cap(2, 4), 2);
    }

    #[test]
    fn selects_hints_by_basename() {
        for program in [b"make".as_slice(), b"/usr/bin/gmake", b"/\xff/make"] {
            assert!(child_hints(OsStr::from_bytes(program)).is_empty());
        }
        assert_eq!(child_hints(OsStr::new("cmake")), &CHILD_HINTS);
        assert_eq!(child_hints(OsStr::new("make/")), &CHILD_HINTS);
    }

    #[test]
    fn detects_make_job_options() {
        for options in [
            &["-j"][..],
            &["-j", "8"],
            &["-j8"],
            &["-ksj8"],
            &["-ksj", "8"],
            &["-J3,4"],
            &["--jobs"],
            &["--jobs", "8"],
            &["--jobs=8"],
            &["--job=8"],
            &["--jobserver-auth=3,4"],
            &["--jobserver-fds", "3,4"],
            &["--jobserver-style=pipe"],
            &["-f", "Makefile", "-j8"],
            &["--fil", "--", "-j32"],
            &["--e", "-j32"],
        ] {
            assert!(
                make_job_conflict(options.iter().map(|arg| arg.as_bytes())),
                "{options:?}"
            );
        }
        for options in [
            &["-kfproj.mk"][..],
            &["-f", "-j8"],
            &["--file", "-j8"],
            &["--file=-j8"],
            &["JOBS=-j8"],
            &["project-jobs"],
        ] {
            assert!(
                !make_job_conflict(options.iter().map(|arg| arg.as_bytes())),
                "{options:?}"
            );
        }
    }

    #[test]
    fn detects_inherited_make_job_options() {
        for flags in [
            "j8",
            "ksj 8",
            "-kj8",
            "ks --jobs=8",
            "w --jobserver-auth=3,4",
        ] {
            assert!(inherited_make_conflict(OsStr::new(flags)), "{flags:?}");
        }
        for flags in [
            "ks",
            "ks -- JOBS=-j8",
            "ks TITLE=hello\\ -j8",
            "JOBS=-j8",
            "",
        ] {
            assert!(!inherited_make_conflict(OsStr::new(flags)), "{flags:?}");
        }
    }
}
