//! The ROM, and its 6502 sources.

/// Where the image lies.
pub const BASE: usize = 0xd000;

/// `$D000`-`$FFFF`, as `make tools` builds it from the sources (ADR 0161).
pub static IMAGE: &[u8; 0x3000] = include_bytes!("../../../rom/rom.bin");

pub const KERNAL: &str = include_str!("../../../rom/kernal.asm");
pub const MONITOR: &str = include_str!("../../../rom/monitor.asm");
/// The OS syscalls at $D900 with their table (ADR 0065).
pub const SHELL: &str = include_str!("../../../rom/shell.asm");
/// The monitor extension at $D000 (ADR 0063, 0105).
pub const MON_EXT: &str = include_str!("../../../rom/monext.asm");

/// The sources. No two of them write the same address.
pub const ALL: [&str; 4] = [KERNAL, MONITOR, SHELL, MON_EXT];

/// Sorts the sections of a source by their origins, because an
/// assembler writes from the origin upward (ADR 0169). What comes before the first one stays there.
pub fn sorted(source: &str) -> String {
    let origin = |line: &str| {
        let hex = line.strip_prefix("* = $")?.get(..4)?;
        u16::from_str_radix(hex, 16).ok()
    };
    let mut sections = vec![(0, String::new())];
    for line in source.lines() {
        if let Some(at) = origin(line) {
            sections.push((at, String::new()));
        }
        let (_, text) = sections.last_mut().expect("one is there");
        *text += &format!("{line}\n");
    }
    sections.sort_by_key(|&(at, _)| at);
    sections.into_iter().map(|(_, text)| text).collect()
}
