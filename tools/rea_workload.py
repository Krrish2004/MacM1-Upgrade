"""Compile and inspect the M1 workload, then measure task-level counters."""
import argparse
import csv
import hashlib
import io
import json
import math
from pathlib import Path
from statistics import median
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
ORDER = [1, 4, 8, 4, 8, 1, 8, 1, 4]


def run(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True, timeout=60)


def metrics(row):
    wall, cpu = float(row["seconds"]), float(row["cpu_seconds"])
    if not all(math.isfinite(x) and x > 0 for x in (wall, cpu)):
        raise ValueError("Invalid elapsed or CPU time")
    if any(int(row[k]) not in (0, 1) for k in ("thermal_start", "thermal_end")):
        raise ValueError("Thermal pressure elevated or unknown")
    result = {"seconds": wall, "avg_busy_cores": cpu / wall}
    cycles, pcycles, instructions, energy = (
        int(row[k] or 0) for k in ("cycles", "pcycles", "instructions", "energy_nj"))
    pt = float(row["ptime_seconds"] or 0)
    if min(cycles, pcycles, instructions, energy) < 0 or not 0 <= pt <= cpu or pcycles > cycles:
        raise ValueError("Inconsistent CPU counters")
    if energy:
        result["process_W"] = energy / 1e9 / wall
    if cycles and instructions:
        result["instructions_per_cycle"] = instructions / cycles
    if pt and pcycles:
        result["P_time_percent"] = 100 * pt / cpu
        if pt >= 0.05:
            result["P_Mcycles_per_cpu_s"] = pcycles / pt / 1e6
        if cpu - pt >= 0.05 and cycles > pcycles:
            result["E_Mcycles_per_cpu_s"] = (cycles - pcycles) / (cpu - pt) / 1e6
    return result


def summarize(raw):
    rows = list(csv.DictReader(io.StringIO(raw)))
    if [int(r["workers"]) for r in rows] != ORDER:
        raise ValueError("Incomplete workload or unexpected order")
    if any(r["checksum"] != "13967bbad1879e1e" for r in rows):
        raise ValueError("Workload checksum mismatch")
    groups = {}
    for n in sorted(set(ORDER)):
        runs = [metrics(r) for r in rows if int(r["workers"]) == n]
        common = set.intersection(*(set(x) for x in runs))
        groups[n] = {k: round(median(x[k] for x in runs), 6) for k in sorted(common)}
    return {"medians": groups, "fastest_workers": min(groups, key=lambda n: groups[n]["seconds"]),
            "thermal_peak": max(int(r[k]) for r in rows for k in ("thermal_start", "thermal_end"))}


def capture():
    if run("sysctl", "-n", "hw.model").strip() != "MacBookAir10,1":
        raise ValueError("Expected MacBookAir10,1")
    captures = ROOT / "local-captures"
    captures.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(dir=captures, prefix="workload."))
    binary = out / "sample"
    run("clang", "-O2", "-Wall", "-Wextra", "-Werror", "-fobjc-arc",
        "-framework", "Foundation", "power-scale.m", "-o", binary)
    report = json.loads(run("rea", "inspect-macho", binary, "--detail", "summary",
                            "--evidence_output", out / "rea.json", "--json"))["summary"]
    ident = report["subject"]["identity"]
    if (ident["format"] != "mach-o" or ident["architecture"] != "arm64"
            or str(report["normalized_result"]["summary"]["file_type"]) != "2"
            or ident["sha256"] != hashlib.sha256(binary.read_bytes()).hexdigest()):
        raise ValueError("Expected a verified native ARM64 executable")
    source = run("pmset", "-g", "batt").splitlines()[0]
    raw = run(binary)
    (out / "passes.csv").write_text(raw)
    if source != run("pmset", "-g", "batt").splitlines()[0]:
        raise ValueError("Power source changed during capture")
    result = dict(summarize(raw), source=source, sha256=ident["sha256"],
                  evidence_id=report["evidence_id"])
    (out / "report.json").write_text(json.dumps(result, indent=2) + "\n")
    print(out, file=sys.stderr)
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--replay", type=Path, help="Summarize previously captured passes")
    args = parser.parse_args()
    try:
        print(json.dumps(summarize(args.replay.read_text()) if args.replay else capture(), indent=2))
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(f"Workload check stopped: {exc}")
