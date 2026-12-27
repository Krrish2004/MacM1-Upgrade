# Performance changes on 27 December 2026

## What changed

The Mac was plugged in. It had eight CPU cores, 8 GB of unified memory, about 3 GB in the memory compressor and elevated memory pressure. CPU idle time was high. The immediate target was reducing work held in memory.

| Action | Verification | Restore |
|---|---|---|
| Stopped idle OrbStack with `orb stop` | No running machines, running or paused containers, Swarm, Kubernetes or visible build clients. The helper had a 509 MB footprint. Status changed to Stopped. | Run `orb start` before using Docker or OrbStack. Startup at login was already off. |
| Closed the empty Hopper session and the System Settings window used for diagnosis | Confirmed both applications exited. No browser tabs or Terminal sessions closed. | Open either app normally. |
| Switched off Auto-play animated images | Verified the switch under System Settings → Accessibility → Motion. Applies to supported animated images, with no assurance of stopping CSS or script animations. | Turn Auto-play animated images on. |
| Switched on Prefer non-blinking cursor | Verified under Accessibility → Motion. App support varies. | Turn Prefer non-blinking cursor off. |

The previous [Dock and display changes](POWER.md) remained in place. These new Motion settings affect all apps that honor them. Neither depends on the Dock profile.

## Before and after

[Recorded intervals](evidence/optimization/intervals.csv) contain selected fields from three 15-second runs of `capture-performance.zsh`. Each run has 15 top intervals plus 16 VM observations including the starting counters. Rows align by sample sequence. The VM clock is recorded separately because the sampling streams drift. Per-process CPU percentages refer to a single core. Compressor size uses the M units reported by top.

| Metric | Before | Transition | After |
|---|---:|---:|---:|
| Memory pressure level, first to last | 2 → 2 | 2 → 1 | 1 → 1 |
| Median compressor size | 3015 M | 2488 M | 2503 M |
| Swap-ins during sample | 19 | 0 | 0 |
| Swap-outs during sample | 0 | 0 | 0 |
| Median machine CPU idle | 90.32% | 90.53% | 90.65% |
| Median Terminal CPU | 11.6% | 11.6% | 11.3% |
| Median WindowServer CPU | 16.1% | 14.4% | 15.0% |

Memory pressure returned to normal. The compressor footprint fell by about 512 MB. Swap allocation remained at 550.25 MB. Some swap-ins occurred between captures. The brief samples combined several changes, background workloads and diagnostic activity. They establish neither the contribution of each change nor an application speedup. No timed user-visible stall was reproduced.

## Other findings

- Spotlight was enabled. Over roughly two minutes, spotlightknowledged.updater added 0.18 CPU seconds, knowledgeconstructiond added none, contactsd added 0.01 seconds and AppleSpell added none. No ongoing spike warranted disabling search, contact sync or spell checking. Recurrence remains possible.
- The previously active WebKit process added about one CPU second over the same interval. Tabs were preserved. The default Terminal profile was Basic. The redraw samples did not justify reducing scrollback or dropping terminal output.
- OrbStack and ChatGPT login entries were disabled. PostgreSQL 17 was loaded at login. Its main process used about 0.18 CPU seconds in over three hours and workers were idle in spot checks. Kept it available to local projects. GoogleUpdater was retained for updates. No startup speed measurement was made.
- No recorded thermal or performance warning appeared. The earlier [power comparison](POWER.md#measurements) remains the battery evidence. No battery status, power limits or system protections were modified. No administrator credential was needed.

## Review record

Ultracode ran a read-only review under `wf_32dcca23-0b4` with five live agents in 163.516 seconds. Phases were Plan, Evidence and reversible experiments, Independent adversarial audit, Verify and Synthesize. Usage was 181,070 input tokens including 111,520 cached and 4,489 output. No agent failures were reported. The budget did not cover a separate coverage check. System changes and follow-up captures were performed locally outside that review.
