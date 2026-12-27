#!/usr/bin/env python3
"""Read the M1 Air's advertised CPU states. No writes to power policy."""
import argparse
import plistlib
import re
import struct
import subprocess
import sys


def read(*args):
    return subprocess.check_output(args)


def cpu_tables(pmgr):
    # Observed T8103 layout only. Reject unfamiliar records instead of guessing.
    domains = list(struct.iter_unpack("<B11x16s", pmgr["perf-domains"]))
    for number, label in [(1, b"ECPU"), (5, b"PCPU")]:
        if sum(i == number and name.rstrip(b"\0") == label for i, name in domains) != 1:
            raise ValueError("Unexpected T8103 domain mapping")
        records = pmgr[f"voltage-states{number}-sram"]
        hz = [freq for freq, _ in struct.iter_unpack("<II", records)]
        if not hz or hz[0] <= 0 or hz != sorted(set(hz)):
            raise ValueError("Unexpected frequency table")
        yield label.decode(), [f / 1_000_000 for f in hz]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--live", action="store_true",
                        help="Also sample five seconds via powermetrics as administrator")
    args = parser.parse_args()
    if sys.platform != "darwin" or read("/usr/sbin/sysctl", "-n", "hw.model").strip() != b"MacBookAir10,1":
        parser.error("Only the M1 MacBook Air layout has been verified")
    nodes = plistlib.loads(read("/usr/sbin/ioreg", "-a", "-p", "IODeviceTree",
                                "-r", "-n", "pmgr", "-d", "1"))
    if len(nodes) != 1:
        parser.error("Expected one power manager")
    print("Device-tree frequency entries in MHz (not live clocks)")
    for label, values in cpu_tables(nodes[0]):
        print(label, " ".join(f"{v:g}" for v in values))
    for line in read("/usr/bin/pmset", "-g", "custom").decode().splitlines():
        if re.search(r"Power:|powermode", line, re.I):
            print(line.strip())
    print(read("/usr/bin/pmset", "-g", "therm").decode().strip())
    if args.live:
        output = read("/usr/bin/sudo", "/usr/bin/powermetrics", "--samplers", "cpu_power",
                      "-i", "1000", "-n", "5").decode()
        lines = [line for line in output.splitlines()
                 if "frequency" in line.lower() and "MHz" in line]
        if not lines:
            parser.error("No MHz measurements in powermetrics output")
        print("\n".join(lines))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, struct.error, subprocess.CalledProcessError) as error:
        sys.exit(f"CPU state check failed: {error}")
