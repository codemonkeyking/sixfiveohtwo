//! Loads assembly sources into the processor. It is the Rust version of the
//! Go package `internal/load`.

use std::path::Path;

use go65_assemble::{Error, assemble, assemble_file};
use go65_cpu::{Bus, Cpu, Outcome, RunOptions};

/// The default origin, just above the OS buffers (ADR 0067).
pub const PROGRAM: u16 = 0x0a00;

pub fn source<B: Bus>(c: &mut Cpu<B>, source: &str) -> Result<u16, Error> {
    assemble(c, source.as_bytes())
}

pub fn file<B: Bus>(c: &mut Cpu<B>, path: &Path) -> Result<u16, Error> {
    assemble_file(c, path)
}

/// Assembles a source and runs it from `addr`, or from its origin when that
/// is 0.
pub fn run<B: Bus>(c: &mut Cpu<B>, source: &str, addr: u16) -> Result<Outcome, Error> {
    let origin = self::source(c, source)?;
    let start = if addr == 0 { origin } else { addr };
    Ok(c.call_from_memory(start, RunOptions::default()))
}
