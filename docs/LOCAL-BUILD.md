# M1 Air 0.1.1 local candidate

This is a local development image for **MacBookAir10,1, macOS build 26C91**. The native CLI and two prebuilt probes use ad-hoc signatures. This is suitable for local build testing. No Developer ID approval, notarization or distribution qualification is claimed. Respect Gatekeeper decisions.

## One-command installer

Use the [README command](../README.md#install-and-apply-in-one-command) from a native foreground Terminal. If Apple developer tools are missing, run `xcode-select --install`, complete the Apple installer, then retry. The script checks the machine and desktop user before cloning. It uses `gh repo clone` when authenticated and otherwise falls back to Git over HTTPS. Both documented commands check out the same revision as the downloaded installer. Running the standalone script without `M1AIR_REV` follows the public `main` branch. Only run code from a source you trust.

The README command waits for curl to finish before running Bash. It sets `M1AIR_REV` inside a subshell, so it leaves your shell environment unchanged. The installer checks the selected commit before starting the build.

For a preview, use the following instead. It builds and installs the CLI and switches the `current` link but skips preference changes.

```sh
(rev=eff6a60603b721b5faf2375a1cdd2b1cb9608615; script=$(/usr/bin/curl -qfsSL "https://raw.githubusercontent.com/Krrish2004/MacM1-Upgrade/$rev/install.sh") && M1AIR_REV="$rev" /bin/bash -c "$script" install.sh --plan)
```

Run these individually after installation.

```sh
"$HOME/Library/Application Support/M1Air/current/m1-air" status
"$HOME/Library/Application Support/M1Air/current/m1-air" undo
```

Each run builds in a temporary clone and retains a separate local package under `~/Library/Application Support/M1Air/build.*`. The `current` link selects the latest installation. The journal stays in `v1`. A missing Rust toolchain triggers a checksum-verified rustup download and a private Rust 1.88.0 install under `~/Library/Caches/M1Air`. The installer leaves shell startup files unchanged. Network access is required.

The installer runs the verified CLI from your original working directory so the legacy marker there remains visible. It cannot detect markers in other checkouts. Read the final receipt to distinguish skipped preferences from changes.

**Starting from a fresh clone?** Follow [Build and verify](#build-and-verify) first. The steps below assume you already built the image.

## Before changing anything

The package targets macOS 11.0 for compilation. Apply and undo require an ARM64-capable MacBookAir10,1 on build 26C91. Run `./dist/current/M1Air/m1-air doctor` and check that `supported_candidate`, `check_probe` and `scale_probe` are all true. Doctor can exit successfully with false values. The CLI checks the foreground desktop session separately when you apply or undo.

Use `status` after each operation. A skip can exit 0. A legacy marker in the working directory blocks both Dock operations, and the command exits 1 if the journal still records active Dock ownership. If a reload is pending, retry the same action or log in again to refresh the Dock. Check the journal before retrying any interrupted operation.

## Run the profile

Open the locally built disk image. In Terminal, use the name of its mounted volume.

```sh
/Volumes/M1Air/m1-air apply
```

From the build checkout you can also run `./dist/current/M1Air/m1-air apply`. The image contains the Rust runtime code and native probes, and needs only macOS system components. Developer programs are unnecessary to **use** the package. A fresh source checkout requires a build. Local build outputs are ignored by Git.

To accept all eligible automatic actions in one go, run this in a local foreground Terminal from the built checkout.

```sh
./dist/current/M1Air/m1-air apply -y
```

The aliases `-y` and `--yes` work before or after `apply` and `undo`. The flag accepts the Dock restart and a 15-second measurement before and after a fresh eligible change. Existing, managed and legacy settings remain protected. Check for legacy profiles in other checkouts yourself before using this flag. No prompts appear. Manual actions are listed without changing their confirmation records. Keep your original settings if you make manual changes independently. `undo -y` restores owned Dock changes and leaves manual reminders intact, returning 1 when they still need attention. Run interactive `undo` to review and clear them.

- Run without arguments to preview. `status` shows recorded choices. Add `--json` for automation. `doctor` checks the local model and helper digests.
- Run `apply` from a local foreground Terminal as the logged-in desktop user. Every question defaults to no. Confirm only settings whose current state you know. Skip missing controls, managed preferences and uncertain workload checks.
- D1 and D2 are automatic with consent. Both Dock preferences must be absent. Preexisting matching values remain unowned. Other combinations block writes. A change restarts only your Dock. No password is requested.
- A1–A4 guide Reduce Motion, Reduce Transparency, autoplay and cursor preferences. O1 prompts for idle OrbStack checks. H1 and S1 cover empty diagnostic windows. These steps require your own manual action and confirmation. No app is automatically closed.
- Run `undo` to review manual changes in reverse order and restore owned Dock keys still matching the applied values. A reminder can be cleared after restoring or deliberately retaining the current choice. Reopening an app does not recreate a session.
- Keep `~/Library/Application Support/M1Air/v1/profile.json` private. The journal survives ejecting the image. An interrupted write with ambiguous ownership blocks automatic removal. Review the stored state and live preferences before manual recovery. Never delete an existing preference merely because it matches the profile.
- A legacy `local-captures/dock-profile-active` in the working directory skips the pair. For another checkout decline the legacy-clear confirmation until you inspect it. There is no automated migration. Use the original [rollback instructions](../POWER.md#reversible-dock-changes) only for a verified earlier installation.
- Apply and undo are intentionally unavailable on other builds pending qualification. Keep the original manual choices for OS upgrades. Exit 0 means normal completion, including explicitly declined changes. Exit 1 signals incomplete work, 2 means invalid input or failed preflight, and 130 indicates input cancellation.

## Optional diagnostics

From the checkout after building, run any of these individually.

```sh
air=./dist/current/M1Air/m1-air
"$air" measure snapshot
"$air" measure gpu 10
mkdir -p local-captures
trial=$(mktemp -d local-captures/trial.XXXXXX)
"$air" measure capture --seconds 15 > "$trial/before.json"
# Make one reversible change, then repeat the same task.
"$air" measure capture --seconds 15 > "$trial/after.json"
"$air" compare "$trial/before.json" "$trial/after.json"
"$air" replay evidence/hardware/passes.csv
"$air" replay-power
"$air" measure check
"$air" measure bench
# Replace /path/to/project with a project containing a Makefile.
"$air" run --jobs 4 -- make -C /path/to/project
```

The last example executes your own project command. Job counts are scheduling hints. Measurements are optional. The two probe commands generate CPU load. Run captures with the same workload and power source, with the change between captures. Comparisons report sample summaries. Use three runs for a preliminary check and the [six-pair protocol](RESULTS.md#measure-your-own-workload) for reporting. Job timing, reported process power and device-tree frequencies cannot diagnose a forced hardware cap by themselves.

Use `measure capture --seconds 15 --export NEW_DIRECTORY` to include private process names, VM/GPU samples, disk throughput and boundary summaries. The directory must be new. No process arguments are requested. Keep redirected JSON private too. Shell redirection is controlled by the calling shell.

## Build and verify

Release builders need macOS on arm64, Rust 1.88.0 with Cargo and rustfmt, and Apple Command Line Tools with the macOS SDK. On this development Mac the ignored local Rust toolchain is detected by the build script. The repository pins the Rust toolchain and Cargo dependencies. From the root run

```sh
./packaging/build.zsh
```

The first source build downloads locked crates unless using the offline source kit. The script runs Rust tests, builds both helpers, signs them locally, embeds their final digests in the native binary, checks Mach-O platform and libraries, packages the read-only image, mounts it for smoke tests and prints the output paths. Successful builds appear under `dist/`. The CLI, manifest, notices, SBOM and DMG checksum are included.

`./packaging/offline-source.zsh` builds a source archive from a clean committed tree with vendored Rust dependencies and reruns the tests with an empty Cargo cache. Creating the kit requires access to the locked crate sources. Extract it on a builder with the pinned Rust and Apple toolchains. No Apple SDKs or proprietary developer tools are redistributed. For individual development tasks put Cargo on PATH, run `cargo fetch --locked` on an uncached source checkout, then run `cargo run --frozen --bin airbuild -- doctor`. Other tasks include `plan probes`, `test runtime`, `test sdk`, `test policy`, `test driverkit-host`, `test driverkit-native`, `inspect FILE`, `evidence FILE` and `test rom-test`. Research recipes reuse the repository's existing scripts and their [separate prerequisites](RUST-TOOLS-PLAN.md).

### Distribution controls

Local packaging does not upload anything. The separate maintainer-only `airbuild release --submit` path is designed to send the signed image to Apple for notarization. It requires a clean, independently approved commit, a reviewed project LICENSE, AIR_APPROVED_REVISION matching HEAD, AIR_DEVELOPER_ID naming a Developer ID Application identity and AIR_NOTARY_PROFILE naming a configured keychain profile. It is untested here. It does not publish a GitHub release. Do not invoke it without release authorization.

See the [original acceptance matrix](M1-AIR-PLAN.md#6-delivery-gates). Open work includes a reviewed license, independent audit, real signing and offline Gatekeeper checks, clean standard-user qualification, physical 16 GB and alternate GPU coverage, additional macOS builds, and real user-confirmed recovery trials. The release builder wraps local Apple tools. It does not replace their compiler, licensed SDKs or signing services.
