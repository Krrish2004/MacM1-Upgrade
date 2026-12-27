# M1 application power policy library

This standalone macOS library schedules batches of CPU work supplied by a C, C++ or Objective-C application. It uses macOS dispatch and process energy accounting. It leaves AppleCLPC and AppleT8103PMGR running. It cannot write chip frequency, voltage or package power limits.

## Build and use

Run `./sdk/build.zsh` in the project root with Apple Command Line Tools. It builds and tests the static library and places the header and archive under `local-captures/m1policy/{include,lib}`. To use it from a project in this directory, supply your own C file with a main function and link it as follows.

```sh
clang app.c -Ilocal-captures/m1policy/include -Llocal-captures/m1policy/lib \
  -lm1policy -framework Foundation -framework IOKit -o app
```

[Public API](m1policy.h) · [Example and tests](test.c) · [Implementation](m1policy.m)

- `m1_read()` reports provider presence, active CPUs, thermal state, Low Power Mode and memory pressure. Provider presence does not imply write access.
- `m1_run()` blocks until all jobs complete or a condition stops the next batch. Give it thread-safe, independent tasks. Use the completed count to resume at the first unfinished index. A serious thermal reading or critical memory pressure returns EAGAIN between batches. Work already running is never interrupted.
- Choose a maximum of 1–8 workers. With target_mw zero, the library uses the available workers up to that maximum. Fair thermal state, Low Power Mode or memory pressure outside normal limits restrict concurrency to at most four.
- A positive target_mw enables feedback. Start with one worker. Add one below 90% of target and drop one above target. If accounting is unavailable the next batch uses one worker. One worker can exceed the target. Process-wide readings include unrelated threads, and short batches can be noisy. The value is a scheduling hint, never a guaranteed power cap.

## On-device test

The [recorded run](../evidence/cpu/policy-run.csv) processed the same 32 integer jobs three times. All results matched. Times sum the measured batch durations. Power is the time-weighted mean of process CPU energy estimates, excluding intervals between batches.

| Maximum jobs in parallel | Target | Batch time | Estimated process power |
|---|---|---:|---:|
| 1 | Disabled | 1.840 s | 1.55 W |
| 8 | Disabled | 0.311 s | 6.58 W |
| 8 | 4 W | 0.827 s | 3.49 W |

These measurements describe one short test. With feedback, individual batches exceeded 4 W and the next batch reduced concurrency. All three configurations used stock hardware settings.

## Deployment boundary

Run `./driverkit/preflight.zsh` to check extension build prerequisites separately. On this Mac the DriverKit SDK, iig and working xcodebuild were unavailable. The host SDK headers and clang++ were present. Ultracode workflow wf_e71b87bf-fab produced the checker and performed a syntax check and static review. The live check exited 1 for missing prerequisites.

REA inspected [three installed kernel extension manifests](../evidence/cpu/driver-dependencies.json). The platform power manager and closed-loop controller declare private and unsupported kernel dependencies. The base PMGR bundle declares Root loading. These are metadata findings, not a complete account of their behavior. The matching records were filtered to T8103. The live registry matched both platform services. The bundle directories had no standalone driver executables.

Apple's [DriverKit model](https://developer.apple.com/documentation/driverkit) uses user-space extensions with [device-specific entitlements](https://developer.apple.com/documentation/driverkit/requesting-entitlements-for-driverkit-development). No public drop-in replacement contract was found. Linux has its own [Apple SoC CPU frequency driver](https://github.com/torvalds/linux/blob/master/drivers/cpufreq/apple-soc-cpufreq.c) for cluster performance states. It is a separate operating-system target and does not establish support for overclocking on this Mac.
