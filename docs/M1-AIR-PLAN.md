# One-command optimization for the M1 MacBook Air

> Historical design record. See [local implementation and outstanding gates](LOCAL-BUILD.md) for current status.

**Design record · 27 December 2026 · Plan only · Baseline commit `cba418f`**

The release goal is one guided command that reproduces all nine actions recorded on the original Mac. A standard user should be able to run it offline from a downloaded release, see every proposed change, skip any action and restore the changes later. The command and Rust tools below are proposed interfaces. This checkout contains the earlier individual tools. It has no unified executable or published installer.

## 1. What the user gets

Download and open **M1Air-<version>-arm64.dmg** from this repository's Releases page. With the default volume name, the proposed command in Terminal is

```sh
/Volumes/M1Air/m1-air apply
```

Opening the image is the acquisition step. No installation, cloning, compiling, dependency download, login, shell profile modification or administrator prompt follows. Show the actual volume path in the image's instructions in case macOS adds a suffix. The command is identical on AC and battery. Its working directory never determines state or output paths.

Ship one signed native Rust executable with built-in prompts, action definitions, recovery instructions, hardware checks, diagnostics, comparison logic and help. Link only to macOS system libraries and frameworks. A README, notices, component inventory and release manifest accompany it. The image can be read-only. Keep the source repository and the prebuilt release clearly distinguished so users without Git or developer tools can get the complete product. The distribution format and build tasks are specified in the [Rust tooling plan](RUST-TOOLS-PLAN.md).

### Contract

| Proposed invocation after the executable name | Behavior |
|---|---|
| No argument or `plan` | Print compatibility, current state, proposed changes, skips and unresolved checks. No writes, locks, restarts or prompts. |
| `apply` | Preview, obtain consent, optionally capture a baseline, perform or guide selected steps, verify each, optionally measure again and print a receipt. Defaults to no action on each prompt. |
| `status` | Reread managed and stored values. Distinguish program verification from earlier user confirmations. Report interrupted work and drift. No mutation. |
| `undo` | Preview the last active profile and restore only still-owned settings with confirmation. Guide manual reversal in reverse order. Can run from a fresh copy of a compatible release. |
| `doctor` | Check model, OS, capabilities, state format and installed optional tools without running workloads or installing anything. |
| `measure`, `compare`, `run` | Optional standalone diagnostics and per-command parallelism. No persistent tuning. See the tooling plan. |

Allow machine-readable JSON for read-only commands. Require a foreground local Terminal and the logged-in desktop account for mutations. Refuse root, redirected input or output, SSH and ambiguous console identity. No unattended application shutdown, implicit yes or execution of input as shell code. No silent collection or upload of reports. An empty selection is a successful explicit no-op.

Exit 0 means every selected action was completed or already satisfied. Exit 1 means a requested action failed, conflicted, needs a reload or remains unresolved. Exit 2 means unsupported target, invalid usage or failed preflight. Exit 130 means cancellation. Report unselected and unavailable items separately, so a no-op cannot look like nine completed optimizations.

## 2. Supported machine and macOS policy

- Target the **2020 MacBook Air with Apple M1**, model identifier `MacBookAir10,1`. Check `hw.model` and native ARM64 hardware support. Use the chip label for display only. A translated parent shell is not evidence of Intel hardware. Test the native arm64 child from both native and translated terminals.
- Cover [Apple's 7- and 8-core GPU configurations and 8 and 16 GB memory options](https://support.apple.com/en-us/111883). Do not depend on storage size, a specific battery health level, charging state or a fixed GPU service name. See [Apple's model list](https://support.apple.com/en-mide/102869).
- Earlier discussion included other M1 Macs. This release targets the Air exclusively. Outside that target give a read-only explanation and refuse writes. Never widen the existing model checks merely by accepting any string starting with M1.
- Set the core deployment target to macOS 11.0. A build target alone grants no compatibility claim. Start with the recorded 27.3.1 build 26C91 environment, then test macOS 11, 12, 13, 14, 15, 26 and 27 where available. Publish actual tested build numbers and feature flags. Unqualified builds get read-only diagnostics. Require a capability check and a physical smoke test for each new build. Keep recovery instructions available even after an OS upgrade. No family-wide or all-version claim until the matrix is complete.
- Use capability checks for each control, localized search hints and the user's own Settings labels. Missing controls are unavailable. Managed settings are preserved. The core does not request Accessibility automation, Full Disk Access or screen recording. If a system interface is unavailable, omit that individual action and explain why. Loss of safe journal access blocks writes.

## 3. Complete action register

The first four actions come from [POWER.md](../POWER.md#reversible-dock-changes). The other five come from [OPTIMIZATION.md](../OPTIMIZATION.md#what-changed). Each row becomes a stable action ID, with the original state, target, verification method and reverse action stored in the versioned manifest.

| ID | Target and eligibility | Verification and reversal |
|---|---|---|
| D1 | Disable Dock launch bounce. Write boolean false to `com.apple.dock/launchanim` only if absent. | Reread exact type and value. Delete only an owned unchanged value. |
| D2 | Use scale minimization. Write string `scale` to `com.apple.dock/mineffect` only if absent. | Same ownership rule. Reload the user's Dock once for the group, only after changes. |
| A1 | Enable Reduce Motion if desired. | Ask for original state and visual confirmation in Accessibility. Restore the recorded switch position manually. |
| A2 | Enable Reduce Transparency if desired. | Same process under Accessibility, usually Display. |
| A3 | Disable Auto-play animated images if supported. | Verify visually. Restore the original choice. Application support varies. |
| A4 | Enable Prefer non-blinking cursor if supported. | Verify visually and restore the original choice. |
| O1 | Stop a locally running, verified idle OrbStack instance only on explicit request. | User stops it in OrbStack and confirms Stopped. Offer manual restart only if this run stopped it. |
| H1 | Close only the empty Hopper session opened for diagnosis. | User checks for active or unsaved analysis, closes it and confirms. Offer to reopen Hopper, with no session reconstruction promise. |
| S1 | Close the diagnostic System Settings window last. | User confirms closure. Offer the previous settings section on reversal. Leave unrelated windows alone. |

**Dock decision.** Treat D1 and D2 as one consent group. Read both typed values and [check forced preferences](https://developer.apple.com/documentation/corefoundation/cfpreferencesappvalueisforced%28_%3A_%3A%29?language=objc). A matching value stays unowned. If both are matching, finish without changing anything. For a fresh change require both keys to be absent, preserving the original helper’s precondition. Mixed states, custom values, management, unreadable keys or ambiguity block the pair. Never reset a domain. Verify using a fresh read. Save the committed state before requesting a reload. If reload fails, show “saved, reload pending”, recommend next login and do not retry writes. A stored preference does not prove that the current OS visibly honors it.

**Accessibility decision.** Provide one guided interaction per switch. Show the visual tradeoff and let users decline independently. Use [Apple's Motion guidance](https://support.apple.com/en-am/guide/mac-help/mchlc03f57a1/mac) and version-specific search terms for Motion and Display. Do not guess hidden preference keys or simulate clicks. Record before state first, then ask the user to verify. An unknown original, existing match or absent switch creates no undo obligation. The receipt says “user-confirmed” for a manually verified outcome.

**Session decision.** Treat an absent app as not applicable. Never launch it just to check. OrbStack requires an explicit local context, no running machines, no running or paused containers, inactive Swarm and Kubernetes, and no active builds, clients or dependent work. Provide a checklist in the app's own UI. A missing or inconclusive answer skips the action. Reconfirm idleness immediately before the user stops it. Do not run Docker against a remote context. Never close browsers, terminals, unrelated projects or other users' processes. An application restart is optional and cannot restore transient work.

## 4. State, failures and recovery

1. Inspect read-only before consent. After consent acquire a per-user exclusive lock shared by all versions and checkouts, then reread live state. Store under `~/Library/Application Support/M1Air/v1/` with directory mode 0700 and file mode 0600. Use the authenticated account's home, validate ownership and reject unsafe symlinks, malformed records, newer schemas and competing writers.
2. Maintain one active profile per user and Mac. Include schema and release versions, run ID, OS build, action ID, source, typed prior value or absence, target, verification, ownership and timestamps. Store the prior manual choice explicitly. Do not collect serial numbers, account names, credentials, window titles or raw registry dumps. Keep measurements opt-in, separate and removable.
3. For each action persist intent before any change. Use a same-directory temporary file, flush and atomic replacement. Record the verified result immediately. States are proposed, skipped, already satisfied, pending, verified, user-confirmed, reload pending, conflict, failed and restored. A user confirmation is never elevated to program verification.
4. Stop writes on unexpected failure. If the second Dock write fails, compensate the first only if ownership and current typed value are certain. Preserve manual reminders and report the exact remaining steps. On restart inspect pending records before offering new actions. A matching value after an interruption does not establish who wrote it. Require explicit review instead of adopting it.
5. Repeated apply never overwrites the original baseline or automatically reasserts a setting changed later. Undo compares current and applied values, preserves subsequent edits, restores in reverse order and remains safe to repeat. If state was lost, matching values stay unowned. Export a redacted receipt on request and retain unresolved records across upgrade, ejection or checkout deletion.
6. The existing [Dock helper](../dock-profile.zsh) uses `local-captures/dock-profile-active` relative to its checkout. The new program cannot discover arbitrary old clones. Ask whether an earlier profile exists and allow explicit selection of an old checkout. Preview any journal before migration. Reject empty markers as proof of ownership. When ownership is unclear, preserve preferences and give guided review. Require explicit confirmation to import a verified journal, retain a backup and retire the old writer. If both histories exist, block automatic writes until reconciled. Keep earlier instructions for the original Mac separate. On an unqualified OS after an upgrade, show recorded originals and manual recovery guidance without applying writes.

## 5. Scope and measurement

Normal AC and battery policy was already selected. Disabling Low Power Mode was not an applied optimization. Keep [m1-power](../m1-power) policy writes out of the shipping profile. Preserve login items, Spotlight, sync, spelling, PostgreSQL, updaters, VM configuration, audio routing, browser tabs and Terminal settings. Leave battery warnings, protection mechanisms, drivers, boot policy and firmware unchanged. No CPU overclock, voltage or package limit change was demonstrated. The [virtual ROM](../firmware/README.md) is an emulator experiment.

Offer private matched 15-second captures before and after a selected change. Record source at both boundaries, pressure, available swap deltas, CPU idle, GPU counters if available and thermal state. Treat missing or reset counters as unknown. Flag changed power source, insufficient samples and unmatched workload. Ask for three matched trials of the same user-visible task before reporting a speed comparison. Show median and range, including regressions. Reapply individual changes separately for attribution.

The [original intervals](../evidence/optimization/intervals.csv) show median compressor size falling from 3015 M to 2503 M and pressure moving from 2 to 1 across multiple changes. The [parallel workload](../HARDWARE.md) ran 5.62 times as fast with eight workers as with one. Neither result guarantees a general speedup. No administrator-only measurements are needed for acceptance.

## 6. Delivery gates

| Stage | Deliverable | Required evidence to proceed |
|---|---|---|
| 0. Freeze behavior | Nine IDs, target machine, action descriptions, consent and recovery fixtures | Every historical change maps to exactly one row. Classify all other scripts using the [tool inventory](RUST-TOOLS-PLAN.md). |
| 1. Read-only native core | Hardware eligibility, version checks, plan/status, local help, JSON | Fixtures cover non-targets, Rosetta, missing tools, localized settings, malformed state and zero file or preference changes during preview. |
| 2. Reversible actions | Typed Dock transaction and seven manual actions | Test custom types, managed settings, preexisting matches, changes during consent, reload failure, parallel launches, cancellation at every journal boundary, two checkouts, lost state and repeat undo. No uncontrolled quits. |
| 3. Tools and parity | Rust diagnostics and optional builder tasks | Compare deterministic results against archived inputs and current test programs. Label unavailable data. Synthetic benchmarks must preserve their checksum. |
| 4. Standard-user trials | Fresh account on each claimed macOS line and both RAM and GPU configurations | Run from a mounted read-only image with development tools absent, network disabled, no admin rights and no previous state. Exercise AC and battery, non-English UI, managed settings, no OrbStack, busy OrbStack and idle opt-in. Record OS, configuration and pass/skip/fail per action. |
| 5. Distribution | Signed, notarized and stapled image, notices, checksums, versioned compatibility table and rollback guide | Test a quarantined download, offline launch, tampered artifact rejection, upgrade, undo from a new copy and preservation of unrelated preferences. Block publication on any ownership, data-loss or unsupported compatibility claim. |

**Definition of done.** A qualifying user starts once, sees all nine outcomes, needs no external development tools, can decline every change and can reverse every owned preference after ejecting the image. Approved manual actions may require clicks. Unsupported actions remain visible. No claim of fully unattended reproduction is permitted while manual work remains.
