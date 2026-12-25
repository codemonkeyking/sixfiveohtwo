//! The 6502 processor of sixfiveohtwo: 151 documented NMOS opcodes, cycle
//! counts and decimal mode. It is the Rust version of the Go package
//! `internal/cpu` (ADR 0133, 0134), and `make parity` compares the two.

mod branches;
mod bus;
mod control;
mod core;
mod execute;
mod flags;
mod format;
mod math;
mod ops;
mod registers;
mod table;

pub use bus::{Bus, Flat};
pub use core::{Core, MEMORY_SIZE};
pub use execute::{Cpu, Error, Outcome, RunOptions, Stop};
pub use format::parse_hex_bytes;
pub use table::{opcode_count, opcode_cycles};
