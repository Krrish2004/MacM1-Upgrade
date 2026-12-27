"""Offline checks for the repository's local Markdown links and published medians."""
import csv
import re
import subprocess
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT / "docs"
RESULTS = (DOCS / "RESULTS.md").read_text()
HOME = (ROOT / "README.md").read_text()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def rows(path):
    with (ROOT / "evidence" / path).open(newline="") as handle:
        return list(csv.DictReader(handle))


def installer():
    """Exercise both documented one-liners with no network or preference writes."""
    guide = (DOCS / "LOCAL-BUILD.md").read_text()
    match = re.search(r"^\(rev=([0-9a-f]{40});", HOME, re.M)
    require(match, "Missing installer revision")
    rev = match.group(1)
    require(f"/blob/{rev}/install.sh" in HOME, "Review link uses a different revision")
    url = "https://raw.githubusercontent.com/Krrish2004/MacM1-Upgrade/$rev/install.sh"
    fetch = f'/usr/bin/curl -qfsSL "{url}"'
    for page, suffix, mode in [(HOME, "", ""), (guide, " install.sh --plan", "--plan")]:
        command = (f'(rev={rev}; script=$({fetch}) && '
                   f'M1AIR_REV="$rev" /bin/bash -c "$script"{suffix})')
        require(command in page.split("```sh\n", 1)[1].split("\n```", 1)[0].splitlines(),
                "Installer example differs from the tested command")
        # A failed transfer may already have returned valid shell code.
        for status in (0, 18):
            fake = f"""echo 'echo "$M1AIR_REV:$*"'; exit {status}"""
            test = command.replace(fetch, fake)
            result = subprocess.run(["/bin/bash", "-c", test], capture_output=True,
                                    text=True, env={"PATH": "/usr/bin:/bin"})
            require(result.returncode == status, "Download failure was masked")
            require(result.stdout == ("" if status else f"{rev}:{mode}\n"),
                    "Installer ran after a partial download or received incorrect arguments")
    print(f"Checked installer, preview and interrupted download at {rev[:7]}")


def links():
    count = 0
    for page in [ROOT / "README.md", *DOCS.rglob("*.md")]:
        for md, html in re.findall(r'\]\(([^)]+)\)|src="([^"]+)"', page.read_text()):
            link = md or html
            if "://" in link:
                continue
            name, _, anchor = link.partition("#")
            target = page.parent / name if name else page
            require(target.exists(), f"{page.name}: missing {link}")
            if anchor:
                headings = re.findall(r"^#+ (.+)", target.read_text(), re.M)
                slugs = {re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-")
                         for h in headings}
                require(anchor in slugs, f"{page.name}: missing {link}")
            count += 1
    print(f"Checked {count} local documentation links")


def build():
    data = rows("hardware/build-trials.csv")
    require(len(data) == 12, "Expected six build pairs")
    for pair in range(1, 7):
        order = [(int(r["position"]), int(r["jobs"])) for r in data
                 if int(r["pair"]) == pair]
        expected = [(1, 1), (2, 4)] if pair % 2 else [(1, 4), (2, 1)]
        require(order == expected, f"Unexpected order in pair {pair}")
    times = []
    for jobs in (1, 4):
        samples = [1000 * float(r["seconds"]) for r in data if int(r["jobs"]) == jobs]
        require(min(samples) > 0, "Invalid timing")
        t = median(samples)
        times.append(t)
        line = f"| {jobs} | 6 | {t:.0f} ms | {min(samples):.0f}–{max(samples):.0f} ms |"
        require(line in RESULTS and f"{t:.0f} ms" in HOME, line)
    a, b = times
    claim = f"{a-b:.0f} ms ({100*(1-b/a):.1f}%)"
    require(claim in RESULTS and claim in HOME, claim)


def archived():
    data = rows("hardware/passes.csv")
    model = (DOCS / "figures/workers.sculta").read_text()
    for jobs in (1, 4, 8):
        samples = [float(r["seconds"]) for r in data if int(r["workers"]) == jobs]
        require(len(samples) == 3, "Missing CPU passes")
        t = median(samples)
        if jobs == 1:
            base = t
        line = f"| {jobs} | {t:.3f} s | {base/t:.2f}× |"
        require(line in RESULTS and f"elapsed({t:.6f}," in model, line)
    data = rows("optimization/intervals.csv")
    model = (DOCS / "figures/air.sculta").read_text()
    sizes = []
    for phase in ("before", "transition", "after"):
        batch = [r for r in data if r["phase"] == phase]
        size = median(float(r["compressor_M"]) for r in batch if r["compressor_M"])
        sizes.append(size)
        require(f"{size:.0f} M" in RESULTS, phase)
        if phase != "transition":
            require(f"bar({size:.0f}," in model, phase)
    require(f"{100*(1-sizes[-1]/sizes[0]):.1f}%" in RESULTS, "Compressor change")
    for r in rows("power-review/summary.csv"):
        a, b = float(r["ac_median_ms"]), float(r["battery_median_ms"])
        line = f"| {a:.2f} ms | {b:.2f} ms | {100*(b/a-1):.2f}% |"
        require(line in RESULTS, line)


if __name__ == "__main__":
    links()
    installer()
    build()
    archived()
    print("Build, CPU, compressor and power comparisons match archived data")
