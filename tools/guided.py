"""Run guided M1 hardware diagnostics or virtual reset tests."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def run(*command, payload=None):
    return subprocess.run(command, cwd=ROOT, timeout=90, check=True, text=True,
                          input=payload, stdout=subprocess.PIPE).stdout


def services():
    print("1. Check the installed platform SDK.")
    if "DEVELOPER_DIR" not in os.environ and run("xcode-select", "-p").strip() == "/Library/Developer/CommandLineTools":
        os.environ["DEVELOPER_DIR"] = "/Applications/Xcode.app/Contents/Developer"
    sdk = run("xcrun", "--sdk", "driverkit", "--show-sdk-path").strip()
    report = json.loads(run(sys.executable, "driverkit-audit.py", "--sdk", sdk))
    print(Path(sdk).name, *report["device_states"])
    print("2. Compare REA declarations with IORegistry service classes.")
    rows = json.loads(run(sys.executable, "-B", "tools/rea_live.py"))
    for row in rows:
        print(row["service"], row["presence"], "declared provider", row["provider"])
    if any(row["presence"] != "present" for row in rows):
        sys.exit("Service presence incomplete. Check IORegistry availability and OS version.")
    print("3. Review the local signing count. Service presence alone grants no control.")
    status = run("security", "find-identity", "-v", "-p", "codesigning")
    import re
    count = re.search(r"(?m)^\s*(\d+) valid identities found\s*$", status)
    print("Valid signing identities", count.group(1) if count else "unknown")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("workflow", choices=["services", "rom", "battery", "gpu", "workload"])
    args = parser.parse_args()
    guide = "research_module" if args.workflow in ("services", "gpu", "battery") else "verify_delivery"
    prompt = json.loads(run("node", "tools/ia-mcp.mjs", "guide", guide))
    print("IA guidance", prompt["rendered_prompt"].splitlines()[0], flush=True)
    if args.workflow == "services":
        services()
    elif args.workflow != "rom":
        prompts = {
            "battery": ("Compare driver metadata, reported health and capacity.",
                        "The adapter rating does not measure CPU power."),
            "gpu": ("Sample IOAccelerator for about five seconds. Reproduce the slowdown now.",
                    "Review utilization during this window. Missing readings remain unknown."),
            "workload": ("Run nine equal-work passes. Keep the power source steady.",
                         "Compare elapsed times within this run. Cycle rates are task averages."),
        }
        before, after = prompts[args.workflow]
        print(before, flush=True)
        print(run(sys.executable, f"tools/rea_{args.workflow}.py"))
        print(after)
    else:
        print("Build reset code, verify the object with REA and run eight emulated boots.", flush=True)
        print(run(sys.executable, "firmware/verify.py"))
        print("Compare rom_sha256 with evidence/virtual-rom/results.json. The board is virtual.")
    if (ROOT / ".ia/project-records.json").exists():
        coverage = json.loads(run("node", "tools/ia-mcp.mjs", "call",
                                  "evaluate_requirement_coverage",
                                  payload=json.dumps({"workspace": str(ROOT)})))
        for req in coverage["requirements"]:
            print(req["status"], req["obligation"])


if __name__ == "__main__":
    main()
