# Virtual ARM64 reset ROM

This is a 4 KiB diagnostic ROM for a custom Unicorn board. It runs from reset through table validation and halts at WFI. It has no OS loader, Apple hardware model or physical power controls. The [Apple silicon boot process](https://support.apple.com/guide/security/secac71d5623/web) begins with [immutable code fabricated into the SoC](https://support.apple.com/guide/security/secf020d1074/web). A virtual ROM cannot replace it. Keep the generated binary in the emulator.

## Reproduce on the M1 MacBook Air

Use the [IA and REA setup](../tools/README.md) with Clang, Python and REA 6.10.1 on PATH. From the repo root run

```sh
python3 -m pip install --only-binary :all: --target local-captures/m1flow/deps -r firmware/requirements.txt
PYTHONPATH="$PWD/local-captures/m1flow/deps" python3 tools/guided.py rom
```

The workflow renders IA verification guidance, compiles reset.S, checks REA's ELF identity against the object digest and extracts relocation-free code. Each run produces reset.o and reset.bin in a new local-captures/virtual-rom.* directory. Compare the ROM digest with the [reference results](../evidence/virtual-rom/results.json). Evidence IDs can vary with the capture location.

## Board contract

The reset PC is zero. Only a read-execute ROM page at zero and a read-write data page at 0x10000 are mapped. The host supplies little-endian 32-bit words containing 0x314D, two counts, then the E and P cluster lists in whole MHz. Each list must contain 1 to 32 strictly increasing positive values. Values come from the device tree via cpu-states.py. They describe advertised frequencies, without measuring current clocks or testing silicon limits.

The guest writes status and two maxima at 0x10200. Status 0 indicates success, 1 a bad tag, 2 invalid counts and 3 invalid ordering or zero frequency. Any error clears both maxima. Each test starts with a new machine and a 2,048 instruction budget.

Eight cases passed on 27 December 2026. These include the captured tables, two maximum-length lists, bad tag, empty and oversized lists, duplicate, descending and zero entries. Two builds produced identical ROM hashes. IA retained the REA 6.9 inspection of reset.o separately from hardware deployment checks.
