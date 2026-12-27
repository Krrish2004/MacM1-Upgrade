# Lightweight Rust tooling and release design

> Historical design record. See [local implementation and outstanding gates](LOCAL-BUILD.md) for current status.

**Planning baseline on 27 December 2026, before implementation.** At that point the checkout contained no Rust binary, SDK bundle or signed image. The [main plan](M1-AIR-PLAN.md) defines who can run the release, the nine actions and how to undo them.

## 1. Architecture decision

Borrow Sculta's small, headless, task-focused design. Define a compact command vocabulary, versioned inputs and outputs, deterministic validation, replayable fixtures and bounded execution. Sculta itself, Blender, a CAD engine and a GUI are unnecessary. No claim about Sculta's development history or binary size is needed.

Build **two Rust executables for different audiences**. `m1-air` is the only user command. `airbuild` is the lightweight Xcode alternative for this repository's maintainers. It understands a fixed set of project recipes, inspects their products and packages releases. The key simplification is to compile the two native probes once on a build Mac. A user running them never needs Xcode. Reimplementing the editor, simulator, compiler frontend, linker, SDK or Apple's signing service would add no optimization capability.

### Proposed release contents

| In the read-only M1Air volume | Purpose |
|---|---|
| `m1-air` | Signed arm64 Rust CLI with compiled-in guide, action manifest, diagnostics, recovery and help. No background daemon. |
| `libexec/air-check` | Signed native build of [power-check.m](../power-check.m). Read thermal, low-power and CPU state. Execute its bounded arithmetic test only when explicitly requested. |
| `libexec/air-scale` | Signed native build of [power-scale.m](../power-scale.m). Retain the exact workload, order, checksum, process accounting and thermal stops. |
| `README.txt`, `NOTICES.txt`, `sbom.json`, `manifest.json` | Offline launch and recovery guide, dependency licenses, component inventory, build revision, target OS, schema versions and signed binary SHA-256 digests. |

Pin the two signed helper digests in the CLI at build time. Resolve them relative to the canonical executable directory and reject missing, changed or escaping files. The external manifest is for auditing. It cannot grant permission to run a replacement binary. Never use a compiler shim, dynamic package resolver, downloaded script or executable from the current directory. A missing probe disables that diagnostic and fails release QA. A tampered package blocks mutation.

**Distribution boundary.** Include every required non-system runtime component. Compile Rust dependencies into the executable. Link against the Mac's system frameworks and libraries. Keep system frameworks, SDKs, headers, Apple developer executables and private keys out of the image. Never install OrbStack or Hopper. Their absence simply removes a session action. All mandatory functionality works without Internet, Git, Homebrew, Cargo, Python, Node, IA, REA, Xcode, Command Line Tools, Docker, a paid account or an admin password on the user's machine.

## 2. Rust workspace and interfaces

| Proposed crate or module | Responsibility and tests |
|---|---|
| `air-core` | Pure typed model of actions, feature availability, consent, rollback ownership and result states. Compute a plan from an input snapshot. No process execution. Test input permutations and repeated runs. |
| `air-macos` | Thin adapters to sysctl, Core Foundation preferences, filesystem locks, console-session identity, IORegistry, pressure and power APIs. Isolate unsafe FFI. Use typed plist data and bound collection size. Test unsupported keys and privacy filters. |
| `air-metrics` | Timestamp, normalize, validate and compare samples. Distinguish missing from zero. Reject negative deltas, duplicate devices, mismatched workloads, invalid measurement units and unsupported schemas. |
| `air-format` | Versioned JSON, local receipt, redaction, atomic journal, migrations, portable fixture reader. Reject unknown future schemas on mutation. Keep old receipts readable. |
| `m1-air` | Terminal UX, local help, consent, dry run, diagnostics, comparison and child command execution. Bind the nine actions to a fixed enum. Do not load executable plugins or user-specified action scripts. |
| `airbuild` | Developer-only recipe graph, toolchain discovery, compilation adapters, object and archive inspection, testing, evidence, packaging and release validation. It is never needed at runtime. |

Start with Rust standard library, `serde`, `serde_json`, `plist`, `libc`, `sha2` and audited target-specific bindings as needed. Use `object` with read-only Mach-O and archive features for builder inspection. Prefer bounded typed parsers to multiple CLI dependencies. Freeze exact versions and features in the first implementation commit with `rust-toolchain.toml`, `Cargo.lock`, a dependency license review and vendored crate checksums. Check in no speculative lockfile during planning. Disable unused features. Keep debug symbols separately. Target a compressed runtime image under 20 MiB and preview under two seconds on the 8 GB Air, measured on clean hardware. Treat these as engineering budgets, not existing results.

### Runtime contracts

- Core commands are defined in the [command contract](M1-AIR-PLAN.md#1-what-the-user-gets). Display action IDs, eligibility, requested change, supplied or observed original, outcome, verification basis and reversible next step. Stable JSON includes schema version, model, OS build, tool version, source, units, sample counts, limitations and timestamps. No secret fields.
- `measure snapshot` reads the available CPU, battery, GPU, memory and service fields. `measure capture --seconds N` accepts 1–300 seconds and defaults to 30 for recorder parity. Guided before/after trials explicitly request 15 seconds. `measure bench` separately opts into a bounded, visible load test with heat checks. `compare BEFORE AFTER` works offline. It reports incompatible inputs instead of comparing them silently.
- `run --jobs N -- COMMAND ...` sets per-child build hints only, capped at the smaller of 8 and the detected active CPU count. Pass argv directly, propagate signals and exit status, preserve the parent environment and reject conflicting make job flags. The user supplies their own build command. Never choose eight jobs for every workload. Do not run a workload during ordinary apply.
- Use system APIs first. Where needed invoke macOS utilities by absolute path with explicit arguments, size limits, closed stdin and timeouts. Potential adapters include `sysctl`, `pmset -g`, `ioreg`, `system_profiler`, `top`, `iostat`, `vm_stat`, `defaults`, `plutil` and a current-user Dock reload. Expose no system-wide kill command. Validate availability and behavior without triggering developer-tool installers. Avoid parsing localized labels as booleans. Missing data must never enable an action.
- Always record units and provenance. Reject raw battery health strings outside validated labels. No full process arguments, serials, registry dumps, provisioning data or authentication material. Optional process names require disclosure and opt-in. Disable telemetry and automatic updates.

## 3. Repository migration and parity map

| Current source | Shipping decision and verification |
|---|---|
| [Dock profile](../dock-profile.zsh) and [tests](../test-dock-profile.zsh) | Reproduce typed reads, group preflight, locks, intent tracking, reload and ownership in Rust. Add lost-state, forced preference, concurrency, drift, interruption and empty-marker tests. Preserve unrelated settings. |
| [Recorder](../capture-performance.zsh) and [intervals](../evidence/optimization/intervals.csv) | Native bounded capture. Keep starting VM counters separate from interval deltas. Validate expected sample counts and independent timing. Make process names optional. |
| [Power comparison](../compare-power.zsh), [summary](../summarize-power.py), [recorded medians](../evidence/power-review/summary.csv) | Use prebuilt air-check and native CSV summaries. Replay five runs and 45 passes, exclude the unmatched baseline and reproduce 1.27% and 6.68% rounded elapsed-time differences. |
| [Workload](../tools/rea_workload.py), [passes](../evidence/hardware/passes.csv), [report](../evidence/hardware/report.json) | Use air-scale and native result validation. Preserve order 1/4/8, 4/8/1, 8/1/4, checksum `13967bbad1879e1e`, CPU-time threshold and absent counter handling. Replay recorded medians. Never require fresh timings to equal archived timings. |
| [CPU tables](../cpu-states.py), [power controller](../m1-power), [tests](../test-m1-power.py) | Validate model and T8103 layout before decoding. Keep advertised tables distinct from live rates. Expose read-only policy and child parallelism. Leave privileged mode writes and powermetrics outside the release. |
| [Battery](../tools/rea_battery.py), [GPU](../tools/rea_gpu.py), [providers](../tools/rea_providers.py), [live services](../tools/rea_live.py) | Read public bundle metadata and allowlisted live observations locally. Validate same bundle identifier and unique class before correlating. Support both GPU variants using observed records. Never fabricate REA IDs for runtime results. |
| [Hardware tests](../tools/test_hardware.py), [guided workflow](../tools/guided.py), [live check](../tools/check.py), [IA bridge](../tools/ia-mcp.mjs) | Compile user instructions into the native guide. Keep Python parity tests and MCP operations as maintainer checks. |
| [Application SDK](../sdk/README.md) | Developer recipe only. Keep the public C ABI, scheduling limits, energy feedback, host tests and progress reporting. No app injection or system-wide worker setting. |
| [DriverKit](../driverkit/README.md), [SDK audit](../driverkit-audit.py), [REA build](../tools/rea-driverkit.zsh) | Builder or research only. Verify adapter objects, simulated tests, SDK layout and policy archive separately. No driver copied into the user image. |
| [Virtual reset code and emulator](../firmware/README.md) | Separate research recipe with a freestanding ARM64 object and eight virtual tests. No boot image in the product. |

## 4. Airbuild, the project-specific Xcode subset

Each recipe has typed inputs, expected architecture and platform, allowed tools, explicit outputs and a verification function. Support `airbuild plan TARGET`, `airbuild build TARGET`, `airbuild test TARGET`, `airbuild inspect FILE`, `airbuild evidence TARGET` and `airbuild release`. Use fixed argument arrays, private temporary output directories and a dependency graph keyed by source, tool versions, target, SDK, flags and lockfile digest. An absent optional tool disables only the affected task. Never label a skipped test as passed.

| Target | Implement in Rust | External build-machine boundary |
|---|---|---|
| `doctor` | Detect OS, selected developer directory, capabilities and target-specific prerequisites. Emit actionable diagnostics. | Probe local CLT or Xcode with scoped `DEVELOPER_DIR`, `xcode-select`, `xcrun` and version queries. No global toolchain switches or license acceptance. |
| `runtime` | Resolve pinned dependencies, compile, validate the binary and inspect linked libraries. | Rust/Cargo for `aarch64-apple-darwin`, system linker and macOS SDK. Build with vendored dependencies and `--frozen`. |
| `probes` | Orchestrate both exact workloads, check Mach-O identity, validate exit status and parse outputs. | Apple Clang, Objective-C ARC, Foundation, IOKit, dispatch, Mach and libproc. No runtime compilation. |
| `sdk` | Manage include paths, static archive membership, exported symbols and C test execution. | Clang and `libtool -static` per [sdk/build.zsh](../sdk/build.zsh). |
| `policy` | Inspect headers, failure fixtures and symbols, confirm no undefined dependencies and exactly the expected public entry. | Freestanding Clang++ C++17 arm64 DriverKit 24.0 object and separate host build per [build-policy.zsh](../driverkit/build-policy.zsh). |
| `driverkit-host`, `driverkit-native` | Parse SDK stubs and declarations. Inspect real arm64 objects. Run only host simulations. | [Host check](../driverkit/check.zsh) uses macOS headers. [Native build](../tools/rea-driverkit.zsh) requires a matching DriverKit SDK and compiler. Full Xcode may be needed on the research Mac. The current [preflight](../driverkit/preflight.zsh) checks for `iig` and `xcodebuild`. The current adapter recipe does not invoke code generation. |
| `rom-test` | Invoke and validate the isolated reference pipeline, record hash and eight outcomes. | ARM64 ELF assembly via Clang, Python with [pinned pyelftools and Unicorn](../firmware/requirements.txt), REA. Optional only. |
| `evidence` | Normalize selected public metadata and compare results against the Rust reader. | Pinned REA, IA and Node in a separate verification environment. |
| `release` | Deterministic staging, version manifest, component inventory, checksums, gate report and DMG assembly. | Authorized release Mac with Apple `codesign`, `hdiutil`, `notarytool`, `stapler`, `spctl`, Developer ID Application identity and release credentials. |

Replace the existing `nm` text matching and Python binary validation with bounded Rust parsers after parity. Require Mach-O 64-bit little-endian arm64, correct executable or object type, non-overlapping bounded load commands and a single expected build-version record. The [DriverKit verifier](../driverkit/verify_object.py) requires platform 10. Reject malformed, duplicate, truncated and wrong-platform inputs with [negative fixtures](../driverkit/test_verifier.py). Check macOS and DriverKit platform IDs independently. Validate nested and ordinary framework roots. An export-name match or service presence never establishes CPU write capability.

No project file generation, IDE, simulator, Swift compiler, package registry, debugger, emulator service or arbitrary shell build plugin is needed. The custom part is a Rust build planner, inspector, test runner and packager. Apple compilers, licensed platform SDKs and signing services remain explicit inputs to the relevant maintainer recipes. See [Apple's toolchain inventory](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools/) and [Rust's Apple target support](https://doc.rust-lang.org/rustc/platform-support/apple-darwin.html).

## 5. Evidence, build order and delivery

1. **Bootstrap once on a maintainer Mac.** Select a compatible pinned Rust toolchain and locally installed Apple tools. Record exact versions, deployment target, source revision and dependency licenses. Build airbuild with Cargo. Use the Rust runner to verify prerequisites for each named recipe. Python 3 and zsh remain reference-test dependencies during migration. Test under a fresh account and minimal PATH.
2. **Establish parity before replacement.** Use [REA driver evidence](../evidence/cpu/rea.tsv), [power services](../evidence/power-review/rea.tsv) and [earlier observations](../evidence/2026-12-27/rea.tsv) as references. Preserve operation, artifact digest, architecture, OS build, session or address only where recorded. Missing provenance stays unknown. Validate GPU sample bounds 1–60, provider present/absent/unknown, battery allowlists, T8103 domains and malformed inputs. Preserve the five recorder outputs in optional compatibility export with initial plus N VM readings and timestamp drift. Offer process names only on request, never arguments. Bundle compact sanitized replay cases in the CLI.
3. **Keep analysis reproducible.** Pin REA 6.10.1 for comparison and isolated `rea-agents@6.9.0` for IA 1.1.0 evidence import, pending interoperability tests. Use Node with the built IA checkout and MCP client dependencies following [the existing setup](../tools/README.md). Reobserve files using the compatible version. Compare identities by normalized fields and SHA-256, not invocation IDs. Hopper is optional for historical analyst workflows. No reverse engineering tool is needed to operate the release.
4. **Build and verify in dependency order.** Build two probes, exercise fixtures, sign probes, embed their final digests, build the CLI, run parity checks, sign the CLI, verify all three binaries and collect fresh REA observations. Use the hardened runtime and minimal entitlements. Reject unexpected linked dependencies, developer paths, wrong deployment target and missing notices. Verify the CLI can start without optional APIs on the oldest target. Feature-gate counters such as `RUSAGE_INFO_V6`.
5. **Package and qualify.** Generate manifest and SBOM, sign the disk image, submit it to Apple, staple the accepted ticket and validate the final image with Gatekeeper and a real offline first launch. Publish the final image hash separately. Track source revision and unsigned reproducible inputs separately from timestamped signatures. See [Apple's distribution instructions](https://developer.apple.com/documentation/xcode/packaging-mac-software-for-distribution) and [notarization guidance](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution). Never advise removing quarantine or disabling protections.
6. **Publish only after independent review.** Require a second clean builder, independent action and dependency audit, all [release gates](M1-AIR-PLAN.md#6-delivery-gates), OS/build matrix, signed artifact, release notes, previous supported image, source snapshot and recovery instructions. A standard user needs only the image. Rebuilding the source requires the maintainer environment.

### Traceability check

The baseline has 40 tracked non-document source, dependency, script and test files outside evidence. Each belongs to one group below. Paths in a directory row are relative to that directory.

| Location | Files | Owner |
|---|---|---|
| Root | `dock-profile.zsh`, `test-dock-profile.zsh`, `capture-performance.zsh`, `compare-power.zsh`, `summarize-power.py`, `cpu-states.py`, `m1-power`, `test-m1-power.py`, `power-check.m`, `power-scale.m` | Runtime parity and probes |
| Root | `driverkit-audit.py` | SDK reader |
| tools | `check.py`, `guided.py`, `ia-mcp.mjs`, `rea-driverkit.zsh`, `rea_battery.py`, `rea_gpu.py`, `rea_live.py`, `rea_providers.py`, `rea_workload.py`, `test_hardware.py` | Analysis and reference tests |
| sdk | `build.zsh`, `m1policy.h`, `m1policy.m`, `test.c` | Application library |
| driverkit | `DriverPower.cpp`, `DriverPower.hpp`, `PowerPolicy.hpp`, `check.zsh`, `preflight.zsh`, `test.cpp` | Adapter and host simulation |
| driverkit | `build-policy.zsh`, `power_policy.cpp`, `power_policy.h`, `test_policy.c`, `test_verifier.py`, `verify_object.py` | Freestanding policy and object verification |
| firmware | `requirements.txt`, `reset.S`, `verify.py` | Virtual-board research only |

## 6. Decision and review record

Both Ultracode design runs used live GPT-6.3 Astra agents with medium reasoning and no reported agent failures.

| Run | Phases | Agents | Duration | Input / output tokens |
|---|---|---:|---:|---:|
| `wf_e94ba7ff-c8b` | Plan, Historical actions and portable command design, Verify, Synthesize | 4 | 155.722 s | 331,566 / 4,772 |
| `wf_177ff2c4-ccb` | Plan, Inventory dependencies and existing behavior, Choose the release architecture, Verify, Synthesize | 6 | 243.634 s | 642,688 / 10,843 |

The later scope supersedes the family-wide shell proposal. Retain explicit `apply` and a read-only default, choose the volume name M1Air and ship the Rust CLI. Use a strict absent-pair Dock policy. Preserve both native kernels for comparable measurements. Keep the normal power settings unchanged. Keep compilation on the build machine.

The first review overlapped a temporary shell prototype. Its references to a new per-user Dock mode or status command describe that prototype. The prototype was set aside when the scope changed to planning only. Its simulated tests do not certify the shipping design. Neither run had a separate independent coverage pass. The inventory is a local cross-check. Independent release review remains required.

**Open release dependencies.** There is no Rust implementation or qualified downloadable image. The local signing check found zero valid identities. The repository has no configured Git remote or tracked top-level license. Before publication, establish an authorized release destination, approve licensing and third-party notices, arrange a Developer ID signing environment and qualify physical devices. These are maintainer tasks. Xcode 27.3 and the later [successful DriverKit object check](../tools/README.md#verification) establish a research build result only. They confer no entitlement or processor control. This planning pass did not publish, enroll, sign, tune the system or install drivers.
