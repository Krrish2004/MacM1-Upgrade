#!/usr/bin/env python3
"""Verify the target metadata of an arm64 DriverKit object file."""

import argparse
import os
import struct
import sys


MH_MAGIC_64 = 0xFEEDFACF
CPU_TYPE_ARM64 = 0x0100000C
MH_OBJECT = 1
LC_BUILD_VERSION = 0x32
PLATFORM_DRIVERKIT = 10

MACH_HEADER = struct.Struct("<IiiIIIII")
LOAD_COMMAND = struct.Struct("<II")
BUILD_VERSION_FIELDS = struct.Struct("<IIII")
BUILD_TOOL_ENTRY = struct.Struct("<II")


def read_struct(object_file, layout, description):
    data = object_file.read(layout.size)
    if len(data) != layout.size:
        raise ValueError(f"truncated {description}")
    return layout.unpack(data)


def minimum_driverkit_os(object_file):
    magic, cpu_type, _, file_type, command_count, command_size, _, _ = read_struct(
        object_file, MACH_HEADER, "Mach-O header"
    )
    if magic != MH_MAGIC_64:
        raise ValueError("expected a little-endian 64-bit Mach-O file")
    if cpu_type != CPU_TYPE_ARM64:
        raise ValueError("expected arm64 architecture")
    if file_type != MH_OBJECT:
        raise ValueError("expected Mach-O file type MH_OBJECT")

    offset = MACH_HEADER.size
    commands_end = offset + command_size
    if command_size % 8 or command_count > command_size // LOAD_COMMAND.size:
        raise ValueError("invalid load-command count or total size")
    if commands_end > os.fstat(object_file.fileno()).st_size:
        raise ValueError("truncated load-command region")

    minimum_os = None
    for _ in range(command_count):
        remaining = commands_end - offset
        if remaining < LOAD_COMMAND.size:
            raise ValueError("truncated load-command header")
        object_file.seek(offset)
        command, size = read_struct(object_file, LOAD_COMMAND, "load-command header")
        if size < LOAD_COMMAND.size or size % 8 or size > remaining:
            raise ValueError("invalid load-command size")

        if command == LC_BUILD_VERSION:
            if minimum_os is not None:
                raise ValueError("duplicate LC_BUILD_VERSION")
            fixed_size = LOAD_COMMAND.size + BUILD_VERSION_FIELDS.size
            if size < fixed_size:
                raise ValueError("truncated LC_BUILD_VERSION")
            platform, minimum_os, _, tool_count = read_struct(
                object_file, BUILD_VERSION_FIELDS, "LC_BUILD_VERSION"
            )
            if size - fixed_size != tool_count * BUILD_TOOL_ENTRY.size:
                raise ValueError("invalid LC_BUILD_VERSION tool entries")
            if platform != PLATFORM_DRIVERKIT:
                raise ValueError("expected DriverKit platform (10) in LC_BUILD_VERSION")

        offset += size

    if offset != commands_end:
        raise ValueError("load commands do not fill their declared region")
    if minimum_os is None:
        raise ValueError("missing LC_BUILD_VERSION")
    return minimum_os >> 16, (minimum_os >> 8) & 0xFF, minimum_os & 0xFF


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("object_path", help="path to the Mach-O object file")
    args = parser.parse_args()

    try:
        with open(args.object_path, "rb") as object_file:
            major, minor, patch = minimum_driverkit_os(object_file)
    except (OSError, ValueError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1

    print(f"DriverKit arm64 Mach-O object metadata (minimum OS {major}.{minor}.{patch})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
