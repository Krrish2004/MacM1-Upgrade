# Power and driver follow-up · 27 December 2026

The short test showed a small elapsed-time difference between power sources. It did not establish a forced CPU cap or connect battery wear to a driver fault.

## Measurements

Run `./compare-power.zsh` on each power source with similar foreground activity. Requires macOS Command Line Tools. The wrapper compiles [power-check.m](power-check.m) locally and saves each run under ignored local-captures. Only compare like job counts. Each job executes the same 300 million iteration integer loop. Eight jobs run through dispatch_apply without CPU pinning. The probe stops before the next pass if thermal pressure reaches serious.

| Run | Median of 3 single-job passes | Median of 6 eight-job passes |
|---|---:|---:|
| [AC before Dock changes](evidence/power-review/ac.txt) | 572.4 ms | 823.9 ms |
| [AC after Dock changes](evidence/power-review/ac-profile.txt) | 584.0 ms | 789.85 ms |
| [Battery](evidence/power-review/battery.txt) | 591.9 ms | 845.6 ms |
| [Battery repeat](evidence/power-review/battery-repeat.txt) | 572.7 ms | 834.9 ms |
| [AC reconnected](evidence/power-review/ac-reconnected.txt) | 567.0 ms | 784.7 ms |

Pooling only passes with matching Dock settings, AC runs before and after unplugging gave medians of 574.95 and 784.70 ms. Battery medians were 582.25 and 837.15 ms, or 1.27% and 6.68% longer. The first AC run is excluded from this comparison because it preceded the preferences change. Background work, scheduling and test order were uncontrolled. The timing ranges overlap. These are short arithmetic tests at full charge, with no sustained workload, low-charge test, GPU benchmark or real build timing. They cannot measure an animation improvement.

### Reproduce the comparison

The [summary CSV](evidence/power-review/summary.csv) uses individual passes across the two matching runs per source. Each source contributes six single-job timings and twelve eight-job timings. The percentage is 100 × (battery median − AC median) / AC median. Positive values mean the same work took longer on battery.

Run the following from the repository root with Python 3. The [verification script](summarize-power.py) checks both source labels and all 45 recorded passes, including the excluded baseline. It reads only the archived files. A successful comparison prints no differences.

```sh
python3 summarize-power.py | diff -u evidence/power-review/summary.csv -
```

### Limits of the measurements

All samples showed nominal thermal state (0), Low Power Mode off and eight active processors. IOPMCopyCPUPowerStatus and IOPMGetThermalWarningLevel returned kIOReturnNotFound. Missing published values leave instantaneous limits unknown. pmset reported no thermal or performance warning. powermetrics required root and was not run with elevated privileges. A three-hour log query for CPU speed and scheduler keys, thermal pressure and battery health in powerd, thermalmonitord and kernel returned no matching entries.

## Battery and driver evidence

System Profiler reported 718 cycles, 74% maximum capacity, Service Recommended and no low-charge warning. IORegistry showed full charge capacity 3233 against design capacity 4382 (73.8%) on battery. A full charge refers to today's reduced capacity. The connected adapter reported 68 W. Consider [battery service](https://support.apple.com/guide/mac-help/check-the-condition-of-your-computers-battery-mh20865/mac) for runtime. No speed improvement from replacement was established.

Loaded drivers included AppleSmartBatteryManager 161.0.0, ApplePMGR and AppleT8103PMGR. AppleSmartBatteryManager's installed extension directory contained metadata without a standalone executable. The following analysis covers user-space services and exposed signals. Kernel and firmware policies remain unverified.

[REA and Hopper](evidence/power-review/rea.tsv) located CPU_Speed_Limit at 0x10007d92b in powerd. References passed through 0x10009f0d0 to 0x1000448f4 in sub_100044820. The decompiled routine reads CPU speed, processor count and scheduler limit keys from a dictionary and includes calls to IOPMCopyCPUPowerStatus and IOPMGetThermalWarningLevel. Session evidence ev_68b521fe90d7e59efc3a3c67c915c3f74e363afe8e71185779f36b682e7b1040. This identifies a reporting path. The thermalPressureLevel string in thermalmonitord also provides no trigger threshold or live reading. See [earlier driver review](INVESTIGATION.md) for graphics, storage and input checks.

## Reversible Dock changes

Both launchanim and mineffect were originally absent. Applied launchanim=false to request no application opening bounce and mineffect=scale for minimization. Verified both stored values, ran undo, verified both keys absent, then reapplied and verified. Actual frame timing remains unmeasured.

- Restore from the original legacy checkout with `./dock-profile.zsh undo`. Keep the ignored local-captures/dock-profile-active marker until rollback. The script preserves later changes to different values.
- Reapply with `./dock-profile.zsh apply` only when both original keys are absent. Each action restarts the current user's Dock.
- If the marker is lost, preserve both preferences unless independent records confirm the original values and ownership. Matching values alone are insufficient. On the original Mac only, restore unchanged profile values with `defaults delete com.apple.dock launchanim` and `defaults delete com.apple.dock mineffect`, then restart the Dock.

No battery warnings, thermal safeguards, drivers, indexing, database services or VM settings were changed. The [ranked experiments](INVESTIGATION.md#experiments-in-suggested-order) remain available for workload-specific delays.

## Follow-up on service status and display settings

System Settings explicitly attributed Service Recommended to significantly reduced capacity. A second IORegistry reading gave 3229 / 4382 (73.7%), consistent with the rounded 74% reading. The low-charge warning was off. REA with Hopper traced IOPSBatteryHealthState in the same powerd build to a dictionary assignment in sub_100018774 (session evidence ev_c79dfdfe09f8aba4f80f425e7acb37a5181cc8fcd1f47299d0c0938966856610). This is evidence of status reporting only. Software edits cannot restore worn cells. No status data was changed. A technician can assess replacement through Battery Health → Service Options.

Reduce Motion and Reduce Transparency were both off before this follow-up. Both switches were enabled and verified in System Settings. They affect animations and background appearance. No speedup is established. To restore the previous appearance, turn off Reduce Motion under Accessibility → Motion and Reduce Transparency under Accessibility → Display. The Dock script manages its two Dock keys separately.

## Increasing CPU utilization on AC

REA with Hopper found LowPowerMode, HighPowerMode and powermode strings in /usr/bin/pmset (arm64, evidence ev_d2b21fe09ae22c8b903d62e52d505170d812ff72c1e8ba79bbbb45cee883f721). The shared utility contains names for multiple models. On this Mac, pmset -g cap listed lowpowermode only among the power modes. It was already off on AC and battery. [Apple's compatibility list](https://support.apple.com/en-ie/101613) excludes the M1 Air from High Power Mode.

The [parallel workload probe](power-scale.m) runs eight independent tasks per pass with a varying number of concurrent workers. On AC, the [nine captured passes](evidence/cpu/scaling.csv) returned the same checksum. Each worker count ran three times in rotating order. All boundary thermal readings were nominal.

| Workers | Median duration | Median process power estimate | Relative throughput |
|---|---:|---:|---:|
| 1 | 2.271 s | 1.59 W | 1.00× |
| 4 | 0.609 s | 5.93 W | 3.73× |
| 8 | 0.390 s | 6.56 W | 5.83× |

Each power estimate divides the change in the process's ri_energy_nj by elapsed seconds and one billion. See [process energy accounting](https://nosleeplab.com/notes/per-app-power-apple-silicon-mach-ticks-ri-energy-nj). These are OS estimates for this process. They exclude unrelated activity and do not measure total chip or wall power. Whole-system telemetry updated too slowly for individual passes. This short integer test cannot predict sustained speed, serial performance or memory-heavy workloads.

To repeat from the repository root with Command Line Tools installed, run

```sh
mkdir -p local-captures
clang -O2 -fobjc-arc -framework Foundation power-scale.m -o local-captures/power-scale
./local-captures/power-scale
```

For real builds that support parallelism, compare four and eight jobs on equivalent inputs. For example, use `cmake --build build --parallel 4` in a configured CMake project and compare against eight jobs. Check memory pressure on this 8 GB machine. No global worker counts, driver settings, power limits or protections were changed.
