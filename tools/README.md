# IA MCP and REA workflows

Run from the repo root. The bridge uses the MCP client from the installed IA checkout and starts a temporary stdio server. It works inside sessions whose tool lists predate registration. It supports the full IA catalog. Tool calls can write to the workspace, so check arguments before running them.

## Connect and inspect

Use Node and a built IA checkout with its dependencies installed. Put the ia launcher on PATH or set IA_ENTRY to the absolute path of scripts/ia.mjs. For native Codex discovery, check `codex mcp get ia`. On this machine IA is already enabled. A fresh Codex app server discovered 47 tools. The original chat used the direct bridge.

```sh
node tools/ia-mcp.mjs list
node tools/ia-mcp.mjs guide research_module
printf '%s\n' '{"action":"list"}' | node tools/ia-mcp.mjs call guided_workflows
```

Rendering a guide prints instructions. Follow the checks below to collect evidence.

## Check M1 driver metadata

With Python 3 and REA 6.10.1 on PATH, run `python3 tools/check.py`. It checks IA discovery, renders two guides and compares three installed driver plists with the saved reference. It ignores invocation-specific evidence IDs. Run `python3 tools/rea_providers.py` to see the extracted records. Review differences after an OS upgrade before updating any reference.

The 27 December 2026 check matched all three records. AppleT8103PMGR declares AppleARMIODevice as provider and AppleCLPC declares ApplePMGRNub. Plists describe matching rules. They cannot establish whether a driver is currently throttling the CPU.

## Compile and retain evidence

IA 1.1.0 rejected the REA 6.10.1 evidence schema. Use isolated REA 6.9.0 to capture fresh observations with its own bundle serializer. The following install is needed once per checkout. It leaves the global REA version in place.

```sh
npm install --prefix local-captures/rea69 --ignore-scripts --no-audit --no-fund rea-agents@6.9.0
./driverkit/preflight.zsh
./driverkit/check.zsh
tools/rea-driverkit.zsh
```

The script uses the selected Xcode or falls back to /Applications/Xcode.app when standalone command line tools are selected. It compiles DriverPower.cpp, checks the platform and object type, compares the SHA-256 digest with REA and validates the bundle. Each run writes a new directory under local-captures.

For an initialized IA workspace, run `tools/rea-driverkit.zsh --attach` to capture and retain a new bundle in the local IA ledger. The current Mac already has this ledger. A new clone needs its own IA project before attaching. Both .ia and local-captures are excluded from Git because they contain machine-specific paths and artifacts.

```sh
node tools/ia-mcp.mjs guide verify_delivery
python3 -c 'import json,os; print(json.dumps(dict(workspace=os.getcwd())))' | node tools/ia-mcp.mjs call evaluate_requirement_coverage
```

## Verification

On 27 December 2026, IA 1.1.0 exposed 47 tools and nine workflows. REA 6.9.0 policy and adapter bundles were accepted. IA reported one real pass and two missing checkpoints.

| Requirement | Observed result |
| --- | --- |
| Compile and inspect the adapter | Passed. ARM64 DriverKit 27.3 MH_OBJECT. IA returned SHA-256 `2c37c8e2d1fb929cfaca7196dc747ab0ee97fcdf0c3dcb5589921df6faf2ab3c`, matching the local object. Host simulation passed separately. |
| Deploy with authorized provisioning | Open. Zero valid local code-signing identities. Provider entitlement and successful extension activation remain unverified. |
| Demonstrate processor tuning | Open. No supported clock, voltage or wattage provider was demonstrated. The adapter requests device power states. |

These repo tools do not install a driver, modify battery warnings or change hardware limits. Repeat the deployment checks when signing or provider support changes.

## Guided checks on 27 December 2026

Run `python3 tools/guided.py services` to render IA research guidance, check the platform SDK, correlate installed REA metadata with IORegistry, count valid signing identities and read the local acceptance ledger if present. Run `python3 -B tools/rea_live.py` for just the service JSON. An unknown result means the query failed. A missing declaration fails the check.

AppleCLPC and AppleT8103PMGR were both present. The [DriverKit 27.3 audit](../evidence/cpu/driverkit-27.3.json) now reads the nested System/DriverKit framework tree and includes the LPW capability. The [device power declarations](https://developer.apple.com/documentation/driverkit/3325571-service_power_capabilities) and matching exports yielded no verified M1 processor control interface. Service presence and signing alone cannot establish one. The signing check still returned zero valid identities.

The [virtual ROM workflow](../firmware/README.md) exercises ARM64 reset code with a snapshot of the M1 tables. The two checks are repo tools backed by REA. IA planned their inputs in an isolated workspace and the local runner implements the steps in Python and assembly. Neither tool changes the native REA catalog.
