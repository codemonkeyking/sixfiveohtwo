//! The program: options, runs of files, sessions, and what they leave behind.
//! It is the Rust version of the Go command `cmd/go65` (ADR 0139, ADR 0140).

mod audio;
mod interrupt;
mod live;
mod number;
mod options;
mod run;
mod screenshot;
mod session;

pub use audio::Movie;
pub use options::{Build, Launch};
pub use run::System;
pub use screenshot::straight;
