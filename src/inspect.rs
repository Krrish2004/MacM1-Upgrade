use std::{fs, path::Path, str};

use object::macho::{CPU_TYPE_ARM64, LC_BUILD_VERSION, MH_EXECUTE, MH_MAGIC_64, MH_OBJECT};
use object::read::{archive::ArchiveFile, macho::MachOFile64};
use object::{LittleEndian, Object, ObjectSymbol};
use serde_json::{json, Value};

const PLATFORM_MACOS: u32 = 1;
const PLATFORM_DRIVERKIT: u32 = 10;
const MACH_HEADER_SIZE: usize = 32;
const COMMAND_HEADER_SIZE: usize = 8;
const BUILD_VERSION_SIZE: usize = 24;
const BUILD_TOOL_SIZE: usize = 8;

pub fn inspect(path: &Path) -> Result<Value, String> {
    let size = fs::metadata(path).map_err(|e| e.to_string())?;
    if !size.is_file() || size.len() > 64 * 1024 * 1024 {
        return Err("Expected a file up to 64 MiB".into());
    }
    let data = fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    inspect_bytes(&data).map_err(|error| format!("{}: {error}", path.display()))
}

fn inspect_bytes(data: &[u8]) -> Result<Value, String> {
    if data.starts_with(b"!<arch>\n") || data.starts_with(b"!<thin>\n") {
        let archive = ArchiveFile::parse(data).map_err(|error| error.to_string())?;
        let mut members = Vec::new();
        for member in archive.members() {
            let member = member.map_err(|error| error.to_string())?;
            let name = str::from_utf8(member.name())
                .map_err(|error| format!("invalid archive member name: {error}"))?;
            members.push(name.to_owned());
        }
        return Ok(json!({ "members": members }));
    }

    let (file_type, platform) = macho_metadata(data)?;
    let file = MachOFile64::<LittleEndian>::parse(data).map_err(|error| error.to_string())?;
    let mut defined = Vec::new();
    let mut undefined = Vec::new();
    for symbol in file.symbols() {
        let name = symbol.name().map_err(|error| error.to_string())?;
        if symbol.is_undefined() {
            undefined.push(name);
        } else {
            defined.push(name);
        }
    }
    defined.sort_unstable();
    undefined.sort_unstable();

    Ok(json!({
        "architecture": "arm64",
        "file_type": file_type,
        "platform": platform,
        "defined": defined,
        "undefined": undefined,
    }))
}

fn word(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap())
}

fn macho_metadata(data: &[u8]) -> Result<(u32, u32), &'static str> {
    let header = data
        .get(..MACH_HEADER_SIZE)
        .ok_or("truncated Mach-O header")?;
    if word(header, 0) != MH_MAGIC_64 {
        return Err("expected a thin little-endian 64-bit Mach-O file");
    }
    if word(header, 4) != CPU_TYPE_ARM64 {
        return Err("expected arm64 architecture");
    }
    let file_type = word(header, 12);
    if !matches!(file_type, MH_OBJECT | MH_EXECUTE) {
        return Err("expected Mach-O file type MH_OBJECT or MH_EXECUTE");
    }

    let command_count = word(header, 16) as usize;
    let command_size = word(header, 20) as usize;
    if command_size % 8 != 0 || command_count > command_size / COMMAND_HEADER_SIZE {
        return Err("invalid load-command count or total size");
    }
    let mut commands = data[MACH_HEADER_SIZE..]
        .get(..command_size)
        .ok_or("truncated load-command region")?;

    let mut platform = None;
    for _ in 0..command_count {
        if commands.len() < COMMAND_HEADER_SIZE {
            return Err("truncated load-command header");
        }
        let kind = word(commands, 0);
        let size = word(commands, 4) as usize;
        if size < COMMAND_HEADER_SIZE || size % 8 != 0 || size > commands.len() {
            return Err("invalid load-command size");
        }
        let (command, remaining) = commands.split_at(size);
        if kind == LC_BUILD_VERSION {
            if platform.is_some() {
                return Err("duplicate LC_BUILD_VERSION");
            }
            if size < BUILD_VERSION_SIZE {
                return Err("truncated LC_BUILD_VERSION");
            }
            let tool_count = word(command, 20) as usize;
            if tool_count != (size - BUILD_VERSION_SIZE) / BUILD_TOOL_SIZE {
                return Err("invalid LC_BUILD_VERSION tool entries");
            }
            platform = Some(word(command, 8));
        }
        commands = remaining;
    }
    if !commands.is_empty() {
        return Err("load commands do not fill their declared region");
    }
    match platform {
        Some(PLATFORM_MACOS) => Ok((file_type, PLATFORM_MACOS)),
        Some(PLATFORM_DRIVERKIT) if file_type == MH_OBJECT => Ok((file_type, PLATFORM_DRIVERKIT)),
        Some(_) => Err("unsupported LC_BUILD_VERSION platform for this Mach-O file type"),
        None => Err("missing LC_BUILD_VERSION"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use object::macho::LC_SYMTAB;

    fn words(values: &[u32]) -> Vec<u8> {
        values
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect()
    }

    fn image(file_type: u32, commands: &[Vec<u8>]) -> Vec<u8> {
        let mut data = words(&[
            MH_MAGIC_64,
            CPU_TYPE_ARM64,
            0,
            file_type,
            commands.len() as u32,
            commands.iter().map(|command| command.len() as u32).sum(),
            0,
            0,
        ]);
        for command in commands {
            data.extend_from_slice(command);
        }
        data
    }

    fn build_version(platform: u32) -> Vec<u8> {
        words(&[LC_BUILD_VERSION, 24, platform, 0, 0, 0])
    }

    fn replace_word(data: &mut [u8], offset: usize, value: u32) {
        data[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    #[test]
    fn inspects_supported_macho_targets() {
        for (file_type, platform) in [
            (MH_OBJECT, PLATFORM_MACOS),
            (MH_EXECUTE, PLATFORM_MACOS),
            (MH_OBJECT, PLATFORM_DRIVERKIT),
        ] {
            let command = words(&[LC_BUILD_VERSION, 32, platform, 0, 0, 1, 1, 0]);
            assert_eq!(
                inspect_bytes(&image(file_type, &[command])).unwrap(),
                json!({
                    "architecture": "arm64",
                    "file_type": file_type,
                    "platform": platform,
                    "defined": [],
                    "undefined": [],
                })
            );
        }
    }

    #[test]
    fn sorts_symbols_and_retains_mach_o_spelling() {
        let strings = b"\0_z\0_missing\0_a\0";
        let symbol_offset = 32 + 24 + 24;
        let string_offset = symbol_offset + 3 * 16;
        let symtab = words(&[
            LC_SYMTAB,
            24,
            symbol_offset,
            3,
            string_offset,
            strings.len() as u32,
        ]);
        let mut data = image(MH_OBJECT, &[build_version(PLATFORM_MACOS), symtab]);
        // n_strx, then n_type/n_sect/n_desc, then the two words of n_value.
        data.extend(words(&[1, 3, 42, 0, 4, 1, 0, 0, 13, 3, 7, 0]));
        data.extend_from_slice(strings);
        let report = inspect_bytes(&data).unwrap();
        assert_eq!(report["defined"], json!(["_a", "_z"]));
        assert_eq!(report["undefined"], json!(["_missing"]));
    }

    #[test]
    fn rejects_unsupported_headers_and_bad_command_regions() {
        let valid = image(MH_OBJECT, &[build_version(PLATFORM_MACOS)]);
        assert!(inspect_bytes(&valid[..31]).is_err());
        for (offset, value) in [
            (0, 0xcffa_edfe), // Swapped magic.
            (0, 0xbeba_feca), // Fat magic.
            (4, 7),           // Non-arm64 CPU.
            (12, 6),          // Unsupported file type.
            (16, 4),          // Too many commands for the region.
            (16, 2),          // No second command header.
            (16, 0),          // Commands leave declared bytes unused.
            (20, 23),         // Misaligned region.
            (20, 32),         // Region extends past EOF.
            (36, 0),          // Command shorter than its header.
            (36, 20),         // Misaligned command.
            (36, 32),         // Command extends past its region.
        ] {
            let mut data = valid.clone();
            replace_word(&mut data, offset, value);
            assert!(
                inspect_bytes(&data).is_err(),
                "offset {offset}, value {value}"
            );
        }
    }

    #[test]
    fn rejects_bad_build_versions_and_platforms() {
        let macos = build_version(PLATFORM_MACOS);
        let bad_commands = [
            vec![],
            vec![macos.clone(), macos],
            vec![words(&[LC_BUILD_VERSION, 16, PLATFORM_MACOS, 0])],
            vec![words(&[
                LC_BUILD_VERSION,
                24,
                PLATFORM_MACOS,
                0,
                0,
                u32::MAX,
            ])],
            vec![words(&[
                LC_BUILD_VERSION,
                32,
                PLATFORM_MACOS,
                0,
                0,
                0,
                1,
                0,
            ])],
            vec![build_version(2)],
        ];
        for commands in bad_commands {
            assert!(inspect_bytes(&image(MH_OBJECT, &commands)).is_err());
        }
        assert!(inspect_bytes(&image(MH_EXECUTE, &[build_version(PLATFORM_DRIVERKIT)])).is_err());
    }

    #[test]
    fn lists_archive_members_in_order_and_rejects_truncation() {
        let mut data = b"!<arch>\n".to_vec();
        for name in ["z.o/", "a.o/"] {
            let header = format!("{name:<16}{:<12}{:<6}{:<6}{:<8}{:<10}`\n", 0, 0, 0, 644, 0);
            data.extend_from_slice(header.as_bytes());
        }
        assert_eq!(
            inspect_bytes(&data).unwrap(),
            json!({ "members": ["z.o", "a.o"] })
        );
        assert!(inspect_bytes(&data[..data.len() - 1]).is_err());
    }
}
