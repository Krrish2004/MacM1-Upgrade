"""Build and execute a reset ROM for a synthetic ARM64 board only."""
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

from elftools.elf.elffile import ELFFile
from unicorn import Uc, UC_ARCH_ARM64, UC_MODE_ARM, UC_PROT_READ, UC_PROT_EXEC, UC_PROT_WRITE
from unicorn.arm64_const import UC_ARM64_REG_PC

ROOT = Path(__file__).resolve().parents[1]
RAM = 0x10000
PAGE = 4096


def boot(image, words):
    cpu = Uc(UC_ARCH_ARM64, UC_MODE_ARM)
    cpu.mem_map(0, PAGE, UC_PROT_READ | UC_PROT_EXEC)
    cpu.mem_write(0, image)
    cpu.mem_map(RAM, PAGE, UC_PROT_READ | UC_PROT_WRITE)
    cpu.mem_write(RAM, struct.pack(f"<{len(words)}I", *words))
    cpu.mem_write(RAM + 512, b"\xff" * 12)
    cpu.emu_start(0, PAGE, count=2048)
    pc = cpu.reg_read(UC_ARM64_REG_PC)
    if pc < 4 or image[pc-4:pc] != bytes.fromhex("7f2003d5"):
        raise RuntimeError("Reset did not reach WFI within instruction budget")
    return struct.unpack("<3I", cpu.mem_read(RAM + 512, 12))


def build(out):
    obj = out / "reset.o"
    subprocess.run(["clang", "-target", "aarch64-none-elf", "-c",
                    ROOT / "firmware/reset.S", "-o", obj], check=True, timeout=30)
    result = json.loads(subprocess.check_output(
        ["rea", "inspect-binary-hardening", obj, "--json"], timeout=30))
    identity = result["subject"]["identity"]
    if (identity["format"] != "elf" or identity["architecture"] != "arm64"
            or identity["sha256"] != hashlib.sha256(obj.read_bytes()).hexdigest()):
        raise ValueError("REA object identity mismatch")
    with obj.open("rb") as src:
        elf = ELFFile(src)
        if any(s["sh_type"] in ("SHT_REL", "SHT_RELA") and s.data_size
               for s in elf.iter_sections()):
            raise ValueError("Unresolved relocations")
        code = elf.get_section_by_name(".text").data()
        start, = elf.get_section_by_name(".symtab").get_symbol_by_name("_start")
        if start["st_value"] or start["st_shndx"] != elf.get_section_index(".text"):
            raise ValueError("Entry point must be at ROM offset zero")
    if not 0 < len(code) <= PAGE:
        raise ValueError("Invalid ROM size")
    image = code.ljust(PAGE, b"\0")
    (out / "reset.bin").write_bytes(image)
    return image, result["evidence_id"]


def tables():
    output = subprocess.check_output([sys.executable, ROOT / "cpu-states.py"],
                                     text=True, timeout=20)
    rows = {line.split()[0]: list(map(int, line.split()[1:]))
            for line in output.splitlines() if line.startswith(("ECPU ", "PCPU "))}
    return rows["ECPU"], rows["PCPU"]


def main():
    captures = ROOT / "local-captures"
    captures.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(dir=captures, prefix="virtual-rom."))
    image, evidence = build(out)
    e, p = tables()
    tag = 0x314D
    cases = [
        ([tag, len(e), len(p), *e, *p], (0, max(e), max(p))),
        ([tag, 32, 32, *range(1, 33), *range(2, 34)], (0, 32, 33)),
        ([0, 1, 1, 1, 1], (1, 0, 0)),
        ([tag, 0, 1], (2, 0, 0)),
        ([tag, 1, 33], (2, 0, 0)),
        ([tag, 2, 1, 2, 2, 3], (3, 0, 0)),
        ([tag, 1, 2, 1, 3, 2], (3, 0, 0)),
        ([tag, 1, 1, 1, 0], (3, 0, 0)),
    ]
    for words, expected in cases:
        observed = boot(image, words)
        if observed != expected:
            raise RuntimeError(f"Expected {expected}, observed {observed}")
    print(json.dumps(dict(board="Unicorn virtual ARM64", passed=len(cases),
                          advertised_MHz=dict(ECPU=e, PCPU=p), object_evidence=evidence,
                          rom_sha256=hashlib.sha256(image).hexdigest()), indent=2))
    print(out, file=sys.stderr)


if __name__ == "__main__":
    main()
