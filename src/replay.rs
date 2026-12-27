//! Reproduce the matched-source experiment from allowlisted fixture files.
use crate::R;
use serde_json::{json, Value};
pub fn archived() -> R<Value> {
    let inputs = [
        (include_str!("../evidence/power-review/ac.txt"), 0, false),
        (
            include_str!("../evidence/power-review/ac-profile.txt"),
            0,
            true,
        ),
        (
            include_str!("../evidence/power-review/ac-reconnected.txt"),
            0,
            true,
        ),
        (
            include_str!("../evidence/power-review/battery.txt"),
            1,
            true,
        ),
        (
            include_str!("../evidence/power-review/battery-repeat.txt"),
            1,
            true,
        ),
    ];
    let mut series = [[Vec::new(), Vec::new()], [Vec::new(), Vec::new()]];
    for (raw, source, matched) in inputs {
        let label = format!("Now drawing from '{} Power'", ["AC", "Battery"][source]);
        let lines: Vec<_> = raw
            .lines()
            .filter(|l| l.starts_with("Now drawing") || l.starts_with("pass="))
            .collect();
        if lines.len() != 11 || lines[0] != label || lines[10] != label {
            return Err("Source label mismatch".into());
        }
        for (i, line) in lines[1..10].iter().enumerate() {
            let parallel = usize::from(i >= 3);
            let prefix = format!("pass={} jobs={} seconds=", i + 1, [1, 8][parallel]);
            let sec=line.strip_prefix(&prefix).and_then(|x|x.strip_suffix(" thermal=0 lowPower=0 activeCPUs=8 warning=unpublished CPUstatus=unpublished")).and_then(|x|x.parse::<f64>().ok()).filter(|x|x.is_finite()&&*x>0.).ok_or("Unexpected archived conditions")?;
            if matched {
                series[parallel][source].push(sec * 1000.0)
            }
        }
    }
    let median = |a: &mut Vec<f64>| {
        a.sort_by(f64::total_cmp);
        (a[a.len() / 2] + a[a.len() / 2 - 1]) / 2.
    };
    let round = |x: f64| (x * 100.).round() / 100.;
    let mut rows = vec![];
    for (i, [ac, battery]) in series.iter_mut().enumerate() {
        let a = median(ac);
        let b = median(battery);
        rows.push(json!({"jobs":([1,8][i]),"passes_per_source":ac.len(),"ac_median_ms":round(a),"battery_median_ms":round(b),"battery_elapsed_increase_pct":round(100.*(b-a)/a)}))
    }
    Ok(
        json!({"experiment":"Archived matched AC and battery trials, December 2026","validated_passes":45,"excluded_first_run":true,"rows":rows}),
    )
}
#[test]
fn historical_medians() {
    let v = archived().unwrap();
    assert_eq!(v["rows"][0]["battery_elapsed_increase_pct"], 1.27);
    assert_eq!(v["rows"][1]["battery_elapsed_increase_pct"], 6.68);
}
