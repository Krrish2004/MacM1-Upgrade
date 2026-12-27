# Documentation

[Project home](../README.md) · [Documentation plan](DOCUMENTATION-PLAN.md)

| I want to… | Start here |
| --- | --- |
| Build, preview, apply or undo | [Local build and recovery](LOCAL-BUILD.md) |
| Understand the numbers | [Results and timing protocol](RESULTS.md) · [Figure sources](figures/README.md) |
| Record a slowdown | [Capture guide](CAPTURE.md) · [Initial investigation](../INVESTIGATION.md) |
| Review specific changes | [Memory and background activity](../OPTIMIZATION.md) · [Legacy Dock rollback](../POWER.md#reversible-dock-changes) |
| Reproduce measurements | [Power comparison](../POWER.md) · [CPU, GPU and battery diagnostics](../HARDWARE.md) |
| Check the evidence | [Package checks](../evidence/airbuild/README.md) · [Binary identities](../evidence/2026-12-27/rea.tsv) · [CPU interface review](../evidence/cpu/interface-review.md) |

## Development and research

[Standalone commands and legacy recovery](ADVANCED.md) covers the earlier Dock script, frequency checks, build parallelism and power policy tools.

The [delivery plan](M1-AIR-PLAN.md) and [Rust tooling design](RUST-TOOLS-PLAN.md) describe goals and outstanding checks. Use the local build guide for current behavior.

[IA and REA workflows](../tools/README.md), the [SDK](../sdk/README.md), [DriverKit experiments](../driverkit/README.md) and the [virtual ARM64 ROM](../firmware/README.md) are separate research projects. Running the guide installs no drivers or firmware.
