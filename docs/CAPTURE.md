# Capture a slowdown

From the repository root on macOS, run the following before repeating the slow action.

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

See the [timing protocol](RESULTS.md#measure-your-own-workload) for comparisons and the [original recorder test](../evidence/2026-12-27/recorder-test/) for example output.
