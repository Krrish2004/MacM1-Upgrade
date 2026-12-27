#!/usr/bin/env python3
"""List power-related DriverKit SDK declarations and export names, read-only."""
import argparse
import json
from pathlib import Path
import re
import subprocess

TERMS = re.compile(r"power|clock|freq|watt|volt|busstall|performance|pmgr|clpc|dvfs", re.I)


def inspect_sdk(sdk):
    relative = Path("System/Library/Frameworks/DriverKit.framework")
    nested = sdk / "System/DriverKit" / relative
    framework = nested if nested.is_dir() else sdk / relative
    declarations = (framework / "Headers/IOService.iig").read_text()
    stub = (framework / "DriverKit.tbd").read_text()
    symbols = sorted({name for name in re.findall(r"\b_+[\w$]+", stub) if TERMS.search(name)})
    states = dict(re.findall(r"\b(kIOServicePowerCapability\w+)\s*=\s*(0x[\da-fA-F]+)", declarations))
    if not states or not symbols:
        raise ValueError("Unrecognized DriverKit SDK layout. Inspect the SDK manually.")
    return {"sdk": sdk.resolve().name, "device_states": states, "matching_exports": symbols}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sdk", type=Path, help="DriverKit or macOS SDK root (defaults to xcrun selection)")
    args = parser.parse_args()
    sdk = args.sdk or Path(subprocess.check_output(["xcrun", "--show-sdk-path"], text=True).strip())
    try:
        print(json.dumps(inspect_sdk(sdk), indent=2))
    except (OSError, ValueError) as exc:
        parser.error(str(exc))
