//! The window that shows the text page or the bitmap and gives keys to the
//! program (ADR 0140).

#[cfg(target_os = "macos")]
mod dock;
#[cfg(target_os = "macos")]
mod gamepad;
mod hands;
mod icon;
mod keys;
mod paint;
mod run;
mod screen;

pub use icon::icon;
pub use paint::{Canvas, place};
pub use run::{Opener, run};
pub use screen::{Painter, Picture, Screen};

/// The title of a window without a program.
const TITLE: &str = "sixfiveohtwo";
