# Documentation plan

The opening page should let a Mac owner decide whether to try the guide, what might change and how to recover. Keep the research available without making it a prerequisite.

| Order | Reader question | Deliverable | Acceptance check |
| --- | --- | --- | --- |
| 1 | Can I use this Mac? | [README](../README.md) with build status, prerequisites and preview | No command assumes a packaged binary exists after cloning |
| 2 | What will change? | [Local guide](LOCAL-BUILD.md) with the two Dock changes, seven manual steps and recovery | Distinguish a skip from a successful write and explain the limits of undo |
| 3 | How much difference could it make? | [Results](RESULTS.md) and Sculta figures | Recompute each comparison from its source and separate profile, power and worker tests |
| 4 | Can I reproduce it? | [Capture instructions](CAPTURE.md), timing protocol and figure sources | Keep private traces out of Git and pair every figure with text values |
| 5 | Where is the underlying research? | [Documentation index](README.md) | Keep historical paths and label experimental tools |

## Next evidence to collect

1. Time a fixed app task with and without one change on the same machine. Record skips and unchanged runs. Use the [paired protocol](RESULTS.md#measure-your-own-workload).
2. Repeat on 8 GB and 16 GB machines and both GPU configurations. Report each OS build and workload separately. Add a sustained run for thermal effects before making sustained performance claims.
3. Test clean installation and recovery as a standard user on every proposed build. Update support claims only after the [release checks](M1-AIR-PLAN.md#6-delivery-gates) pass.

## Maintenance

When evidence changes, regenerate the figures, inspect the rendered README at narrow widths, check relative links and rerun the replay commands. Keep the version and compatibility boundary aligned with the CLI. Review any new evidence for identifiers and process names before committing. Keep distribution, license and signing decisions separate from documentation edits.
