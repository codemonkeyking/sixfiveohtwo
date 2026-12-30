//! Messages of LocoNet, the bus between the devices of some model railroads (ADR
//! 0201), as far as they tell of the track power, a stop of all engines and
//! turnouts. The format is that of the LocoNet Personal Use Edition 1.0 by Digitrax.
//! This crate knows nothing of the machine or of a line.
//!
//! The first byte of a message is the only one with bit 7 set, and tells the length.
//! The last one makes the exclusive or of all `$FF`.

/// The number of the last turnout.
pub const TURNOUTS: u16 = 2048;

/// What a message says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Message {
    /// The track has power, or has none.
    Power(bool),
    /// Every engine is to stop, at once.
    Stop,
    /// The output of a turnout for closed or thrown goes on or off.
    Turnout { number: u16, closed: bool, on: bool },
    /// A good message about something else.
    Other,
}

/// Bytes that are no message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault;

/// Finds the messages in bytes.
#[derive(Default)]
pub struct Reader {
    bytes: Vec<u8>,
    /// The last byte has come, and the next one begins a message.
    done: bool,
    /// Nothing counts until the next first byte.
    lost: bool,
    /// The turnout whose state was asked for.
    asked: Option<u16>,
}

impl Reader {
    /// Takes a byte, and gives what is complete with it.
    pub fn take(&mut self, b: u8) -> Option<Result<Message, Fault>> {
        if b & 0x80 != 0 {
            let cut_off = !self.done && !self.bytes.is_empty();
            self.bytes = vec![b];
            (self.done, self.lost) = (false, false);
            return cut_off.then_some(Err(Fault));
        }
        if self.lost {
            return None;
        }
        if self.done || self.bytes.is_empty() {
            return Some(Err(self.lose()));
        }
        self.bytes.push(b);
        let length = match self.bytes[0] >> 5 & 3 {
            0 => 2,
            1 => 4,
            2 => 6,
            _ => usize::from(self.bytes[1]),
        };
        if length < 3 && self.bytes[0] >> 5 & 3 == 3 {
            return Some(Err(self.lose()));
        }
        if self.bytes.len() < length {
            return None;
        }
        if self.bytes.iter().fold(0, |sum, b| sum ^ b) != 0xff {
            return Some(Err(self.lose()));
        }
        self.done = true;
        Some(Ok(self.read()))
    }

    /// The bytes of the message that `take` gave last.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    fn lose(&mut self) -> Fault {
        self.bytes.clear();
        (self.done, self.lost) = (false, true);
        Fault
    }

    fn read(&mut self) -> Message {
        match *self.bytes {
            [0x82, _] => Message::Power(false),
            [0x83, _] => Message::Power(true),
            [0x85, _] => Message::Stop,
            // A request to move, with or without an answer.
            [0xb0 | 0xbd, low, high, _] => Message::Turnout {
                number: number(low, high),
                closed: high & 0x20 != 0,
                on: high & 0x10 != 0,
            },
            // The outputs of a turnout, of which one is on.
            [0xb1, low, high, _] if matches!(high & 0x70, 0x10 | 0x20) => Message::Turnout {
                number: number(low, high),
                closed: high & 0x20 != 0,
                on: true,
            },
            [0xbc, low, high, _] => {
                self.asked = Some(number(low, high));
                Message::Other
            }
            // The answer to that.
            [0xb4, 0x3c, state, _] => match self.asked.take() {
                Some(number) if state & 0x10 != 0 => Message::Turnout {
                    number,
                    closed: state & 0x20 != 0,
                    on: true,
                },
                _ => Message::Other,
            },
            // The data of an engine, in the older and the newer form.
            [0xe7, 14, slot, _, _, _, _, track, ..] | [0xe6, 21, _, slot, _, _, _, track, ..]
                if (1..0x78).contains(&slot) =>
            {
                Message::Power(power_is_on(track))
            }
            _ => Message::Other,
        }
    }
}

/// Of the byte about the track in the data of an engine.
fn power_is_on(track: u8) -> bool {
    track & 1 != 0
}

fn number(low: u8, high: u8) -> u16 {
    (u16::from(high & 0x0f) << 7 | u16::from(low)) + 1
}

/// Builds the message that has every engine stop.
pub fn stop() -> [u8; 2] {
    [0x85, !0x85]
}

/// Builds the message for a turnout, or none when there is no such number.
pub fn turnout(number: u16, closed: bool, on: bool) -> Option<[u8; 4]> {
    if !(1..=TURNOUTS).contains(&number) {
        return None;
    }
    let low = ((number - 1) & 0x7f) as u8;
    let high = ((number - 1) >> 7) as u8 | u8::from(closed) << 5 | u8::from(on) << 4;
    Some([0xb0, low, high, !(0xb0 ^ low ^ high)])
}
