# M1 MacBook Air performance investigation

**M1 Air local candidate** · [Run, build and recover](docs/LOCAL-BUILD.md) · [Original decisions](docs/M1-AIR-PLAN.md) · [Tooling design](docs/RUST-TOOLS-PLAN.md)

After building and opening the local image, start the nine-action guide with `/Volumes/M1Air/m1-air apply`. Use `/Volumes/M1Air/m1-air apply -y` to accept eligible automatic steps without prompts. Manual actions remain a checklist. The local build targets MacBookAir10,1 on build 26C91. It is ad-hoc signed and has not been notarized. This repository has no published release yet.

**27 December 2026 · macOS 27.3.1 · MacBookAir10,1 · 8 GB unified memory**

The Mac had CPU headroom throughout the samples. The strongest leads were short bursts of background work and recurring display updates. No confirmed slowdown was timestamped during recording, so the cause remains open. The follow-up changed two Dock animation preferences. Drivers, services and battery protections were left unchanged.

- [Hardware workflows and measured CPU, GPU and battery results](HARDWARE.md)
- [Virtual ARM64 reset ROM and eight emulation tests](firmware/README.md)
- [IA MCP setup, REA workflows and DriverKit verification](tools/README.md)
- [Power comparison and rollback](POWER.md) · [Verified medians](evidence/power-review/summary.csv) · [Power service REA evidence](evidence/power-review/rea.tsv)
- [Investigation and ranked experiments](INVESTIGATION.md)
- [REA binary identities and hashes](evidence/2026-12-27/rea.tsv)
- [Original recorder test](evidence/2026-12-27/recorder-test/) with trailing whitespace removed

## Capture a slowdown

From this directory on macOS, run the following before repeating the slow action.

```zsh
./capture-performance.zsh 30
```

The recorder accepts 1–300 seconds and defaults to 30. It creates a private temporary folder and prints its location. To keep new recordings in this checkout, use the ignored local folder.

```zsh
mkdir -p local-captures
TMPDIR="$PWD/local-captures" ./capture-performance.zsh 60
```

Record the clock time, action, visible delay, battery or AC power and open apps. Repeat with one change at a time. Compare at least three similar trials using elapsed task time or the number of visible stalls. Keep the recorder running in both conditions because it adds some CPU and display activity.

| Output | How to read it |
|---|---|
| processes.txt | Timestamped top 12 processes. A process at 100% consumes approximately one core. CPU idle covers the whole machine. |
| memory-gpu.csv | Compare successive cumulative swap, decompression and GPU recovery counters. GPU utilization is a point sample. Pressure level was 1 during the test. |
| disk-cpu.txt | Interval disk throughput and CPU activity. The first cumulative iostat row is omitted. |
| start.txt and end.txt | Compare swap allocation, thermal warnings and the first block storage driver's cumulative counters. |

Sampling is approximately once per second. The streams start independently and can drift. Subsecond frame misses, individual I/O delays, clock speeds and thread scheduling require finer tracing. Review process names and timestamps before sharing recordings.

## Follow-up on battery performance and Dock preferences

See [power tests and rollback](POWER.md) for the later AC and battery comparison, REA findings and the two preferences changed after the initial investigation. Run `./dock-profile.zsh undo` to restore the original Dock settings.

## Display and rollback verification

The later [display changes](POWER.md#follow-up-on-service-status-and-display-settings) enabled Reduce Motion and Reduce Transparency independently of the Dock profile. Those switches require separate rollback.

Run `./test-dock-profile.zsh` to test the Dock script with a temporary preference file and a simulated restart. Tests cover repeated calls, an existing profile, preserving custom settings, an interrupted apply and a read failure after a successful write. Retry the same command after resolving a temporary error. Retain the local marker and journal during recovery.

See [performance changes, measurements and rollback](OPTIMIZATION.md) for the subsequent memory and background activity review.

## M1 CPU frequency check

Run `./cpu-states.py` on MacBookAir10,1 to inspect the frequency entries and power settings. The optional `./cpu-states.py --live` asks sudo to run only Apple's powermetrics for five samples. The live path requires local administrator authentication and was not tested with privileges.

[REA bundle inspection](evidence/cpu/rea.tsv) identified the ApplePMGR, AppleT8103PMGR and AppleT8103CLPCv3 driver metadata. The latter matches AppleCLPC on ApplePMGRNub. The installed bundles lacked standalone executables. The inspection covered their property lists, not kernel code. Loaded driver and IORegistry checks confirmed the platform matches.

The [observed frequency tables](evidence/cpu/states.txt) came separately from IODeviceTree under pmgr. The parser checks the observed 28-byte domain records for ECPU (1) and PCPU (5) and reads the first little-endian word of each eight-byte SRAM state entry as hertz. This model-specific interpretation gives top entries of 2,064 and 3,204 MHz. Entries do not guarantee a sustained frequency or prove a hardware ceiling.

Low Power Mode was off on both sources. The captured machine offered no overclock control through pmset. Apple's [power mode compatibility list](https://support.apple.com/en-ie/101613) excludes this model from High Power Mode. No clock, voltage, driver or thermal setting was changed.

## M1 power and build controls

[The controller](m1-power) runs in user space on MacBookAir10,1. It does not install a driver or change clock, voltage or package wattage limits.

```sh
./m1-power status
./m1-power mode ac normal
./m1-power mode battery low
./m1-power run 4 -- make
./m1-power run 8 -- cmake --build build
```

Mode commands preview changes unless you append `--apply`. Applying uses sudo for Apple's pmset and persists for the selected power source. The tool prints the restore command first. Both sources were already in normal mode. Low mode conserves energy. Normal mode disables Low Power Mode and leaves frequency selection to macOS.

Use run inside the relevant project. It adds -j to make or gmake. For other commands it sets CMAKE_BUILD_PARALLEL_LEVEL, CARGO_BUILD_JOBS and RAYON_NUM_THREADS in the child environment. Commands that ignore those variables will not change. Avoid conflicting job flags. On this 8 GB machine, compare four and eight workers on your actual task. These hints cannot make serial code parallel.

Run `python3 test-m1-power.py` for simulated policy writes, verification failures and a child environment check. Actual privileged mode writes have not been tested. The [driver notes](evidence/cpu/interface-review.md) explain the hardware boundary.

## DriverKit service API

See [the device power interface](driverkit/README.md) for provider state notifications, low-power requests and host tests. CPU clock, voltage and package power writes are unsupported.

## Application power policy library

Build and test with `./sdk/build.zsh`. See the [public C interface, measurements and limits](sdk/README.md). Use `./driverkit/preflight.zsh` to check the separate DriverKit toolchain.

The [freestanding policy build](driverkit/README.md#freestanding-policy-build) produces an ARM64 DriverKit-targeted static archive using Command Line Tools. The archive alone cannot be installed as a driver.
