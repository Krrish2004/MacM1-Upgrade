"""Compare one and four make jobs using the same four repository sources."""
import csv
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
OBJECTS = ("power-check.o", "power-scale.o", "m1policy.o", "test.o")


def source():
    return subprocess.check_output(
        ["/usr/bin/pmset", "-g", "batt"], text=True
    ).splitlines()[0]


def main():
    env = os.environ.copy()
    for key in ("MAKEFLAGS", "MFLAGS", "MAKEFILES", "GNUMAKEFLAGS"):
        env.pop(key, None)
    power = source()
    rows = []
    reference = None
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        (base / "source").symlink_to(ROOT, target_is_directory=True)
        for pair in range(7):
            for position, jobs in enumerate((1, 4) if pair % 2 else (4, 1), 1):
                work = base / f"build-{jobs}-{pair}"
                work.mkdir()
                cmd = [str(ROOT / "m1-power"), "run", str(jobs), "--",
                       "/usr/bin/make", "-s", "-f", "../source/tools/build-trials.mk"]
                start = time.perf_counter()
                subprocess.run(cmd, cwd=work, env=env, check=True, stdout=subprocess.DEVNULL)
                seconds = time.perf_counter() - start
                hashes = [hashlib.sha256((work / name).read_bytes()).digest()
                          for name in OBJECTS]
                if reference is None:
                    reference = hashes
                if hashes != reference or source() != power:
                    raise SystemExit("Build output or power source changed. Discarding run.")
                if pair:
                    rows.append((pair, position, jobs, f"{seconds:.6f}"))
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(("pair", "position", "jobs", "seconds"))
    writer.writerows(rows)


if __name__ == "__main__":
    main()
