"""Report allowlisted M1 battery measurements and REA driver identity."""
import json
import plistlib
import re
import subprocess
import sys

BUNDLE = "com.apple.driver.AppleSmartBatteryManager"
HEALTH = {"Normal", "Check Battery", "Service Recommended", "Replace Soon",
          "Replace Now", "Service Battery", "Good", "Fair", "Poor"}
CYCLES = "sppower_battery_cycle_count"
CONDITION = "sppower_battery_health"
MAXIMUM = "sppower_battery_health_maximum_capacity"


def optional(value):
    if isinstance(value, str) and value.strip().lower() in {
            "", "-", "--", "unknown", "n/a", "not available", "sppower_battery_health_unknown"}:
        return None
    return value


def number(value, percent=False):
    value = optional(value)
    if value is None:
        return None
    if isinstance(value, str) and re.fullmatch(r"[0-9]{1,6}%?" if percent else r"[0-9]{1,6}", value):
        value = int(value.rstrip("%"))
    if type(value) is not int or not 0 <= value <= (100 if percent else 999999):
        raise ValueError("Invalid battery measurement")
    return value


def section(record, key):
    value = record.get(key)
    if value is None:
        return {}
    if not isinstance(value, dict):
        raise ValueError("Malformed battery section")
    return value


def summarize(rea, registry, profiler):
    bundle = rea["normalized_result"]["value"]
    if bundle["CFBundleIdentifier"] != BUNDLE:
        raise ValueError("Unexpected battery driver")
    version = bundle["CFBundleVersion"]
    if not re.fullmatch(r"[0-9]+(?:\.[0-9]+){0,4}", version) or not re.fullmatch(
            r"ev_[0-9a-f]{64}", rea["evidence_id"]):
        raise ValueError("Invalid REA metadata")
    if not isinstance(registry, list) or len(registry) != 1:
        raise ValueError("Expected one battery")
    battery = registry[0]
    details = section(battery, "BatteryData")
    raw = number(details.get("AppleRawMaxCapacity"))
    design = number(details.get("DesignCapacity"))
    connected = optional(battery.get("ExternalConnected"))
    if connected is not None and type(connected) is not bool:
        raise ValueError("Invalid AC state")
    entries = profiler["SPPowerDataType"]
    if not isinstance(entries, list):
        raise ValueError("Invalid profiler response")
    key = "sppower_battery_health_info"
    rows = [section(row, key) for row in entries if key in row]
    if len(rows) > 1:
        raise ValueError("Ambiguous battery health")
    info = rows[0] if rows else {}
    health = optional(info.get(CONDITION))
    if health is not None and health not in HEALTH:
        raise ValueError("Unrecognized health label")
    return {"evidence_id": rea["evidence_id"], "CFBundleVersion": version,
            "AppleRawMaxCapacity": raw, "DesignCapacity": design,
            "capacity_percent": round(100 * raw / design, 2) if design and raw is not None else None,
            "ExternalConnected": connected, "adapter_rating_W": number(section(battery, "AdapterDetails").get("Watts")),
            "cycles": number(info.get(CYCLES)), "condition": health,
            "reported_max_percent": number(info.get(MAXIMUM), percent=True)}


def read(*args):
    return subprocess.check_output(args, stderr=subprocess.DEVNULL, timeout=30)


if __name__ == "__main__":
    try:
        summary = summarize(
            json.loads(read("rea", "inspect-plist", "/System/Library/Extensions/AppleSmartBatteryManager.kext", "--json")),
            plistlib.loads(read("/usr/sbin/ioreg", "-ar", "-c", "AppleSmartBattery", "-d", "1")),
            json.loads(read("/usr/sbin/system_profiler", "SPPowerDataType", "-json")))
    except (OSError, subprocess.SubprocessError, ValueError, AttributeError, TypeError,
            KeyError, plistlib.InvalidFileException):
        sys.exit("Battery report unavailable. Check driver identity, command output schema and health label.")
    print(json.dumps(summary, indent=2))
