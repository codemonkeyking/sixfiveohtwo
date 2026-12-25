//! The program: options, runs of files, sessions, and what they leave behind.
//! It is the Rust version of the Go command `cmd/go65` without its window (ADR
//! 0139): where that one would open a window, this one uses the terminal.

mod audio;
mod interrupt;
mod number;
mod options;
mod run;
mod screenshot;
mod session;

pub use audio::Movie;
pub use options::{Build, Launch};
pub use run::System;
pub use screenshot::straight;
