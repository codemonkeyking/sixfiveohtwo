//! A serial device of the host, such as an interface on USB (ADR 0201).

use std::fs::{File, OpenOptions};
use std::io::{self, IsTerminal};
use std::process::Command;

/// 57600 baud, 8 data bits, no parity, 1 stop bit, and bytes as they are. The
/// standard library cannot set these.
const SETTINGS: [&str; 6] = ["57600", "raw", "-echo", "cs8", "-parenb", "-cstopb"];

/// Opens the device of a path and sets it.
pub fn open(path: &str) -> io::Result<File> {
    let device = OpenOptions::new().read(true).write(true).open(path)?;
    if !device.is_terminal() {
        return Err(io::Error::other("not a serial device"));
    }
    set(&device)?;
    Ok(device)
}

/// The settings hold while the device is open.
fn set(device: &File) -> io::Result<()> {
    let done = Command::new("stty")
        .args(SETTINGS)
        .stdin(device.try_clone()?)
        .output()
        .map_err(|err| io::Error::other(format!("stty: {err}")))?;
    if done.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&done.stderr);
    Err(io::Error::other(said.trim().to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_stty_says_is_in_the_error() {
        let err = set(&File::open("/dev/null").unwrap()).unwrap_err();
        assert!(err.to_string().starts_with("stty: "), "{err}");
    }
}
