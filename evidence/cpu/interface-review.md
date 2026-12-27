# M1 power interface review

REA with Hopper inspected the ARM64 slice of /usr/bin/cpuctl. The usage strings and local cpuctl(8) manual describe list, online and offline operations. The list query failed to acquire the privileged host port, so active CPU count was checked independently with hw.activecpu (8). No cores were taken offline.

- File SHA-256 `cd141dfd051abe12b3374486c0f71fedac9890a56eb77797d89149452c46ed8c`
- REA search evidence `ev_5ead48578f97bdb6ec811438c8a02791cd47b77e01703d9268ae5f7b6d47769a`

IORegistry confirmed AppleT8103PMGR on AppleARMIODevice and AppleCLPC on ApplePMGRNub. The [bundle evidence](rea.tsv) documents their metadata. A user client name does not specify supported operations. No private calls were issued.

The installed macOS SDK's DriverKit/IOService.iig describes SetPowerState as provider notification and ChangePowerState as a device low-power request. Neither accepts a CPU frequency or power budget. Apple's [DriverKit overview](https://developer.apple.com/documentation/driverkit) lists device families. No supported M1 CPU overclock interface was identified. Command Line Tools are installed, with no full Xcode installation found. Installing Xcode alone would not supply a CPU control contract.

The [power policy and device-tree checks](states.txt) and [parallel workload results](../../POWER.md) cover different capabilities. The utility changes the selected stock policy or job concurrency. It cannot add firmware frequency states. No kernel extension, system extension or boot policy change was made.
