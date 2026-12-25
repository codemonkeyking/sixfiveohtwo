//! Raw terminal input. It is the Rust version of the Go package `internal/tty`.

use std::fs::File;
use std::os::fd::AsFd;

use rustix::termios::{
    InputModes, LocalModes, OptionalActions, SpecialCodeIndex, Termios, tcgetattr, tcsetattr,
};

/// Puts a terminal back as it was when this is dropped.
pub struct Raw(Option<(File, Termios)>);

/// Has a terminal give each key at once and not echo it. It does nothing to
/// anything else.
pub fn raw(input: impl AsFd) -> Raw {
    Raw(make_raw(input))
}

fn make_raw(input: impl AsFd) -> Option<(File, Termios)> {
    let old = tcgetattr(&input).ok()?;
    let file = File::from(input.as_fd().try_clone_to_owned().ok()?);
    let mut raw = old.clone();
    raw.input_modes -=
        InputModes::BRKINT | InputModes::ICRNL | InputModes::ISTRIP | InputModes::IXON;
    // ISIG stays, so Ctrl+C in a terminal still ends go65. Without it ^C is the
    // byte $03, which BRK frames never read.
    raw.local_modes -= LocalModes::ECHO | LocalModes::ICANON | LocalModes::IEXTEN;
    raw.special_codes[SpecialCodeIndex::VMIN] = 1;
    raw.special_codes[SpecialCodeIndex::VTIME] = 0;
    tcsetattr(&input, OptionalActions::Now, &raw).ok()?;
    Some((file, old))
}

impl Drop for Raw {
    fn drop(&mut self) {
        if let Some((file, old)) = &self.0 {
            // The terminal may be gone, and then so is its state.
            let _ = tcsetattr(file, OptionalActions::Now, old);
        }
    }
}
