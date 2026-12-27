"""Run the read-only live checks from the repository root."""
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent


def run(*args):
    result = subprocess.run(args, cwd=ROOT, check=True, capture_output=True, timeout=65)
    return json.loads(result.stdout)


def metadata(rows):
    return [{k: v for k, v in row.items() if k != "id"} for row in rows]


catalog = run("node", "tools/ia-mcp.mjs", "list")
required = {"get_project_evidence", "attach_project_evidence", "guided_workflows"}
if required.difference(catalog["tools"]):
    sys.exit("Missing required IA tools")
for guide in ("research_module", "verify_delivery"):
    rendered = run("node", "tools/ia-mcp.mjs", "guide", guide)
    if rendered["workflow_id"] != guide or not rendered["rendered_prompt"]:
        sys.exit(f"Could not render {guide}")
print(f'IA reported {catalog["count"]} tools and {len(catalog["workflows"])} workflows')
expected = json.loads((ROOT / "evidence/cpu/driver-dependencies.json").read_text())
actual = run(sys.executable, "tools/rea_providers.py")
if metadata(actual) != metadata(expected):
    sys.exit("Provider metadata changed. Review python3 tools/rea_providers.py output.")
print("All three driver metadata records match the reference")
