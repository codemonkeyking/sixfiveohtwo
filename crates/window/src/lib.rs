//! The window that shows the text page or the bitmap and gives keys to the
//! program. It is the Rust version of the Go package `internal/display/window`,
//! with another font (ADR 0140).

mod keys;
mod paint;
mod run;
mod screen;

pub use paint::Canvas;
pub use run::{Opener, run};
pub use screen::{Painter, Picture, Screen};

/// The title of a window without a program.
const TITLE: &str = "sixfiveohtwo";
