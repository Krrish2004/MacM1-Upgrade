"""Compare REA provider declarations with live IORegistry service presence."""

import argparse
import json
import re
import subprocess
import sys
from operator import itemgetter

if __package__:
    from . import rea_providers
else:
    import rea_providers


SERVICES = ("AppleCLPC", "AppleT8103PMGR")
IOCLASS_PROPERTY = re.compile(r'[ \t|]*"IOClass"[ \t]*=[ \t]*"([^"\r\n]*)"[ \t]*')
TIMEOUT_SECONDS = 5


def has_ioclass(output, service):
    """Match a complete IOClass property line with the exact quoted value."""
    for line in output.splitlines():
        match = IOCLASS_PROPERTY.fullmatch(line)
        if match and match.group(1) == service:
            return True
    return False


def correlate(summaries):
    """Select the declarations for the expected services from REA summaries."""
    declarations = [
        {
            "id": summary["id"],
            "name": match["name"],
            "service": match["service"],
            "provider": match["provider"],
        }
        for summary in summaries
        for match in summary["matches"]
        if match["service"] in SERVICES
    ]
    if {entry["service"] for entry in declarations} != set(SERVICES):
        raise ValueError("Missing a declaration for an expected service.")
    return sorted(declarations, key=itemgetter("service", "name", "provider", "id"))


def _presence(service):
    try:
        result = subprocess.run(
            ["ioreg", "-r", "-c", service, "-d", "1", "-w0"],
            capture_output=True,
            encoding="utf-8",
            timeout=TIMEOUT_SECONDS,
        )
    except (OSError, subprocess.SubprocessError, UnicodeError):
        return "unknown"
    if result.returncode != 0:
        return "unknown"
    return "present" if has_ioclass(result.stdout, service) else "absent"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.parse_args(argv)
    try:
        summaries = [
            rea_providers._inspect(identifier)
            for identifier in rea_providers._reference_order()
        ]
    except (OSError, RuntimeError, ValueError):
        print("Unable to inspect REA provider metadata.", file=sys.stderr)
        return 1
    try:
        declarations = correlate(summaries)
    except ValueError:
        print("Missing a declaration for an expected service.", file=sys.stderr)
        return 1

    presence = {service: _presence(service) for service in SERVICES}
    for entry in declarations:
        entry["presence"] = presence[entry["service"]]
    print(json.dumps(declarations, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
