//! The 6502 processor of sixfiveohtwo: 151 documented NMOS opcodes, cycle
//! counts and decimal mode (ADR 0134). A bus can ask for a 65C02 instead.

mod branches;
mod bus;
mod cmos;
mod control;
mod core;
mod execute;
mod flags;
mod format;
mod math;
mod ops;
mod registers;
mod table;

pub use bus::{Bus, Flat, FlatCmos};
pub use core::{Core, MEMORY_SIZE};
pub use execute::{Cpu, Error, Outcome, RunOptions, Stop};
pub use format::parse_hex_bytes;
pub use table::{opcode_count, opcode_cycles};
