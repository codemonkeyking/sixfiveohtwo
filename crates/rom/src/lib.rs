//! The 6502 sources of the ROM. It is the Rust version of the Go package
//! `rom`.

pub const KERNAL: &str = include_str!("../../../rom/kernal.asm");
pub const MONITOR: &str = include_str!("../../../rom/monitor.asm");
/// The OS shell image at $D900 with its syscall table (ADR 0065).
pub const SHELL: &str = include_str!("../../../rom/shell.asm");
/// The monitor extension image at $D000 (ADR 0063, 0105).
pub const MON_EXT: &str = include_str!("../../../rom/monext.asm");

/// All of them, in the order they are assembled.
pub const ALL: [&str; 4] = [KERNAL, MONITOR, SHELL, MON_EXT];
