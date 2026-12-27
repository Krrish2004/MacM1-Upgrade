"""Summarize REA plist evidence for the M1 power-management drivers."""

import argparse
import json
import subprocess
import sys
from pathlib import Path


BUNDLES = {
    f"com.apple.driver.{name}": f"/System/Library/Extensions/{name}.kext"
    for name in ("ApplePMGR", "AppleT8103PMGR", "AppleT8103CLPCv3")
}
TIMEOUT_SECONDS = 15


def _dictionary(value, field):
    if not isinstance(value, dict):
        raise ValueError(f"{field} must be an object")
    return value


def _nonempty_string(value, field):
    if not isinstance(value, str) or not value.strip():
        raise ValueError(f"{field} must be a nonempty string")
    return value


def _t8103_matches(personalities):
    matches = []
    for label, personality in personalities.items():
        field = f"IOKitPersonalities[{label!r}]"
        _dictionary(personality, field)
        names = personality.get("IONameMatch", [])
        if isinstance(names, str):
            names = [names]
        if not isinstance(names, list):
            raise ValueError(f"{field}.IONameMatch must be a string or an array of strings")

        t8103_names = []
        for name in names:
            _nonempty_string(name, f"{field}.IONameMatch entry")
            if "t8103" in name.lower().split(","):
                t8103_names.append(name)
        if t8103_names:
            service = _nonempty_string(personality.get("IOClass"), f"{field}.IOClass")
            provider = _nonempty_string(
                personality.get("IOProviderClass"), f"{field}.IOProviderClass"
            )
            matches.extend(
                {"name": name, "service": service, "provider": provider}
                for name in t8103_names
            )
    return matches


def summarize(record, expected_id):
    """Return one driver dependency entry from a decoded REA response."""
    _dictionary(record, "REA response")
    evidence_id = _nonempty_string(record.get("evidence_id"), "evidence_id")
    normalized = _dictionary(record.get("normalized_result"), "normalized_result")
    plist = _dictionary(normalized.get("value"), "normalized_result.value")
    identifier = _nonempty_string(plist.get("CFBundleIdentifier"), "CFBundleIdentifier")
    if identifier != expected_id:
        raise ValueError(f"CFBundleIdentifier does not match {expected_id}")

    package = _nonempty_string(plist.get("CFBundlePackageType"), "CFBundlePackageType")
    libraries = _dictionary(plist.get("OSBundleLibraries"), "OSBundleLibraries")
    for dependency in libraries:
        _nonempty_string(dependency, "OSBundleLibraries key")
    personalities = _dictionary(plist.get("IOKitPersonalities"), "IOKitPersonalities")

    summary = {
        "id": evidence_id,
        "identifier": identifier,
        "package": package,
        "dependencies": sorted(libraries),
        "matches": _t8103_matches(personalities),
    }
    if "OSBundleRequired" in plist:
        summary["required"] = _nonempty_string(plist["OSBundleRequired"], "OSBundleRequired")
    return summary


def _reference_order():
    reference = Path(__file__).resolve().parents[1] / "evidence/cpu/driver-dependencies.json"
    try:
        entries = json.loads(reference.read_text(encoding="utf-8"))
    except OSError as exc:
        raise ValueError(f"cannot read {reference}: {exc.strerror}") from exc
    except (ValueError, RecursionError) as exc:
        raise ValueError(f"{reference}: invalid JSON") from exc

    if not isinstance(entries, list) or len(entries) != len(BUNDLES):
        raise ValueError(f"{reference}: expected exactly {len(BUNDLES)} driver entries")
    identifiers = []
    for entry in entries:
        identifier = entry.get("identifier") if isinstance(entry, dict) else None
        if (
            not isinstance(identifier, str)
            or identifier not in BUNDLES
            or identifier in identifiers
        ):
            raise ValueError(f"{reference}: unexpected, missing or duplicate driver identifier")
        identifiers.append(identifier)
    return identifiers


def _inspect(expected_id):
    bundle = BUNDLES[expected_id]
    try:
        result = subprocess.run(
            ["rea", "inspect-plist", bundle, "--json"],
            capture_output=True,
            timeout=TIMEOUT_SECONDS,
        )
    except FileNotFoundError as exc:
        raise ValueError("rea executable not found on PATH") from exc
    except subprocess.TimeoutExpired as exc:
        raise ValueError(f"{bundle}: rea timed out after {TIMEOUT_SECONDS} seconds") from exc
    except OSError as exc:
        raise ValueError(f"{bundle}: cannot run rea: {exc.strerror}") from exc
    if result.returncode != 0:
        raise ValueError(f"{bundle}: rea exited with status {result.returncode}")
    try:
        record = json.loads(result.stdout)
    except (ValueError, RecursionError) as exc:
        raise ValueError(f"{bundle}: rea returned invalid JSON") from exc
    try:
        return summarize(record, expected_id)
    except ValueError as exc:
        raise ValueError(f"{bundle}: {exc}") from exc


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.parse_args(argv)
    try:
        summaries = [_inspect(identifier) for identifier in _reference_order()]
    except ValueError as exc:
        print(f"{parser.prog}: {exc}", file=sys.stderr)
        return 1
    print(json.dumps(summaries, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
