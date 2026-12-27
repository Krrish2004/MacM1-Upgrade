"""Rebuild the December 2026 comparison from the five archived probe runs."""
import csv
import re
import sys
from decimal import Decimal
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parent / "evidence" / "power-review"
RUNS = [
    ("ac", "AC", False),
    ("ac-profile", "AC", True),
    ("battery", "Battery", True),
    ("battery-repeat", "Battery", True),
    ("ac-reconnected", "AC", True),
]


def read_run(name, source):
    lines = (ROOT / f"{name}.txt").read_text().splitlines()
    labels = [line for line in lines if line.startswith("Now drawing")]
    if labels != [f"Now drawing from '{source} Power'"] * 2:
        raise ValueError(f"{name}: check power source at start and finish")
    passes = [line for line in lines if line.startswith("pass=")]
    if len(passes) != 9:
        raise ValueError(f"{name}: expected nine passes")
    times = {1: [], 8: []}
    for index, line in enumerate(passes, 1):
        jobs = 1 if index <= 3 else 8
        match = re.fullmatch(
            rf"pass={index} jobs={jobs} seconds=(\d+\.\d+) thermal=0 lowPower=0 "
            r"activeCPUs=8 warning=unpublished CPUstatus=unpublished", line
        )
        if not match:
            raise ValueError(f"{name}: unexpected conditions on pass {index}")
        times[jobs].append(Decimal(match[1]) * 1000)
    return times


def main():
    runs = {name: read_run(name, source) for name, source, _ in RUNS}
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["jobs", "passes_per_source", "ac_median_ms",
                     "battery_median_ms", "battery_elapsed_increase_pct"])
    for jobs in (1, 8):
        pooled = {"AC": [], "Battery": []}
        for name, source, matched in RUNS:
            if matched:
                pooled[source].extend(runs[name][jobs])
        ac = median(pooled["AC"])
        battery = median(pooled["Battery"])
        delta = 100 * (battery - ac) / ac
        writer.writerow([jobs, len(pooled["AC"]), f"{ac:.2f}",
                         f"{battery:.2f}", f"{delta:.2f}"])


if __name__ == "__main__":
    main()
