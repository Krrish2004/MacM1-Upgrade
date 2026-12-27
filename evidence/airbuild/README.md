# M1 Air local candidate verification · 27 December 2026

Source revision `1c5bd8f5719cfd2a9ce4d1b1c728605269fb9aab`, macOS 27.3.1 build 26C91, MacBookAir10,1. The local [manifest](manifest.json) records the locked inputs and package content hashes. See [build and recovery](../../docs/LOCAL-BUILD.md).

| Local output | SHA-256 |
|---|---|
| M1Air-local-arm64.dmg | `d686833d2945011ec44a4f31774e1e851618d48b8cfeb6ba29923c7782aeaa98` |
| M1Air-source-1c5bd8f.tar.gz | `df43b59b643bb2195b0fda2fbb5f5e345253c0e9de3783e6f23e147d9cda2599` |

Hashes identify these specific outputs. Packaging timestamps and signatures can vary. Both artifacts are in the local ignored dist directory. Neither has been published.

REA inspected all three packaged ARM64 executables. Each subject digest matched both an independent file hash and the manifest. These are the summary evidence IDs for this build.

| File | REA evidence ID |
|---|---|
| m1-air | `ev_c6d26649cea725a15d521c05865ecc6a05dcbb12144d97789e52afd4c3b030f7` |
| libexec/air-check | `ev_7b9c51969f570b0d23090b2818d6bec4368b807ebcfd00ce45ec3b9cf81bd960` |
| libexec/air-scale | `ev_458f20c9ef7fdff1ffb136d19881fecb78032e556d49a387ebfc9d138779b89d` |

## Checks performed

- 23 Rust tests passed in the working checkout and again from vendored sources using a fresh Cargo cache. Tests include controlled interruption, managed and custom preferences, rollback, a temporary Core Foundation domain, corrupt inputs, process hint conflicts and historical replay.
- The mounted image passed [smoke tests](../../packaging/smoke.zsh) with a minimal environment, code signature checks, both helper hashes, rejection of a tampered test copy, a snapshot, two short captures, comparison, child-only jobs and noninteractive mutation refusal. The interactive preview was cancelled before changes. No live Dock write, manual preference change, app shutdown or privilege escalation was performed.
- Both compiled probe workloads ran on AC during development. The parallel workload's median durations were 2.291, 0.607 and 0.386 seconds for one, four and eight workers. Thermal readings at pass boundaries were nominal. No causal improvement from profile changes was tested.
- The legacy Dock fixture, five power tests, four hardware tests and power-summary replay passed. The application SDK, policy verification including ten negative cases, DriverKit host simulation, native DriverKit object and eight virtual ROM tests passed. No hardware controller was installed.
- Ultracode implementation run `wf_e86fbf00-488` used nine live GPT-6.2 Sol agents at medium effort over 283.509 seconds with 752,257 input and 20,986 output tokens. Its review rejected the proposed Make flag parser. The local integration used working copies of the modules, corrected ambiguous option handling and tested both reported conflict cases. The workflow did not approve the final integration.

These results are for one Mac with developer tools installed. Restricted PATH testing is not clean-machine certification. There was no Developer ID identity, no notarization, no independent release approval and no public rollout. Legacy profiles require manual review. Other builds are read-only for profile operations.
