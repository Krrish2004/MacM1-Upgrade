# ALL MAC OS MACHINES

A local command-line guide for testing reversible changes on an  MacBook AND MACHINES RUNNING MAC OS . Preview the settings, measure a workload and keep a record of what to restore.

[Build and recover](docs/LOCAL-BUILD.md) · [Performance results](docs/RESULTS.md) · [All documentation](docs/README.md)

**0.1.1 · Local build only**

## Mac compatibility

The maintainer reports success on **every Mac they tested**. The full list of models, macOS builds and commands tested is still undocumented.

**The published one-command installer requires an M1 MacBook Air (`MacBookAir10,1`) running macOS build `26C91`** in a native arm64 Terminal. The [installer](install.sh) stops on other configurations. The [app](src/profile.rs) also restricts apply and undo to that model and build.

Check your model with `sysctl -n hw.model` and your macOS build with `sw_vers -buildVersion` before installing.

The local image is ad-hoc signed. There is no notarized release.

## Install and apply in one command

Run in a local Terminal on the supported Mac with Apple Command Line Tools installed. One command downloads the [installer](https://github.com/Krrish2004/MacM1-Upgrade/blob/eff6a60603b721b5faf2375a1cdd2b1cb9608615/install.sh) and builds the same pinned revision.

```sh
(rev=eff6a60603b721b5faf2375a1cdd2b1cb9608615; script=$(/usr/bin/curl -qfsSL "https://raw.githubusercontent.com/Krrish2004/MacM1-Upgrade/$rev/install.sh") && M1AIR_REV="$rev" /bin/bash -c "$script")
```

The installer clones the public repo, prepares Rust if needed, builds and tests the app, checks both probes and runs `apply -y`. No GitHub login or sudo required.

**What changes automatically?** If both Dock preferences are absent, the tool disables launch animation, selects scale minimization and restarts the Dock. It takes two 15-second measurements. Seven other steps remain manual. Check for older Dock profiles in other checkouts first.

[Preview, check status or undo](docs/LOCAL-BUILD.md#one-command-installer) · [Build manually](#start-from-a-clone)

## Measured improvements

![On one 8 GB M1 Air, synthetic CPU time fell from 2.307 s with one worker to 0.410 s with eight. A four-file compile fell from 625 ms to 246 ms with four jobs. Median compressed memory fell from 3015 M to 2503 M after cleanup.](docs/figures/readme.png)

| Metric | Improvement |
| --- | ---: |
| [Four-file parallel compilation](docs/RESULTS.md#how-much-time-did-a-parallel-build-save) · 1 → 4 Make jobs | **60.7% less time** |
| [Compressed memory](docs/RESULTS.md#did-the-cleanup-relieve-memory-pressure) · before → after cleanup | **17% reduction** |
| [Synthetic CPU workload](docs/RESULTS.md#does-parallel-work-finish-sooner) · 1 → 8 workers | **5.62× throughput** |

These three comparisons came from separate tests on one 8 GB M1 Air. They don’t predict how much faster your apps will run after `apply -y`.

## What difference can I expect?

**App speedup is unknown.** You may notice less animation when launching or minimizing windows. If your Mac already has ample memory and little background activity, you may see no measurable change.

On one 8 GB Air, median compressed memory fell from **3015 M to 2503 M** after several changes, including stopping idle OrbStack and closing two diagnostic apps. No one timed an app task during those samples.

The separate [CPU and power tests](docs/RESULTS.md) show how the same machine handled different worker counts and power sources. The guide leaves clocks, voltage, drivers and battery warnings unchanged.

### A measured build improvement

Compiling four source files with four Make jobs took **246 ms** at the median, down from **625 ms** with one job. That saved **379 ms (60.7%)** on this task. Parallel builds use a [separate command](docs/RESULTS.md#how-much-time-did-a-parallel-build-save). Running `apply -y` leaves job counts alone.

## Start from a clone

Build on Apple silicon with Apple Command Line Tools, the macOS SDK and Rust 1.88.0 with Cargo and rustfmt. The first build needs network access for crates. Run from the repository root.

```sh
./packaging/build.zsh
./dist/current/M1Air/m1-air doctor
./dist/current/M1Air/m1-air plan
```

The last two commands only inspect your Mac. In the doctor output, check that `supported_candidate`, `check_probe` and `scale_probe` are all true. A successful exit alone does not confirm eligibility. Review the plan before choosing a command below. Use a local foreground Terminal as the logged-in desktop user.

| Goal | Command after building |
| --- | --- |
| Walk through each choice | `./dist/current/M1Air/m1-air apply` |
| Accept eligible automatic steps without prompts | `./dist/current/M1Air/m1-air apply -y` |
| See recorded changes | `./dist/current/M1Air/m1-air status` |
| Review and reverse changes | `./dist/current/M1Air/m1-air undo` |

**Two automatic settings.** When both Dock preferences are absent, the tool disables launch animation and selects the scale minimize effect. The `-y` option also accepts a Dock restart and two 15-second captures. Check for an older Dock profile in other checkouts first.

**Seven manual steps.** Four accessibility settings, idle OrbStack and two diagnostic windows remain a checklist with `-y`. No app closes automatically. Record your original settings if you change them yourself.

**Recovery.** Undo restores only Dock values the tool owns and that still match. It guides you through recorded manual changes. Keep the [private journal](docs/LOCAL-BUILD.md#run-the-profile). For the older shell script, use its [separate rollback procedure](POWER.md#reversible-dock-changes).

## Investigate a slowdown

[Capture the slow action](docs/CAPTURE.md) while it happens. Note the time, open apps and power source. Then [repeat the same task](docs/RESULTS.md#measure-your-own-workload) with one change at a time. Keep raw recordings private.
