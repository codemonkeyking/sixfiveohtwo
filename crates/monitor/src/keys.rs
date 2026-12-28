//! Turns what a terminal sends into the key bytes that programs read.

use std::io::{BufRead, BufReader, Read};
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError, sync_channel};
use std::thread;
use std::time::Duration;

use six_keyboard::Try;

pub const KEY_LEFT: u8 = 0x08;
pub const KEY_RIGHT: u8 = 0x15;
pub const KEY_UP: u8 = 0x10;
pub const KEY_DOWN: u8 = 0x0e;
pub const KEY_ESCAPE: u8 = 0x1b;
pub const KEY_BACKSPACE: u8 = 0x7f;
pub const KEY_PAGE_DOWN: u8 = 0x06;
pub const KEY_PAGE_UP: u8 = 0x02;
pub const KEY_INSERT: u8 = 0x0f;
pub const KEY_HOME: u8 = 0x01;
pub const KEY_END: u8 = 0x05;
pub(crate) const CTRL_C: u8 = 0x03;

/// Where a session's keys come from.
pub trait Keyboard {
    /// A key that is there, without waiting.
    fn poll(&mut self) -> Try {
        Try::Empty
    }

    /// Waits for a key. `None` means there will be no more.
    fn wait(&mut self) -> Option<u8>;

    /// Waits for a key, but only so long.
    fn wait_for(&mut self, most: Duration) -> Try {
        match self.poll() {
            Try::Empty => {
                thread::sleep(most);
                self.poll()
            }
            found => found,
        }
    }
}

pub(crate) fn normalize_key(b: u8) -> u8 {
    match b & 0x7f {
        b'\n' => b'\r',
        key => key,
    }
}

fn translate_key(b: u8) -> u8 {
    match normalize_key(b) {
        0x08 => KEY_BACKSPACE,
        key => key,
    }
}

/// The key at the start of `raw`, and how many bytes it takes: ESC [ A-D or
/// ESC O A-D is an arrow, H and F there are Home and End, ESC [ n ~ is Home (1
/// or 7), End (4 or 8), Insert (2), Delete (3, sent as
/// Backspace), Page Up (5) or Page Down (6), Backspace $08 becomes $7F, and LF
/// becomes CR.
fn first_key(raw: &[u8]) -> Option<(u8, usize)> {
    let sequence = match raw {
        [KEY_ESCAPE, b'[', b'2', b'~', ..] => Some((KEY_INSERT, 4)),
        [KEY_ESCAPE, b'[', b'3', b'~', ..] => Some((KEY_BACKSPACE, 4)),
        [KEY_ESCAPE, b'[', b'5', b'~', ..] => Some((KEY_PAGE_UP, 4)),
        [KEY_ESCAPE, b'[', b'6', b'~', ..] => Some((KEY_PAGE_DOWN, 4)),
        [KEY_ESCAPE, b'[', b'1' | b'7', b'~', ..] => Some((KEY_HOME, 4)),
        [KEY_ESCAPE, b'[', b'4' | b'8', b'~', ..] => Some((KEY_END, 4)),
        [KEY_ESCAPE, b'[' | b'O', b'H', ..] => Some((KEY_HOME, 3)),
        [KEY_ESCAPE, b'[' | b'O', b'F', ..] => Some((KEY_END, 3)),
        [KEY_ESCAPE, b'[' | b'O', b'A', ..] => Some((KEY_UP, 3)),
        [KEY_ESCAPE, b'[' | b'O', b'B', ..] => Some((KEY_DOWN, 3)),
        [KEY_ESCAPE, b'[' | b'O', b'C', ..] => Some((KEY_RIGHT, 3)),
        [KEY_ESCAPE, b'[' | b'O', b'D', ..] => Some((KEY_LEFT, 3)),
        _ => None,
    };
    sequence.or_else(|| Some((translate_key(*raw.first()?), 1)))
}

/// Turns the bytes of a terminal into key bytes.
pub fn translate_keys(mut raw: &[u8]) -> Vec<u8> {
    let mut keys = Vec::new();
    while let Some((key, n)) = first_key(raw) {
        keys.push(key);
        raw = &raw[n..];
    }
    keys
}

/// Reads one key. A sequence counts as one only if it arrived in one read, so
/// that a lone ESC stays one.
fn read_key(input: &mut impl BufRead) -> Option<u8> {
    let (key, n) = first_key(input.fill_buf().ok()?)?;
    input.consume(n);
    Some(key)
}

/// The keys of a terminal or a pipe, read ahead by a thread.
pub(crate) struct Terminals {
    keys: Receiver<u8>,
    /// The session has a cycle limit, and so outlives its input.
    limited: bool,
}

impl Terminals {
    pub fn new(input: impl Read + Send + 'static, limited: bool) -> Self {
        let (sender, keys) = sync_channel(256);
        thread::spawn(move || {
            let mut input = BufReader::with_capacity(4096, input);
            while let Some(key) = read_key(&mut input) {
                if sender.send(key).is_err() {
                    break;
                }
            }
        });
        Terminals { keys, limited }
    }
}

impl Keyboard for Terminals {
    fn poll(&mut self) -> Try {
        match self.keys.try_recv() {
            Ok(key) => Try::Key(key),
            Err(TryRecvError::Disconnected) if !self.limited => Try::Closed,
            Err(_) => Try::Empty,
        }
    }

    fn wait(&mut self) -> Option<u8> {
        self.keys.recv().ok()
    }

    fn wait_for(&mut self, most: Duration) -> Try {
        match self.keys.recv_timeout(most) {
            Ok(key) => Try::Key(key),
            Err(RecvTimeoutError::Timeout) => Try::Empty,
            Err(RecvTimeoutError::Disconnected) => Try::Closed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write, pipe};

    fn read_all(input: impl Read) -> Vec<u8> {
        let mut input = BufReader::new(input);
        std::iter::from_fn(|| read_key(&mut input)).collect()
    }

    #[test]
    fn sequences_are_one_key() {
        let raw = b"\x1b[6~\x1b[5~\x1b[2~\x1b[3~\x1b[A\x1bOB\x1b[C\x1bOD\x08\n\xc1\x1b[9~\x1b";
        let want = [
            KEY_PAGE_DOWN,
            KEY_PAGE_UP,
            KEY_INSERT,
            KEY_BACKSPACE,
            KEY_UP,
            KEY_DOWN,
            KEY_RIGHT,
            KEY_LEFT,
            KEY_BACKSPACE,
            b'\r',
            b'A',
            KEY_ESCAPE,
            b'[',
            b'9',
            b'~',
            KEY_ESCAPE,
        ];
        assert_eq!(translate_keys(raw), want);
        assert_eq!(read_all(Cursor::new(raw)), want);
    }

    #[test]
    fn home_and_end() {
        let raw = b"\x1b[H\x1bOH\x1b[1~\x1b[7~\x1b[F\x1bOF\x1b[4~\x1b[8~";
        assert_eq!(translate_keys(raw), [1, 1, 1, 1, 5, 5, 5, 5]);
    }

    #[test]
    fn an_escape_that_came_alone_stays_one() {
        let (reader, mut writer) = pipe().unwrap();
        writer.write_all(&[KEY_ESCAPE]).unwrap();
        let mut input = BufReader::new(reader);
        assert_eq!(read_key(&mut input), Some(KEY_ESCAPE));
        writer.write_all(b"[5~").unwrap();
        drop(writer);
        assert_eq!(read_all(input), b"[5~");
    }
}
