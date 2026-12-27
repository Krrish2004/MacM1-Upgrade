# M1 power interface review

REA with Hopper inspected the ARM64 slice of /usr/bin/cpuctl. The usage strings and local cpuctl(8) manual describe list, online and offline operations. The list query failed to acquire the privileged host port, so active CPU count was checked independently with hw.activecpu (8). No cores were taken offline.

- File SHA-256 `cd141dfd051abe12b3374486c0f71fedac9890a56eb77797d89149452c46ed8c`
- REA search evidence `ev_5ead48578f97bdb6ec811438c8a02791cd47b77e01703d9268ae5f7b6d47769a`

IORegistry confirmed AppleT8103PMGR on AppleARMIODevice and AppleCLPC on ApplePMGRNub. The [bundle evidence](rea.tsv) documents their metadata. A user client name does not specify supported operations. No private calls were issued.

The installed macOS SDK's DriverKit/IOService.iig describes SetPowerState as provider notification and ChangePowerState as a device low-power request. Neither accepts a CPU frequency or power budget. Apple's [DriverKit overview](https://developer.apple.com/documentation/driverkit) lists device families. No supported M1 CPU overclock interface was identified. At the initial check only Command Line Tools were installed. Xcode 27.3 is now installed. Installing Xcode alone would not supply a CPU control contract.

The [power policy and device-tree checks](states.txt) and [parallel workload results](../../POWER.md) cover different capabilities. The utility changes the selected stock policy or job concurrency. It cannot add firmware frequency states. No kernel extension, system extension or boot policy change was made.

## Public DriverKit power interface audit

REA inspected the installed com.apple.DriverKit framework bundle, version 1.0, using open_bundle_resources and inspect_plist. Evidence ev_ff95706ea1b20fba60f28238504aa193f8392ebb116a92c47144b03acb5c0257 identifies the framework only. The bundle exposed no standalone executable for REA to inspect.

The separate [SDK audit](../../driverkit-audit.py) reads IOService.iig and the framework linker stub. Run `./driverkit-audit.py` for the selected SDK, or pass `--sdk` and the path to another macOS SDK. The [14.5](driverkit-14.5.json) and [15.5](driverkit-15.5.json) results both show off, on and low states. Those two SDKs predate the running macOS 27.3.1. The name filter is a discovery aid and cannot establish the absence of undocumented hardware capabilities.

| Public method | Scope |
|---|---|
| [SetPowerState](https://developer.apple.com/documentation/driverkit/ioservice/setpowerstate) | Callback for a provider power transition |
| [ChangePowerState](https://developer.apple.com/documentation/driverkit/ioservice/changepowerstate) | Device state request using [capability flags](https://developer.apple.com/documentation/driverkit/3325571-service_power_capabilities) |
| SetPowerOverride, found in the 15.5 stub | Controls how child power demands affect the service |
| RequireMaxBusStall | Describes memory latency tolerance during device transfers |

Clock symbols found in the stub read time or compute deadlines. No reviewed method provides an M1 CPU frequency, voltage or package power-limit setter. Publishing a custom client protocol alone cannot supply that missing hardware operation. No driver was installed or settings changed.
