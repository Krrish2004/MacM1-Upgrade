"""Correlate the M1 GPU driver with a bounded live IOAccelerator sample."""
import argparse
import json
import plistlib
import statistics
import subprocess
import sys
import time

BUNDLE = "com.apple.AGXG13G"
KEYS = ["Device Utilization %", "Renderer Utilization %", "Tiler Utilization %",
        "In use system memory", "recoveryCount"]


def observation(plist, nodes):
    if plist["CFBundleIdentifier"] != BUNDLE:
        raise ValueError("Unexpected GPU bundle")
    classes = {item["IOClass"] for item in plist["IOKitPersonalities"].values()
               if item.get("IOClass", "").startswith("AGXAccelerator")}
    matches = [x for x in nodes if x.get("CFBundleIdentifier") == BUNDLE
               and x.get("IOClass") in classes]
    if len(matches) != 1:
        raise ValueError("Expected one matching M1 GPU service")
    stats = matches[0].get("PerformanceStatistics", {})
    values = {}
    for key in KEYS:
        v = stats.get(key)
        if v is not None and (type(v) is not int or v < 0 or (key.endswith("%") and v > 100)):
            raise ValueError(f"Invalid GPU counter {key}")
        values[key] = v
    return matches[0]["IOClass"], values


def collect(count):
    result = json.loads(subprocess.check_output([
        "rea", "inspect-plist", "/System/Library/Extensions/AGXG13G.kext", "--json"
    ], timeout=20))
    plist = result["normalized_result"]["value"]
    samples = []
    start = time.monotonic()
    for index in range(count):
        if index:
            time.sleep(0.5)
        nodes = plistlib.loads(subprocess.check_output(
            ["/usr/sbin/ioreg", "-ar", "-c", "IOAccelerator", "-d", "1"], timeout=5))
        service, values = observation(plist, nodes)
        if index and service != previous:
            raise ValueError("GPU service class changed")
        previous = service
        samples.append(values)
    metrics = {}
    for key in KEYS:
        seen = [row[key] for row in samples if row[key] is not None]
        metrics[key] = (dict(readings=len(seen), minimum=min(seen),
                             median=statistics.median(seen), maximum=max(seen))
                        if seen else None)
    return dict(bundle=BUNDLE, version=plist["CFBundleVersion"], service=service,
                evidence_id=result["evidence_id"], samples=count,
                elapsed_s=round(time.monotonic()-start, 3), metrics=metrics)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--samples", type=int, choices=range(1, 61), default=10,
                        metavar="1..60")
    try:
        print(json.dumps(collect(parser.parse_args().samples), indent=2))
    except (KeyError, ValueError, OSError, subprocess.SubprocessError, plistlib.InvalidFileException) as exc:
        sys.exit(f"GPU observation failed: {exc}")
