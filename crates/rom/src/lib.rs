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
