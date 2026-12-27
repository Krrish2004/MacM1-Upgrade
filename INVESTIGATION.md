# Investigation log

## Scope and confidence

Observations were collected around 06:51–06:56 IST on 27 December 2026. Historical CPU reports cover earlier activity that morning. The [three-second test](evidence/2026-12-27/recorder-test/) validates the recorder only. Earlier measurements and stack samples are summarized below. Full system logs, personal records, application binaries and raw stack dumps are excluded.

## Machine and baseline

| Area | Evidence | Interpretation |
|---|---|---|
| Hardware | Apple M1, 8 CPU cores, 7 GPU cores, built-in 2560 × 1600 display | Aggregate idle time can coexist with one busy thread. |
| Software | macOS 27.3.1 build 26C91, installed 25 December | Timing alone cannot establish an update regression. |
| CPU | Initial iostat intervals 69–84% idle. One later top sample reached 64.34% idle. Recorder test 84.7–87.57% idle. | No sustained whole-machine saturation observed. |
| Memory | 8 GB, roughly 1.9–2.2 GB compressor footprint, swap used 884.31 then 876.31 MB | Pressure level stayed at 1 in the 20-point sample. Swap-ins rose from 9,716 to 9,881 while swap-outs stayed at 66,324. No sustained swap churn demonstrated. |
| Graphics | AGXG13G 363.5.5. GPU utilization 4–54% across 20 samples, zero recoveries | No observed GPU reset. Frame timing remains unknown. |
| Disk | IONVMeFamily 2.1.0, 104 GiB available on data volume, zero reported read/write errors or retries on first storage driver | No evidence of a full disk or repeated failures. Latency spikes remain possible. |
| Power | Running on battery, Low Power Mode off on battery and AC. No thermal or performance warnings recorded by pmset. | CPU frequency was not measured. |
| Battery | 718 cycles, 74% maximum capacity, Service Recommended | Consider service for runtime. No evidence of a CPU speed benefit. See [Apple battery guidance](https://support.apple.com/guide/mac-help/check-the-condition-of-your-computers-battery-mh20865/mac). |

## CPU activity and stack samples

The percentages below refer to one CPU core. Measurements from different intervals should not be added together.

| Report end, IST | macOS CPU resource report | Average CPU | Duration |
|---|---|---:|---:|
| 04:58:08 | spotlightknowledged | 82% | 110 s |
| 05:22:24 | knowledgeconstructiond | 94% | 96 s |
| 06:05:39 | spotlightknowledged | 90% | 100 s |
| 06:16:54 | spotlightknowledged.updater | 73% | 123 s |

The 94% event belonged to knowledgeconstructiond. Spotlight-specific reports peaked at 90%. Each report recorded 90 CPU seconds. No report established that a visible stall happened then.

- **Contacts and spelling.** contactsd reached about 66–77% and AppleSpell 35–41%. A sample showed AppleSpell calling CNChangeHistoryFetchExecutor fullSync and enumerating contacts. contactsd serviced Core Data requests. Both later fell to 0%. This supports a transient sync and leaves recurrence unproven.
- **Display activity.** WindowServer reached about 18–47%. WebKit content frequently used 22–24% before dropping to about 4%. Sampled WebCore stacks included animation timelines, keyframe interpolation and style work. Terminal often used 13–23% and showed AppKit drawing and QuartzCore flushes. Diagnostic output itself can contribute.
- **Startup and background apps.** PostgreSQL 17 was running with near-zero sampled CPU. OrbStack Helper briefly reached 13.6% and 516 MB in the test. Google updater agents and an OrbStack privileged helper were present. Registration alone says little about resource use.
- **Historical memory event.** A 25 December Jetsam report listed a per-process limit. WindowServer was the largest process. That field alone does not identify the terminated process or prove system-wide memory exhaustion.

## Driver review and methods

[REA manifest](evidence/2026-12-27/rea.tsv) records the selected architecture, SHA-256 and session-specific evidence IDs. REA inspected Apple Wi-Fi, Apple HID, ParrotAudioPlugin and AppleSpell with inspect_macho, and eqMac with binary_overview. All five contained native ARM64 code. Static inspection cannot measure runtime latency.

The live Wi-Fi, HID and eqMac processes showed little CPU activity in spot checks. Built-in speakers were the default output. The Parrot plug-in was installed. No third-party kernel extensions appeared in the loaded list, and systemextensionsctl reported zero system extensions. Audio HAL plug-ins are a separate category. GPU and NVMe findings came from loaded module metadata and live counters. Their kernel code was not decompiled.

Tools included top, ps, sample, vm_stat, sysctl, iostat, ioreg, pmset, system_profiler, kmutil and macOS diagnostic reports. Ultracode run wf_6b712ae7-d64 completed Plan, Sluggishness differential, Verify and Synthesize with four live agents in 55.803 seconds, using 45,572 input and 1,430 output tokens. It reviewed the initial metrics only. The agent budget left no independent coverage check. The review found insufficient evidence to rank causes confidently.

## Experiments in suggested order

These changes remain untested. Use the [capture procedure](README.md#capture-a-slowdown) and restore the starting state after each comparison.

| Order | Test | Measure and restore |
|---|---|---|
| 1 | Compare the same UI action with animated browser content paused, then with a busy Terminal window hidden. Test separately. | Count stalls and compare WebKit, Terminal and WindowServer CPU. Resume playback or show the window. |
| 2 | Repeat the workload during a background spike and again after Contacts, AppleSpell or Spotlight settle. | Compare task duration and process CPU. Leave indexing and sync enabled. |
| 3 | Close unused heavy tabs or apps. Separately quit OrbStack when no workloads depend on it. | Compare pressure, swap deltas and app-switch delays. Reopen the same workload. |
| 4 | Try Reduce Motion and Reduce Transparency individually under Accessibility → Display. | Compare perceived responsiveness and WindowServer activity. Restore prior settings. |
| 5 | Review login items and PostgreSQL only if startup is slow. Check dependencies before pausing optional services. | Compare login-to-ready time. Restore original launch settings. Low priority given sampled CPU. |
| 6 | If audio stutters, compare built-in output with optional audio processing bypassed. | Count dropouts under the same playback workload. Restore routing. Current evidence gives no reason to uninstall drivers. |
| 7 | Repeat a sustained workload on battery and AC at similar temperatures. | Compare completion times and thermal warnings. Treat battery service as a separate maintenance decision. |

If delays persist with spare CPU and stable memory counters, capture a time-aligned Instruments trace of the affected app. Inspect main-thread waits, frame delivery and storage latency around the exact stall before changing drivers.
