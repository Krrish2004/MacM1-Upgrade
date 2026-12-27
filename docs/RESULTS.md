# How much faster will my Mac feel?

**There is no measured percentage for app speedup.** On the tested 8 GB M1 Air, the clearest change was less compressed memory after closing idle software and adjusting display preferences. If your workload is already CPU-bound, these observations give you no reason to budget for a shorter build or render.

All results below come from one MacBookAir10,1 on 27 December 2026. Each section answers a different question.

## Did the cleanup relieve memory pressure?

| Metric | Before | During changes | After |
| --- | ---: | ---: | ---: |
| Median compressor size, top units | 3015 M | 2488 M | 2503 M |
| Memory pressure level, start → end | 2 → 2 | 2 → 1 | 1 → 1 |
| Swap-ins per interval of 15 seconds | 19 | 0 | 0 |
| Median machine CPU idle | 90.32% | 90.53% | 90.65% |

The compressor shrank by **512 M (17.0%)** relative to the first sample. CPU idle rose just **0.33 percentage points**. A smaller compressor does not tell us how much faster apps ran.

Each column represents one 15-second capture. For the medians, use the 15 nonempty readings in each phase. For swap-ins, subtract the first counter from the last. The counters show another 159 swap-ins between the first and second captures. The zero counts apply only to the recorded intervals. The Dock settings were already active. OrbStack, two apps and Motion settings changed together, so this cannot isolate a single action or predict what `apply -y` will do.

[Recorded intervals](../evidence/optimization/intervals.csv) · [Actions and restoration](../OPTIMIZATION.md)

## How much time did a parallel build save?

We compiled four files from this repository with [m1-power](../m1-power) and Make. Four jobs finished sooner in all six pairs. Each run produced the same four byte-identical object files.

| Make jobs | Measured runs | Median elapsed | Range |
| ---: | ---: | ---: | ---: |
| 1 | 6 | 625 ms | 618–630 ms |
| 4 | 6 | 246 ms | 243–247 ms |

Changing only the requested job count saved **379 ms (60.7%)** using unrounded medians. This is a short clean compile with warm caches. A full build may spend more time linking, waiting for dependencies or running out of memory.

### Reproduce the build comparison

On an M1 Air with Python 3 and Apple Command Line Tools, run the following from the repository root. The script uses temporary directories and leaves power settings unchanged.

```sh
python3 tools/build_trials.py
```

The [runner](../tools/build_trials.py) warms up once per job count, then alternates the order of one and four jobs across six pairs. Each trial times the wrapper, Make and Clang. It excludes setup, output validation, linking and packaging. The [Makefile](../tools/build-trials.mk) compiles the two power probes, SDK implementation and SDK test. The runner discards results if the power source differs at a check or the objects differ.

The [saved run](../evidence/hardware/build-trials.csv) used AC power, 8 GB memory, macOS build 26C91 and Apple Clang 17.0.0 (clang-1700.0.13.5). Other apps remained open. We did not control background activity or record per-trial temperature. These results do not establish sustained speed or performance on other configurations.

## Does parallel work finish sooner?

![Median time for a fixed CPU task, from top to bottom. One worker took 2.307 seconds, four took 0.612 and eight took 0.410.](figures/workers.png)

*Each square represents one worker. Shorter bars mean less time for the same work.*

| Workers | Median time | Speed relative to one worker | Estimated process power |
| ---: | ---: | ---: | ---: |
| 1 | 2.307 s | 1.00× | 1.57 W |
| 4 | 0.612 s | 3.77× | 5.83 W |
| 8 | 0.410 s | 5.62× | 6.36 W |

Process power is the median of each pass’s energy in nanojoules divided by elapsed seconds and one billion. It excludes other processes. The arithmetic probe ran three times per setting on AC with matching checksums. Divide the one-worker median by each unrounded median. Moving from four to eight workers saved about 0.20 seconds here. Apps must be able to split their work to benefit. The profile does not change worker counts.

[Raw passes](../evidence/hardware/passes.csv) · [Method and limitations](../HARDWARE.md#method)

## Did power source matter?

| Jobs | Passes per source | AC median | Battery median | Extra time on battery |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 6 | 574.95 ms | 582.25 ms | 1.27% |
| 8 | 12 | 784.70 ms | 837.15 ms | 6.68% |

This separate probe assigns a full loop to **each** job. Compare across a row only. Extra time is the battery median divided by the AC median, minus one, expressed as a percentage. The comparison excludes the AC run before the Dock change. Timing ranges overlap and background activity varied. These results cannot establish a driver limit or a battery fault.

[Matched medians](../evidence/power-review/summary.csv) · [Original runs](../POWER.md#measurements)

## Replay the archived CPU and power tests

Run `python3 tools/check_docs.py` from the root to validate local documentation links and the published comparisons without a build. Worker replay reads the supplied CSV. Power replay reads the trial files embedded at build time.

From the root of a [built checkout](LOCAL-BUILD.md#build-and-verify), these commands read saved data without generating a fresh benchmark.

```sh
./dist/current/M1Air/m1-air replay evidence/hardware/passes.csv
./dist/current/M1Air/m1-air replay-power
```

## Measure your own workload

1. Choose one repeatable task with a clear finish, such as exporting the same project. Pick elapsed seconds or a count of visible stalls before testing.
2. Record the Mac model, memory, OS build, power source, open apps and cache state. Warm up the workload once. Use the same [recorder](CAPTURE.md) in both conditions.
3. Compare the original state A with one reversible change B. Verify that it took effect. A skipped action gives no comparison. Alternate AB and BA pairs for at least six pairs, returning to comparable thermal conditions each time.
4. Publish individual timings, sample counts, medians and ranges. For elapsed time use `100 × (median A − median B) / median A` when A is positive. Report regressions too. If the difference is small relative to run-to-run variation, call it inconclusive.
5. Restore the original setting using the [recovery guide](LOCAL-BUILD.md#run-the-profile). Remove private identifiers before sharing results.
