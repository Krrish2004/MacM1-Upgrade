use serde_json::{json, Map, Number, Value};
use std::collections::BTreeMap;
use std::iter::Peekable;
use std::str::Chars;

const ORDER: [u32; 9] = [1, 4, 8, 4, 8, 1, 8, 1, 4];
const CHECKSUM: &str = "13967bbad1879e1e";
const COLUMNS: [&str; 11] = [
    "workers",
    "seconds",
    "cpu_seconds",
    "energy_nj",
    "thermal_start",
    "thermal_end",
    "checksum",
    "cycles",
    "instructions",
    "pcycles",
    "ptime_seconds",
];

type Metrics = BTreeMap<&'static str, f64>;

// Read a CSV record, including doubled quotes and line breaks inside quoted fields.
fn record(input: &mut Peekable<Chars<'_>>) -> Result<Option<Vec<String>>, String> {
    let Some(&first) = input.peek() else {
        return Ok(None);
    };
    let blank = matches!(first, '\r' | '\n');
    let mut fields = Vec::new();
    loop {
        let mut field = String::new();
        if input.next_if_eq(&'"').is_some() {
            loop {
                match input.next() {
                    Some('"') if input.next_if_eq(&'"').is_none() => break,
                    Some(ch) => field.push(ch),
                    None => return Err("Unclosed quoted CSV field".into()),
                }
            }
        } else {
            while let Some(ch) = input.next_if(|ch| !matches!(*ch, ',' | '\r' | '\n')) {
                field.push(ch);
            }
        }
        fields.push(field);
        match input.next() {
            Some(',') => continue,
            Some('\r') => {
                input.next_if_eq(&'\n');
            }
            Some('\n') | None => {}
            Some(_) => return Err("Unexpected character after quoted CSV field".into()),
        }
        if blank {
            fields.clear();
        }
        return Ok(Some(fields));
    }
}

fn parse<T: std::str::FromStr>(raw: &str, column: &str) -> Result<T, String> {
    raw.trim().parse().map_err(|_| format!("Invalid {column}"))
}

fn counter(raw: &str, column: &str) -> Result<u128, String> {
    if raw.is_empty() {
        return Ok(0);
    }
    let raw = raw.trim();
    if let Some(digits) = raw.strip_prefix('-') {
        if !digits.is_empty() && digits.bytes().all(|digit| digit == b'0') {
            return Ok(0);
        }
    }
    parse(raw, column)
}

fn metrics<'a>(field: impl Fn(&str) -> &'a str) -> Result<(Metrics, i32), String> {
    let wall: f64 = parse(field("seconds"), "seconds")?;
    let cpu: f64 = parse(field("cpu_seconds"), "cpu_seconds")?;
    if !wall.is_finite() || wall <= 0.0 || !cpu.is_finite() || cpu <= 0.0 {
        return Err("Invalid elapsed or CPU time".into());
    }
    let start: i32 = parse(field("thermal_start"), "thermal_start")?;
    let end: i32 = parse(field("thermal_end"), "thermal_end")?;
    if !matches!(start, 0 | 1) || !matches!(end, 0 | 1) {
        return Err("Thermal pressure elevated or unknown".into());
    }

    let cycles = counter(field("cycles"), "cycles")?;
    let pcycles = counter(field("pcycles"), "pcycles")?;
    let instructions = counter(field("instructions"), "instructions")?;
    let energy = counter(field("energy_nj"), "energy_nj")?;
    let pt = match field("ptime_seconds") {
        "" => 0.0,
        raw => parse(raw, "ptime_seconds")?,
    };
    if !(0.0..=cpu).contains(&pt) || pcycles > cycles {
        return Err("Inconsistent CPU counters".into());
    }

    let mut values = Metrics::from([("seconds", wall), ("avg_busy_cores", cpu / wall)]);
    if energy > 0 {
        values.insert("process_W", energy as f64 / 1e9 / wall);
    }
    if cycles > 0 && instructions > 0 {
        values.insert(
            "instructions_per_cycle",
            instructions as f64 / cycles as f64,
        );
    }
    if pt > 0.0 && pcycles > 0 {
        values.insert("P_time_percent", 100.0 * pt / cpu);
        if pt >= 0.05 {
            values.insert("P_Mcycles_per_cpu_s", pcycles as f64 / pt / 1e6);
        }
        if cpu - pt >= 0.05 && cycles > pcycles {
            values.insert(
                "E_Mcycles_per_cpu_s",
                (cycles - pcycles) as f64 / (cpu - pt) / 1e6,
            );
        }
    }
    Ok((values, start.max(end)))
}

fn round_six(value: f64) -> Result<f64, String> {
    // Fixed decimal formatting rounds the original binary float to nearest, ties to even.
    // Scaling by 1e6 first can introduce ties that weren't present in the original.
    if !value.is_finite() {
        return Err("Nonfinite median cannot be represented in JSON".into());
    }
    parse(&format!("{value:.6}"), "median")
}

pub fn summarize(raw: &str) -> Result<Value, String> {
    let mut input = raw.chars().peekable();
    let header = record(&mut input)?.ok_or("Missing CSV header")?;
    let mut columns = BTreeMap::new();
    for name in COLUMNS {
        let index = header
            .iter()
            .rposition(|column| column.as_str() == name)
            .ok_or_else(|| format!("Missing CSV column {name}"))?;
        columns.insert(name, index);
    }
    let mut remaining = ORDER.into_iter();
    let mut groups = BTreeMap::<u32, Vec<Metrics>>::new();
    let mut thermal_peak = 0;
    while let Some(row) = record(&mut input)? {
        if row.is_empty() {
            continue;
        }
        let field = |name: &str| row.get(columns[name]).map_or("", String::as_str);
        let workers: u32 = parse(field("workers"), "workers")?;
        if remaining.next() != Some(workers) {
            return Err("Incomplete workload or unexpected order".into());
        }
        if field("checksum") != CHECKSUM {
            return Err("Workload checksum mismatch".into());
        }
        let (run, thermal) = metrics(field)?;
        groups.entry(workers).or_default().push(run);
        thermal_peak = thermal_peak.max(thermal);
    }
    if remaining.len() != 0 {
        return Err("Incomplete workload or unexpected order".into());
    }

    let mut medians = Map::new();
    let mut fastest_workers = 0;
    let mut fastest_wall = f64::INFINITY;
    for (workers, runs) in groups {
        let mut group = Map::new();
        for (&key, &first) in &runs[0] {
            if let (Some(&second), Some(&third)) = (runs[1].get(key), runs[2].get(key)) {
                let mut values = [first, second, third];
                values.sort_by(f64::total_cmp);
                let rounded = round_six(values[1])?;
                if key == "seconds" && rounded < fastest_wall {
                    fastest_workers = workers;
                    fastest_wall = rounded;
                }
                let number = Number::from_f64(rounded).ok_or("Invalid median")?;
                group.insert(key.into(), Value::Number(number));
            }
        }
        medians.insert(workers.to_string(), Value::Object(group));
    }
    Ok(json!({
        "medians": medians,
        "fastest_workers": fastest_workers,
        "thermal_peak": thermal_peak,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSES: &str = include_str!("../evidence/hardware/passes.csv");
    const REPORT: &str = include_str!("../evidence/hardware/report.json");

    #[test]
    fn replays_recorded_passes() {
        let actual = summarize(PASSES).unwrap();
        let expected: Value = serde_json::from_str(REPORT).unwrap();
        assert_eq!(
            actual,
            json!({
                "medians": expected["medians"],
                "fastest_workers": expected["fastest_workers"],
                "thermal_peak": expected["thermal_peak"],
            })
        );
    }

    #[test]
    fn rejects_malformed_passes() {
        assert!(summarize(PASSES.lines().next().unwrap()).is_err());
        for (original, replacement) in [
            ("1,2.300629", "4,2.300629"),
            (CHECKSUM, "13967bbad1879e1f"),
            ("2.300629", "NaN"),
            ("2.298583", "0"),
            ("0,0,13967bbad1879e1e", "0,2,13967bbad1879e1e"),
            ("7219774241", "-1"),
            ("7219774241", "7227047473"),
            ("2.294995", "2.298584"),
            ("2.294995", "-0.01"),
            ("2.300629", "\"2.300629"),
        ] {
            assert!(summarize(&PASSES.replacen(original, replacement, 1)).is_err());
        }
    }

    #[test]
    fn defaults_blank_counters_and_intersects_available_metrics() {
        let raw = PASSES.replacen(
            "1,2.300629,2.298583,3606672245,0,0,13967bbad1879e1e,7227047472,6009149864,7219774241,2.294995",
            "1,2.300629,2.298583,,1,0,13967bbad1879e1e,,,,",
            1,
        );
        let actual = summarize(&raw).unwrap();
        assert_eq!(
            actual["medians"]["1"],
            json!({
                "avg_busy_cores": 0.991404,
                "seconds": 2.306627,
            })
        );
        assert!(actual["medians"]["8"].get("E_Mcycles_per_cpu_s").is_some());
        assert_eq!(actual["thermal_peak"], 1);
        assert_eq!(
            summarize(&raw.replacen("13967bbad1879e1e,,,,", CHECKSUM, 1)).unwrap(),
            actual,
        );
    }

    #[test]
    fn uses_headers_thresholds_and_rounded_wall_times() {
        let mut raw = String::from(
            "\"ptime_seconds\",pcycles,instructions,cycles,checksum,thermal_end,thermal_start,energy_nj,cpu_seconds,seconds,workers\r\n",
        );
        for workers in ORDER {
            let (wall, pt) = match workers {
                1 => ("1.0000004", "0.05"),
                4 => ("1.0000001", "0.049999"),
                _ => ("1.0000002", "0.050001"),
            };
            raw.push_str(&format!(
                "{pt},500000,1,1000000,{CHECKSUM},0,0,,0.1,\"{wall}\",{workers}\r\n"
            ));
        }
        let actual = summarize(&raw).unwrap();
        let medians = &actual["medians"];
        assert_eq!(actual["fastest_workers"], 1);
        assert_eq!(medians["1"]["P_Mcycles_per_cpu_s"], 10.0);
        assert_eq!(medians["1"]["E_Mcycles_per_cpu_s"], 10.0);
        assert!(medians["4"].get("P_Mcycles_per_cpu_s").is_none());
        assert!(medians["4"].get("E_Mcycles_per_cpu_s").is_some());
        assert!(medians["8"].get("E_Mcycles_per_cpu_s").is_none());
    }

    #[test]
    fn rounds_binary_floats_to_six_decimal_places() {
        assert_eq!(round_six(0.0078125).unwrap(), 0.007812);
        assert_eq!(round_six(0.0234375).unwrap(), 0.023438);
        assert_eq!(round_six(1.0000005).unwrap(), 1.000001);
    }
}
