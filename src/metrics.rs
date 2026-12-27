use crate::{output, text, R};
use serde_json::{json, Value};
use std::{
    io::Cursor,
    thread,
    time::{Duration, Instant},
};
type P = plist::Value;
fn node(args: &[&str]) -> Option<P> {
    let raw = output("/usr/sbin/ioreg", args, 8).ok()?;
    let data = P::from_reader(Cursor::new(raw)).ok()?;
    let rows = data.as_array()?;
    (rows.len() == 1).then(|| rows[0].clone())
}
fn get<'a>(dict: &'a P, key: &str) -> Option<&'a P> {
    dict.as_dictionary()?.get(key)
}
fn number(dict: &P, key: &str) -> Option<u64> {
    get(dict, key)?.as_unsigned_integer()
}
fn bundle(name: &str, id: &str) -> Option<P> {
    let dir = format!("/System/Library/Extensions/{name}.kext/Contents/Info.plist");
    let p = P::from_file(dir).ok()?;
    (get(&p, "CFBundleIdentifier")?.as_string()? == id).then_some(p)
}
pub fn battery() -> Option<Value> {
    let b = node(&["-ar", "-c", "AppleSmartBattery", "-d", "1"])?;
    let meta = bundle(
        "AppleSmartBatteryManager",
        "com.apple.driver.AppleSmartBatteryManager",
    )?;
    let data = get(&b, "BatteryData")?;
    let raw = number(data, "AppleRawMaxCapacity");
    let design = number(data, "DesignCapacity");
    let ratio = raw
        .zip(design)
        .filter(|(_, n)| *n > 0)
        .map(|(r, n)| (10000. * r as f64 / n as f64).round() / 100.);
    let profiler: Value = output(
        "/usr/sbin/system_profiler",
        &["SPPowerDataType", "-json"],
        25,
    )
    .ok()
    .and_then(|v| serde_json::from_slice(&v).ok())
    .unwrap_or_default();
    let info = profiler["SPPowerDataType"]
        .as_array()
        .and_then(|a| a.iter().find_map(|x| x.get("sppower_battery_health_info")));
    let health = info
        .and_then(|x| x["sppower_battery_health"].as_str())
        .filter(|x| {
            matches!(
                *x,
                "Check Battery"
                    | "Service Recommended"
                    | "Normal"
                    | "Replace Soon"
                    | "Replace Now"
                    | "Service Battery"
                    | "Good"
                    | "Fair"
                    | "Poor"
            )
        });
    let capacity = info
        .and_then(|x| x["sppower_battery_health_maximum_capacity"].as_str())
        .and_then(|s| s.trim_end_matches('%').parse::<u8>().ok())
        .filter(|n| *n <= 100);
    Some(
        json!({"driver":get(&meta,"CFBundleVersion").and_then(P::as_string),"cycles":number(&b,"CycleCount"),"condition":health,"reported_max_percent":capacity,"raw":raw,"design":design,"capacity_percent":ratio,"adapter_rating_W":get(&b,"AdapterDetails").and_then(|a|number(a,"Watts"))}),
    )
}
fn gpu() -> Option<Value> {
    let g = node(&["-ar", "-c", "IOAccelerator", "-d", "1"])?;
    let id = get(&g, "CFBundleIdentifier")?.as_string()?;
    if id != "com.apple.AGXG13G" {
        return None;
    }
    let class = get(&g, "IOClass")?.as_string()?;
    let meta = bundle("AGXG13G", id)?;
    if !class.starts_with("AGXAccelerator")
        || !get(&meta, "IOKitPersonalities")?
            .as_dictionary()?
            .values()
            .any(|item| get(item, "IOClass").and_then(P::as_string) == Some(class))
    {
        return None;
    }
    let s = get(&g, "PerformanceStatistics")?;
    let util = |k| number(s, k).filter(|n| *n <= 100);
    Some(
        json!({"class":class,"bundle":id,"device_percent":util("Device Utilization %"),"renderer_percent":util("Renderer Utilization %"),"tiler_percent":util("Tiler Utilization %"),"recoveries":number(s,"recoveryCount"),"memory_bytes":number(s,"In use system memory")}),
    )
}
pub fn gpus(n: usize) -> R<Value> {
    if !(1..=60).contains(&n) {
        return Err("GPU samples must be 1–60".into());
    }
    let mut rows = vec![];
    for i in 0..n {
        if i > 0 {
            thread::sleep(Duration::from_millis(500))
        }
        rows.push(gpu());
    }
    Ok(json!({"samples":rows}))
}
fn tables() -> Option<Value> {
    let p = node(&["-a", "-p", "IODeviceTree", "-r", "-n", "pmgr", "-d", "1"])?;
    let d = get(&p, "perf-domains")?.as_data()?;
    if d.len() % 28 != 0 {
        return None;
    }
    let mut result = json!({});
    for (n, label) in [(1, "ECPU"), (5, "PCPU")] {
        if d.chunks_exact(28)
            .filter(|r| r[0] == n && r[12..].split(|b| *b == 0).next() == Some(label.as_bytes()))
            .count()
            != 1
        {
            return None;
        }
        let bytes = get(&p, &format!("voltage-states{n}-sram"))?.as_data()?;
        if bytes.is_empty() || bytes.len() % 8 != 0 || bytes.len() > 8192 {
            return None;
        }
        let mut last = 0;
        let mut values = vec![];
        for r in bytes.chunks_exact(8) {
            let hz = u32::from_le_bytes(r[..4].try_into().ok()?);
            if hz <= last {
                return None;
            }
            last = hz;
            values.push(hz as f64 / 1e6);
        }
        result[label] = json!(values);
    }
    Some(result)
}
fn present(class: &str) -> Option<bool> {
    let raw = output("/usr/sbin/ioreg", &["-ar", "-c", class, "-d", "1"], 5).ok()?;
    let data = P::from_reader(Cursor::new(raw)).ok()?;
    Some(
        data.as_array()?
            .iter()
            .any(|x| get(x, "IOClass").and_then(P::as_string) == Some(class)),
    )
}
pub fn source() -> Option<&'static str> {
    match text("/usr/bin/pmset", &["-g", "batt"])
        .ok()?
        .lines()
        .next()?
    {
        "Now drawing from 'AC Power'" => Some("AC"),
        "Now drawing from 'Battery Power'" => Some("Battery"),
        _ => None,
    }
}
pub fn snapshot() -> Value {
    let policy = text("/usr/bin/pmset", &["-g", "custom"]).ok().map(|s| {
        s.lines()
            .filter(|l| l.ends_with("Power:") || l.contains("powermode"))
            .map(str::trim)
            .map(String::from)
            .collect::<Vec<_>>()
    });
    json!({"schema":1,"source":source(),"battery":battery(),"gpu":gpu(),"advertised_MHz":tables(),"power_modes":policy,
 "active_cpus":sys("hw.activecpu"),"pressure":sys("kern.memorystatus_vm_pressure_level"),"CLPC_present":present("AppleCLPC"),"PMGR_present":present("AppleT8103PMGR"),"limitations":"Device-tree entries are advertised operating points. Missing data is unknown."})
}
fn sys(key: &str) -> Option<u64> {
    text("/usr/sbin/sysctl", &["-n", key]).ok()?.parse().ok()
}
fn boundary() -> Value {
    let thermal = crate::check()
        .ok()
        .and_then(|p| text(p.to_str()?, &[]).ok())
        .and_then(|v| {
            v.split_whitespace()
                .next()?
                .strip_prefix("thermal=")?
                .parse::<u8>()
                .ok()
        });
    json!({"thermal_state":thermal,"source":source(),"swap":text("/usr/sbin/sysctl",&["-n","vm.swapusage"]).ok(),
 "thermal_warnings":text("/usr/bin/pmset",&["-g","therm"]).ok()})
}
pub fn capture(seconds: u64) -> R<Value> {
    collect(seconds, None)
}
pub fn collect(seconds: u64, export: Option<&str>) -> R<Value> {
    if !(1..=300).contains(&seconds) {
        return Err("Duration must be 1–300 seconds".into());
    }
    let begin = boundary();
    let dest = export.map(std::path::Path::new);
    if let Some(dir) = dest {
        std::fs::create_dir(dir)
            .map_err(|_| "Choose a new private directory for diagnostic export")?;
    }
    let names = dest.is_some();
    let disk = dest.map(|_| {
        thread::spawn(move || {
            output(
                "/usr/sbin/iostat",
                &["-w", "1", "-c", &(seconds + 1).to_string()],
                seconds + 20,
            )
        })
    });
    let start = Instant::now();
    let top = thread::spawn(move || {
        output(
            "/usr/bin/top",
            &[
                "-l",
                &(seconds + 1).to_string(),
                "-s",
                "1",
                "-n",
                if names { "12" } else { "0" },
                "-o",
                "cpu",
                "-stats",
                "pid,command,cpu,mem,state",
            ],
            seconds + 20,
        )
    });
    let mut samples = Vec::new();
    for i in 0..=seconds {
        if let Some(t) = (start + Duration::from_secs(i)).checked_duration_since(Instant::now()) {
            thread::sleep(t)
        }
        let stats = text("/usr/bin/vm_stat", &[])?;
        let read = |key: &str| {
            stats.lines().find_map(|l| {
                l.strip_prefix(key)?
                    .trim()
                    .trim_end_matches('.')
                    .parse::<u64>()
                    .ok()
            })
        };
        samples.push(json!({"elapsed_ms":start.elapsed().as_millis(),"source":source(),"pressure":sys("kern.memorystatus_vm_pressure_level"),
 "swapins":read("Swapins:"),"swapouts":read("Swapouts:"),"decompressions":read("Decompressions:"),"gpu":gpu()}));
    }
    let end = boundary();
    let raw = top.join().map_err(|_| "CPU sampling interrupted")??;
    let idle: Vec<f64> = String::from_utf8_lossy(&raw)
        .lines()
        .filter(|l| l.starts_with("CPU usage:"))
        .skip(1)
        .filter_map(|l| {
            l.strip_suffix("% idle ")
                .or_else(|| l.strip_suffix("% idle"))?
                .split_whitespace()
                .last()?
                .parse::<f64>()
                .ok()
        })
        .filter(|x| (0.0..=100.0).contains(x))
        .collect();
    if idle.len() != seconds as usize {
        return Err("Incomplete CPU idle samples".into());
    }
    if let (Some(dir), Some(iostat)) = (dest, disk) {
        let devices = iostat.join().map_err(|_| "Disk sampling interrupted")??;
        let filtered = String::from_utf8_lossy(&devices)
            .lines()
            .enumerate()
            .filter_map(|(i, l)| (i != 2).then_some(l))
            .collect::<Vec<_>>()
            .join("\n");
        let cpu = String::from_utf8_lossy(&raw);
        let visible = cpu
            .match_indices("Processes:")
            .nth(1)
            .ok_or("Missing CPU interval")?
            .0;
        let mut csv=String::from("elapsed_ms,pressure,swapins_total,swapouts_total,decompressions_total,gpu_percent,gpu_recoveries\n");
        for x in &samples {
            let row = [
                &x["elapsed_ms"],
                &x["pressure"],
                &x["swapins"],
                &x["swapouts"],
                &x["decompressions"],
                &x["gpu"]["device_percent"],
                &x["gpu"]["recoveries"],
            ];
            csv.push_str(
                &row.map(|v| {
                    if v.is_null() {
                        String::new()
                    } else {
                        v.to_string()
                    }
                })
                .join(","),
            );
            csv.push('\n');
        }
        use std::io::Write;
        for (file, value) in [
            ("start.txt", begin.to_string()),
            ("end.txt", end.to_string()),
            ("disk-cpu.txt", filtered),
            ("processes.txt", cpu[visible..].to_owned()),
            ("memory-gpu.csv", csv),
        ] {
            std::fs::File::create_new(dir.join(file))
                .and_then(|mut f| f.write_all(value.as_bytes()))
                .map_err(|_| "Could not save private export")?;
        }
    }
    Ok(
        json!({"schema":1,"kind":"m1-air-capture","seconds":seconds,"cpu_idle_pct":idle,"samples":samples,"start":begin,"end":end}),
    )
}
fn summary(data: &Value) -> R<Value> {
    let s = data["samples"].as_array().ok_or("Missing samples")?;
    let n = data["seconds"]
        .as_u64()
        .filter(|v| (1..=300).contains(v))
        .ok_or("Invalid duration")? as usize;
    if data["kind"] != "m1-air-capture"
        || data["schema"] != 1
        || s.len() != n + 1
        || !matches!(s[0]["source"].as_str(), Some("AC" | "Battery"))
        || s.iter().any(|x| x["source"] != s[0]["source"])
        || ["start","end"].iter().any(|k|data.get(k).is_some_and(|b|b["source"]!=s[0]["source"]))
        || s.windows(2).any(|pair|!matches!((pair[0]["elapsed_ms"].as_u64(),pair[1]["elapsed_ms"].as_u64()),(Some(a),Some(b)) if b>a))
    {
        return Err("Invalid capture, missing readings or power source changed".into());
    }
    let delta = |k: &str| {
        s.windows(2).try_fold(0u64, |sum, p| {
            sum.checked_add(p[1][k].as_u64()?.checked_sub(p[0][k].as_u64()?)?)
        })
    };
    let mut idle = data["cpu_idle_pct"]
        .as_array()
        .and_then(|a| a.iter().map(Value::as_f64).collect::<Option<Vec<_>>>())
        .ok_or("Missing idle samples")?;
    if idle.len() != n || idle.iter().any(|v| !(0.0..=100.0).contains(v)) {
        return Err("Invalid idle series".into());
    }
    idle.sort_by(f64::total_cmp);
    Ok(
        json!({"source":s[0]["source"],"seconds":n,"median_idle_pct":(idle[n/2]+idle[(n-1)/2])/2.0,"idle_range":[idle[0],idle[n-1]],"swapins":delta("swapins"),"swapouts":delta("swapouts"),"decompressions":delta("decompressions"),"pressure_start":s[0]["pressure"],"pressure_end":s[n]["pressure"]}),
    )
}
pub fn compare(a: &Value, b: &Value) -> R<Value> {
    let before = summary(a)?;
    let after = summary(b)?;
    if before["seconds"] != after["seconds"] || before["source"] != after["source"] {
        return Err("Duration or power source mismatch".into());
    }
    Ok(
        json!({"before":before,"after":after,"limitations":"Match tasks and power. Compare at least three trials before inferring a change."}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comparisons() {
        let capture = json!({"kind":"m1-air-capture","schema":1,"seconds":1,"samples":[{"elapsed_ms":2,"source":"AC","swapins":7},{"elapsed_ms":1000,"source":"AC","swapins":9}],"cpu_idle_pct":[55]});
        assert_eq!(summary(&capture).unwrap()["swapins"], 2);
        let mut other = capture.clone();
        other["samples"][1]["swapins"] = json!(2);
        assert!(summary(&other).unwrap()["swapins"].is_null());
        other["samples"][1]["source"] = json!("Battery");
        assert!(compare(&capture, &other).is_err());
        other = capture.clone();
        other["samples"][1]["elapsed_ms"] = json!(0);
        assert!(summary(&other).is_err());
        other = capture.clone();
        other["cpu_idle_pct"] = json!([]);
        assert!(summary(&other).is_err());
    }
}
