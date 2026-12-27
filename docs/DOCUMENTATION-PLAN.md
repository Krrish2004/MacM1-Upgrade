# Documentation plan

The opening page should let a Mac owner decide whether to try the guide, what might change and how to recover. Keep the research available without making it a prerequisite.

| Order | Reader question | Deliverable | Acceptance check |
| --- | --- | --- | --- |
| 1 | Can I use this Mac? | [README](../README.md) with build status, prerequisites and preview | No command assumes a packaged binary exists after cloning |
| 2 | What will change? | [Local guide](LOCAL-BUILD.md) with the two Dock changes, seven manual steps and recovery | Distinguish a skip from a successful write and explain the limits of undo |
| 3 | How much difference could it make? | [Results](RESULTS.md) and Sculta figures | Recompute each comparison from its source and separate profile, power and worker tests |
| 4 | Can I reproduce it? | [Capture instructions](CAPTURE.md), timing protocol and figure sources | Keep private traces out of Git and pair every figure with text values |
| 5 | Where is the underlying research? | [Documentation index](README.md) | Keep historical paths and label experimental tools |

## Verification record

- The [paired build comparison](RESULTS.md#how-much-time-did-a-parallel-build-save) covers a real compiler workload. It tests the standalone job control. Desktop app response time remains unmeasured.
- A clean local clone of revision `89aa08a` built in a path containing a space on build 26C91 with the existing toolchain and Cargo cache. All 25 Rust tests, package smoke tests, doctor and plan passed. The desktop account retained its existing journal. This run did not exercise preference writes or recovery on a fresh user account.

## Next evidence to collect

1. Time a fixed app task with and without one change on the same machine. Record skips and unchanged runs. Use the [paired protocol](RESULTS.md#measure-your-own-workload).
2. Repeat on 8 GB and 16 GB machines and both GPU configurations. Report each OS build and workload separately. Add a sustained run for thermal effects before making sustained performance claims.
3. Test clean installation and recovery as a standard user on every proposed build. Update support claims only after the [release checks](M1-AIR-PLAN.md#6-delivery-gates) pass.

## Maintenance

When evidence changes, regenerate the figures, inspect the rendered README at narrow widths, check relative links and rerun the replay commands. Keep the version and compatibility boundary aligned with the CLI. Review any new evidence for identifiers and process names before committing. Keep distribution, license and signing decisions separate from documentation edits.

## Offline verification on 27 December 2026

Revision `e314f0a` passed 27 Rust tests and the mounted-image smoke tests on the original 8 GB Air. We rebuilt the full disk image from the extracted source archive with an empty Cargo home and `CARGO_NET_OFFLINE=true`. Rust 1.88.0 and the Apple tools were installed beforehand. Cargo offline mode covers dependency resolution. We did not disconnect the machine from the network.

The smoke tests checked the signatures, helper digests, tampered copy, archived replays and directory-specific legacy markers. All four noninteractive apply and undo variants exited 2 with the expected session error and unchanged status. Simulated Dock tests covered lost ownership records and interrupted removal. No live Dock write or user preference rollback was attempted.

Run `python3 tools/check_docs.py` to repeat the link and data checks. The [original package evidence](../evidence/airbuild/README.md) describes an earlier build.

## One-command verification on 27 December 2026

The published installer and checkout both used `eff6a60603b721b5faf2375a1cdd2b1cb9608615`. GitHub CLI completed the automatic path. Anonymous HTTPS Git completed the preview with GitHub CLI off PATH. This Mac already had the Dock targets and an older profile marker. The automatic path skipped the Dock pair and left the journal unchanged. Fresh preference writes remain untested in this run.

An unavailable revision stopped before building and preserved the current link. Run `python3 tools/check_docs.py` for the documented command and partial-download tests. Run `bash tools/test-installer.sh` for the Rust, Cargo and rustfmt selection checks. When updating the pinned revision, change the installer review link, apply command and preview together.
