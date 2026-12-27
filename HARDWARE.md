# M1 hardware diagnostics

Run from the repository root on MacBookAir10,1. The guided commands use [IA MCP and REA](tools/README.md), Python 3, and Apple command line tools. IA renders a guide, the local Python code runs the checks, then IA shows the existing project acceptance status when the local ledger is present. These are repository tools. They leave driver registration, boot settings and power policy unchanged.

| Command | When to run | How to interpret |
| --- | --- | --- |
| `python3 tools/guided.py battery` | On either power source | Compare macOS health, raw capacity fraction and charger rating. A full charge and diminished capacity can coexist. |
| `python3 tools/guided.py gpu` | While reproducing UI lag | Match the REA bundle to one IOAccelerator class and sample utilization. Longer capture available with `python3 tools/rea_gpu.py --samples 60`. |
| `python3 tools/guided.py workload` | With the same power source throughout | Compare one, four and eight workers on identical tasks. The script compiles the probe, checks its architecture, executable type and digest with REA, then runs nine passes. |
| `python3 tools/guided.py services` | After OS or toolchain changes | Check PMGR, CLPC, SDK declarations and local signing count. |

## Method

The workload reports deltas from proc_pid_rusage for its own process. [Apple's XNU Recount documentation](https://github.com/apple-oss-distributions/xnu/blob/main/doc/observability/recount.md) describes CPU accounting by core kind. P rates divide performance-core cycles by performance-core CPU seconds. E rates use the residual cycles and time on this two-cluster M1. Both are aggregate rates during execution. They cannot reveal voltage, instantaneous clocks, demand while idle, or a firmware limit. Values are omitted when counters are unavailable or cluster CPU time is below 50 ms in any of the three passes. Process watts use reported process energy divided by elapsed time. They exclude other processes and are estimates.

The probe checks thermal pressure at pass boundaries. Serious or critical readings invalidate the comparison. It also checks order and a fixed checksum. Power source is checked at both endpoints only. Raw local captures remain in local-captures. No raw IORegistry or System Profiler dump is saved.

Replay the saved CPU run with `python3 tools/rea_workload.py --replay evidence/hardware/passes.csv`. Run offline checks with `python3 -B tools/test_hardware.py`.

## Observations on 27 December 2026

The [recorded run](evidence/hardware/report.json) began and ended on AC. All [nine passes](evidence/hardware/passes.csv) had the same checksum and nominal thermal states at the boundaries. A separate [initial trial](evidence/hardware/trial.csv) and the [final guided run](evidence/hardware/final.csv) gave the same worker ranking. The final run used the same executable digest and took 2.265, 0.608 and 0.379 seconds respectively.

| Workers | Median wall time | Process power estimate | P-core share of CPU time | P-core million cycles per CPU second |
| --- | ---: | ---: | ---: | ---: |
| 1 | 2.307 s | 1.57 W | 99.7% | 3146 |
| 4 | 0.612 s | 5.83 W | 97.5% | 2988 |
| 8 | 0.410 s | 6.36 W | 55.0% | 2989 |

Eight workers completed this job 5.62 times as fast as one. The eight-worker E-core rate was about 2064 million cycles per CPU second. Scheduling more parallel work increased total throughput and estimated process power despite the lower P-core cycle rate. This comparison cannot establish a driver-imposed cap or predict the best worker count for memory-intensive builds. The existing `./m1-power run 8 COMMAND` can request parallelism from jobs that honor its environment variables.

The [GPU snapshot](evidence/hardware/gpu.json) matched AGXAcceleratorG13G_B0. Device utilization ranged from 0% to 4% in ten readings. The recovery counter stayed at zero. There was no known slowdown during sampling.

The [battery report](evidence/hardware/battery.json) recorded 718 cycles, 74% reported maximum capacity, a raw ratio of 3229 / 4382 (73.69%) and the macOS label “Check Battery”. The adapter reported a 68 W rating. No measurement here attributes CPU throttling to the battery. Unknown numeric readings remain null. Unexpected health labels, including unrecognized localizations, stop the report so arbitrary text cannot be copied into an evidence file.

## Delivery status

IA planned the battery and workload checks and retained three REA observations for the probe executable and the battery and GPU bundles. The accompanying runtime counter data came from the local probes. Ultracode run `wf_0a37575e-a86` exhausted its five-agent budget during review. Its battery patch was not applied. The local implementation validates the health label and numeric fields. Direct system-wide powermetrics capture was unavailable without administrator authentication.

Hardware deployment and processor tuning remain open in IA. This work added diagnostics and exercised existing CPU scheduling. It did not install a driver, change processor limits or alter the battery warning.
